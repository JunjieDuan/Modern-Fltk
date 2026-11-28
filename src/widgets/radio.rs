use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::flex::FlexDirection;
use crate::widgets::{
    is_keyboard_focus_event, request_widget_redraw, set_constraints_col_span,
    set_constraints_visible, set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::draw;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

const ITEM_ROW_H: i32 = 28;

struct RadioGroupState {
    widget_id: String,
    options: Vec<String>,
    selected: Option<usize>,
    direction: FlexDirection,
    gap: i32,
    hovered_idx: Option<usize>,
    focused: bool,
    disabled: bool,
    parent_is_card: bool,
    on_change: Option<Py<PyAny>>,
}

fn measure_radio_group(options: &[String], direction: FlexDirection, gap: i32) -> (i32, i32) {
    if options.is_empty() {
        return (80, ITEM_ROW_H);
    }
    draw::set_font(Font::Helvetica, 14);
    let mut item_widths = Vec::with_capacity(options.len());
    for opt in options {
        let (mw, _) = draw::measure(opt, false);
        let tw = if mw > 0 {
            mw
        } else {
            (opt.chars().count() as i32) * 8
        };
        item_widths.push(26 + tw + 8);
    }
    let n = options.len() as i32;
    let total_gaps = gap * (n - 1).max(0);
    match direction {
        FlexDirection::Column => {
            let max_w = item_widths.into_iter().max().unwrap_or(80);
            (max_w, n * ITEM_ROW_H + total_gaps)
        }
        FlexDirection::Row => {
            let sum_w: i32 = item_widths.into_iter().sum();
            (sum_w + total_gaps, ITEM_ROW_H)
        }
    }
}

fn emit_radio_change(state: &Rc<RefCell<RadioGroupState>>, mx: Option<i32>, my: Option<i32>) {
    let extracted = Python::with_gil(|py| {
        let st = state.borrow();
        let idx = st.selected?;
        let val = st.options.get(idx)?.clone();
        st.on_change
            .as_ref()
            .map(|cb| (cb.clone_ref(py), st.widget_id.clone(), idx, val))
    });
    if let Some((cb, wid, idx, val)) = extracted {
        let ev = Event::new(wid, "change", mx, my)
            .with_text(val)
            .with_index(Some(idx));
        runtime::dispatch_event(&cb, ev);
    }
}

/// Custom-drawn mutually exclusive radio button group (`column` or `row`).
#[pyclass(module = "modernfltk", unsendable)]
pub struct RadioGroup {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<RadioGroupState>>,
}

impl RadioGroup {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "RadioGroup '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl RadioGroup {
    #[new]
    #[pyo3(signature = (options, value=None, direction="column", gap=8))]
    pub fn new(
        options: Vec<String>,
        value: Option<&str>,
        direction: &str,
        gap: i32,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if options.is_empty() {
            return Err(MfltkError::Layout(
                "RadioGroup requires at least one option.".to_string(),
            )
            .into());
        }
        if gap < 0 {
            return Err(
                MfltkError::Layout(format!("RadioGroup gap must be >= 0, got {gap}.")).into(),
            );
        }
        let dir = match direction.trim() {
            "column" | "col" => FlexDirection::Column,
            "row" => FlexDirection::Row,
            other => {
                return Err(MfltkError::Layout(format!(
                    "Invalid RadioGroup direction '{other}': expected 'column' or 'row'."
                ))
                .into());
            }
        };

        let selected = match value {
            Some(v) => {
                let pos = options.iter().position(|o| o == v).ok_or_else(|| {
                    MfltkError::General(format!(
                        "Initial RadioGroup value '{v}' is not present in options."
                    ))
                })?;
                Some(pos)
            }
            None => None,
        };

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("radio-group")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let (iw, ih) = measure_radio_group(&options, dir, gap);
        let mut fltk_widget = fltk::widget::Widget::default().with_size(iw, ih);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk_widget.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(RadioGroupState {
            widget_id: widget_id.clone(),
            options,
            selected,
            direction: dir,
            gap,
            hovered_idx: None,
            focused: false,
            disabled: false,
            parent_is_card,
            on_change: None,
        }));

        let state_for_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let palette = runtime::current_theme_unchecked();
            let (opts, sel, dir, gap, hov, focused, disabled, is_card) = {
                let st = state_for_draw.borrow();
                (
                    st.options.clone(),
                    st.selected,
                    st.direction,
                    st.gap,
                    st.hovered_idx,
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

            let count = opts.len();
            if count == 0 {
                return;
            }
            let row_slot_w = if dir == FlexDirection::Row {
                let total_gaps = gap * ((count as i32) - 1).max(0);
                ((w.w() - total_gaps).max(1)) / (count as i32)
            } else {
                w.w()
            };

            for (idx, label) in opts.iter().enumerate() {
                let (ix, iy, iw_slot, ih_slot) = match dir {
                    FlexDirection::Column => (
                        w.x(),
                        w.y() + (idx as i32) * (ITEM_ROW_H + gap),
                        w.w(),
                        ITEM_ROW_H,
                    ),
                    FlexDirection::Row => (
                        w.x() + (idx as i32) * (row_slot_w + gap),
                        w.y(),
                        row_slot_w,
                        w.h().max(ITEM_ROW_H),
                    ),
                };

                let d = 18;
                let cx = ix + 2;
                let cy = iy + (ih_slot - d) / 2;
                let is_sel = sel == Some(idx);
                let border_col = if disabled {
                    palette.disabled_border
                } else if is_sel {
                    palette.primary
                } else if hov == Some(idx) {
                    palette.muted_foreground
                } else {
                    palette.border
                };
                let fill = if disabled {
                    palette.disabled_bg
                } else {
                    palette.input_bg
                };

                primitives::set_ambient_surface(outer_surface);
                primitives::draw_circle_disc(cx, cy, d, fill, Some((border_col, 2)));
                if is_sel {
                    let dot_d = 8;
                    let dot_col = if disabled {
                        palette.disabled_foreground
                    } else {
                        palette.primary
                    };
                    primitives::set_ambient_surface(fill);
                    primitives::draw_circle_disc(
                        cx + (d - dot_d) / 2,
                        cy + (d - dot_d) / 2,
                        dot_d,
                        dot_col,
                        None,
                    );
                    primitives::set_ambient_surface(outer_surface);
                }

                if focused && !disabled && (is_sel || (sel.is_none() && idx == 0)) {
                    primitives::draw_focus_ring(
                        cx - 2,
                        cy - 2,
                        d + 4,
                        d + 4,
                        (d + 4) / 2,
                        palette.focus_ring,
                    );
                }

                let fg = if disabled {
                    palette.disabled_foreground
                } else {
                    palette.foreground
                };
                let tx = cx + d + 8;
                let tw = (ix + iw_slot - tx).max(0);
                primitives::draw_label_text(
                    label,
                    tx,
                    iy,
                    tw,
                    ih_slot,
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
            let hit_index = |mx: i32, my: i32, st: &RadioGroupState| -> Option<usize> {
                let count = st.options.len();
                if count == 0 {
                    return None;
                }
                match st.direction {
                    FlexDirection::Column => {
                        let rel_y = my - w.y();
                        if rel_y < 0 {
                            return None;
                        }
                        let stride = ITEM_ROW_H + st.gap;
                        let idx = (rel_y / stride) as usize;
                        if idx < count && (rel_y % stride) <= ITEM_ROW_H {
                            Some(idx)
                        } else {
                            None
                        }
                    }
                    FlexDirection::Row => {
                        let rel_x = mx - w.x();
                        if rel_x < 0 || w.w() <= 0 {
                            return None;
                        }
                        let total_gaps = st.gap * ((count as i32) - 1).max(0);
                        let slot_w = ((w.w() - total_gaps).max(1)) / (count as i32);
                        let stride = (slot_w + st.gap).max(1);
                        let idx = (rel_x / stride) as usize;
                        if idx < count && (rel_x % stride) <= slot_w {
                            Some(idx)
                        } else {
                            None
                        }
                    }
                }
            };

            match ev {
                FltkEvent::Enter => {
                    if !state_for_handle.borrow().disabled {
                        if let Some(mut win) = w.window() {
                            win.set_cursor(Cursor::Hand);
                        }
                    }
                    true
                }
                FltkEvent::Move => {
                    let changed = {
                        let mut st = state_for_handle.borrow_mut();
                        if st.disabled {
                            false
                        } else {
                            let hit = hit_index(runtime::ev_x(), runtime::ev_y(), &st);
                            if st.hovered_idx != hit {
                                st.hovered_idx = hit;
                                true
                            } else {
                                false
                            }
                        }
                    };
                    if changed {
                        w.redraw();
                    }
                    true
                }
                FltkEvent::Leave => {
                    state_for_handle.borrow_mut().hovered_idx = None;
                    if let Some(mut win) = w.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    w.redraw();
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
                        request_widget_redraw(w);
                    }
                    ok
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
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let changed = {
                        let mut st = state_for_handle.borrow_mut();
                        if st.disabled {
                            false
                        } else if let Some(idx) = hit_index(mx, my, &st) {
                            let is_new = st.selected != Some(idx);
                            st.selected = Some(idx);
                            st.focused = false;
                            is_new
                        } else {
                            false
                        }
                    };
                    let _ = w.take_focus();
                    request_widget_redraw(w);
                    if changed {
                        emit_radio_change(&state_for_handle, Some(mx), Some(my));
                    }
                    true
                }
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    let changed = {
                        let mut st = state_for_handle.borrow_mut();
                        if st.disabled || st.options.is_empty() {
                            false
                        } else {
                            let count = st.options.len();
                            let cur = st.selected.unwrap_or(0);
                            let next = if key == Key::Down || key == Key::Right {
                                Some((cur + 1) % count)
                            } else if key == Key::Up || key == Key::Left {
                                Some((cur + count - 1) % count)
                            } else if key == Key::from_char(' ') && st.selected.is_none() {
                                Some(0)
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
                        w.redraw();
                        emit_radio_change(&state_for_handle, None, None);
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

        let constraints = Rc::new(RefCell::new(LayoutConstraints::new(
            iw,
            ih,
            false,
            dir == FlexDirection::Row,
        )));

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
                MfltkError::General(format!(
                    "RadioGroup value '{value}' is not present in options."
                ))
            })?;
            st.selected = Some(pos);
            drop(st);
            this.fltk_widget.clone().redraw();
        }
        Ok(slf)
    }

    #[pyo3(signature = (disabled=true))]
    pub fn disabled<'py>(slf: Bound<'py, Self>, disabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().disabled = disabled;
            this.fltk_widget.clone().redraw();
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("RadioGroup width must be > 0, got {width}.")).into(),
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
                MfltkError::Layout(format!("RadioGroup height must be > 0, got {height}.")).into(),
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
                    "RadioGroup.on_change expects a callable accepting an Event parameter."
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
