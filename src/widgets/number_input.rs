use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::{
    is_keyboard_focus_event, request_widget_redraw, set_constraints_col_span,
    set_constraints_visible, set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

const STEP_BTN_W: i32 = 34;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HoveredPart {
    None,
    Minus,
    Plus,
}

struct NumberInputState {
    widget_id: String,
    value: f64,
    min: Option<f64>,
    max: Option<f64>,
    step: f64,
    precision: usize,
    invalid: bool,
    hovered: HoveredPart,
    focused: bool,
    disabled: bool,
    parent_is_card: bool,
    on_change: Option<Py<PyAny>>,
}

impl NumberInputState {
    fn clamp_val(&self, raw: f64) -> f64 {
        let mut v = raw;
        if let Some(lo) = self.min {
            v = v.max(lo);
        }
        if let Some(hi) = self.max {
            v = v.min(hi);
        }
        v
    }

    fn formatted(&self) -> String {
        format!("{:.prec$}", self.value, prec = self.precision)
    }
}

fn emit_number_change(state: &Rc<RefCell<NumberInputState>>, mx: Option<i32>, my: Option<i32>) {
    let extracted = Python::with_gil(|py| {
        let st = state.borrow();
        st.on_change
            .as_ref()
            .map(|cb| (cb.clone_ref(py), st.widget_id.clone(), st.value))
    });
    if let Some((cb, wid, val)) = extracted {
        let ev = Event::new(wid, "change", mx, my).with_float(val);
        runtime::dispatch_event(&cb, ev);
    }
}

/// Custom-drawn numeric stepper control (`-` / value / `+`) with keyboard & scroll wheel support.
#[pyclass(module = "modernfltk", unsendable)]
pub struct NumberInput {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<NumberInputState>>,
}

impl NumberInput {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "NumberInput '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl NumberInput {
    #[new]
    #[pyo3(signature = (value=0.0, min=None, max=None, step=1.0, precision=0))]
    pub fn new(
        value: f64,
        min: Option<f64>,
        max: Option<f64>,
        step: f64,
        precision: usize,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if !value.is_finite() || !step.is_finite() || step <= 0.0 {
            return Err(MfltkError::Layout(
                "NumberInput requires finite value and positive step.".to_string(),
            )
            .into());
        }
        if let (Some(lo), Some(hi)) = (min, max) {
            if hi < lo {
                return Err(MfltkError::Layout(format!(
                    "NumberInput max ({hi}) cannot be less than min ({lo})."
                ))
                .into());
            }
        }
        if precision > 10 {
            return Err(
                MfltkError::Layout("NumberInput precision must be <= 10.".to_string()).into(),
            );
        }

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("number-input")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let iw = 156;
        let ih = 36;
        let mut fltk_widget = fltk::widget::Widget::default().with_size(iw, ih);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk_widget.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut init = NumberInputState {
            widget_id: widget_id.clone(),
            value,
            min,
            max,
            step,
            precision,
            invalid: false,
            hovered: HoveredPart::None,
            focused: false,
            disabled: false,
            parent_is_card,
            on_change: None,
        };
        init.value = init.clamp_val(value);
        let state = Rc::new(RefCell::new(init));

        let state_for_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let palette = runtime::current_theme_unchecked();
            let (text_val, invalid, hovered, focused, disabled, is_card) = {
                let st = state_for_draw.borrow();
                (
                    st.formatted(),
                    st.invalid,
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

            let fill = if disabled {
                palette.disabled_bg
            } else {
                palette.input_bg
            };
            let border = if disabled {
                palette.disabled_border
            } else if invalid {
                palette.danger
            } else {
                palette.border
            };
            primitives::draw_rounded_box(
                w.x(),
                w.y(),
                w.w(),
                w.h(),
                palette.radius_small,
                fill,
                Some(border),
            );

            if hovered == HoveredPart::Minus && !disabled {
                fltk::draw::draw_rect_fill(
                    w.x() + 2,
                    w.y() + 2,
                    STEP_BTN_W - 2,
                    w.h() - 4,
                    palette.muted.to_fltk(),
                );
            } else if hovered == HoveredPart::Plus && !disabled {
                fltk::draw::draw_rect_fill(
                    w.x() + w.w() - STEP_BTN_W,
                    w.y() + 2,
                    STEP_BTN_W - 2,
                    w.h() - 4,
                    palette.muted.to_fltk(),
                );
            }

            fltk::draw::draw_rect_fill(
                w.x() + STEP_BTN_W,
                w.y() + 1,
                1,
                w.h() - 2,
                border.to_fltk(),
            );
            fltk::draw::draw_rect_fill(
                w.x() + w.w() - STEP_BTN_W - 1,
                w.y() + 1,
                1,
                w.h() - 2,
                border.to_fltk(),
            );

            let icon_col = if disabled {
                palette.disabled_foreground
            } else {
                palette.foreground
            };
            primitives::draw_plus_minus(
                w.x() + STEP_BTN_W / 2,
                w.y() + w.h() / 2,
                4,
                false,
                icon_col,
            );
            primitives::draw_plus_minus(
                w.x() + w.w() - STEP_BTN_W / 2,
                w.y() + w.h() / 2,
                4,
                true,
                icon_col,
            );

            primitives::draw_label_text(
                &text_val,
                w.x() + STEP_BTN_W + 4,
                w.y(),
                (w.w() - STEP_BTN_W * 2 - 8).max(0),
                w.h(),
                Font::HelveticaBold,
                14,
                icon_col,
                Align::Center | Align::Inside | Align::Clip,
            );

            if focused && !disabled {
                primitives::draw_focus_ring(
                    w.x(),
                    w.y(),
                    w.w(),
                    w.h(),
                    palette.radius_small,
                    if invalid {
                        palette.danger
                    } else {
                        palette.focus_ring
                    },
                );
            }
        });

        let state_for_handle = Rc::clone(&state);
        let lifecycle_for_handle = Rc::clone(&lifecycle);
        fltk_widget.handle(move |w, ev| {
            if lifecycle_for_handle.is_closed() {
                return false;
            }
            let part_at = |mx: i32| -> HoveredPart {
                if mx >= w.x() && mx <= w.x() + STEP_BTN_W {
                    HoveredPart::Minus
                } else if mx >= w.x() + w.w() - STEP_BTN_W && mx <= w.x() + w.w() {
                    HoveredPart::Plus
                } else {
                    HoveredPart::None
                }
            };

            match ev {
                FltkEvent::Enter | FltkEvent::Move => {
                    let hit = part_at(runtime::ev_x());
                    let changed = {
                        let mut st = state_for_handle.borrow_mut();
                        if st.disabled {
                            false
                        } else if st.hovered != hit {
                            st.hovered = hit;
                            true
                        } else {
                            false
                        }
                    };
                    if let Some(mut win) = w.window() {
                        if hit != HoveredPart::None && !state_for_handle.borrow().disabled {
                            win.set_cursor(Cursor::Hand);
                        } else {
                            win.set_cursor(Cursor::Default);
                        }
                    }
                    if changed {
                        w.redraw();
                    }
                    true
                }
                FltkEvent::Leave => {
                    state_for_handle.borrow_mut().hovered = HoveredPart::None;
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
                    let hit = part_at(mx);
                    let changed = {
                        let mut st = state_for_handle.borrow_mut();
                        if st.disabled {
                            return false;
                        }
                        st.focused = false;
                        let delta = match hit {
                            HoveredPart::Minus => -st.step,
                            HoveredPart::Plus => st.step,
                            HoveredPart::None => 0.0,
                        };
                        if delta.abs() > 0.0 {
                            let nv = st.clamp_val(st.value + delta);
                            let diff = (nv - st.value).abs() > f64::EPSILON;
                            st.value = nv;
                            diff
                        } else {
                            false
                        }
                    };
                    let _ = w.take_focus();
                    request_widget_redraw(w);
                    if changed {
                        emit_number_change(&state_for_handle, Some(mx), Some(my));
                    }
                    true
                }
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    let changed = {
                        let mut st = state_for_handle.borrow_mut();
                        if st.disabled {
                            false
                        } else if key == Key::Up || key == Key::Right {
                            let nv = st.clamp_val(st.value + st.step);
                            let diff = (nv - st.value).abs() > f64::EPSILON;
                            st.value = nv;
                            diff
                        } else if key == Key::Down || key == Key::Left {
                            let nv = st.clamp_val(st.value - st.step);
                            let diff = (nv - st.value).abs() > f64::EPSILON;
                            st.value = nv;
                            diff
                        } else {
                            false
                        }
                    };
                    if changed {
                        w.redraw();
                        emit_number_change(&state_for_handle, None, None);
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

        let mut lc = LayoutConstraints::new(iw, ih, false, false);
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
    pub fn value(&self) -> PyResult<f64> {
        self.ensure_alive()?;
        Ok(self.state.borrow().value)
    }

    pub fn set_value<'py>(slf: Bound<'py, Self>, value: f64) -> PyResult<Bound<'py, Self>> {
        if !value.is_finite() {
            return Err(MfltkError::General("NumberInput value must be finite.".to_string()).into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            st.value = st.clamp_val(value);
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
            return Err(
                MfltkError::Layout(format!("NumberInput width must be > 0, got {width}.")).into(),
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
                MfltkError::Layout(format!("NumberInput height must be > 0, got {height}.")).into(),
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
                    "NumberInput.on_change expects a callable accepting an Event parameter."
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
