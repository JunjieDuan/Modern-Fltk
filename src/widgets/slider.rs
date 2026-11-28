use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::{
    is_keyboard_focus_event, request_widget_redraw, set_constraints_col_span, set_constraints_flex,
    set_constraints_visible, set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::enums::{Cursor, Event as FltkEvent, FrameType, Key};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

struct SliderState {
    widget_id: String,
    min: f64,
    max: f64,
    value: f64,
    step: f64,
    hovered: bool,
    dragging: bool,
    focused: bool,
    disabled: bool,
    parent_is_card: bool,
    on_change: Option<Py<PyAny>>,
}

impl SliderState {
    fn snap_and_clamp(&self, raw: f64) -> f64 {
        let clamped = raw.clamp(self.min, self.max);
        if self.step > 0.0 {
            let steps = ((clamped - self.min) / self.step).round();
            (self.min + steps * self.step).clamp(self.min, self.max)
        } else {
            clamped
        }
    }

    fn ratio(&self) -> f64 {
        let span = self.max - self.min;
        if span <= f64::EPSILON {
            0.0
        } else {
            ((self.value - self.min) / span).clamp(0.0, 1.0)
        }
    }
}

fn emit_slider_change(state: &Rc<RefCell<SliderState>>, mx: Option<i32>, my: Option<i32>) {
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

/// Custom-drawn modern range Slider with pill progress track, circular thumb, and keyboard step support.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Slider {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<SliderState>>,
}

impl Slider {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Slider '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Slider {
    #[new]
    #[pyo3(signature = (min=0.0, max=100.0, value=50.0, step=1.0))]
    pub fn new(min: f64, max: f64, value: f64, step: f64) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if !min.is_finite() || !max.is_finite() || !value.is_finite() || !step.is_finite() {
            return Err(MfltkError::General(
                "Slider min, max, value, and step must be finite numbers.".to_string(),
            )
            .into());
        }
        if max <= min {
            return Err(MfltkError::Layout(format!(
                "Slider max ({max}) must be greater than min ({min})."
            ))
            .into());
        }
        if step < 0.0 {
            return Err(MfltkError::Layout(format!(
                "Slider step cannot be negative, got {step}."
            ))
            .into());
        }

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("slider")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let iw = 220;
        let ih = 28;
        let mut fltk_widget = fltk::widget::Widget::default().with_size(iw, ih);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk_widget.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut initial_state = SliderState {
            widget_id: widget_id.clone(),
            min,
            max,
            value,
            step,
            hovered: false,
            dragging: false,
            focused: false,
            disabled: false,
            parent_is_card,
            on_change: None,
        };
        initial_state.value = initial_state.snap_and_clamp(value);
        let state = Rc::new(RefCell::new(initial_state));

        let state_for_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let palette = runtime::current_theme_unchecked();
            let (ratio, is_hovered, is_dragging, is_focused, is_disabled, is_card) = {
                let st = state_for_draw.borrow();
                (
                    st.ratio(),
                    st.hovered,
                    st.dragging,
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

            let thumb_d = 16;
            let pad_x = thumb_d / 2 + 2;
            let track_x = w.x() + pad_x;
            let track_w = (w.w() - pad_x * 2).max(4);
            let track_h = 6;
            let track_y = w.y() + (w.h() - track_h) / 2;

            let track_bg = if is_disabled {
                palette.disabled_bg
            } else {
                palette.secondary
            };
            primitives::draw_rounded_box(
                track_x,
                track_y,
                track_w,
                track_h,
                track_h / 2,
                track_bg,
                None,
            );

            let fill_w = ((track_w as f64) * ratio).round() as i32;
            if fill_w > 0 {
                let fill_col = if is_disabled {
                    palette.disabled_foreground
                } else {
                    palette.primary
                };
                primitives::draw_rounded_box(
                    track_x,
                    track_y,
                    fill_w,
                    track_h,
                    track_h / 2,
                    fill_col,
                    None,
                );
            }

            let center_x = track_x + fill_w;
            let thumb_x = center_x - thumb_d / 2;
            let thumb_y = w.y() + (w.h() - thumb_d) / 2;
            let thumb_border = if is_disabled {
                palette.disabled_border
            } else if is_dragging || is_hovered {
                palette.primary_hover
            } else {
                palette.primary
            };
            primitives::draw_circle_disc(
                thumb_x,
                thumb_y,
                thumb_d,
                palette.card,
                Some((thumb_border, 2)),
            );

            if is_focused && !is_disabled {
                primitives::draw_focus_ring(
                    thumb_x - 2,
                    thumb_y - 2,
                    thumb_d + 4,
                    thumb_d + 4,
                    (thumb_d + 4) / 2,
                    palette.focus_ring,
                );
            }
        });

        let state_for_handle = Rc::clone(&state);
        let lifecycle_for_handle = Rc::clone(&lifecycle);
        fltk_widget.handle(move |w, ev| {
            if lifecycle_for_handle.is_closed() {
                return false;
            }
            let value_from_mouse = |mx: i32, st: &SliderState| -> f64 {
                let pad_x = 10;
                let track_x = w.x() + pad_x;
                let track_w = (w.w() - pad_x * 2).max(1) as f64;
                let rel = ((mx - track_x) as f64 / track_w).clamp(0.0, 1.0);
                st.snap_and_clamp(st.min + rel * (st.max - st.min))
            };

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
                    {
                        let mut st = state_for_handle.borrow_mut();
                        st.focused = false;
                        st.dragging = false;
                    }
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
                            return false;
                        }
                        st.dragging = true;
                        st.focused = false;
                        let nv = value_from_mouse(mx, &st);
                        let diff = (nv - st.value).abs() > f64::EPSILON;
                        st.value = nv;
                        diff
                    };
                    let _ = w.take_focus();
                    request_widget_redraw(w);
                    if changed {
                        emit_slider_change(&state_for_handle, Some(mx), Some(my));
                    }
                    true
                }
                FltkEvent::Drag => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let changed = {
                        let mut st = state_for_handle.borrow_mut();
                        if st.disabled || !st.dragging {
                            return false;
                        }
                        let nv = value_from_mouse(mx, &st);
                        let diff = (nv - st.value).abs() > f64::EPSILON;
                        st.value = nv;
                        diff
                    };
                    if changed {
                        request_widget_redraw(w);
                        emit_slider_change(&state_for_handle, Some(mx), Some(my));
                    }
                    true
                }
                FltkEvent::Released => {
                    state_for_handle.borrow_mut().dragging = false;
                    request_widget_redraw(w);
                    true
                }
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    let changed = {
                        let mut st = state_for_handle.borrow_mut();
                        if st.disabled {
                            false
                        } else {
                            let step = if st.step > 0.0 {
                                st.step
                            } else {
                                (st.max - st.min) / 100.0
                            };
                            let target = if key == Key::Right || key == Key::Up {
                                Some(st.snap_and_clamp(st.value + step))
                            } else if key == Key::Left || key == Key::Down {
                                Some(st.snap_and_clamp(st.value - step))
                            } else if key == Key::Home {
                                Some(st.min)
                            } else if key == Key::End {
                                Some(st.max)
                            } else {
                                None
                            };
                            if let Some(nv) = target {
                                let diff = (nv - st.value).abs() > f64::EPSILON;
                                st.value = nv;
                                diff
                            } else {
                                false
                            }
                        }
                    };
                    if changed {
                        w.redraw();
                        emit_slider_change(&state_for_handle, None, None);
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

        let constraints = Rc::new(RefCell::new(LayoutConstraints::new(iw, ih, false, true)));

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
            return Err(MfltkError::General("Slider value must be finite.".to_string()).into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            st.value = st.snap_and_clamp(value);
            drop(st);
            this.fltk_widget.clone().redraw();
        }
        Ok(slf)
    }

    pub fn step<'py>(slf: Bound<'py, Self>, step: f64) -> PyResult<Bound<'py, Self>> {
        if !step.is_finite() || step < 0.0 {
            return Err(
                MfltkError::Layout(format!("Slider step must be >= 0, got {step}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            st.step = step;
            st.value = st.snap_and_clamp(st.value);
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
            return Err(MfltkError::Layout(format!("Slider width must be > 0, got {width}.")).into());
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
                MfltkError::Layout(format!("Slider height must be > 0, got {height}.")).into(),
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
                    "Slider.on_change expects a callable accepting an Event parameter.".to_string(),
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
