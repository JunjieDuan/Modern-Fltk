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

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActiveThumb {
    Low,
    High,
}

struct RangeSliderState {
    widget_id: String,
    min: f64,
    max: f64,
    low: f64,
    high: f64,
    step: f64,
    active_thumb: ActiveThumb,
    dragging: bool,
    hovered: bool,
    focused: bool,
    disabled: bool,
    parent_is_card: bool,
    on_change: Option<Py<PyAny>>,
}

impl RangeSliderState {
    fn snap(&self, raw: f64) -> f64 {
        let clamped = raw.clamp(self.min, self.max);
        if self.step > f64::EPSILON {
            let steps = ((clamped - self.min) / self.step).round();
            (self.min + steps * self.step).clamp(self.min, self.max)
        } else {
            clamped
        }
    }

    fn set_pair_clamped(&mut self, raw_low: f64, raw_high: f64) -> bool {
        let nl = self.snap(raw_low);
        let nh = self.snap(raw_high).max(nl);
        let nl_final = nl.min(nh);
        let changed =
            (nl_final - self.low).abs() > 1e-9 || (nh - self.high).abs() > 1e-9;
        self.low = nl_final;
        self.high = nh;
        changed
    }

    fn ratios(&self) -> (f64, f64) {
        let span = self.max - self.min;
        if span <= f64::EPSILON {
            (0.0, 1.0)
        } else {
            (
                ((self.low - self.min) / span).clamp(0.0, 1.0),
                ((self.high - self.min) / span).clamp(0.0, 1.0),
            )
        }
    }
}

fn emit_range_change(state: &Rc<RefCell<RangeSliderState>>, mx: Option<i32>, my: Option<i32>) {
    let extracted = Python::with_gil(|py| {
        let st = state.borrow();
        st.on_change
            .as_ref()
            .map(|cb| (cb.clone_ref(py), st.widget_id.clone(), st.low, st.high))
    });
    if let Some((cb, wid, lo, hi)) = extracted {
        let ev = Event::new(wid, "change", mx, my).with_float_pair(lo, hi);
        runtime::dispatch_event(&cb, ev);
    }
}

/// Dual-thumb numeric interval `RangeSlider` (`(low, high)`) with smooth capsule track,
/// primary active range bar, non-crossing thumb clamping, and keyboard navigation.
#[pyclass(module = "modernfltk", unsendable)]
pub struct RangeSlider {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<RangeSliderState>>,
}

impl RangeSlider {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "RangeSlider '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl RangeSlider {
    #[new]
    #[pyo3(signature = (min=0.0, max=100.0, value=(20.0, 80.0), step=1.0))]
    pub fn new(min: f64, max: f64, value: (f64, f64), step: f64) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if !min.is_finite()
            || !max.is_finite()
            || !value.0.is_finite()
            || !value.1.is_finite()
            || !step.is_finite()
        {
            return Err(MfltkError::General(
                "RangeSlider min, max, value, and step must be finite numbers.".to_string(),
            )
            .into());
        }
        if max <= min {
            return Err(MfltkError::Layout(format!(
                "RangeSlider max ({max}) must be strictly greater than min ({min})."
            ))
            .into());
        }
        if step < 0.0 {
            return Err(MfltkError::Layout(format!(
                "RangeSlider step cannot be negative, got {step}."
            ))
            .into());
        }
        if value.0 > value.1 {
            return Err(MfltkError::General(format!(
                "RangeSlider initial low ({}) cannot exceed high ({}).",
                value.0, value.1
            ))
            .into());
        }

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("range-slider")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let iw = 220;
        let ih = 28;
        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, ih, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk_widget.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut init = RangeSliderState {
            widget_id: widget_id.clone(),
            min,
            max,
            low: value.0,
            high: value.1,
            step,
            active_thumb: ActiveThumb::Low,
            dragging: false,
            hovered: false,
            focused: false,
            disabled: false,
            parent_is_card,
            on_change: None,
        };
        let _ = init.set_pair_clamped(value.0, value.1);
        let state = Rc::new(RefCell::new(init));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let pal = runtime::current_theme_unchecked();
            let ((r_lo, r_hi), act_thumb, is_hov, is_drag, is_foc, is_dis, is_card) = {
                let st = st_draw.borrow();
                (
                    st.ratios(),
                    st.active_thumb,
                    st.hovered,
                    st.dragging,
                    st.focused,
                    st.disabled,
                    st.parent_is_card,
                )
            };

