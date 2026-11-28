use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::{
    is_keyboard_focus_event, request_widget_redraw, set_constraints_col_span, set_constraints_flex,
    set_constraints_visible, set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::draw;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

struct CheckboxState {
    widget_id: String,
    label: String,
    checked: bool,
    hovered: bool,
    focused: bool,
    disabled: bool,
    parent_is_card: bool,
    on_change: Option<Py<PyAny>>,
}

fn measure_checkbox_intrinsic(label: &str) -> (i32, i32) {
    draw::set_font(Font::Helvetica, 14);
    let (mw, _) = draw::measure(label, false);
    let text_w = if label.is_empty() {
        0
    } else if mw > 0 {
        mw + 10
    } else {
        (label.chars().count() as i32) * 8 + 10
    };
    (20 + text_w, 28)
}

fn emit_checkbox_change(state: &Rc<RefCell<CheckboxState>>, mx: Option<i32>, my: Option<i32>) {
    let extracted = Python::with_gil(|py| {
        let st = state.borrow();
        st.on_change
            .as_ref()
            .map(|cb| (cb.clone_ref(py), st.widget_id.clone(), st.checked))
    });
    if let Some((cb, wid, checked)) = extracted {
        let ev = Event::new(wid, "change", mx, my).with_bool(checked);
        runtime::dispatch_event(&cb, ev);
    }
}

/// Custom-drawn modern Checkbox control with vector checkmark, label, and focus ring.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Checkbox {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<CheckboxState>>,
    i18n_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_hook: Cell<bool>,
}

