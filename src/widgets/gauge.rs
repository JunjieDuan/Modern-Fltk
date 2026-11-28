use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::theme::{ColorSpec, RgbColor};
use crate::widgets::button::extract_color_spec;
use crate::widgets::charts::{format_compact_val, series_palette_color};
use crate::widgets::{
    request_widget_redraw, set_constraints_col_span, set_constraints_flex, set_constraints_visible,
    set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::draw;
use fltk::enums::{Align, Event as FltkEvent, Font, FrameType};
use fltk::prelude::*;
use pyo3::prelude::*;
use pyo3::types::PySequence;
use std::cell::{Cell, RefCell};
use std::f64::consts::PI;
use std::rc::Rc;

/// Draws a filled pie sector from `start_deg` to `end_deg` (`start_deg < end_deg`, counter-clockwise),
/// automatically splitting sweeps `> 180°` in half so Win32 GDI `Pie()` never degenerates near `360°`.
fn draw_pie_sector_safe(x: i32, y: i32, d: i32, start_deg: f64, end_deg: f64, color: RgbColor) {
    if d <= 0 || end_deg <= start_deg + 0.05 {
        return;
    }
    let sweep = end_deg - start_deg;
    if sweep >= 359.8 {
        primitives::draw_circle_disc(x, y, d, color, None);
        return;
    }
    draw::set_draw_color(color.to_fltk());
    if sweep > 180.0 {
        let mid = (start_deg + end_deg) * 0.5;
        draw::draw_pie(x, y, d, d, start_deg, mid + 0.3);
        draw::draw_pie(x, y, d, d, mid - 0.3, end_deg);
    } else {
        draw::draw_pie(x, y, d, d, start_deg, end_deg);
    }
}

#[derive(Clone)]
pub struct DonutSliceSpec {
    pub label: String,
    pub value: f64,
    pub color: Option<ColorSpec>,
}

fn parse_donut_slices(raw: &Bound<'_, PyAny>) -> PyResult<Vec<DonutSliceSpec>> {
    let seq = raw.downcast::<PySequence>().map_err(|_| {
        MfltkError::General(
            "DonutChart 'slices' must be a sequence of (label, value) or (label, value, color) tuples."
                .to_string(),
        )
    })?;
    let len = seq.len()?;
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let item = seq.get_item(i)?;
        let t = item.downcast::<PySequence>().map_err(|_| {
            MfltkError::General(
                "Each DonutChart slice must be (label, value[, color]).".to_string(),
            )
        })?;
        let tlen = t.len()?;
        if !(2..=3).contains(&tlen) {
            return Err(MfltkError::General(
                "Each DonutChart slice must have 2 or 3 elements: (label, value[, color])."
                    .to_string(),
            )
            .into());
        }
        let label = t.get_item(0)?.extract::<String>().map_err(|_| {
            MfltkError::General("DonutChart slice label must be a string.".to_string())
        })?;
        let val = t.get_item(1)?.extract::<f64>().map_err(|_| {
            MfltkError::General(format!(
                "DonutChart slice '{label}' value must be a number."
            ))
        })?;
        if !val.is_finite() || val < 0.0 {
            return Err(MfltkError::General(format!(
                "DonutChart slice '{label}' value must be finite and >= 0, got {val}."
            ))
            .into());
        }
        let color = if tlen == 3 {
            let c_obj = t.get_item(2)?;
            if c_obj.is_none() {
                None
            } else {
                Some(extract_color_spec(&c_obj)?)
            }
        } else {
            None
        };
        out.push(DonutSliceSpec {
            label,
            value: val,
            color,
        });
    }
    Ok(out)
}

struct DonutChartState {
    title: String,
    slices: Vec<DonutSliceSpec>,
    center_text: Option<String>,
    center_subtext: Option<String>,
    thickness_ratio: f64,
    show_legend: bool,
    hovered: Option<usize>,
    parent_is_card: bool,
}

