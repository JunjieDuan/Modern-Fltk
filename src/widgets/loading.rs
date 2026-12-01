use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::theme::{ColorSpec, SemanticColor};
use crate::widgets::{
    request_widget_redraw, set_constraints_col_span, set_constraints_flex, set_constraints_visible,
    set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use crate::PyColor;
use fltk::draw;
use fltk::enums::{Align, Font, FrameType};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

fn extract_color_spec_opt(val: Option<&Bound<'_, PyAny>>, fallback: SemanticColor) -> MfltkResult<ColorSpec> {
    let Some(obj) = val else {
        return Ok(ColorSpec::Semantic(fallback));
    };
    if let Ok(py_c) = obj.extract::<PyRef<'_, PyColor>>() {
        return Ok(py_c.spec);
    }
    if let Ok(s) = obj.extract::<String>() {
        return ColorSpec::parse_str(&s);
    }
    Err(MfltkError::General(
        "Invalid color: expected semantic token name, '#RRGGBB', or Color instance.".to_string(),
    ))
}

fn widget_effectively_shown(w: &fltk::widget::Widget, lc: &WindowLifecycle) -> bool {
    !lc.is_closed()
        && !w.was_deleted()
        && w.visible_r()
        && w.top_window().is_some_and(|win| win.shown())
}

// ============================================================================
// 1. Spinner
// ============================================================================

struct SpinnerState {
    widget_id: String,
    size: i32,
    label: Option<String>,
    color: ColorSpec,
    spinning: bool,
    timer_running: bool,
    angle_deg: f64,
}

fn measure_spinner_intrinsic_w(size: i32, label: Option<&str>) -> i32 {
    match label {
        Some(s) if !s.is_empty() => {
            draw::set_font(Font::Helvetica, 13);
            let (lw, _) = draw::measure(s, false);
            let tw = if lw > 0 {
                lw
            } else {
                (s.chars().count() as i32) * 8
            };
            size + 10 + tw + 6
        }
        _ => size + 4,
    }
}

fn ensure_spinner_timer(
    state: &Rc<RefCell<SpinnerState>>,
    widget: &fltk::widget::Widget,
    lifecycle: &Rc<WindowLifecycle>,
) {
    let should_start = {
        let mut st = state.borrow_mut();
        if st.spinning && !st.timer_running && widget_effectively_shown(widget, lifecycle) {
            st.timer_running = true;
            true
        } else {
            false
        }
    };
    if !should_start {
        return;
    }

    let st_rc = Rc::clone(state);
    let wid = widget.clone();
    let lc = Rc::clone(lifecycle);
    fltk::app::add_timeout3(0.05, move |handle| {
        let keep_going = {
            let Ok(mut st) = st_rc.try_borrow_mut() else {
                return;
            };
            if !st.spinning || !widget_effectively_shown(&wid, &lc) {
                st.timer_running = false;
                false
            } else {
                st.angle_deg = (st.angle_deg - 30.0).rem_euclid(360.0);
                true
            }
        };
        if keep_going {
            request_widget_redraw(&wid);
            fltk::app::repeat_timeout3(0.05, handle);
        }
    });
}

/// Animated radial arc loading indicator (`Spinner`) that automatically suspends its timer
/// (`0%` CPU) whenever hidden, switched off-tab, or minimized into `SystemTray`.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Spinner {
    fltk_widget: fltk::widget::Widget,
    state: Rc<RefCell<SpinnerState>>,
    constraints: Rc<RefCell<LayoutConstraints>>,
    parent: ContainerFrame,
    lifecycle: Rc<WindowLifecycle>,
}

impl Spinner {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        self.lifecycle.ensure_open(&self.state.borrow().widget_id)?;
        if self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(
                "Underlying Spinner widget was already deleted.".to_string(),
            ));
        }
        Ok(())
    }
}

