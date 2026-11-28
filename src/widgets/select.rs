use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::overlay::OverlayMenuItem;
use crate::widgets::{
    is_keyboard_focus_event, request_widget_redraw, set_constraints_col_span, set_constraints_flex,
    set_constraints_visible, set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

struct SelectState {
    widget_id: String,
    options: Vec<String>,
    selected: Option<usize>,
    placeholder: String,
    invalid: bool,
    hovered: bool,
    focused: bool,
    popup_open: bool,
    disabled: bool,
    parent_is_card: bool,
    on_change: Option<Py<PyAny>>,
}

fn open_modern_select_overlay(
    window_id: u64,
    trigger: &fltk::widget::Widget,
    state: &Rc<RefCell<SelectState>>,
) {
    let (opts, current_sel) = {
        let st = state.borrow();
        if st.disabled || st.options.is_empty() {
            return;
        }
        (st.options.clone(), st.selected)
    };

    let Some((overlay_host, win_w, win_h)) = runtime::window_overlay_and_size(window_id) else {
        return;
    };

    let items: Vec<OverlayMenuItem> = opts
        .into_iter()
        .enumerate()
        .map(|(idx, label)| OverlayMenuItem {
            label,
            icon: None,
            shortcut_hint: None,
            checked: current_sel == Some(idx),
            disabled: false,
            divider_after: false,
        })
        .collect();

    state.borrow_mut().popup_open = true;
    request_widget_redraw(trigger);

    let st_pick = Rc::clone(state);
    let trig_pick = trigger.clone();
    let on_pick: Rc<dyn Fn(usize)> = Rc::new(move |idx: usize| {
        let changed = {
            let mut st = st_pick.borrow_mut();
            st.popup_open = false;
            let diff = st.selected != Some(idx);
            st.selected = Some(idx);
            diff
        };
        request_widget_redraw(&trig_pick);
        if changed {
            emit_select_change(&st_pick);
        }
    });

    let st_dismiss = Rc::clone(state);
    let trig_dismiss = trigger.clone();
    let on_dismiss: Rc<dyn Fn()> = Rc::new(move || {
        st_dismiss.borrow_mut().popup_open = false;
        request_widget_redraw(&trig_dismiss);
    });

    overlay_host.open_menu(
        trigger.x(),
        trigger.y(),
        trigger.w(),
        trigger.h(),
        win_w,
        win_h,
        items,
        current_sel,
        on_pick,
        Some(on_dismiss),
    );
}

fn emit_select_change(state: &Rc<RefCell<SelectState>>) {
    let extracted = Python::with_gil(|py| {
        let st = state.borrow();
        let idx = st.selected?;
        let val = st.options.get(idx)?.clone();
        st.on_change
            .as_ref()
            .map(|cb| (cb.clone_ref(py), st.widget_id.clone(), idx, val))
    });
    if let Some((cb, wid, idx, val)) = extracted {
        let ev = Event::new(wid, "change", None, None)
            .with_text(val)
            .with_index(Some(idx));
        runtime::dispatch_event(&cb, ev);
    }
}

/// Shadcn-inspired dropdown Select widget built on a pure custom `Widget` (eliminating native
/// `Fl_Menu_Button` double-popup and bevel-box artifacts) with a single aligned popup menu.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Select {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<SelectState>>,
}

impl Select {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Select '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Select {
    #[new]
    #[pyo3(signature = (options, value=None, placeholder="Select..."))]
    pub fn new(options: Vec<String>, value: Option<&str>, placeholder: &str) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("select")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let selected = match value {
            Some(v) => {
                let pos = options.iter().position(|o| o == v).ok_or_else(|| {
                    MfltkError::General(format!(
                        "Initial Select value '{v}' is not present in options."
                    ))
                })?;
                Some(pos)
            }
            None => None,
        };