fn donut_circle_geometry(
    wx: i32,
    wy: i32,
    ww: i32,
    wh: i32,
    has_title: bool,
    show_legend: bool,
) -> (i32, i32, i32) {
    let top = wy + if has_title { 38 } else { 14 };
    let avail_h = (wy + wh - 14 - top).max(32);
    let legend_reserve = if show_legend && ww >= 240 {
        (ww * 44 / 100).clamp(108, 176)
    } else {
        0
    };
    let avail_w = (ww - 28 - legend_reserve).max(32);
    let diameter = avail_w.min(avail_h).max(32);
    let cx = wx + 14 + avail_w / 2;
    let cy = top + avail_h / 2;
    (cx, cy, diameter)
}

/// Proportion DonutChart / PieChart (`thickness_ratio=0.0` for solid Pie, default `0.38` for Donut)
/// with center metric summary, percentage legend, and interactive polar slice hover tooltip.
#[pyclass(module = "modernfltk", unsendable)]
pub struct DonutChart {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<DonutChartState>>,
    i18n_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_hook: Cell<bool>,
}

impl DonutChart {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "DonutChart '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl DonutChart {
    #[new]
    #[pyo3(signature = (slices, title="", center_text=None, center_subtext=None, thickness_ratio=0.38, show_legend=true))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        slices: &Bound<'_, PyAny>,
        title: &str,
        center_text: Option<&str>,
        center_subtext: Option<&str>,
        thickness_ratio: f64,
        show_legend: bool,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if !thickness_ratio.is_finite() || !(0.0..=0.75).contains(&thickness_ratio) {
            return Err(MfltkError::General(format!(
                "DonutChart thickness_ratio must be between 0.0 and 0.75, got {thickness_ratio}."
            ))
            .into());
        }
        let parsed = parse_donut_slices(slices)?;

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("donut-chart")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let iw = 320;
        let ih = 210;
        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, ih, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(DonutChartState {
            title: title.to_string(),
            slices: parsed,
            center_text: center_text.map(str::to_string),
            center_subtext: center_subtext.map(str::to_string),
            thickness_ratio,
            show_legend,
            hovered: None,
            parent_is_card,
        }));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let pal = runtime::current_theme_unchecked();
            let (title_s, slices_v, c_txt, c_sub, thick, show_leg, hov, is_card) = {
                let st = st_draw.borrow();
                (
                    st.title.clone(),
                    st.slices.clone(),
                    st.center_text.clone(),
                    st.center_subtext.clone(),
                    st.thickness_ratio,
                    st.show_legend,
                    st.hovered,
                    st.parent_is_card,
                )
            };

            let outer = if is_card { pal.card } else { pal.background };
            primitives::clear_surface(w.x(), w.y(), w.w(), w.h(), outer);
            primitives::draw_rounded_box(
                w.x(),
                w.y(),
                w.w(),
                w.h(),
                pal.radius_medium,
                pal.card,
                Some(pal.border),
            );

            let has_title = !title_s.is_empty();
            if has_title {
                primitives::draw_label_text(
                    &title_s,
                    w.x() + 16,
                    w.y() + 10,
                    (w.w() - 32).max(24),
                    24,
                    Font::HelveticaBold,
                    14,
                    pal.foreground,
                    Align::Left | Align::Inside | Align::Clip,
                );
            }

            let total: f64 = slices_v.iter().map(|s| s.value.max(0.0)).sum();
            let (cx, cy, d) =
                donut_circle_geometry(w.x(), w.y(), w.w(), w.h(), has_title, show_leg);
            let outer_r = d / 2;

            if total <= 1e-9 || slices_v.is_empty() {
                primitives::draw_circle_disc(cx - outer_r, cy - outer_r, d, pal.muted, None);
                if thick > 0.01 {
                    let hole_d = ((f64::from(d) * (1.0 - thick)).round() as i32).max(8);
                    primitives::draw_circle_disc(
                        cx - hole_d / 2,
                        cy - hole_d / 2,
                        hole_d,
                        pal.card,
                        None,
                    );
                }
                primitives::draw_label_text(
                    "0%",
                    cx - outer_r,
                    cy - 12,
                    d,
                    24,
                    Font::HelveticaBold,
                    14,
                    pal.muted_foreground,
                    Align::Center | Align::Inside,
                );
                return;
            }

            // Draw clockwise starting from 12-o'clock (90.0 deg)
            let mut acc_frac = 0.0f64;
            for (i, sl) in slices_v.iter().enumerate() {
                if sl.value <= 0.0 {
                    continue;
                }
                let frac = sl.value / total;
                let f0 = acc_frac;
                let f1 = (acc_frac + frac).min(1.0);
                acc_frac = f1;

                let top_deg = 90.0 - f0 * 360.0;
                let bot_deg = 90.0 - f1 * 360.0;
                let scol = sl
                    .color
                    .map_or_else(|| series_palette_color(i, &pal), |cs| cs.resolve(&pal));
                let is_hov = hov == Some(i);
                let cur_d = if is_hov { d + 6 } else { d };
                let cur_r = cur_d / 2;
                let col = if is_hov { scol.shift(14) } else { scol };
                draw_pie_sector_safe(cx - cur_r, cy - cur_r, cur_d, bot_deg, top_deg, col);
            }

            // Inner donut hole + center headline & subtext
            if thick > 0.01 {
                let hole_d = ((f64::from(d) * (1.0 - thick)).round() as i32).max(16);
                primitives::draw_circle_disc(
                    cx - hole_d / 2,
                    cy - hole_d / 2,
                    hole_d,
                    pal.card,
                    None,
                );

                let headline = if let Some(h_idx) = hov.and_then(|idx| slices_v.get(idx)) {
                    format!("{:.0}%", (h_idx.value / total) * 100.0)
                } else {
                    c_txt.unwrap_or_else(|| format_compact_val(total))
                };
                let sub = if let Some(h_idx) = hov.and_then(|idx| slices_v.get(idx)) {
                    Some(h_idx.label.clone())
                } else {
                    c_sub
                };

                if let Some(sub_line) = sub {
                    primitives::draw_label_text(
                        &headline,
                        cx - hole_d / 2 + 4,
                        cy - 18,
                        (hole_d - 8).max(16),
                        22,
                        Font::HelveticaBold,
                        18,
                        pal.foreground,
                        Align::Center | Align::Inside | Align::Clip,
                    );
                    primitives::draw_label_text(
                        &sub_line,
                        cx - hole_d / 2 + 4,
                        cy + 2,
                        (hole_d - 8).max(16),
                        16,
                        Font::Helvetica,
                        11,
                        pal.muted_foreground,
                        Align::Center | Align::Inside | Align::Clip,
                    );
                } else {
                    primitives::draw_label_text(
                        &headline,
                        cx - hole_d / 2 + 4,
                        cy - 12,
                        (hole_d - 8).max(16),
                        24,
                        Font::HelveticaBold,
                        18,
                        pal.foreground,
                        Align::Center | Align::Inside | Align::Clip,
                    );
                }
            }

            // Right-side percentage legend
            if show_leg && w.w() >= 240 {
                let leg_w = (w.w() * 44 / 100).clamp(108, 176);
                let leg_x = w.x() + w.w() - leg_w - 12;
                let row_h = 22i32;
                let max_rows = ((w.h() - if has_title { 46 } else { 20 }) / row_h).max(1) as usize;
                let vis_n = slices_v.len().min(max_rows);
                let total_leg_h = (vis_n as i32) * row_h;
                let start_y = cy - total_leg_h / 2;

                for (i, sl) in slices_v.iter().take(vis_n).enumerate() {
                    let ry = start_y + (i as i32) * row_h;
                    let scol = sl
                        .color
                        .map_or_else(|| series_palette_color(i, &pal), |cs| cs.resolve(&pal));
                    primitives::draw_rounded_box(leg_x, ry + 6, 9, 9, 3, scol, None);
                    let pct_txt = format!("{:.0}%", (sl.value / total) * 100.0);
                    primitives::draw_label_text(
                        &sl.label,
                        leg_x + 14,
                        ry,
                        (leg_w - 50).max(20),
                        row_h,
                        if hov == Some(i) {
                            Font::HelveticaBold
                        } else {
                            Font::Helvetica
                        },
                        12,
                        pal.foreground,
                        Align::Left | Align::Inside | Align::Clip,
                    );
                    primitives::draw_label_text(
                        &pct_txt,
                        leg_x + leg_w - 36,
                        ry,
                        36,
                        row_h,
                        Font::Courier,
                        11,
                        pal.muted_foreground,
                        Align::Right | Align::Inside,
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
            match ev {
                FltkEvent::Enter | FltkEvent::Move => {
                    let changed = {
                        let mut st = st_handle.borrow_mut();
                        let total: f64 = st.slices.iter().map(|s| s.value.max(0.0)).sum();
                        if total <= 1e-9 || st.slices.is_empty() {
                            false
                        } else {
                            let (cx, cy, d) = donut_circle_geometry(
                                w.x(),
                                w.y(),
                                w.w(),
                                w.h(),
                                !st.title.is_empty(),
                                st.show_legend,
                            );
                            let dx = f64::from(runtime::ev_x() - cx);
                            let dy = f64::from(runtime::ev_y() - cy);
                            let r = (dx * dx + dy * dy).sqrt();
                            let outer_r = f64::from(d) * 0.5 + 4.0;
                            let inner_r = if st.thickness_ratio > 0.01 {
                                f64::from(d) * 0.5 * (1.0 - st.thickness_ratio)
                            } else {
                                0.0
                            };

                            let next = if r >= inner_r && r <= outer_r {
                                let cw_deg = dx.atan2(-dy).to_degrees().rem_euclid(360.0);
                                let frac = cw_deg / 360.0;
                                let mut acc = 0.0f64;
                                let mut found = None;
                                for (i, sl) in st.slices.iter().enumerate() {
                                    let f_next = acc + sl.value / total;
                                    if frac >= acc && frac <= f_next + 1e-6 {
                                        found = Some(i);
                                        break;
                                    }
                                    acc = f_next;
                                }
                                found
                            } else {
                                None
                            };
                            let diff = st.hovered != next;
                            st.hovered = next;
                            diff
                        }
                    };
                    if changed {
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Leave => {
                    let changed = st_handle.borrow_mut().hovered.take().is_some();
                    if changed {
                        request_widget_redraw(w);
                    }
                    true
                }
                _ => false,
            }
        });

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
            i18n_slot: Rc::new(RefCell::new(None)),
            i18n_hook: Cell::new(false),
        })
    }

    pub fn set_title<'py>(slf: Bound<'py, Self>, title: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_slot.borrow_mut() = None;
            this.state.borrow_mut().title = title.to_string();
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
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
            let w_clone = this.fltk_widget.clone();
            crate::i18n::bind_widget_i18n(
                this.lifecycle.window_id,
                &this.i18n_slot,
                &this.i18n_hook,
                binding,
                move |txt| {
                    st_rc.borrow_mut().title = txt;
                    request_widget_redraw(&w_clone);
                },
            )?;
        }
        Ok(slf)
    }

    pub fn set_slices<'py>(
        slf: Bound<'py, Self>,
        slices: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        let parsed = parse_donut_slices(slices)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                st.slices = parsed;
                st.hovered = None;
            }
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[pyo3(signature = (center_text=None, center_subtext=None))]
    pub fn set_center_text<'py>(
        slf: Bound<'py, Self>,
        center_text: Option<&str>,
        center_subtext: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                st.center_text = center_text.map(str::to_string);
                if center_subtext.is_some() {
                    st.center_subtext = center_subtext.map(str::to_string);
                }
            }
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("DonutChart width must be > 0, got {width}.")).into(),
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
                MfltkError::Layout(format!("DonutChart height must be > 0, got {height}.")).into(),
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

