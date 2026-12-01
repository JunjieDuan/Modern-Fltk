use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::theme::RgbColor;
use crate::widgets::button::extract_color_spec;
use crate::widgets::menu::ContextMenu;
use crate::widgets::text::{FontWeight, TextAlign};
use crate::widgets::{
    request_widget_redraw, set_constraints_col_span, set_constraints_flex, set_constraints_visible,
    set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::{self, MouseButton};
use fltk::draw;
use fltk::enums::{Align, Event as FltkEvent, FrameType};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

fn resolve_py_color(obj: &Bound<'_, PyAny>) -> MfltkResult<RgbColor> {
    let spec = extract_color_spec(obj)?;
    let pal = runtime::current_theme_unchecked();
    Ok(spec.resolve(&pal))
}

/// Safe stack-frame-scoped 2D drawing context passed to `Canvas.on_draw(ctx)`.
/// Automatically invalidated as soon as the `on_draw` callback returns so Python code
/// can never invoke FLTK drawing routines outside an active paint frame.
#[pyclass(module = "modernfltk", unsendable)]
pub struct DrawContext {
    active: Rc<Cell<bool>>,
    clip_depth: Rc<Cell<usize>>,
    origin_x: i32,
    origin_y: i32,
    width: i32,
    height: i32,
}

impl DrawContext {
    fn ensure_active(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if !self.active.get() {
            return Err(MfltkError::Lifecycle(
                "DrawContext is only valid during an active Canvas.on_draw callback.".to_string(),
            ));
        }
        Ok(())
    }
}

#[pymethods]
impl DrawContext {
    #[getter]
    pub fn width(&self) -> PyResult<i32> {
        self.ensure_active()?;
        Ok(self.width)
    }

    #[getter]
    pub fn height(&self) -> PyResult<i32> {
        self.ensure_active()?;
        Ok(self.height)
    }

    #[pyo3(signature = (color=None))]
    pub fn clear(&self, color: Option<&Bound<'_, PyAny>>) -> PyResult<()> {
        self.ensure_active()?;
        let col = match color {
            Some(c) => resolve_py_color(c)?,
            None => runtime::current_theme_unchecked().card,
        };
        primitives::clear_surface(self.origin_x, self.origin_y, self.width, self.height, col);
        Ok(())
    }

    #[pyo3(signature = (x1, y1, x2, y2, color=None, width=1))]
    pub fn line(
        &self,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        color: Option<&Bound<'_, PyAny>>,
        width: i32,
    ) -> PyResult<()> {
        self.ensure_active()?;
        let col = match color {
            Some(c) => resolve_py_color(c)?,
            None => runtime::current_theme_unchecked().foreground,
        };
        let lw = width.clamp(1, 32);
        let ax1 = self.origin_x + x1;
        let ay1 = self.origin_y + y1;
        let ax2 = self.origin_x + x2;
        let ay2 = self.origin_y + y2;
        if x1 == x2 || y1 == y2 {
            draw::set_draw_color(col.to_fltk());
            draw::set_line_style(draw::LineStyle::Solid | draw::LineStyle::CapRound, lw);
            draw::draw_line(ax1, ay1, ax2, ay2);
            draw::set_line_style(draw::LineStyle::Solid, 0);
        } else {
            let bg = primitives::current_ambient_surface();
            primitives::draw_aa_segment(
                f64::from(ax1),
                f64::from(ay1),
                f64::from(ax2),
                f64::from(ay2),
                f64::from(lw),
                col,
                bg,
            );
        }
        Ok(())
    }

    #[pyo3(signature = (points, color=None, width=2, closed=false))]
    pub fn polyline(
        &self,
        points: Vec<(i32, i32)>,
        color: Option<&Bound<'_, PyAny>>,
        width: i32,
        closed: bool,
    ) -> PyResult<()> {
        self.ensure_active()?;
        if points.len() < 2 {
            return Ok(());
        }
        let col = match color {
            Some(c) => resolve_py_color(c)?,
            None => runtime::current_theme_unchecked().primary,
        };
        let lw = width.clamp(1, 32);
        let bg = primitives::current_ambient_surface();
        let abs_pts: Vec<(f64, f64)> = points
            .iter()
            .map(|&(px, py)| (f64::from(self.origin_x + px), f64::from(self.origin_y + py)))
            .collect();
        primitives::draw_aa_polyline_direct(&abs_pts, f64::from(lw), col, bg, closed);
        Ok(())
    }

    #[pyo3(signature = (x, y, w, h, fill=None, border=None, border_width=1))]
    #[allow(clippy::too_many_arguments)]
    pub fn rect(
        &self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        fill: Option<&Bound<'_, PyAny>>,
        border: Option<&Bound<'_, PyAny>>,
        border_width: i32,
    ) -> PyResult<()> {
        self.ensure_active()?;
        if w <= 0 || h <= 0 {
            return Ok(());
        }
        let ax = self.origin_x + x;
        let ay = self.origin_y + y;
        if let Some(f) = fill {
            let fc = resolve_py_color(f)?;
            draw::draw_rect_fill(ax, ay, w, h, fc.to_fltk());
        }
        if let Some(b) = border {
            let bc = resolve_py_color(b)?;
            let bw = border_width.clamp(1, 32);
            draw::set_draw_color(bc.to_fltk());
            draw::set_line_style(draw::LineStyle::Solid, bw);
            draw::draw_rect(ax, ay, w, h);
            draw::set_line_style(draw::LineStyle::Solid, 0);
        }
        Ok(())
    }

    #[pyo3(signature = (x, y, w, h, radius=6, fill=None, border=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn rounded_rect(
        &self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        radius: i32,
        fill: Option<&Bound<'_, PyAny>>,
        border: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<()> {
        self.ensure_active()?;
        if w <= 0 || h <= 0 {
            return Ok(());
        }
        let ax = self.origin_x + x;
        let ay = self.origin_y + y;
        let border_col = border.map(resolve_py_color).transpose()?;
        if let Some(f) = fill {
            let fc = resolve_py_color(f)?;
            primitives::draw_rounded_box(ax, ay, w, h, radius, fc, border_col);
        } else if let Some(bc) = border_col {
            primitives::stroke_smooth_rounded_rect(ax, ay, w, h, radius, 1, bc);
        }
        Ok(())
    }

    #[pyo3(signature = (cx, cy, radius, fill=None, border=None, border_width=1))]
    pub fn circle(
        &self,
        cx: i32,
        cy: i32,
        radius: i32,
        fill: Option<&Bound<'_, PyAny>>,
        border: Option<&Bound<'_, PyAny>>,
        border_width: i32,
    ) -> PyResult<()> {
        self.ensure_active()?;
        if radius <= 0 {
            return Ok(());
        }
        let d = radius * 2;
        let bx = self.origin_x + cx - radius;
        let by = self.origin_y + cy - radius;
        let fill_col = fill.map(resolve_py_color).transpose()?;
        let border_col = border.map(resolve_py_color).transpose()?;
        match (fill_col, border_col) {
            (Some(fc), Some(bc)) => {
                primitives::draw_circle_disc(bx, by, d, fc, Some((bc, border_width.max(1))));
            }
            (Some(fc), None) => {
                primitives::draw_circle_disc(bx, by, d, fc, None);
            }
            (None, Some(bc)) => {
                let bw = border_width.clamp(1, 32);
                let bg = primitives::current_ambient_surface();
                let mid_r = (f64::from(radius) - f64::from(bw) * 0.5).max(1.0);
                primitives::draw_aa_arc_layers(
                    f64::from(self.origin_x + cx),
                    f64::from(self.origin_y + cy),
                    mid_r,
                    f64::from(bw),
                    bg,
                    &[(0.0, 360.0, bc)],
                );
            }
            (None, None) => {}
        }
        Ok(())
    }

    #[pyo3(signature = (x, y, w, h, start_deg, end_deg, color=None, width=2))]
    #[allow(clippy::too_many_arguments)]
    pub fn arc(
        &self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        start_deg: f64,
        end_deg: f64,
        color: Option<&Bound<'_, PyAny>>,
        width: i32,
    ) -> PyResult<()> {
        self.ensure_active()?;
        if w <= 0 || h <= 0 {
            return Ok(());
        }
        let col = match color {
            Some(c) => resolve_py_color(c)?,
            None => runtime::current_theme_unchecked().primary,
        };
        let lw = width.clamp(1, 32);
        if (w - h).abs() <= 1 {
            let bg = primitives::current_ambient_surface();
            let r = f64::from(w) * 0.5;
            primitives::draw_aa_arc_layers(
                f64::from(self.origin_x + x) + r,
                f64::from(self.origin_y + y) + r,
                (r - f64::from(lw) * 0.5).max(1.0),
                f64::from(lw),
                bg,
                &[(start_deg, end_deg - start_deg, col)],
            );
        } else {
            draw::set_draw_color(col.to_fltk());
            draw::set_line_style(draw::LineStyle::Solid | draw::LineStyle::CapRound, lw);
            draw::draw_arc(
                self.origin_x + x,
                self.origin_y + y,
                w,
                h,
                start_deg,
                end_deg,
            );
            draw::set_line_style(draw::LineStyle::Solid, 0);
        }
        Ok(())
    }

    #[pyo3(signature = (x, y, w, h, start_deg, end_deg, fill=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn pie(
        &self,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        start_deg: f64,
        end_deg: f64,
        fill: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<()> {
        self.ensure_active()?;
        if w <= 0 || h <= 0 {
            return Ok(());
        }
        let col = match fill {
            Some(c) => resolve_py_color(c)?,
            None => runtime::current_theme_unchecked().primary,
        };
        let bg = primitives::current_ambient_surface();
        primitives::draw_aa_pie_sector_direct(
            self.origin_x + x,
            self.origin_y + y,
            w,
            h,
            start_deg,
            end_deg,
            col,
            bg,
        );
        Ok(())
    }

    #[pyo3(signature = (content, x, y, w=None, h=None, size=13, color=None, weight="normal", mono=false, align="left"))]
    #[allow(clippy::too_many_arguments)]
    pub fn text(
        &self,
        content: &str,
        x: i32,
        y: i32,
        w: Option<i32>,
        h: Option<i32>,
        size: i32,
        color: Option<&Bound<'_, PyAny>>,
        weight: &str,
        mono: bool,
        align: &str,
    ) -> PyResult<()> {
        self.ensure_active()?;
        let fw = FontWeight::parse(weight)?;
        let ta = TextAlign::parse(align)?;
        let col = match color {
            Some(c) => resolve_py_color(c)?,
            None => runtime::current_theme_unchecked().foreground,
        };
        let font = fw.to_fltk_font_with_mono(mono);
        let sz = size.clamp(6, 200);
        let box_w = w.unwrap_or((self.width - x).max(16));
        let box_h = h.unwrap_or(((sz * 135) / 100 + 4).max(18));
        let horiz = match ta {
            TextAlign::Left => Align::Left,
            TextAlign::Center => Align::Center,
            TextAlign::Right => Align::Right,
        };
        primitives::draw_label_text(
            content,
            self.origin_x + x,
            self.origin_y + y,
            box_w,
            box_h,
            font,
            sz,
            col,
            horiz | Align::Inside,
        );
        Ok(())
    }

    pub fn push_clip(&self, x: i32, y: i32, w: i32, h: i32) -> PyResult<()> {
        self.ensure_active()?;
        draw::push_clip(
            self.origin_x + x,
            self.origin_y + y,
            w.max(0),
            h.max(0),
        );
        self.clip_depth.set(self.clip_depth.get() + 1);
        Ok(())
    }

    pub fn pop_clip(&self) -> PyResult<()> {
        self.ensure_active()?;
        let cur = self.clip_depth.get();
        if cur == 0 {
            return Err(MfltkError::Layout(
                "DrawContext.pop_clip called without a matching push_clip.".to_string(),
            )
            .into());
        }
        draw::pop_clip();
        self.clip_depth.set(cur - 1);
        Ok(())
    }
}

struct DrawFrameScopeGuard {
    active: Rc<Cell<bool>>,
    clip_depth: Rc<Cell<usize>>,
}

impl Drop for DrawFrameScopeGuard {
    fn drop(&mut self) {
        self.active.set(false);
        let remaining = self.clip_depth.get();
        for _ in 0..remaining {
            draw::pop_clip();
        }
        self.clip_depth.set(0);
        draw::set_line_style(draw::LineStyle::Solid, 0);
        draw::pop_clip();
    }
}

struct CanvasState {
    widget_id: String,
    parent_is_card: bool,
    border: bool,
    custom_radius: Option<i32>,
    on_draw: Option<Py<PyAny>>,
    on_click: Option<Py<PyAny>>,
    on_mouse_down: Option<Py<PyAny>>,
    on_mouse_up: Option<Py<PyAny>>,
    on_mouse_move: Option<Py<PyAny>>,
    on_wheel: Option<Py<PyAny>>,
}

/// Safe Python 2D custom drawing surface for charts, waveforms, gauges, and interactive diagrams.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Canvas {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<CanvasState>>,
}

