use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::theme::{ColorSpec, RgbColor, ThemeTokens};
use crate::widgets::button::extract_color_spec;
use crate::widgets::menu::ContextMenu;
use crate::widgets::statcard::validate_finite_series;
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
use std::rc::Rc;

pub fn series_palette_color(index: usize, pal: &ThemeTokens) -> RgbColor {
    const EXTRA_CYAN: RgbColor = RgbColor::new(6, 182, 212);
    const EXTRA_VIOLET: RgbColor = RgbColor::new(139, 92, 246);
    match index % 6 {
        0 => pal.primary,
        1 => pal.success,
        2 => pal.warning,
        3 => EXTRA_VIOLET,
        4 => EXTRA_CYAN,
        _ => pal.danger,
    }
}

pub fn format_compact_val(v: f64) -> String {
    let abs = v.abs();
    if abs >= 1_000_000.0 {
        format!("{:.1}M", v / 1_000_000.0)
    } else if abs >= 10_000.0 {
        format!("{:.1}k", v / 1_000.0)
    } else if (v - v.round()).abs() < 1e-4 {
        format!("{:.0}", v)
    } else {
        format!("{:.1}", v)
    }
}

#[derive(Clone)]
pub struct LineSeriesData {
    pub name: String,
    pub values: Vec<f64>,
    pub color: Option<ColorSpec>,
}

fn parse_series_seq(raw: Option<&Bound<'_, PyAny>>) -> PyResult<Vec<LineSeriesData>> {
    let Some(obj) = raw else {
        return Ok(Vec::new());
    };
    let seq = obj.downcast::<PySequence>().map_err(|_| {
        MfltkError::General(
            "LineChart 'series' must be a sequence of (name, values) or (name, values, color) tuples."
                .to_string(),
        )
    })?;
    let len = seq.len()?;
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let item = seq.get_item(i)?;
        let item_seq = item.downcast::<PySequence>().map_err(|_| {
            MfltkError::General(
                "Each LineChart series entry must be (name, values[, color]).".to_string(),
            )
        })?;
        let ilen = item_seq.len()?;
        if !(2..=3).contains(&ilen) {
            return Err(MfltkError::General(
                "Each LineChart series entry must have 2 or 3 elements: (name, values[, color])."
                    .to_string(),
            )
            .into());
        }
        let name = item_seq.get_item(0)?.extract::<String>().map_err(|_| {
            MfltkError::General("LineChart series name must be a string.".to_string())
        })?;
        let values = item_seq.get_item(1)?.extract::<Vec<f64>>().map_err(|_| {
            MfltkError::General(format!(
                "LineChart series '{name}' values must be a sequence of numbers."
            ))
        })?;
        validate_finite_series(&values, &format!("LineChart series '{name}'"))?;
        let color = if ilen == 3 {
            let col_obj = item_seq.get_item(2)?;
            if col_obj.is_none() {
                None
            } else {
                Some(extract_color_spec(&col_obj)?)
            }
        } else {
            None
        };
        out.push(LineSeriesData {
            name,
            values,
            color,
        });
    }
    Ok(out)
}

struct LineChartState {
    title: String,
    labels: Vec<String>,
    series: Vec<LineSeriesData>,
    y_min: Option<f64>,
    y_max: Option<f64>,
    area: bool,
    show_points: bool,
    show_legend: bool,
    hover_index: Option<usize>,
    parent_is_card: bool,
}

fn compute_plot_rect(
    wx: i32,
    wy: i32,
    ww: i32,
    wh: i32,
    has_header: bool,
    has_x_labels: bool,
) -> (i32, i32, i32, i32) {
    let top = wy + if has_header { 42 } else { 18 };
    let bottom_pad = if has_x_labels { 28 } else { 14 };
    let left_pad = 48;
    let right_pad = 18;
    let px = wx + left_pad;
    let py = top;
    let pw = (ww - left_pad - right_pad).max(16);
    let ph = (wy + wh - bottom_pad - py).max(16);
    (px, py, pw, ph)
}