#[pymethods]
impl Spinner {
    #[new]
    #[pyo3(signature = (size=22, label=None, spinning=true, color=None))]
    pub fn new(
        size: i32,
        label: Option<&str>,
        spinning: bool,
        color: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        let parent = runtime::require_active_container("Spinner")?;
        if !(12..=160).contains(&size) {
            return Err(MfltkError::Layout(format!(
                "Spinner size must be between 12 and 160 logical pixels, got {size}."
            ))
            .into());
        }
        let color_spec = extract_color_spec_opt(color, SemanticColor::Primary)?;

        let (_id, widget_id) = runtime::next_entity_id("spinner")?;
        let lifecycle = parent.lifecycle();
        let iw = measure_spinner_intrinsic_w(size, label);
        let ih = size.max(24) + 4;

        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, ih, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let constraints = Rc::new(RefCell::new(LayoutConstraints::new(iw, ih, false, false)));
        let state = Rc::new(RefCell::new(SpinnerState {
            widget_id,
            size,
            label: label.map(str::to_string),
            color: color_spec,
            spinning,
            timer_running: false,
            angle_deg: 90.0,
        }));

        let st_draw = Rc::clone(&state);
        let lc_draw = Rc::clone(&lifecycle);
        fltk_widget.draw(move |w| {
            ensure_spinner_timer(&st_draw, w, &lc_draw);
            let palette = runtime::current_theme_unchecked();
            let st = st_draw.borrow();
            let (wx, wy, ww, wh) = (w.x(), w.y(), w.w(), w.h());
            if ww <= 4 || wh <= 4 {
                return;
            }

            let d = st.size.min(wh).min(ww).max(10);
            let stroke = (d / 7).clamp(2, 5);
            let cx = wx + 2;
            let cy = wy + (wh - d) / 2;

            // Analytical SDF round-cap track + rotating active arc
            let accent = st.color.resolve(&palette);
            let bg = primitives::current_ambient_surface();
            let mid_r = (f64::from(d) - f64::from(stroke)) * 0.5;
            let layers = [
                (0.0, 360.0, palette.muted),
                (st.angle_deg, 255.0, accent),
            ];
            primitives::draw_aa_arc_layers(
                f64::from(cx) + f64::from(d) * 0.5,
                f64::from(cy) + f64::from(d) * 0.5,
                mid_r.max(2.0),
                f64::from(stroke),
                bg,
                &layers,
            );

            if let Some(ref lbl) = st.label {
                if !lbl.is_empty() && ww > d + 12 {
                    primitives::draw_label_text(
                        lbl,
                        cx + d + 10,
                        wy,
                        (ww - d - 12).max(8),
                        wh,
                        Font::Helvetica,
                        13,
                        palette.muted_foreground,
                        Align::Left | Align::Inside | Align::Clip,
                    );
                }
            }
        });

        parent.add_child(ChildElement::leaf(
            fltk_widget.clone(),
            Rc::clone(&constraints),
        ))?;

        let win_id = lifecycle.window_id;
        let w_ref = fltk_widget.clone();
        runtime::register_window_refresh_hook(win_id, move |_tokens| {
            if !w_ref.was_deleted() {
                request_widget_redraw(&w_ref);
            }
        })?;
        let st_clean = Rc::clone(&state);
        runtime::register_window_cleanup_hook(win_id, move || {
            if let Ok(mut st) = st_clean.try_borrow_mut() {
                st.spinning = false;
                st.timer_running = false;
            }
        })?;

        Ok(Self {
            fltk_widget,
            state,
            constraints,
            parent,
            lifecycle,
        })
    }

    #[pyo3(signature = (spinning=true))]
    pub fn set_spinning<'py>(slf: Bound<'py, Self>, spinning: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().spinning = spinning;
            if spinning {
                ensure_spinner_timer(&this.state, &this.fltk_widget, &this.lifecycle);
            }
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[pyo3(signature = (label=None))]
    pub fn set_label<'py>(
        slf: Bound<'py, Self>,
        label: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let iw = {
                let mut st = this.state.borrow_mut();
                st.label = label.map(str::to_string);
                measure_spinner_intrinsic_w(st.size, label)
            };
            this.constraints.borrow_mut().intrinsic_width = iw;
            this.parent.request_relayout();
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("Spinner width must be > 0, got {width}.")).into(),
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
                MfltkError::Layout(format!("Spinner height must be > 0, got {height}.")).into(),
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

    #[pyo3(signature = (weight=1.0))]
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
    pub fn is_spinning(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.state.borrow().spinning)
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
        Ok(self.state.borrow().widget_id.clone())
    }
}

// ============================================================================
// 2. Skeleton
// ============================================================================

struct SkeletonState {
    widget_id: String,
    radius: i32,
    animated: bool,
    timer_running: bool,
    phase_tick: u32,
}

fn ensure_skeleton_timer(
    state: &Rc<RefCell<SkeletonState>>,
    widget: &fltk::widget::Widget,
    lifecycle: &Rc<WindowLifecycle>,
) {
    let should_start = {
        let mut st = state.borrow_mut();
        if st.animated && !st.timer_running && widget_effectively_shown(widget, lifecycle) {
            st.timer_running = true;
            true
        } else {
            false
        }
    };
    if !should_start {
        return;
    }

    let st_rc = Rc::clone(state);
    let wid = widget.clone();
    let lc = Rc::clone(lifecycle);
    fltk::app::add_timeout3(0.065, move |handle| {
        let keep_going = {
            let Ok(mut st) = st_rc.try_borrow_mut() else {
                return;
            };
            if !st.animated || !widget_effectively_shown(&wid, &lc) {
                st.timer_running = false;
                false
            } else {
                st.phase_tick = (st.phase_tick + 1) % 24;
                true
            }
        };
        if keep_going {
            request_widget_redraw(&wid);
            fltk::app::repeat_timeout3(0.065, handle);
        }
    });
}