            let outer = if is_card { pal.card } else { pal.background };
            primitives::clear_surface(w.x(), w.y(), w.w(), w.h(), outer);

            let thumb_d = 16;
            let pad_x = thumb_d / 2 + 2;
            let track_x = w.x() + pad_x;
            let track_w = (w.w() - pad_x * 2).max(12);
            let track_h = 6;
            let track_y = w.y() + (w.h() - track_h) / 2;

            let track_bg = if is_dis { pal.disabled_bg } else { pal.secondary };
            primitives::draw_rounded_box(
                track_x,
                track_y,
                track_w,
                track_h,
                track_h / 2,
                track_bg,
                None,
            );

            let cx_lo = track_x + ((f64::from(track_w) * r_lo).round() as i32);
            let cx_hi = track_x + ((f64::from(track_w) * r_hi).round() as i32);
            let fill_col = if is_dis {
                pal.disabled_foreground
            } else {
                pal.primary
            };
            let span_w = (cx_hi - cx_lo).max(0);
            if span_w > 0 {
                primitives::draw_rounded_box(
                    cx_lo,
                    track_y,
                    span_w,
                    track_h,
                    track_h / 2,
                    fill_col,
                    None,
                );
            }

            let ty = w.y() + (w.h() - thumb_d) / 2;
            for (which, cx) in [(ActiveThumb::Low, cx_lo), (ActiveThumb::High, cx_hi)] {
                let is_active = which == act_thumb;
                let border_c = if is_dis {
                    pal.disabled_border
                } else if (is_drag || is_hov) && is_active {
                    pal.primary_hover
                } else {
                    pal.primary
                };
                primitives::draw_circle_disc(
                    cx - thumb_d / 2,
                    ty,
                    thumb_d,
                    pal.card,
                    Some((border_c, 2)),
                );
                if is_foc && !is_dis && is_active {
                    primitives::draw_focus_ring(
                        cx - thumb_d / 2 - 2,
                        ty - 2,
                        thumb_d + 4,
                        thumb_d + 4,
                        (thumb_d + 4) / 2,
                        pal.focus_ring,
                    );
                }
            }
        });

        let st_handle = Rc::clone(&state);
        let lc_handle = Rc::clone(&lifecycle);
        fltk_widget.handle(move |w, ev| {
            if lc_handle.is_closed() {
                return false;
            }
            let thumb_d = 16;
            let pad_x = thumb_d / 2 + 2;
            let val_at_mx = |mx: i32, st: &RangeSliderState| -> f64 {
                let track_x = w.x() + pad_x;
                let track_w = (w.w() - pad_x * 2).max(1);
                let ratio = (f64::from(mx - track_x) / f64::from(track_w)).clamp(0.0, 1.0);
                st.min + ratio * (st.max - st.min)
            };

            match ev {
                FltkEvent::Enter => {
                    let ok = {
                        let mut st = st_handle.borrow_mut();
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
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Leave => {
                    st_handle.borrow_mut().hovered = false;
                    if let Some(mut win) = w.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    request_widget_redraw(w);
                    true
                }
                FltkEvent::Focus => {
                    let ok = {
                        let mut st = st_handle.borrow_mut();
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
                        let mut st = st_handle.borrow_mut();
                        st.focused = false;
                        st.dragging = false;
                    }
                    request_widget_redraw(w);
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let changed = {
                        let mut st = st_handle.borrow_mut();
                        if st.disabled {
                            return false;
                        }
                        st.focused = false;
                        st.dragging = true;
                        let target_v = val_at_mx(mx, &st);
                        let dist_lo = (target_v - st.low).abs();
                        let dist_hi = (target_v - st.high).abs();
                        let pick = if dist_lo < dist_hi
                            || ((dist_lo - dist_hi).abs() < 1e-9 && target_v < st.low)
                        {
                            ActiveThumb::Low
                        } else {
                            ActiveThumb::High
                        };
                        st.active_thumb = pick;
                        match pick {
                            ActiveThumb::Low => {
                                let hi = st.high;
                                st.set_pair_clamped(target_v.min(hi), hi)
                            }
                            ActiveThumb::High => {
                                let lo = st.low;
                                st.set_pair_clamped(lo, target_v.max(lo))
                            }
                        }
                    };
                    let _ = w.take_focus();
                    request_widget_redraw(w);
                    if changed {
                        emit_range_change(&st_handle, Some(mx), Some(my));
                    }
                    true
                }
                FltkEvent::Drag => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let changed = {
                        let mut st = st_handle.borrow_mut();
                        if st.disabled || !st.dragging {
                            return false;
                        }
                        let target_v = val_at_mx(mx, &st);
                        match st.active_thumb {
                            ActiveThumb::Low => {
                                let hi = st.high;
                                st.set_pair_clamped(target_v.min(hi), hi)
                            }
                            ActiveThumb::High => {
                                let lo = st.low;
                                st.set_pair_clamped(lo, target_v.max(lo))
                            }
                        }
                    };
                    if changed {
                        request_widget_redraw(w);
                        emit_range_change(&st_handle, Some(mx), Some(my));
                    }
                    true
                }
                FltkEvent::Released if runtime::ev_mouse_button() == MouseButton::Left => {
                    st_handle.borrow_mut().dragging = false;
                    request_widget_redraw(w);
                    true
                }
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    if key == Key::from_char('[') || key == Key::from_char('1') {
                        st_handle.borrow_mut().active_thumb = ActiveThumb::Low;
                        request_widget_redraw(w);
                        return true;
                    }
                    if key == Key::from_char(']') || key == Key::from_char('2') {
                        st_handle.borrow_mut().active_thumb = ActiveThumb::High;
                        request_widget_redraw(w);
                        return true;
                    }
                    if matches!(key, Key::Left | Key::Right | Key::Up | Key::Down) {
                        let changed = {
                            let mut st = st_handle.borrow_mut();
                            if st.disabled {
                                return false;
                            }
                            let delta = if st.step > f64::EPSILON {
                                st.step
                            } else {
                                (st.max - st.min) / 100.0
                            } * if matches!(key, Key::Right | Key::Up) {
                                1.0
                            } else {
                                -1.0
                            };
                            match st.active_thumb {
                                ActiveThumb::Low => {
                                    let next_lo = (st.low + delta).min(st.high);
                                    let hi = st.high;
                                    st.set_pair_clamped(next_lo, hi)
                                }
                                ActiveThumb::High => {
                                    let next_hi = (st.high + delta).max(st.low);
                                    let lo = st.low;
                                    st.set_pair_clamped(lo, next_hi)
                                }
                            }
                        };
                        if changed {
                            request_widget_redraw(w);
                            emit_range_change(&st_handle, None, None);
                        }
                        return true;
                    }
                    false
                }
                _ => false,
            }
        });

        let st_cleanup = Rc::clone(&state);
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if let Ok(mut st) = st_cleanup.try_borrow_mut() {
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
    pub fn value(&self) -> PyResult<(f64, f64)> {
        self.ensure_alive()?;
        let st = self.state.borrow();
        Ok((st.low, st.high))
    }

    pub fn set_value<'py>(
        slf: Bound<'py, Self>,
        low: f64,
        high: f64,
    ) -> PyResult<Bound<'py, Self>> {
        if !low.is_finite() || !high.is_finite() {
            return Err(
                MfltkError::General("RangeSlider low and high must be finite.".to_string()).into(),
            );
        }
        if low > high {
            return Err(MfltkError::General(format!(
                "RangeSlider low ({low}) cannot exceed high ({high})."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let _ = this.state.borrow_mut().set_pair_clamped(low, high);
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn step<'py>(slf: Bound<'py, Self>, step: f64) -> PyResult<Bound<'py, Self>> {
        if !step.is_finite() || step < 0.0 {
            return Err(MfltkError::Layout(format!(
                "RangeSlider step must be finite and >= 0, got {step}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            st.step = step;
            let (lo, hi) = (st.low, st.high);
            let _ = st.set_pair_clamped(lo, hi);
            drop(st);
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

    pub fn on_change<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "RangeSlider.on_change expects a callable accepting an Event parameter."
                    .to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().on_change = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(MfltkError::Layout(format!(
                "RangeSlider width must be > 0, got {width}."
            ))
            .into());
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
            return Err(MfltkError::Layout(format!(
                "RangeSlider height must be > 0, got {height}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.constraints.borrow_mut().explicit_height = Some(height);
            this.parent.request_relayout();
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