impl Canvas {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Canvas '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Canvas {
    #[new]
    #[pyo3(signature = (width=None, height=None, border=true))]
    pub fn new(width: Option<i32>, height: Option<i32>, border: bool) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if let Some(w) = width {
            if w <= 0 {
                return Err(MfltkError::Layout(format!(
                    "Canvas width must be > 0, got width={w}."
                ))
                .into());
            }
        }
        if let Some(h) = height {
            if h <= 0 {
                return Err(MfltkError::Layout(format!(
                    "Canvas height must be > 0, got height={h}."
                ))
                .into());
            }
        }
        let iw = width.unwrap_or(360);
        let ih = height.unwrap_or(200);

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("canvas")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, ih, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(CanvasState {
            widget_id: widget_id.clone(),
            parent_is_card,
            border,
            custom_radius: None,
            on_draw: None,
            on_click: None,
            on_mouse_down: None,
            on_mouse_up: None,
            on_mouse_move: None,
            on_wheel: None,
        }));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let pal = runtime::current_theme_unchecked();
            let (is_card, has_border, custom_r) = {
                let st = st_draw.borrow();
                (st.parent_is_card, st.border, st.custom_radius)
            };
            let rad = custom_r.unwrap_or(pal.radius_medium);
            let outer = if is_card { pal.card } else { pal.background };
            primitives::clear_surface(w.x(), w.y(), w.w(), w.h(), outer);
            primitives::draw_rounded_box(
                w.x(),
                w.y(),
                w.w(),
                w.h(),
                rad,
                pal.card,
                if has_border { Some(pal.border) } else { None },
            );

            let ox = if has_border { w.x() + 1 } else { w.x() };
            let oy = if has_border { w.y() + 1 } else { w.y() };
            let cw = (if has_border { w.w() - 2 } else { w.w() }).max(1);
            let ch = (if has_border { w.h() - 2 } else { w.h() }).max(1);

            let maybe_cb = Python::with_gil(|py| {
                st_draw.borrow().on_draw.as_ref().map(|cb| cb.clone_ref(py))
            });
            let Some(draw_cb) = maybe_cb else {
                return;
            };

            draw::push_clip(ox, oy, cw, ch);
            let active = Rc::new(Cell::new(true));
            let clip_depth = Rc::new(Cell::new(0usize));
            let _guard = DrawFrameScopeGuard {
                active: Rc::clone(&active),
                clip_depth: Rc::clone(&clip_depth),
            };

            Python::with_gil(|py| {
                let ctx = DrawContext {
                    active: Rc::clone(&active),
                    clip_depth: Rc::clone(&clip_depth),
                    origin_x: ox,
                    origin_y: oy,
                    width: cw,
                    height: ch,
                };
                match Py::new(py, ctx) {
                    Ok(py_ctx) => {
                        if let Err(py_err) = draw_cb.bind(py).call1((py_ctx,)) {
                            py_err.print(py);
                        }
                    }
                    Err(py_err) => py_err.print(py),
                }
            });
        });

        let st_handle = Rc::clone(&state);
        let lc_handle = Rc::clone(&lifecycle);
        fltk_widget.handle(move |w, ev| {
            if lc_handle.is_closed() {
                return false;
            }
            let local_x = runtime::ev_x() - w.x();
            let local_y = runtime::ev_y() - w.y();

            match ev {
                FltkEvent::Enter | FltkEvent::Leave => true,
                FltkEvent::Push => {
                    let btn_name = match runtime::ev_mouse_button() {
                        MouseButton::Left => "left",
                        MouseButton::Right => "right",
                        MouseButton::Middle => "middle",
                        _ => "other",
                    };
                    let cbs = Python::with_gil(|py| {
                        let st = st_handle.borrow();
                        let down = st.on_mouse_down.as_ref().map(|c| c.clone_ref(py));
                        let click = if btn_name == "left" {
                            st.on_click.as_ref().map(|c| c.clone_ref(py))
                        } else {
                            None
                        };
                        (st.widget_id.clone(), down, click)
                    });
                    if let Some(cb) = cbs.1 {
                        let ev_obj =
                            Event::new(cbs.0.clone(), "mouse_down", Some(local_x), Some(local_y))
                                .with_text(btn_name.to_string());
                        runtime::dispatch_event(&cb, ev_obj);
                    }
                    if let Some(cb) = cbs.2 {
                        let ev_obj = Event::new(cbs.0, "click", Some(local_x), Some(local_y));
                        runtime::dispatch_event(&cb, ev_obj);
                    }
                    true
                }
                FltkEvent::Released => {
                    let btn_name = match runtime::ev_mouse_button() {
                        MouseButton::Left => "left",
                        MouseButton::Right => "right",
                        MouseButton::Middle => "middle",
                        _ => "other",
                    };
                    let extracted = Python::with_gil(|py| {
                        let st = st_handle.borrow();
                        st.on_mouse_up
                            .as_ref()
                            .map(|c| (c.clone_ref(py), st.widget_id.clone()))
                    });
                    if let Some((cb, wid)) = extracted {
                        let ev_obj = Event::new(wid, "mouse_up", Some(local_x), Some(local_y))
                            .with_text(btn_name.to_string());
                        runtime::dispatch_event(&cb, ev_obj);
                    }
                    true
                }
                FltkEvent::Move | FltkEvent::Drag => {
                    let phase = if ev == FltkEvent::Drag { "drag" } else { "move" };
                    let extracted = Python::with_gil(|py| {
                        let st = st_handle.borrow();
                        st.on_mouse_move
                            .as_ref()
                            .map(|c| (c.clone_ref(py), st.widget_id.clone()))
                    });
                    if let Some((cb, wid)) = extracted {
                        let ev_obj = Event::new(wid, "mouse_move", Some(local_x), Some(local_y))
                            .with_text(phase.to_string());
                        runtime::dispatch_event(&cb, ev_obj);
                    }
                    true
                }
                FltkEvent::MouseWheel => {
                    let dy = match runtime::ev_dy() {
                        app::MouseWheel::Down => 1usize,
                        app::MouseWheel::Up => 0usize,
                        _ => return false,
                    };
                    let wheel_dir = if dy == 1 { "down" } else { "up" };
                    let extracted = Python::with_gil(|py| {
                        let st = st_handle.borrow();
                        st.on_wheel
                            .as_ref()
                            .map(|c| (c.clone_ref(py), st.widget_id.clone()))
                    });
                    if let Some((cb, wid)) = extracted {
                        let ev_obj = Event::new(wid, "wheel", Some(local_x), Some(local_y))
                            .with_text(wheel_dir.to_string())
                            .with_index(Some(dy));
                        runtime::dispatch_event(&cb, ev_obj);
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
                st.on_draw = None;
                st.on_click = None;
                st.on_mouse_down = None;
                st.on_mouse_up = None;
                st.on_mouse_move = None;
                st.on_wheel = None;
            }
        })?;

        let constraints = Rc::new(RefCell::new(
            LayoutConstraints::new(iw, ih, false, true).with_explicit_size(width, height),
        ));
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

    pub fn on_draw<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "Canvas.on_draw expects a callable accepting a DrawContext parameter."
                        .to_string(),
                )
                .into());
            }
            this.state.borrow_mut().on_draw = Some(callback.clone().unbind());
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn on_click<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "Canvas.on_click expects a callable accepting an Event parameter.".to_string(),
                )
                .into());
            }
            this.state.borrow_mut().on_click = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn on_mouse_down<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "Canvas.on_mouse_down expects a callable accepting an Event parameter."
                        .to_string(),
                )
                .into());
            }
            this.state.borrow_mut().on_mouse_down = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn on_mouse_up<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "Canvas.on_mouse_up expects a callable accepting an Event parameter."
                        .to_string(),
                )
                .into());
            }
            this.state.borrow_mut().on_mouse_up = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn on_mouse_move<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "Canvas.on_mouse_move expects a callable accepting an Event parameter."
                        .to_string(),
                )
                .into());
            }
            this.state.borrow_mut().on_mouse_move = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn on_wheel<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "Canvas.on_wheel expects a callable accepting an Event parameter.".to_string(),
                )
                .into());
            }
            this.state.borrow_mut().on_wheel = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn redraw<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(MfltkError::Layout(format!("Canvas width must be > 0, got {width}.")).into());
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
                MfltkError::Layout(format!("Canvas height must be > 0, got {height}.")).into(),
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

    #[pyo3(signature = (weight=1.0))]
    pub fn flex<'py>(slf: Bound<'py, Self>, weight: f32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if weight > 0.0 {
                this.constraints.borrow_mut().explicit_height = None;
            }
            set_constraints_flex(&this.constraints, &this.parent, weight)?;
        }
        Ok(slf)
    }

    pub fn radius<'py>(slf: Bound<'py, Self>, radius: i32) -> PyResult<Bound<'py, Self>> {
        if radius < 0 {
            return Err(
                MfltkError::Layout(format!("Canvas radius cannot be negative, got {radius}."))
                    .into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().custom_radius = Some(radius);
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[pyo3(signature = (x, y, button="left"))]
    pub fn simulate_mouse_down(&self, x: i32, y: i32, button: &str) -> PyResult<()> {
        self.ensure_alive()?;
        let cbs = Python::with_gil(|py| {
            let st = self.state.borrow();
            let down = st.on_mouse_down.as_ref().map(|c| c.clone_ref(py));
            let click = if button == "left" {
                st.on_click.as_ref().map(|c| c.clone_ref(py))
            } else {
                None
            };
            (st.widget_id.clone(), down, click)
        });
        if let Some(cb) = cbs.1 {
            let ev_obj = Event::new(cbs.0.clone(), "mouse_down", Some(x), Some(y))
                .with_text(button.to_string());
            runtime::dispatch_event(&cb, ev_obj);
        }
        if let Some(cb) = cbs.2 {
            let ev_obj = Event::new(cbs.0, "click", Some(x), Some(y));
            runtime::dispatch_event(&cb, ev_obj);
        }
        Ok(())
    }

    #[pyo3(signature = (x, y, dragging=false))]
    pub fn simulate_mouse_move(&self, x: i32, y: i32, dragging: bool) -> PyResult<()> {
        self.ensure_alive()?;
        let extracted = Python::with_gil(|py| {
            let st = self.state.borrow();
            st.on_mouse_move
                .as_ref()
                .map(|c| (c.clone_ref(py), st.widget_id.clone()))
        });
        if let Some((cb, wid)) = extracted {
            let phase = if dragging { "drag" } else { "move" };
            let ev_obj = Event::new(wid, "mouse_move", Some(x), Some(y))
                .with_text(phase.to_string());
            runtime::dispatch_event(&cb, ev_obj);
        }
        Ok(())
    }

    #[pyo3(signature = (x, y, button="left"))]
    pub fn simulate_mouse_up(&self, x: i32, y: i32, button: &str) -> PyResult<()> {
        self.ensure_alive()?;
        let extracted = Python::with_gil(|py| {
            let st = self.state.borrow();
            st.on_mouse_up
                .as_ref()
                .map(|c| (c.clone_ref(py), st.widget_id.clone()))
        });
        if let Some((cb, wid)) = extracted {
            let ev_obj = Event::new(wid, "mouse_up", Some(x), Some(y))
                .with_text(button.to_string());
            runtime::dispatch_event(&cb, ev_obj);
        }
        Ok(())
    }

    #[pyo3(signature = (x, y, direction="down"))]
    pub fn simulate_wheel(&self, x: i32, y: i32, direction: &str) -> PyResult<()> {
        self.ensure_alive()?;
        let dy = if direction == "up" { 0usize } else { 1usize };
        let wheel_dir = if dy == 1 { "down" } else { "up" };
        let extracted = Python::with_gil(|py| {
            let st = self.state.borrow();
            st.on_wheel
                .as_ref()
                .map(|c| (c.clone_ref(py), st.widget_id.clone()))
        });
        if let Some((cb, wid)) = extracted {
            let ev_obj = Event::new(wid, "wheel", Some(x), Some(y))
                .with_text(wheel_dir.to_string())
                .with_index(Some(dy));
            runtime::dispatch_event(&cb, ev_obj);
        }
        Ok(())
    }

    pub fn col_span<'py>(slf: Bound<'py, Self>, span: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_col_span(&this.constraints, &this.parent, span)?;
        }
        Ok(slf)
    }

    pub fn context_menu<'py>(
        slf: Bound<'py, Self>,
        menu: &ContextMenu,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            runtime::register_widget_context_menu(
                this.lifecycle.window_id,
                this.fltk_widget.clone(),
                menu.clone(),
            )?;
        }
        Ok(slf)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        Ok((
            self.fltk_widget.x(),
            self.fltk_widget.y(),
            self.fltk_widget.w(),
            self.fltk_widget.h(),
        ))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.widget_id.clone())
    }
}