struct GaugeState {
    value: f64,
    min: f64,
    max: f64,
    unit: String,
    label: String,
    thresholds: Option<(f64, f64)>,
    color_override: Option<ColorSpec>,
    parent_is_card: bool,
}

fn draw_arc_cap(cx: i32, cy: i32, mid_r: f64, thickness: i32, deg: f64, color: RgbColor) {
    let rad = deg * PI / 180.0;
    let ex = cx + (mid_r * rad.cos()).round() as i32;
    let ey = cy - (mid_r * rad.sin()).round() as i32;
    primitives::draw_circle_disc(
        ex - thickness / 2,
        ey - thickness / 2,
        thickness,
        color,
        None,
    );
}

/// 240-degree horseshoe radial Dashboard Gauge for CPU/GPU/Memory load, temperature, or RPM,
/// featuring semantic threshold auto-coloring (`primary`/`success` -> `warning` -> `danger`).
#[pyclass(module = "modernfltk", unsendable)]
pub struct Gauge {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<GaugeState>>,
    i18n_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_hook: Cell<bool>,
}

impl Gauge {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Gauge '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Gauge {
    #[new]
    #[pyo3(signature = (value=0.0, min=0.0, max=100.0, unit="%", label="", thresholds=None, color=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        value: f64,
        min: f64,
        max: f64,
        unit: &str,
        label: &str,
        thresholds: Option<(f64, f64)>,
        color: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if !value.is_finite() || !min.is_finite() || !max.is_finite() {
            return Err(
                MfltkError::General("Gauge value, min, and max must be finite.".to_string()).into(),
            );
        }
        if min >= max {
            return Err(MfltkError::General(format!(
                "Gauge min ({min}) must be strictly less than max ({max})."
            ))
            .into());
        }
        if let Some((warn, crit)) = thresholds {
            if !warn.is_finite() || !crit.is_finite() || warn > crit {
                return Err(MfltkError::General(
                    "Gauge thresholds (warn, danger) must be finite with warn <= danger."
                        .to_string(),
                )
                .into());
            }
        }
        let col_override = color.map(extract_color_spec).transpose()?;

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("gauge")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let iw = 200;
        let ih = 184;
        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, ih, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(GaugeState {
            value: value.clamp(min, max),
            min,
            max,
            unit: unit.to_string(),
            label: label.to_string(),
            thresholds,
            color_override: col_override,
            parent_is_card,
        }));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let pal = runtime::current_theme_unchecked();
            let (val, min_v, max_v, unit_s, label_s, thresh, c_over, is_card) = {
                let st = st_draw.borrow();
                (
                    st.value,
                    st.min,
                    st.max,
                    st.unit.clone(),
                    st.label.clone(),
                    st.thresholds,
                    st.color_override,
                    st.parent_is_card,
                )
            };

            let outer = if is_card { pal.card } else { pal.background };
            primitives::clear_surface(w.x(), w.y(), w.w(), w.h(), outer);
            primitives::draw_rounded_box(
                w.x(),
                w.y(),
                w.w(),
                w.h(),
                pal.radius_medium,
                pal.card,
                Some(pal.border),
            );

            let avail_w = (w.w() - 28).max(48);
            let avail_h = (w.h() - 28).max(48);
            let d = avail_w.min((avail_h * 112) / 100).max(56);
            let ring_t = (d / 11).clamp(10, 18);
            let inner_d = (d - ring_t * 2).max(16);
            let cx = w.x() + w.w() / 2;
            let cy = w.y() + w.h() / 2 + d / 10;

            // Track spans 240 deg over top: [-30.0, 210.0]
            draw_pie_sector_safe(cx - d / 2, cy - d / 2, d, -30.0, 210.0, pal.muted);

            let ratio = ((val - min_v) / (max_v - min_v).max(1e-9)).clamp(0.0, 1.0);
            let active_col = if let Some(cs) = c_over {
                cs.resolve(&pal)
            } else {
                let (warn_t, crit_t) = thresh.unwrap_or((
                    min_v + (max_v - min_v) * 0.70,
                    min_v + (max_v - min_v) * 0.90,
                ));
                if val >= crit_t {
                    pal.danger
                } else if val >= warn_t {
                    pal.warning
                } else {
                    pal.primary
                }
            };

            let sweep = ratio * 240.0;
            if sweep > 0.5 {
                let a_start = 210.0 - sweep;
                draw_pie_sector_safe(cx - d / 2, cy - d / 2, d, a_start, 210.0, active_col);
            }

            // Cut out inner circle to form uniform-width horseshoe ring
            primitives::draw_circle_disc(
                cx - inner_d / 2,
                cy - inner_d / 2,
                inner_d,
                pal.card,
                None,
            );

            // Semicircular rounded end-caps on track and active arc
            let mid_r = f64::from(d - ring_t) * 0.5;
            draw_arc_cap(cx, cy, mid_r, ring_t, -30.0, pal.muted);
            draw_arc_cap(cx, cy, mid_r, ring_t, 210.0, if sweep > 0.5 { active_col } else { pal.muted });
            if sweep > 0.5 {
                draw_arc_cap(cx, cy, mid_r, ring_t, 210.0 - sweep, active_col);
            }

            // Center readout + label
            let val_str = format!("{}{}", format_compact_val(val), unit_s);
            primitives::draw_label_text(
                &val_str,
                cx - inner_d / 2 + 4,
                cy - 22,
                (inner_d - 8).max(20),
                28,
                Font::HelveticaBold,
                22,
                pal.foreground,
                Align::Center | Align::Inside | Align::Clip,
            );
            if !label_s.is_empty() {
                primitives::draw_label_text(
                    &label_s,
                    cx - d / 2,
                    cy + 8,
                    d,
                    20,
                    Font::Helvetica,
                    12,
                    pal.muted_foreground,
                    Align::Center | Align::Inside | Align::Clip,
                );
            }

            // Min / Max foot labels
            let min_lbl = format_compact_val(min_v);
            let max_lbl = format_compact_val(max_v);
            let foot_y = (cy + (mid_r * 0.5).round() as i32 + ring_t / 2 + 2).min(w.y() + w.h() - 18);
            let foot_dx = (mid_r * (30.0 * PI / 180.0).cos()).round() as i32;
            primitives::draw_label_text(
                &min_lbl,
                cx - foot_dx - 20,
                foot_y,
                40,
                16,
                Font::Courier,
                10,
                pal.muted_foreground,
                Align::Center | Align::Inside,
            );
            primitives::draw_label_text(
                &max_lbl,
                cx + foot_dx - 20,
                foot_y,
                40,
                16,
                Font::Courier,
                10,
                pal.muted_foreground,
                Align::Center | Align::Inside,
            );
        });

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
            i18n_slot: Rc::new(RefCell::new(None)),
            i18n_hook: Cell::new(false),
        })
    }

    #[getter]
    pub fn value(&self) -> PyResult<f64> {
        self.ensure_alive()?;
        Ok(self.state.borrow().value)
    }

    pub fn set_value<'py>(slf: Bound<'py, Self>, value: f64) -> PyResult<Bound<'py, Self>> {
        if !value.is_finite() {
            return Err(MfltkError::General("Gauge value must be finite.".to_string()).into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                st.value = value.clamp(st.min, st.max);
            }
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn label<'py>(slf: Bound<'py, Self>, label: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_slot.borrow_mut() = None;
            this.state.borrow_mut().label = label.to_string();
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn set_label<'py>(slf: Bound<'py, Self>, label: &str) -> PyResult<Bound<'py, Self>> {
        Self::label(slf, label)
    }

    pub fn set_title<'py>(slf: Bound<'py, Self>, label: &str) -> PyResult<Bound<'py, Self>> {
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
            let w_clone = this.fltk_widget.clone();
            crate::i18n::bind_widget_i18n(
                this.lifecycle.window_id,
                &this.i18n_slot,
                &this.i18n_hook,
                binding,
                move |txt| {
                    st_rc.borrow_mut().label = txt;
                    request_widget_redraw(&w_clone);
                },
            )?;
        }
        Ok(slf)
    }

    pub fn color<'py>(
        slf: Bound<'py, Self>,
        color: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        let spec = extract_color_spec(color)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().color_override = Some(spec);
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(MfltkError::Layout(format!("Gauge width must be > 0, got {width}.")).into());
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
                MfltkError::Layout(format!("Gauge height must be > 0, got {height}.")).into(),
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