impl Checkbox {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Checkbox '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Checkbox {
    #[new]
    #[pyo3(signature = (label="", checked=false))]
    pub fn new(label: &str, checked: bool) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("checkbox")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let (iw, ih) = measure_checkbox_intrinsic(label);
        let mut fltk_widget = fltk::widget::Widget::default().with_size(iw, ih);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk_widget.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(CheckboxState {
            widget_id: widget_id.clone(),
            label: label.to_string(),
            checked,
            hovered: false,
            focused: false,
            disabled: false,
            parent_is_card,
            on_change: None,
        }));

        let state_for_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let palette = runtime::current_theme_unchecked();
            let (label_txt, is_checked, is_hovered, is_focused, is_disabled, is_card) = {
                let st = state_for_draw.borrow();
                (
                    st.label.clone(),
                    st.checked,
                    st.hovered,
                    st.focused,
                    st.disabled,
                    st.parent_is_card,
                )
            };

            let outer_surface = if is_card {
                palette.card
            } else {
                palette.background
            };
            primitives::clear_surface(w.x(), w.y(), w.w(), w.h(), outer_surface);

            let box_size = 18;
            let bx = w.x() + 2;
            let by = w.y() + (w.h() - box_size) / 2;

            let (fill, border_col) = if is_disabled {
                (palette.disabled_bg, Some(palette.disabled_border))
            } else if is_checked {
                let bg = if is_hovered {
                    palette.primary_hover
                } else {
                    palette.primary
                };
                (bg, None)
            } else {
                let border = if is_hovered {
                    palette.muted_foreground
                } else {
                    palette.border
                };
                (palette.input_bg, Some(border))
            };

            primitives::draw_rounded_box(bx, by, box_size, box_size, 4, fill, border_col);

            if is_checked {
                let check_col = if is_disabled {
                    palette.disabled_foreground
                } else {
                    palette.primary_foreground
                };
                primitives::draw_checkmark(bx, by, box_size, check_col);
            }

            if is_focused && !is_disabled {
                primitives::draw_focus_ring(
                    bx - 2,
                    by - 2,
                    box_size + 4,
                    box_size + 4,
                    6,
                    palette.focus_ring,
                );
            }

            if !label_txt.is_empty() {
                let fg = if is_disabled {
                    palette.disabled_foreground
                } else {
                    palette.foreground
                };
                let tx = bx + box_size + 8;
                let tw = (w.x() + w.w() - tx).max(0);
                primitives::draw_label_text(
                    &label_txt,
                    tx,
                    w.y(),
                    tw,
                    w.h(),
                    Font::Helvetica,
                    14,
                    fg,
                    Align::Left | Align::Inside | Align::Clip,
                );
            }
        });

        let state_for_handle = Rc::clone(&state);
        let lifecycle_for_handle = Rc::clone(&lifecycle);
        fltk_widget.handle(move |w, ev| {
            if lifecycle_for_handle.is_closed() {
                return false;
            }
            match ev {
                FltkEvent::Enter => {
                    let enabled = {
                        let mut st = state_for_handle.borrow_mut();
                        if st.disabled {
                            false
                        } else {
                            st.hovered = true;
                            true
                        }
                    };
                    if enabled {
                        if let Some(mut win) = w.window() {
                            win.set_cursor(Cursor::Hand);
                        }
                        w.redraw();
                    }
                    true
                }
                FltkEvent::Leave => {
                    state_for_handle.borrow_mut().hovered = false;
                    if let Some(mut win) = w.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    w.redraw();
                    true
                }
                FltkEvent::Focus => {
                    let can_focus = {
                        let mut st = state_for_handle.borrow_mut();
                        if st.disabled {
                            false
                        } else {
                            st.focused = is_keyboard_focus_event();
                            true
                        }
                    };
                    if can_focus {
                        request_widget_redraw(w);
                    }
                    can_focus
                }
                FltkEvent::Unfocus => {
                    state_for_handle.borrow_mut().focused = false;
                    request_widget_redraw(w);
                    true
                }
                FltkEvent::Push => {
                    if runtime::ev_mouse_button() != MouseButton::Left {
                        return false;
                    }
                    let toggled = {
                        let mut st = state_for_handle.borrow_mut();
                        if st.disabled {
                            false
                        } else {
                            st.checked = !st.checked;
                            st.focused = false;
                            true
                        }
                    };
                    if toggled {
                        let _ = w.take_focus();
                        request_widget_redraw(w);
                        emit_checkbox_change(
                            &state_for_handle,
                            Some(runtime::ev_x()),
                            Some(runtime::ev_y()),
                        );
                    }
                    toggled
                }
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    if key == Key::from_char(' ') || key == Key::Enter {
                        let toggled = {
                            let mut st = state_for_handle.borrow_mut();
                            if st.disabled {
                                false
                            } else {
                                st.checked = !st.checked;
                                true
                            }
                        };
                        if toggled {
                            w.redraw();
                            emit_checkbox_change(&state_for_handle, None, None);
                            return true;
                        }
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

        let constraints = Rc::new(RefCell::new(LayoutConstraints::new(iw, ih, false, false)));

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
            i18n_slot: Rc::new(RefCell::new(None)),
            i18n_hook: Cell::new(false),
        })
    }

    #[getter]
    pub fn checked(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.state.borrow().checked)
    }

    pub fn set_checked<'py>(slf: Bound<'py, Self>, checked: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().checked = checked;
            this.fltk_widget.clone().redraw();
        }
        Ok(slf)
    }

    pub fn toggle<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                st.checked = !st.checked;
            }
            this.fltk_widget.clone().redraw();
            emit_checkbox_change(&this.state, None, None);
        }
        Ok(slf)
    }

    pub fn label<'py>(slf: Bound<'py, Self>, label: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_slot.borrow_mut() = None;
            this.state.borrow_mut().label = label.to_string();
            let (iw, _ih) = measure_checkbox_intrinsic(label);
            this.constraints.borrow_mut().intrinsic_width = iw;
            this.parent.request_relayout();
            this.fltk_widget.clone().redraw();
        }
        Ok(slf)
    }

    pub fn set_label<'py>(slf: Bound<'py, Self>, label: &str) -> PyResult<Bound<'py, Self>> {
        Self::label(slf, label)
    }

    #[pyo3(signature = (key, **kwargs))]
    pub fn i18n<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let binding = crate::i18n::I18nBinding::new(key, crate::i18n::extract_i18n_kwargs(kwargs));
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let st_rc = Rc::clone(&this.state);
            let c_rc = Rc::clone(&this.constraints);
            let p_clone = this.parent.clone();
            let w_clone = this.fltk_widget.clone();
            crate::i18n::bind_widget_i18n(
                this.lifecycle.window_id,
                &this.i18n_slot,
                &this.i18n_hook,
                binding,
                move |txt| {
                    st_rc.borrow_mut().label = txt.clone();
                    let (iw, _) = measure_checkbox_intrinsic(&txt);
                    c_rc.borrow_mut().intrinsic_width = iw;
                    p_clone.request_relayout();
                    request_widget_redraw(&w_clone);
                },
            )?;
        }
        Ok(slf)
    }

    #[pyo3(signature = (disabled=true))]
    pub fn disabled<'py>(slf: Bound<'py, Self>, disabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            st.disabled = disabled;
            if disabled {
                st.hovered = false;
                st.focused = false;
            }
            drop(st);
            this.fltk_widget.clone().redraw();
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("Checkbox width must be > 0, got {width}.")).into(),
            );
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
                MfltkError::Layout(format!("Checkbox height must be > 0, got {height}.")).into(),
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
                    "Checkbox.on_change expects a callable accepting an Event parameter."
                        .to_string(),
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
    pub fn is_disabled(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.state.borrow().disabled)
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