        let iw = 200;
        let ih = 36;
        let mut fltk_widget = fltk::widget::Widget::default().with_size(iw, ih);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk_widget.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(SelectState {
            widget_id: widget_id.clone(),
            options,
            selected,
            placeholder: placeholder.to_string(),
            invalid: false,
            hovered: false,
            focused: false,
            popup_open: false,
            disabled: false,
            parent_is_card,
            on_change: None,
        }));

        let state_for_draw = Rc::clone(&state);
        fltk_widget.draw(move |m| {
            let palette = runtime::current_theme_unchecked();
            let (
                display_text,
                is_placeholder,
                is_invalid,
                is_hovered,
                is_focused,
                is_open,
                is_disabled,
                is_card,
            ) = {
                let st = state_for_draw.borrow();
                let current = st.selected.and_then(|i| st.options.get(i).cloned());
                let (txt, ph) = match current {
                    Some(v) => (v, false),
                    None => (st.placeholder.clone(), true),
                };
                (
                    txt,
                    ph,
                    st.invalid,
                    st.hovered,
                    st.focused,
                    st.popup_open,
                    st.disabled,
                    st.parent_is_card,
                )
            };

            let outer_surface = if is_card {
                palette.card
            } else {
                palette.background
            };
            primitives::clear_surface(m.x(), m.y(), m.w(), m.h(), outer_surface);

            let fill = if is_disabled {
                palette.disabled_bg
            } else {
                palette.input_bg
            };
            let border = if is_disabled {
                palette.disabled_border
            } else if is_invalid {
                palette.danger
            } else if is_open {
                palette.focus_ring
            } else if is_hovered {
                palette.muted_foreground
            } else {
                palette.border
            };
            primitives::draw_rounded_box(
                m.x(),
                m.y(),
                m.w(),
                m.h(),
                palette.radius_small,
                fill,
                Some(border),
            );

            if (is_focused || is_open) && !is_disabled {
                primitives::draw_focus_ring_with_fill(
                    m.x(),
                    m.y(),
                    m.w(),
                    m.h(),
                    palette.radius_small,
                    if is_invalid {
                        palette.danger
                    } else {
                        palette.focus_ring
                    },
                    fill,
                );
            }
            primitives::set_ambient_surface(fill);

            let fg = if is_disabled {
                palette.disabled_foreground
            } else if is_placeholder {
                palette.muted_foreground
            } else {
                palette.foreground
            };

            primitives::draw_label_text(
                &display_text,
                m.x() + 12,
                m.y(),
                (m.w() - 36).max(0),
                m.h(),
                Font::Helvetica,
                14,
                fg,
                Align::Left | Align::Inside | Align::Clip,
            );

            let arrow_col = if is_disabled {
                palette.disabled_foreground
            } else {
                palette.muted_foreground
            };
            if is_open {
                primitives::draw_chevron_up(
                    m.x() + m.w() - 16,
                    m.y() + m.h() / 2,
                    4,
                    arrow_col,
                );
            } else {
                primitives::draw_chevron_down(
                    m.x() + m.w() - 16,
                    m.y() + m.h() / 2,
                    4,
                    arrow_col,
                );
            }
        });

        let state_for_handle = Rc::clone(&state);
        let lifecycle_for_handle = Rc::clone(&lifecycle);
        fltk_widget.handle(move |m, ev| {
            if lifecycle_for_handle.is_closed() {
                return false;
            }
            match ev {
                FltkEvent::Enter => {
                    let ok = {
                        let mut st = state_for_handle.borrow_mut();
                        if st.disabled {
                            false
                        } else {
                            st.hovered = true;
                            true
                        }
                    };
                    if ok {
                        if let Some(mut win) = m.window() {
                            win.set_cursor(Cursor::Hand);
                        }
                        request_widget_redraw(m);
                    }
                    true
                }
                FltkEvent::Leave => {
                    state_for_handle.borrow_mut().hovered = false;
                    if let Some(mut win) = m.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    request_widget_redraw(m);
                    true
                }
                FltkEvent::Focus => {
                    let ok = {
                        let mut st = state_for_handle.borrow_mut();
                        if st.disabled {
                            false
                        } else {
                            st.focused = is_keyboard_focus_event();
                            true
                        }
                    };
                    if ok {
                        request_widget_redraw(m);
                    }
                    ok
                }
                FltkEvent::Unfocus => {
                    state_for_handle.borrow_mut().focused = false;
                    request_widget_redraw(m);
                    true
                }
                FltkEvent::Push => {
                    if runtime::ev_mouse_button() != MouseButton::Left {
                        return false;
                    }
                    let can_open = {
                        let st = state_for_handle.borrow();
                        !st.disabled && !st.options.is_empty()
                    };
                    if !can_open {
                        return false;
                    }
                    open_modern_select_overlay(
                        lifecycle_for_handle.window_id,
                        m,
                        &state_for_handle,
                    );
                    true
                }
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    if key == Key::Enter || key == Key::from_char(' ') {
                        let can_open = {
                            let st = state_for_handle.borrow();
                            !st.disabled && !st.options.is_empty()
                        };
                        if can_open {
                            open_modern_select_overlay(
                                lifecycle_for_handle.window_id,
                                m,
                                &state_for_handle,
                            );
                        }
                        return true;
                    }
                    let changed = {
                        let mut st = state_for_handle.borrow_mut();
                        if st.disabled || st.options.is_empty() {
                            false
                        } else {
                            let count = st.options.len();
                            let next = if key == Key::Down {
                                Some(st.selected.map_or(0, |i| (i + 1) % count))
                            } else if key == Key::Up {
                                Some(st.selected.map_or(0, |i| (i + count - 1) % count))
                            } else {
                                None
                            };
                            if let Some(n_idx) = next {
                                let diff = st.selected != Some(n_idx);
                                st.selected = Some(n_idx);
                                diff
                            } else {
                                false
                            }
                        }
                    };
                    if changed {
                        request_widget_redraw(m);
                        emit_select_change(&state_for_handle);
                        return true;
                    }
                    false
                }
                _ => false,
            }
        });

        let state_for_cleanup = Rc::clone(&state);
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if let Ok(mut st) = state_for_cleanup.try_borrow_mut() {
                st.on_change = None;
            }
        })?;

        let mut lc = LayoutConstraints::new(iw, ih, false, true);
        let st_inv = Rc::clone(&state);
        let w_inv = fltk_widget.clone();
        lc.set_invalid_hook = Some(Rc::new(move |inv| {
            st_inv.borrow_mut().invalid = inv;
            request_widget_redraw(&w_inv);
        }));
        let constraints = Rc::new(RefCell::new(lc));

        parent.add_child(ChildElement::leaf(
            fltk_widget.clone(),
            Rc::clone(&constraints),
        ))?;

        Ok(Self {
            widget_id,
            fltk_widget,
            lifecycle,
            parent,
            constraints,
            state,
        })
    }

    #[getter]
    pub fn value(&self) -> PyResult<Option<String>> {
        self.ensure_alive()?;
        let st = self.state.borrow();
        Ok(st.selected.and_then(|i| st.options.get(i).cloned()))
    }

    #[getter]
    pub fn selected_index(&self) -> PyResult<Option<usize>> {
        self.ensure_alive()?;
        Ok(self.state.borrow().selected)
    }

    pub fn set_value<'py>(slf: Bound<'py, Self>, value: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            let pos = st.options.iter().position(|o| o == value).ok_or_else(|| {
                MfltkError::General(format!("Select value '{value}' is not in options."))
            })?;
            st.selected = Some(pos);
            drop(st);
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn set_options<'py>(
        slf: Bound<'py, Self>,
        options: Vec<String>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                st.options = options;
                st.selected = None;
            }
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[pyo3(signature = (disabled=true))]
    pub fn disabled<'py>(slf: Bound<'py, Self>, disabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().disabled = disabled;
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[pyo3(signature = (invalid=true))]
    pub fn invalid<'py>(slf: Bound<'py, Self>, invalid: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().invalid = invalid;
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[getter]
    pub fn is_invalid(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.state.borrow().invalid)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(MfltkError::Layout(format!("Select width must be > 0, got {width}.")).into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.constraints.borrow_mut().explicit_width = Some(width);
            this.parent.request_relayout();
        }
        Ok(slf)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if height <= 0 {
            return Err(
                MfltkError::Layout(format!("Select height must be > 0, got {height}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.constraints.borrow_mut().explicit_height = Some(height);
            this.parent.request_relayout();
        }
        Ok(slf)
    }

    pub fn on_change<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "Select.on_change expects a callable accepting an Event parameter.".to_string(),
                )
                .into());
            }
            this.state.borrow_mut().on_change = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_visible(&this.constraints, &this.fltk_widget, &this.parent, visible);
        }
        Ok(slf)
    }

    pub fn tooltip<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_widget_tooltip(&this.fltk_widget, text);
        }
        Ok(slf)
    }

    pub fn flex<'py>(slf: Bound<'py, Self>, weight: f32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_flex(&this.constraints, &this.parent, weight)?;
        }
        Ok(slf)
    }

    pub fn col_span<'py>(slf: Bound<'py, Self>, span: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_col_span(&this.constraints, &this.parent, span)?;
        }
        Ok(slf)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let w = &self.fltk_widget;
        Ok((w.x(), w.y(), w.w(), w.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.widget_id.clone())
    }
}