/// Multi-series time-series Dashboard LineChart / AreaChart with auto-scaled grid ticks,
/// legend, interactive hover crosshair + floating tooltip, and real-time `.push_point(...)` streaming.
#[pyclass(module = "modernfltk", unsendable)]
pub struct LineChart {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<LineChartState>>,
    i18n_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_hook: Cell<bool>,
}

impl LineChart {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "LineChart '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl LineChart {
    #[new]
    #[pyo3(signature = (labels=None, series=None, title="", y_min=None, y_max=None, area=true, show_points=true, show_legend=true))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        labels: Option<Vec<String>>,
        series: Option<&Bound<'_, PyAny>>,
        title: &str,
        y_min: Option<f64>,
        y_max: Option<f64>,
        area: bool,
        show_points: bool,
        show_legend: bool,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if let Some(lo) = y_min {
            if !lo.is_finite() {
                return Err(MfltkError::General("LineChart y_min must be finite.".to_string()).into());
            }
        }
        if let Some(hi) = y_max {
            if !hi.is_finite() {
                return Err(MfltkError::General("LineChart y_max must be finite.".to_string()).into());
            }
        }
        if let (Some(lo), Some(hi)) = (y_min, y_max) {
            if lo >= hi {
                return Err(MfltkError::General(format!(
                    "LineChart y_min ({lo}) must be strictly less than y_max ({hi})."
                ))
                .into());
            }
        }
        let parsed_series = parse_series_seq(series)?;

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("line-chart")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let iw = 380;
        let ih = 220;
        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, ih, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(LineChartState {
            title: title.to_string(),
            labels: labels.unwrap_or_default(),
            series: parsed_series,
            y_min,
            y_max,
            area,
            show_points,
            show_legend,
            hover_index: None,
            parent_is_card,
        }));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let pal = runtime::current_theme_unchecked();
            let (
                title_s,
                labels_v,
                series_v,
                ymin_opt,
                ymax_opt,
                draw_area,
                draw_pts,
                draw_leg,
                hov_idx,
                is_card,
            ) = {
                let st = st_draw.borrow();
                (
                    st.title.clone(),
                    st.labels.clone(),
                    st.series.clone(),
                    st.y_min,
                    st.y_max,
                    st.area,
                    st.show_points,
                    st.show_legend,
                    st.hover_index,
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
            primitives::set_ambient_surface(pal.card);

            let has_header = !title_s.is_empty() || (draw_leg && !series_v.is_empty());
            if !title_s.is_empty() {
                primitives::draw_label_text(
                    &title_s,
                    w.x() + 16,
                    w.y() + 10,
                    (w.w() / 2).max(40),
                    24,
                    Font::HelveticaBold,
                    14,
                    pal.foreground,
                    Align::Left | Align::Inside | Align::Clip,
                );
            }

            if draw_leg && !series_v.is_empty() {
                let mut right_cursor = w.x() + w.w() - 16;
                for (s_idx, s) in series_v.iter().enumerate().rev() {
                    let scol = s
                        .color
                        .map_or_else(|| series_palette_color(s_idx, &pal), |cs| cs.resolve(&pal));
                    draw::set_font(Font::Helvetica, 12);
                    let (tw, _) = draw::measure(&s.name, false);
                    let lw = if tw > 0 { tw } else { (s.name.chars().count() as i32) * 7 };
                    let item_w = 14 + lw;
                    if right_cursor - item_w < w.x() + 16 {
                        break;
                    }
                    right_cursor -= item_w;
                    primitives::draw_rounded_box(right_cursor, w.y() + 17, 9, 9, 3, scol, None);
                    primitives::draw_label_text(
                        &s.name,
                        right_cursor + 13,
                        w.y() + 10,
                        lw + 4,
                        22,
                        Font::Helvetica,
                        12,
                        pal.muted_foreground,
                        Align::Left | Align::Inside,
                    );
                    right_cursor -= 12;
                }
            }

            let max_pts = series_v.iter().map(|s| s.values.len()).max().unwrap_or(0);
            if max_pts == 0 {
                primitives::draw_label_text(
                    "No chart data",
                    w.x(),
                    w.y(),
                    w.w(),
                    w.h(),
                    Font::Helvetica,
                    13,
                    pal.muted_foreground,
                    Align::Center | Align::Inside,
                );
                return;
            }

            let (px, py, pw, ph) =
                compute_plot_rect(w.x(), w.y(), w.w(), w.h(), has_header, !labels_v.is_empty());

            let mut data_min = f64::INFINITY;
            let mut data_max = f64::NEG_INFINITY;
            for s in &series_v {
                for &v in &s.values {
                    data_min = data_min.min(v);
                    data_max = data_max.max(v);
                }
            }
            if !data_min.is_finite() || !data_max.is_finite() {
                data_min = 0.0;
                data_max = 100.0;
            }

            let raw_span = data_max - data_min;
            let lo = ymin_opt.unwrap_or_else(|| {
                if raw_span.abs() < 1e-9 {
                    if (0.0..=10.0).contains(&data_min) {
                        0.0
                    } else {
                        data_min - 1.0
                    }
                } else if data_min >= 0.0 && data_min < raw_span * 0.25 {
                    0.0
                } else {
                    data_min - raw_span * 0.08
                }
            });
            let mut hi = ymax_opt.unwrap_or_else(|| {
                if raw_span.abs() < 1e-9 {
                    data_max + 1.0
                } else {
                    data_max + raw_span * 0.08
                }
            });
            if (hi - lo).abs() < 1e-9 {
                hi = lo + 1.0;
            }
            let y_span = hi - lo;

            let x_for_idx = |i: usize| -> i32 {
                if max_pts <= 1 {
                    px + pw / 2
                } else {
                    px + ((i as i64 * i64::from(pw)) / ((max_pts - 1) as i64)) as i32
                }
            };
            let y_for_val = |v: f64| -> i32 {
                let norm = ((v - lo) / y_span).clamp(0.0, 1.0);
                py + ph - ((norm * f64::from(ph)).round() as i32)
            };
            let yf_local = |v: f64| -> f64 {
                let norm = ((v - lo) / y_span).clamp(0.0, 1.0);
                4.0 + f64::from(ph) * (1.0 - norm)
            };
            let xf_local = |i: usize| -> f64 {
                if max_pts <= 1 {
                    4.0 + f64::from(pw) * 0.5
                } else {
                    4.0 + (i as f64 * f64::from(pw)) / ((max_pts - 1) as f64)
                }
            };

            primitives::set_ambient_surface(pal.card);
            // Offscreen anti-aliased plot raster (padded by 4px so endpoint discs never clip!)
            let r_pad = 4;
            let mut raster = primitives::AaRaster::new(
                px - r_pad,
                py - r_pad,
                pw + r_pad * 2,
                ph + r_pad * 2,
                pal.card,
            );

            // 1. Horizontal Y grid lines & monospace tick labels
            let grid_col = pal.border.blend(pal.card, 70);
            for step in 0..=4 {
                let frac = f64::from(step) / 4.0;
                let gy = py + ph - ((frac * f64::from(ph)).round() as i32);
                raster.draw_hline(r_pad, r_pad + pw - 1, gy - (py - r_pad), grid_col, 1.0);

                let tick_val = lo + frac * y_span;
                let tick_txt = format_compact_val(tick_val);
                primitives::draw_label_text(
                    &tick_txt,
                    w.x() + 4,
                    gy - 8,
                    (px - w.x() - 10).max(16),
                    16,
                    Font::Courier,
                    11,
                    pal.muted_foreground,
                    Align::Right | Align::Inside,
                );
            }

            // 2. Smooth translucent vertical-gradient area fills (composited over grid lines!)
            if draw_area && max_pts >= 2 {
                for (s_idx, s) in series_v.iter().enumerate() {
                    if s.values.len() < 2 {
                        continue;
                    }
                    let scol = s
                        .color
                        .map_or_else(|| series_palette_color(s_idx, &pal), |cs| cs.resolve(&pal));
                    let pts: Vec<(f64, f64)> = s
                        .values
                        .iter()
                        .enumerate()
                        .map(|(i, &val)| (xf_local(i), yf_local(val)))
                        .collect();
                    let top_a = if s_idx == 0 { 0.24 } else { 0.16 };
                    raster.draw_gradient_area(&pts, f64::from(r_pad + ph), scol, top_a, 0.02);
                }
            }

            // 3. Decimated non-overlapping X-axis labels
            if !labels_v.is_empty() {
                draw::set_font(Font::Helvetica, 11);
                let sample_lw = labels_v
                    .iter()
                    .take(12)
                    .map(|l| draw::measure(l, false).0.max((l.chars().count() as i32) * 7))
                    .max()
                    .unwrap_or(32);
                let max_ticks = (pw / (sample_lw + 18).max(36)).max(2) as usize;
                let stride = (labels_v.len().div_ceil(max_ticks)).max(1);
                let mut last_right_edge = i32::MIN;

                for (i, lbl) in labels_v.iter().enumerate().take(max_pts) {
                    let is_last = i + 1 == labels_v.len().min(max_pts);
                    if i % stride != 0 && !is_last {
                        continue;
                    }
                    let cx = x_for_idx(i);
                    let box_w = (sample_lw + 8).max(28);
                    let lx = (cx - box_w / 2).clamp(px - 8, px + pw - box_w + 8);
                    if lx < last_right_edge + 6 {
                        continue;
                    }
                    primitives::draw_label_text(
                        lbl,
                        lx,
                        py + ph + 5,
                        box_w,
                        18,
                        Font::Helvetica,
                        11,
                        pal.muted_foreground,
                        Align::Center | Align::Inside | Align::Clip,
                    );
                    last_right_edge = lx + box_w;
                }
            }

            // 4. Continuous SDF anti-aliased series polylines & data-point discs
            for (s_idx, s) in series_v.iter().enumerate() {
                if s.values.is_empty() {
                    continue;
                }
                let scol = s
                    .color
                    .map_or_else(|| series_palette_color(s_idx, &pal), |cs| cs.resolve(&pal));
                let pts: Vec<(f64, f64)> = s
                    .values
                    .iter()
                    .enumerate()
                    .map(|(i, &val)| (xf_local(i), yf_local(val)))
                    .collect();

                if pts.len() >= 2 {
                    raster.draw_polyline_aa(&pts, 2.1, scol, false);
                }

                if draw_pts && pts.len() <= 36 {
                    for &(lx, ly) in &pts {
                        raster.draw_disc_aa(lx, ly, 3.2, scol, Some((pal.card, 1.2)));
                    }
                }
            }

            // 5. Hover vertical dashed crosshair + highlighted data-point rings
            let mut hover_tooltip: Option<(i32, Vec<(RgbColor, String)>)> = None;
            if let Some(h_idx) = hov_idx.filter(|&idx| idx < max_pts) {
                let hx = x_for_idx(h_idx);
                let lhx = hx - (px - r_pad);
                raster.draw_vline_dashed(
                    lhx,
                    r_pad,
                    r_pad + ph,
                    4,
                    3,
                    pal.muted_foreground,
                    0.75,
                );

                let mut tip_rows: Vec<(RgbColor, String)> = Vec::new();
                for (s_idx, s) in series_v.iter().enumerate() {
                    if let Some(&val) = s.values.get(h_idx) {
                        let scol = s.color.map_or_else(
                            || series_palette_color(s_idx, &pal),
                            |cs| cs.resolve(&pal),
                        );
                        raster.draw_disc_aa(
                            xf_local(h_idx),
                            yf_local(val),
                            5.0,
                            scol,
                            Some((pal.card, 2.0)),
                        );
                        tip_rows.push((scol, format!("{}: {}", s.name, format_compact_val(val))));
                    }
                }
                if !tip_rows.is_empty() {
                    hover_tooltip = Some((hx, tip_rows));
                }
            }

            raster.blit();

            if let Some((hx, tip_rows)) = hover_tooltip {
                if let Some(h_idx) = hov_idx {
                    let _ = y_for_val;
                    let hdr_txt = labels_v
                        .get(h_idx)
                        .cloned()
                        .unwrap_or_else(|| format!("#{h_idx}"));
                    draw::set_font(Font::HelveticaBold, 11);
                    let mut max_tw = draw::measure(&hdr_txt, false).0 + 20;
                    for (_, line) in &tip_rows {
                        max_tw = max_tw.max(draw::measure(line, false).0 + 30);
                    }
                    let tip_w = max_tw.clamp(92, 200);
                    let tip_h = 22 + (tip_rows.len() as i32) * 18 + 6;
                    let tip_x = if hx + 12 + tip_w <= w.x() + w.w() - 8 {
                        hx + 12
                    } else {
                        (hx - 12 - tip_w).max(w.x() + 8)
                    };
                    let tip_y = (py + 6).min((py + ph - tip_h).max(w.y() + 6));

                    primitives::draw_elevated_rounded_box(
                        tip_x,
                        tip_y,
                        tip_w,
                        tip_h,
                        pal.radius_small,
                        pal.background,
                        Some(pal.border),
                        pal.subtle_shadow,
                    );
                    primitives::draw_label_text(
                        &hdr_txt,
                        tip_x + 8,
                        tip_y + 4,
                        tip_w - 16,
                        16,
                        Font::HelveticaBold,
                        11,
                        pal.muted_foreground,
                        Align::Left | Align::Inside | Align::Clip,
                    );
                    for (r_i, (scol, line)) in tip_rows.iter().enumerate() {
                        let ry = tip_y + 22 + (r_i as i32) * 18;
                        primitives::draw_rounded_box(tip_x + 8, ry + 4, 8, 8, 2, *scol, None);
                        primitives::draw_label_text(
                            line,
                            tip_x + 20,
                            ry,
                            tip_w - 26,
                            16,
                            Font::Courier,
                            11,
                            pal.foreground,
                            Align::Left | Align::Inside | Align::Clip,
                        );
                    }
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
                        let max_pts = st.series.iter().map(|s| s.values.len()).max().unwrap_or(0);
                        if max_pts == 0 {
                            false
                        } else {
                            let has_hdr =
                                !st.title.is_empty() || (st.show_legend && !st.series.is_empty());
                            let (px, py, pw, ph) = compute_plot_rect(
                                w.x(),
                                w.y(),
                                w.w(),
                                w.h(),
                                has_hdr,
                                !st.labels.is_empty(),
                            );
                            let mx = runtime::ev_x();
                            let my = runtime::ev_y();
                            let next = if mx >= px - 6
                                && mx <= px + pw + 6
                                && my >= py - 6
                                && my <= py + ph + 6
                            {
                                if max_pts <= 1 {
                                    Some(0)
                                } else {
                                    let ratio =
                                        (f64::from(mx - px) / f64::from(pw.max(1))).clamp(0.0, 1.0);
                                    Some((ratio * ((max_pts - 1) as f64)).round() as usize)
                                }
                            } else {
                                None
                            };
                            let diff = st.hover_index != next;
                            st.hover_index = next;
                            diff
                        }
                    };
                    if changed {
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Leave => {
                    let changed = {
                        let mut st = st_handle.borrow_mut();
                        st.hover_index.take().is_some()
                    };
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

    #[pyo3(signature = (name, values, color=None))]
    pub fn add_series<'py>(
        slf: Bound<'py, Self>,
        name: &str,
        values: Vec<f64>,
        color: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, Self>> {
        validate_finite_series(&values, &format!("LineChart series '{name}'"))?;
        let col_spec = color.map(extract_color_spec).transpose()?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().series.push(LineSeriesData {
                name: name.to_string(),
                values,
                color: col_spec,
            });
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn set_data<'py>(
        slf: Bound<'py, Self>,
        labels: Vec<String>,
        series: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        let parsed = parse_series_seq(Some(series))?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                st.labels = labels;
                st.series = parsed;
                st.hover_index = None;
            }
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[pyo3(signature = (label, values, max_points=60))]
    pub fn push_point<'py>(
        slf: Bound<'py, Self>,
        label: &str,
        values: &Bound<'py, PyAny>,
        max_points: usize,
    ) -> PyResult<Bound<'py, Self>> {
        let pt_vals: Vec<f64> = if let Ok(single) = values.extract::<f64>() {
            vec![single]
        } else {
            values.extract::<Vec<f64>>().map_err(|_| {
                MfltkError::General(
                    "LineChart.push_point 'values' must be a float or a sequence of floats."
                        .to_string(),
                )
            })?
        };
        validate_finite_series(&pt_vals, "LineChart.push_point")?;
        let cap = max_points.max(2);

        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                if st.series.is_empty() {
                    for (idx, &v) in pt_vals.iter().enumerate() {
                        st.series.push(LineSeriesData {
                            name: format!("Series {}", idx + 1),
                            values: vec![v],
                            color: None,
                        });
                    }
                } else if pt_vals.len() != st.series.len() {
                    return Err(MfltkError::General(format!(
                        "LineChart.push_point expected {} values (matching active series count), got {}.",
                        st.series.len(),
                        pt_vals.len()
                    ))
                    .into());
                } else {
                    for (s, &v) in st.series.iter_mut().zip(pt_vals.iter()) {
                        s.values.push(v);
                        if s.values.len() > cap {
                            let drop_n = s.values.len() - cap;
                            s.values.drain(0..drop_n);
                        }
                    }
                }

                st.labels.push(label.to_string());
                if st.labels.len() > cap {
                    let drop_n = st.labels.len() - cap;
                    st.labels.drain(0..drop_n);
                }
            }
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("LineChart width must be > 0, got {width}.")).into(),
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
                MfltkError::Layout(format!("LineChart height must be > 0, got {height}.")).into(),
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
        let w = &self.fltk_widget;
        Ok((w.x(), w.y(), w.w(), w.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.widget_id.clone())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarOrientation {
    Vertical,
    Horizontal,
}

impl BarOrientation {
    pub fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "vertical" | "column" | "columns" => Ok(Self::Vertical),
            "horizontal" | "row" | "rows" => Ok(Self::Horizontal),
            other => Err(MfltkError::General(format!(
                "Invalid BarChart orientation '{other}': expected 'vertical' or 'horizontal'."
            ))),
        }
    }
}

struct BarChartState {
    title: String,
    categories: Vec<String>,
    values: Vec<f64>,
    orientation: BarOrientation,
    color_spec: Option<ColorSpec>,
    show_values: bool,
    y_max: Option<f64>,
    hovered: Option<usize>,
    parent_is_card: bool,
}

/// Vertical column chart & Horizontal Top-N leaderboard BarChart with rounded bars and hover states.
#[pyclass(module = "modernfltk", unsendable)]
pub struct BarChart {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<BarChartState>>,
    i18n_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_hook: Cell<bool>,
}

impl BarChart {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "BarChart '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl BarChart {
    #[new]
    #[pyo3(signature = (categories, values, title="", orientation="vertical", color=None, show_values=true, y_max=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        categories: Vec<String>,
        values: Vec<f64>,
        title: &str,
        orientation: &str,
        color: Option<&Bound<'_, PyAny>>,
        show_values: bool,
        y_max: Option<f64>,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if categories.len() != values.len() {
            return Err(MfltkError::General(format!(
                "BarChart categories length ({}) must match values length ({}).",
                categories.len(),
                values.len()
            ))
            .into());
        }
        validate_finite_series(&values, "BarChart")?;
        if values.iter().any(|&v| v < 0.0) {
            return Err(MfltkError::General(
                "BarChart values must be non-negative (>= 0.0).".to_string(),
            )
            .into());
        }
        if let Some(ym) = y_max {
            if !ym.is_finite() || ym <= 0.0 {
                return Err(MfltkError::General(
                    "BarChart y_max must be finite and > 0.".to_string(),
                )
                .into());
            }
        }
        let parsed_orient = BarOrientation::parse(orientation)?;
        let col_spec = color.map(extract_color_spec).transpose()?;

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("bar-chart")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let iw = 340;
        let ih = 220;
        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, ih, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(BarChartState {
            title: title.to_string(),
            categories,
            values,
            orientation: parsed_orient,
            color_spec: col_spec,
            show_values,
            y_max,
            hovered: None,
            parent_is_card,
        }));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let pal = runtime::current_theme_unchecked();
            let (title_s, cats, vals, orient, cspec, show_vals, ymax_opt, hov, is_card) = {
                let st = st_draw.borrow();
                (
                    st.title.clone(),
                    st.categories.clone(),
                    st.values.clone(),
                    st.orientation,
                    st.color_spec,
                    st.show_values,
                    st.y_max,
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
            primitives::set_ambient_surface(pal.card);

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

            if vals.is_empty() {
                primitives::draw_label_text(
                    "No bar data",
                    w.x(),
                    w.y(),
                    w.w(),
                    w.h(),
                    Font::Helvetica,
                    13,
                    pal.muted_foreground,
                    Align::Center | Align::Inside,
                );
                return;
            }

            let max_val = ymax_opt
                .unwrap_or_else(|| vals.iter().copied().fold(0.0f64, f64::max) * 1.12)
                .max(1.0);
            let base_col = cspec.map_or(pal.primary, |cs| cs.resolve(&pal));

            match orient {
                BarOrientation::Vertical => {
                    let px = w.x() + 44;
                    let py = w.y() + if has_title { 42 } else { 18 };
                    let pw = (w.w() - 60).max(24);
                    let ph = (w.y() + w.h() - 30 - py).max(24);

                    let grid_col = pal.border.blend(pal.card, 70);
                    for step in 0..=3 {
                        let frac = f64::from(step) / 3.0;
                        let gy = py + ph - ((frac * f64::from(ph)).round() as i32);
                        draw::draw_rect_fill(px, gy, pw, 1, grid_col.to_fltk());
                        let tick = format_compact_val(frac * max_val);
                        primitives::draw_label_text(
                            &tick,
                            w.x() + 4,
                            gy - 8,
                            34,
                            16,
                            Font::Courier,
                            11,
                            pal.muted_foreground,
                            Align::Right | Align::Inside,
                        );
                    }

                    let n = vals.len() as i32;
                    let slot_w = (pw / n.max(1)).max(8);
                    let bar_w = ((slot_w * 62) / 100).clamp(6, 48);

                    for (i, (&val, cat)) in vals.iter().zip(cats.iter()).enumerate() {
                        let slot_x = px + (i as i32) * pw / n.max(1);
                        let bx = slot_x + (slot_w - bar_w) / 2;
                        let ratio = (val / max_val).clamp(0.0, 1.0);
                        let bh = ((ratio * f64::from(ph)).round() as i32).max(if val > 0.0 { 3 } else { 0 });
                        let by = py + ph - bh;

                        let fill = if hov == Some(i) {
                            base_col.shift(18)
                        } else {
                            base_col
                        };
                        if bh > 0 {
                            primitives::draw_rounded_box(bx, by, bar_w, bh, 4, fill, None);
                        }
                        if show_vals && py + ph - bh - 16 >= py - 10 {
                            let vtxt = format_compact_val(val);
                            primitives::draw_label_text(
                                &vtxt,
                                slot_x,
                                (by - 16).max(w.y() + 4),
                                slot_w,
                                14,
                                Font::Courier,
                                10,
                                if hov == Some(i) {
                                    pal.foreground
                                } else {
                                    pal.muted_foreground
                                },
                                Align::Center | Align::Inside,
                            );
                        }
                        primitives::draw_label_text(
                            cat,
                            slot_x + 2,
                            py + ph + 5,
                            (slot_w - 4).max(8),
                            18,
                            Font::Helvetica,
                            11,
                            pal.muted_foreground,
                            Align::Center | Align::Inside | Align::Clip,
                        );
                    }
                }
                BarOrientation::Horizontal => {
                    let top_y = w.y() + if has_title { 42 } else { 16 };
                    let avail_h = (w.y() + w.h() - 14 - top_y).max(24);
                    let n = vals.len() as i32;
                    let row_h = (avail_h / n.max(1)).clamp(20, 38);

                    draw::set_font(Font::Helvetica, 12);
                    let max_lbl_w = cats
                        .iter()
                        .map(|c| draw::measure(c, false).0.max((c.chars().count() as i32) * 7))
                        .max()
                        .unwrap_or(60)
                        .clamp(56, (w.w() * 36 / 100).max(60));
                    let val_gutter = if show_vals { 52 } else { 8 };
                    let track_x = w.x() + 16 + max_lbl_w + 10;
                    let track_w = (w.x() + w.w() - 16 - val_gutter - track_x).max(24);

                    for (i, (&val, cat)) in vals.iter().zip(cats.iter()).enumerate() {
                        let ry = top_y + (i as i32) * row_h;
                        primitives::draw_label_text(
                            cat,
                            w.x() + 16,
                            ry,
                            max_lbl_w,
                            row_h,
                            Font::Helvetica,
                            12,
                            if hov == Some(i) {
                                pal.foreground
                            } else {
                                pal.muted_foreground
                            },
                            Align::Left | Align::Inside | Align::Clip,
                        );

                        let bar_h = (row_h - 12).clamp(8, 16);
                        let bar_y = ry + (row_h - bar_h) / 2;
                        primitives::draw_rounded_box(
                            track_x,
                            bar_y,
                            track_w,
                            bar_h,
                            bar_h / 2,
                            pal.muted,
                            None,
                        );

                        let ratio = (val / max_val).clamp(0.0, 1.0);
                        let fw = ((ratio * f64::from(track_w)).round() as i32).max(if val > 0.0 { 4 } else { 0 });
                        if fw > 0 {
                            let fill = if hov == Some(i) {
                                base_col.shift(18)
                            } else {
                                base_col
                            };
                            primitives::draw_rounded_box(
                                track_x,
                                bar_y,
                                fw.min(track_w),
                                bar_h,
                                bar_h / 2,
                                fill,
                                None,
                            );
                        }

                        if show_vals {
                            let vtxt = format_compact_val(val);
                            primitives::draw_label_text(
                                &vtxt,
                                track_x + track_w + 6,
                                ry,
                                val_gutter - 6,
                                row_h,
                                Font::Courier,
                                11,
                                pal.foreground,
                                Align::Right | Align::Inside,
                            );
                        }
                    }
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
                        let n = st.values.len();
                        let mx = runtime::ev_x();
                        let my = runtime::ev_y();
                        let next = if n == 0 {
                            None
                        } else {
                            let has_title = !st.title.is_empty();
                            match st.orientation {
                                BarOrientation::Vertical => {
                                    let px = w.x() + 44;
                                    let py = w.y() + if has_title { 42 } else { 18 };
                                    let pw = (w.w() - 60).max(24);
                                    let ph = (w.y() + w.h() - 30 - py).max(24);
                                    if mx >= px && mx < px + pw && my >= py && my <= py + ph {
                                        Some((((mx - px) * (n as i32)) / pw).clamp(0, (n as i32) - 1) as usize)
                                    } else {
                                        None
                                    }
                                }
                                BarOrientation::Horizontal => {
                                    let top_y = w.y() + if has_title { 42 } else { 16 };
                                    let avail_h = (w.y() + w.h() - 14 - top_y).max(24);
                                    let row_h = (avail_h / (n as i32)).clamp(20, 38);
                                    let total_h = row_h * (n as i32);
                                    if my >= top_y && my < top_y + total_h && mx >= w.x() + 12 && mx <= w.x() + w.w() - 12 {
                                        Some(((my - top_y) / row_h).clamp(0, (n as i32) - 1) as usize)
                                    } else {
                                        None
                                    }
                                }
                            }
                        };
                        let diff = st.hovered != next;
                        st.hovered = next;
                        diff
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

    pub fn set_data<'py>(
        slf: Bound<'py, Self>,
        categories: Vec<String>,
        values: Vec<f64>,
    ) -> PyResult<Bound<'py, Self>> {
        if categories.len() != values.len() {
            return Err(MfltkError::General(format!(
                "BarChart categories length ({}) must match values length ({}).",
                categories.len(),
                values.len()
            ))
            .into());
        }
        validate_finite_series(&values, "BarChart")?;
        if values.iter().any(|&v| v < 0.0) {
            return Err(MfltkError::General(
                "BarChart values must be non-negative (>= 0.0).".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                st.categories = categories;
                st.values = values;
                st.hovered = None;
            }
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("BarChart width must be > 0, got {width}.")).into(),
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
                MfltkError::Layout(format!("BarChart height must be > 0, got {height}.")).into(),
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