/// Pulsing placeholder block (`Skeleton`) for loading states, automatically suspending its
/// pulse timer (`0%` CPU) when hidden, switched off-tab, or minimized into `SystemTray`.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Skeleton {
    fltk_widget: fltk::widget::Widget,
    state: Rc<RefCell<SkeletonState>>,
    constraints: Rc<RefCell<LayoutConstraints>>,
    parent: ContainerFrame,
    lifecycle: Rc<WindowLifecycle>,
}

impl Skeleton {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        self.lifecycle.ensure_open(&self.state.borrow().widget_id)?;
        if self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(
                "Underlying Skeleton widget was already deleted.".to_string(),
            ));
        }
        Ok(())
    }
}

#[pymethods]
impl Skeleton {
    #[new]
    #[pyo3(signature = (width=None, height=20, radius=6, animated=true))]
    pub fn new(width: Option<i32>, height: i32, radius: i32, animated: bool) -> PyResult<Self> {
        let parent = runtime::require_active_container("Skeleton")?;
        if let Some(w) = width {
            if w <= 0 {
                return Err(
                    MfltkError::Layout(format!("Skeleton width must be > 0, got {w}.")).into(),
                );
            }
        }
        if height <= 0 {
            return Err(
                MfltkError::Layout(format!("Skeleton height must be > 0, got {height}.")).into(),
            );
        }
        if !(0..=64).contains(&radius) {
            return Err(MfltkError::Layout(format!(
                "Skeleton radius must be in 0..=64, got {radius}."
            ))
            .into());
        }

        let (_id, widget_id) = runtime::next_entity_id("skeleton")?;
        let lifecycle = parent.lifecycle();
        let iw = width.unwrap_or(180);

        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, height, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut lc = LayoutConstraints::new(iw, height, false, width.is_none());
        lc.explicit_width = width;
        lc.explicit_height = Some(height);
        let constraints = Rc::new(RefCell::new(lc));

        let state = Rc::new(RefCell::new(SkeletonState {
            widget_id,
            radius,
            animated,
            timer_running: false,
            phase_tick: 0,
        }));

        let st_draw = Rc::clone(&state);
        let lc_draw = Rc::clone(&lifecycle);
        fltk_widget.draw(move |w| {
            ensure_skeleton_timer(&st_draw, w, &lc_draw);
            let palette = runtime::current_theme_unchecked();
            let st = st_draw.borrow();
            let (wx, wy, ww, wh) = (w.x(), w.y(), w.w(), w.h());
            if ww <= 1 || wh <= 1 {
                return;
            }
            let alpha = if st.animated {
                // Smooth triangle wave 0..=12 -> 40..=210
                let dist = if st.phase_tick <= 12 {
                    st.phase_tick
                } else {
                    24 - st.phase_tick
                };
                (40 + dist * 14).min(220) as u8
            } else {
                128
            };
            let fill = palette.muted.blend(palette.secondary, alpha);
            let r = st.radius.min(ww / 2).min(wh / 2);
            primitives::draw_rounded_box(wx, wy, ww, wh, r, fill, None);
        });

        parent.add_child(ChildElement::leaf(
            fltk_widget.clone(),
            Rc::clone(&constraints),
        ))?;

        let win_id = lifecycle.window_id;
        let w_ref = fltk_widget.clone();
        runtime::register_window_refresh_hook(win_id, move |_tokens| {
            if !w_ref.was_deleted() {
                request_widget_redraw(&w_ref);
            }
        })?;
        let st_clean = Rc::clone(&state);
        runtime::register_window_cleanup_hook(win_id, move || {
            if let Ok(mut st) = st_clean.try_borrow_mut() {
                st.animated = false;
                st.timer_running = false;
            }
        })?;

        Ok(Self {
            fltk_widget,
            state,
            constraints,
            parent,
            lifecycle,
        })
    }

    #[pyo3(signature = (animated=true))]
    pub fn set_animated<'py>(slf: Bound<'py, Self>, animated: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().animated = animated;
            if animated {
                ensure_skeleton_timer(&this.state, &this.fltk_widget, &this.lifecycle);
            }
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("Skeleton width must be > 0, got {width}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut c = this.constraints.borrow_mut();
            c.explicit_width = Some(width);
            c.stretch_cross_by_default = false;
            drop(c);
            this.parent.request_relayout();
        }
        Ok(slf)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if height <= 0 {
            return Err(
                MfltkError::Layout(format!("Skeleton height must be > 0, got {height}.")).into(),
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

    #[pyo3(signature = (weight=1.0))]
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

    #[getter]
    pub fn is_animated(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.state.borrow().animated)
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
        Ok(self.state.borrow().widget_id.clone())
    }
}
