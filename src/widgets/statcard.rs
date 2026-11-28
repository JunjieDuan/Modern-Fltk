use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::theme::{ColorSpec, RgbColor, SemanticColor};
use crate::widgets::button::extract_color_spec;
use crate::widgets::image::{build_icon_svg_markup, draw_tinted_icon};
use crate::widgets::menu::ContextMenu;
use crate::widgets::{
    request_widget_redraw, set_constraints_col_span, set_constraints_flex, set_constraints_visible,
    set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::draw;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SparklineVariant {
    Line,
    Bar,
}

impl SparklineVariant {
    pub fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "line" | "area" => Ok(Self::Line),
            "bar" | "bars" => Ok(Self::Bar),
            other => Err(MfltkError::General(format!(
                "Invalid Sparkline variant '{other}': expected 'line' or 'bar'."
            ))),
        }
    }
}

pub fn validate_finite_series(values: &[f64], ctx_name: &str) -> MfltkResult<()> {
    if values.iter().any(|v| !v.is_finite()) {
        return Err(MfltkError::General(format!(
            "{ctx_name} values must be finite numbers (no NaN or Infinity)."
        )));
    }
    Ok(())
}

/// Shared renderer for compact axis-free sparklines (used by both `Sparkline` and `StatCard`).
#[allow(clippy::too_many_arguments)]
pub fn draw_sparkline_box(
    values: &[f64],
    variant: SparklineVariant,
    accent: RgbColor,
    surface: RgbColor,
    border_fallback: RgbColor,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) {
    if w <= 4 || h <= 4 {
        return;
    }
    if values.is_empty() {
        let mid_y = y + h / 2;
        draw::set_draw_color(border_fallback.to_fltk());
        draw::set_line_style(draw::LineStyle::Dash, 1);
        draw::draw_line(x + 2, mid_y, x + w - 2, mid_y);
        draw::set_line_style(draw::LineStyle::Solid, 0);
        return;
    }

    let mut min_v = f64::INFINITY;
    let mut max_v = f64::NEG_INFINITY;
    for &v in values {
        if v.is_finite() {
            min_v = min_v.min(v);
            max_v = max_v.max(v);
        }
    }
    if !min_v.is_finite() || !max_v.is_finite() {
        return;
    }

    let pad_x = 4;
    let pad_y = 4;
    let plot_x = x + pad_x;
    let plot_y = y + pad_y;
    let plot_w = (w - pad_x * 2).max(2);
    let plot_h = (h - pad_y * 2).max(2);

    match variant {
        SparklineVariant::Line => {
            if values.len() == 1 {
                let cy = plot_y + plot_h / 2;
                draw::set_draw_color(accent.blend(surface, 35).to_fltk());
                draw::set_line_style(draw::LineStyle::Solid, 1);
                draw::draw_line(plot_x, cy, plot_x + plot_w, cy);
                draw::set_line_style(draw::LineStyle::Solid, 0);
                primitives::draw_circle_disc(
                    plot_x + plot_w / 2 - 3,
                    cy - 3,
                    6,
                    accent,
                    Some((surface, 1)),
                );
                return;
            }

            let span = max_v - min_v;
            let n = values.len();
            let mut coords: Vec<(i32, i32)> = Vec::with_capacity(n);
            for (i, &val) in values.iter().enumerate() {
                let px = plot_x + ((i as i64 * i64::from(plot_w)) / ((n - 1) as i64)) as i32;
                let norm = if span.abs() > 1e-9 {
                    ((val - min_v) / span).clamp(0.0, 1.0)
                } else {
                    0.5
                };
                let py = plot_y + plot_h - ((norm * f64::from(plot_h)).round() as i32);
                coords.push((px, py));
            }

            // Subtle blended area fill underneath the sparkline curve
            let area_col = accent.blend(surface, 18);
            draw::set_draw_color(area_col.to_fltk());
            draw::begin_complex_polygon();
            draw::vertex(f64::from(coords[0].0), f64::from(plot_y + plot_h));
            for &(px, py) in &coords {
                draw::vertex(f64::from(px), f64::from(py));
            }
            if let Some(&(last_x, _)) = coords.last() {
                draw::vertex(f64::from(last_x), f64::from(plot_y + plot_h));
            }
            draw::end_complex_polygon();

            draw::set_draw_color(accent.to_fltk());
            draw::set_line_style(
                draw::LineStyle::Solid | draw::LineStyle::CapRound | draw::LineStyle::JoinRound,
                2,
            );
            for pair in coords.windows(2) {
                draw::draw_line(pair[0].0, pair[0].1, pair[1].0, pair[1].1);
            }
            draw::set_line_style(draw::LineStyle::Solid, 0);

            if let Some(&(lx, ly)) = coords.last() {
                primitives::draw_circle_disc(lx - 3, ly - 3, 6, accent, Some((surface, 1)));
            }
        }
        SparklineVariant::Bar => {
            let n = values.len() as i32;
            let gap = if n > 20 { 1 } else { 2 };
            let bar_w = ((plot_w - gap * (n - 1).max(0)) / n.max(1)).max(1);
            let used_w = bar_w * n + gap * (n - 1).max(0);
            let start_x = plot_x + ((plot_w - used_w).max(0)) / 2;
            let base_min = min_v.min(0.0);
            let span = (max_v - base_min).max(1e-9);
            let muted_bar = accent.blend(surface, 55);

            for (i, &val) in values.iter().enumerate() {
                let ratio = if (max_v - min_v).abs() < 1e-9 {
                    0.65
                } else {
                    ((val - base_min) / span).clamp(0.08, 1.0)
                };
                let bh = ((ratio * f64::from(plot_h)).round() as i32).max(2);
                let bx = start_x + (i as i32) * (bar_w + gap);
                let by = plot_y + plot_h - bh;
                let fill = if i + 1 == values.len() {
                    accent
                } else {
                    muted_bar
                };
                primitives::draw_rounded_box(bx, by, bar_w, bh, 2, fill, None);
            }
        }
    }
}

struct SparklineState {
    values: Vec<f64>,
    variant: SparklineVariant,
    color_spec: ColorSpec,
    parent_is_card: bool,
}

/// Compact axis-free mini trend chart (`line` or `bar`) embeddable in cards, rows, or dashboards.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Sparkline {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<SparklineState>>,
}

impl Sparkline {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Sparkline '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Sparkline {
    #[new]
    #[pyo3(signature = (values=None, variant="line", color=None))]
    pub fn new(
        values: Option<Vec<f64>>,
        variant: &str,
        color: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let vals = values.unwrap_or_default();
        validate_finite_series(&vals, "Sparkline")?;
        let parsed_variant = SparklineVariant::parse(variant)?;
        let color_spec = match color {
            Some(c) => extract_color_spec(c)?,
            None => ColorSpec::Semantic(SemanticColor::Primary),
        };

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("sparkline")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let iw = 140;
        let ih = 38;
        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, ih, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(SparklineState {
            values: vals,
            variant: parsed_variant,
            color_spec,
            parent_is_card,
        }));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let pal = runtime::current_theme_unchecked();
            let (vals, var, cspec, is_card) = {
                let st = st_draw.borrow();
                (
                    st.values.clone(),
                    st.variant,
                    st.color_spec,
                    st.parent_is_card,
                )
            };
            let surface = if is_card { pal.card } else { pal.background };
            primitives::clear_surface(w.x(), w.y(), w.w(), w.h(), surface);
            let accent = cspec.resolve(&pal);
            draw_sparkline_box(
                &vals,
                var,
                accent,
                surface,
                pal.border,
                w.x(),
                w.y(),
                w.w(),
                w.h(),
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
        })
    }

    #[getter]
    pub fn values(&self) -> PyResult<Vec<f64>> {
        self.ensure_alive()?;
        Ok(self.state.borrow().values.clone())
    }

    pub fn set_values<'py>(slf: Bound<'py, Self>, values: Vec<f64>) -> PyResult<Bound<'py, Self>> {
        validate_finite_series(&values, "Sparkline")?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().values = values;
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[pyo3(signature = (value, max_points=32))]
    pub fn push<'py>(
        slf: Bound<'py, Self>,
        value: f64,
        max_points: usize,
    ) -> PyResult<Bound<'py, Self>> {
        if !value.is_finite() {
            return Err(
                MfltkError::General("Sparkline.push value must be finite.".to_string()).into(),
            );
        }
        let cap = max_points.max(2);
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                st.values.push(value);
                if st.values.len() > cap {
                    let drop_n = st.values.len() - cap;
                    st.values.drain(0..drop_n);
                }
            }
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn variant<'py>(slf: Bound<'py, Self>, variant: &str) -> PyResult<Bound<'py, Self>> {
        let parsed = SparklineVariant::parse(variant)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().variant = parsed;
            request_widget_redraw(&this.fltk_widget);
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
            this.state.borrow_mut().color_spec = spec;
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("Sparkline width must be > 0, got {width}.")).into(),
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
                MfltkError::Layout(format!("Sparkline height must be > 0, got {height}.")).into(),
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricTrend {
    Up,
    Down,
    Neutral,
}

impl MetricTrend {
    pub fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "up" | "positive" | "increase" => Ok(Self::Up),
            "down" | "negative" | "decrease" => Ok(Self::Down),
            "neutral" | "flat" | "" => Ok(Self::Neutral),
            other => Err(MfltkError::General(format!(
                "Invalid StatCard trend '{other}': expected 'up', 'down', or 'neutral'."
            ))),
        }
    }
}

struct StatCardState {
    widget_id: String,
    title: String,
    value: String,
    delta: String,
    trend: MetricTrend,
    subtitle: String,
    icon: Option<String>,
    sparkline: Vec<f64>,
    hovered: bool,
    parent_is_card: bool,
    on_click: Option<Py<PyAny>>,
}

impl StatCardState {
    fn natural_height(&self) -> i32 {
        let mut h = 98;
        if !self.subtitle.is_empty() {
            h += 18;
        }
        if !self.sparkline.is_empty() {
            h += 38;
        }
        h
    }
}

/// Executive KPI Dashboard StatCard displaying title, icon badge, bold primary metric,
/// semantic trend delta pill (`up` / `down` / `neutral`), subtitle, and optional embedded sparkline.
#[pyclass(module = "modernfltk", unsendable)]
pub struct StatCard {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<StatCardState>>,
    i18n_title_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_sub_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_hook: Cell<bool>,
}

impl StatCard {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "StatCard '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }

    fn sync_height_and_redraw(&self) {
        let nh = self.state.borrow().natural_height();
        let prev_h = self.constraints.borrow().intrinsic_height;
        if prev_h != nh {
            self.constraints.borrow_mut().intrinsic_height = nh;
            self.parent.request_relayout();
        }
        request_widget_redraw(&self.fltk_widget);
    }
}

#[pymethods]
impl StatCard {
    #[new]
    #[pyo3(signature = (title, value, delta="", trend="neutral", subtitle="", icon=None, sparkline=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        title: &str,
        value: &str,
        delta: &str,
        trend: &str,
        subtitle: &str,
        icon: Option<&str>,
        sparkline: Option<Vec<f64>>,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parsed_trend = MetricTrend::parse(trend)?;
        let spark_vals = sparkline.unwrap_or_default();
        validate_finite_series(&spark_vals, "StatCard.sparkline")?;
        if let Some(ic) = icon {
            let pal = runtime::current_theme()?;
            let _ = build_icon_svg_markup(ic, pal.foreground)?;
        }

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("stat-card")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let st_init = StatCardState {
            widget_id: widget_id.clone(),
            title: title.to_string(),
            value: value.to_string(),
            delta: delta.to_string(),
            trend: parsed_trend,
            subtitle: subtitle.to_string(),
            icon: icon.map(|s| s.trim().to_string()),
            sparkline: spark_vals,
            hovered: false,
            parent_is_card,
            on_click: None,
        };
        let iw = 210;
        let ih = st_init.natural_height();

        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, ih, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(st_init));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let pal = runtime::current_theme_unchecked();
            let (title_s, val_s, delta_s, tr, sub_s, icon_opt, spark, is_hov, is_card, clickable) = {
                let st = st_draw.borrow();
                (
                    st.title.clone(),
                    st.value.clone(),
                    st.delta.clone(),
                    st.trend,
                    st.subtitle.clone(),
                    st.icon.clone(),
                    st.sparkline.clone(),
                    st.hovered,
                    st.parent_is_card,
                    st.on_click.is_some(),
                )
            };

            let outer = if is_card { pal.card } else { pal.background };
            primitives::clear_surface(w.x(), w.y(), w.w(), w.h(), outer);

            let border_col = if clickable && is_hov {
                pal.muted_foreground
            } else {
                pal.border
            };
            primitives::draw_elevated_rounded_box(
                w.x(),
                w.y(),
                w.w(),
                w.h(),
                pal.radius_medium,
                pal.card,
                Some(border_col),
                pal.subtle_shadow,
            );

            let pad = 16;
            let ix = w.x() + pad;
            let mut iy = w.y() + 14;
            let iw = (w.w() - pad * 2).max(24);

            let accent = match tr {
                MetricTrend::Up => pal.success,
                MetricTrend::Down => pal.danger,
                MetricTrend::Neutral => pal.primary,
            };

            // Header row: title + optional icon badge
            let icon_reserve = if icon_opt.is_some() { 34 } else { 0 };
            primitives::draw_label_text(
                &title_s,
                ix,
                iy,
                (iw - icon_reserve).max(16),
                22,
                Font::HelveticaBold,
                13,
                pal.muted_foreground,
                Align::Left | Align::Inside | Align::Clip,
            );
            if let Some(ref ic_name) = icon_opt {
                let bx = w.x() + w.w() - pad - 28;
                let by = iy - 2;
                primitives::draw_rounded_box(
                    bx,
                    by,
                    28,
                    28,
                    pal.radius_small,
                    accent.blend(pal.card, 16),
                    None,
                );
                draw_tinted_icon(ic_name, bx + 6, by + 6, 16, accent);
            }
            iy += 28;

            // Main metric value + delta pill
            draw::set_font(Font::HelveticaBold, 24);
            let (vw, _) = draw::measure(&val_s, false);
            let val_draw_w = if vw > 0 { (vw + 6).min(iw) } else { iw };
            primitives::draw_label_text(
                &val_s,
                ix,
                iy,
                val_draw_w,
                32,
                Font::HelveticaBold,
                24,
                pal.foreground,
                Align::Left | Align::Inside | Align::Clip,
            );

            if !delta_s.is_empty() {
                draw::set_font(Font::HelveticaBold, 11);
                let (dw, _) = draw::measure(&delta_s, false);
                let arrow_extra = if tr != MetricTrend::Neutral { 12 } else { 0 };
                let pill_w = ((if dw > 0 { dw } else { 36 }) + 14 + arrow_extra).min(iw / 2 + 20);
                let pill_h = 20;
                let avail_after_val = iw - val_draw_w - 8;
                if avail_after_val >= pill_w {
                    let px = ix + val_draw_w + 6;
                    let py = iy + (32 - pill_h) / 2;
                    let (pill_bg, pill_fg) = match tr {
                        MetricTrend::Up => (pal.success.blend(pal.card, 18), pal.success),
                        MetricTrend::Down => (pal.danger.blend(pal.card, 18), pal.danger),
                        MetricTrend::Neutral => (pal.secondary, pal.muted_foreground),
                    };
                    primitives::draw_rounded_box(px, py, pill_w, pill_h, pill_h / 2, pill_bg, None);
                    let mut text_x = px + 6;
                    if tr == MetricTrend::Up {
                        primitives::draw_sort_arrow(px + 10, py + pill_h / 2, true, pill_fg);
                        text_x += 11;
                    } else if tr == MetricTrend::Down {
                        primitives::draw_sort_arrow(px + 10, py + pill_h / 2, false, pill_fg);
                        text_x += 11;
                    }
                    primitives::draw_label_text(
                        &delta_s,
                        text_x,
                        py,
                        (px + pill_w - 4 - text_x).max(8),
                        pill_h,
                        Font::HelveticaBold,
                        11,
                        pill_fg,
                        Align::Left | Align::Inside | Align::Clip,
                    );
                }
            }
            iy += 36;

            if !sub_s.is_empty() {
                primitives::draw_label_text(
                    &sub_s,
                    ix,
                    iy,
                    iw,
                    16,
                    Font::Helvetica,
                    12,
                    pal.muted_foreground,
                    Align::Left | Align::Inside | Align::Clip,
                );
                iy += 20;
            }

            if !spark.is_empty() {
                let rem_h = (w.y() + w.h() - 10 - iy).max(18);
                draw_sparkline_box(
                    &spark,
                    SparklineVariant::Line,
                    accent,
                    pal.card,
                    pal.border,
                    ix - 2,
                    iy,
                    iw + 4,
                    rem_h,
                );
            }
        });

        let st_handle = Rc::clone(&state);
        let lc_handle = Rc::clone(&lifecycle);
        fltk_widget.handle(move |w, ev| {
            if lc_handle.is_closed() {
                return false;
            }
            match ev {
                FltkEvent::Enter => {
                    let clickable = {
                        let mut st = st_handle.borrow_mut();
                        st.hovered = true;
                        st.on_click.is_some()
                    };
                    if clickable {
                        if let Some(mut win) = w.window() {
                            win.set_cursor(Cursor::Hand);
                        }
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Leave => {
                    let clickable = {
                        let mut st = st_handle.borrow_mut();
                        st.hovered = false;
                        st.on_click.is_some()
                    };
                    if clickable {
                        if let Some(mut win) = w.window() {
                            win.set_cursor(Cursor::Default);
                        }
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    let extracted = Python::with_gil(|py| {
                        let st = st_handle.borrow();
                        st.on_click
                            .as_ref()
                            .map(|cb| (cb.clone_ref(py), st.widget_id.clone(), st.value.clone()))
                    });
                    if let Some((cb, wid, val)) = extracted {
                        let ev_obj =
                            Event::new(wid, "click", Some(runtime::ev_x()), Some(runtime::ev_y()))
                                .with_text(val);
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
                st.on_click = None;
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
            i18n_title_slot: Rc::new(RefCell::new(None)),
            i18n_sub_slot: Rc::new(RefCell::new(None)),
            i18n_hook: Cell::new(false),
        })
    }

    pub fn set_title<'py>(slf: Bound<'py, Self>, title: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_title_slot.borrow_mut() = None;
            this.state.borrow_mut().title = title.to_string();
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[pyo3(signature = (title_key, subtitle_key=None, **kwargs))]
    pub fn i18n<'py>(
        slf: Bound<'py, Self>,
        title_key: &str,
        subtitle_key: Option<&str>,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let params = crate::i18n::extract_i18n_kwargs(kwargs);
        let t_bind = crate::i18n::I18nBinding::new(title_key, params.clone());
        let s_bind = subtitle_key.map(|sk| crate::i18n::I18nBinding::new(sk, params));
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let init_t = t_bind.resolve();
            let init_s = s_bind.as_ref().map(crate::i18n::I18nBinding::resolve);
            *this.i18n_title_slot.borrow_mut() = Some(t_bind);
            *this.i18n_sub_slot.borrow_mut() = s_bind;
            {
                let mut st = this.state.borrow_mut();
                st.title = init_t;
                if let Some(s) = init_s {
                    st.subtitle = s;
                }
            }
            this.sync_height_and_redraw();

            if !this.i18n_hook.replace(true) {
                let t_slot = Rc::clone(&this.i18n_title_slot);
                let s_slot = Rc::clone(&this.i18n_sub_slot);
                let st_rc = Rc::clone(&this.state);
                let c_rc = Rc::clone(&this.constraints);
                let p_clone = this.parent.clone();
                let w_clone = this.fltk_widget.clone();
                runtime::register_window_locale_hook(this.lifecycle.window_id, move |_loc| {
                    let next_t = t_slot.borrow().as_ref().map(crate::i18n::I18nBinding::resolve);
                    let next_s = s_slot.borrow().as_ref().map(crate::i18n::I18nBinding::resolve);
                    let nh = {
                        let mut st = st_rc.borrow_mut();
                        if let Some(t) = next_t {
                            st.title = t;
                        }
                        if let Some(s) = next_s {
                            st.subtitle = s;
                        }
                        st.natural_height()
                    };
                    if c_rc.borrow().intrinsic_height != nh {
                        c_rc.borrow_mut().intrinsic_height = nh;
                        p_clone.request_relayout();
                    }
                    request_widget_redraw(&w_clone);
                })?;
            }
        }
        Ok(slf)
    }

    #[getter]
    pub fn value(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.state.borrow().value.clone())
    }

    pub fn set_value<'py>(slf: Bound<'py, Self>, value: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().value = value.to_string();
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[pyo3(signature = (delta, trend=None))]
    pub fn set_delta<'py>(
        slf: Bound<'py, Self>,
        delta: &str,
        trend: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        let parsed_tr = trend.map(MetricTrend::parse).transpose()?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                st.delta = delta.to_string();
                if let Some(t) = parsed_tr {
                    st.trend = t;
                }
            }
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn set_subtitle<'py>(slf: Bound<'py, Self>, subtitle: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_sub_slot.borrow_mut() = None;
            this.state.borrow_mut().subtitle = subtitle.to_string();
            this.sync_height_and_redraw();
        }
        Ok(slf)
    }

    pub fn set_sparkline<'py>(
        slf: Bound<'py, Self>,
        values: Vec<f64>,
    ) -> PyResult<Bound<'py, Self>> {
        validate_finite_series(&values, "StatCard.sparkline")?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().sparkline = values;
            this.sync_height_and_redraw();
        }
        Ok(slf)
    }

    #[pyo3(signature = (value, max_points=24))]
    pub fn push_sparkline<'py>(
        slf: Bound<'py, Self>,
        value: f64,
        max_points: usize,
    ) -> PyResult<Bound<'py, Self>> {
        if !value.is_finite() {
            return Err(MfltkError::General(
                "StatCard.push_sparkline value must be finite.".to_string(),
            )
            .into());
        }
        let cap = max_points.max(2);
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                st.sparkline.push(value);
                if st.sparkline.len() > cap {
                    let drop_n = st.sparkline.len() - cap;
                    st.sparkline.drain(0..drop_n);
                }
            }
            this.sync_height_and_redraw();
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
                    "StatCard.on_click expects a callable accepting an Event parameter."
                        .to_string(),
                )
                .into());
            }
            this.state.borrow_mut().on_click = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("StatCard width must be > 0, got {width}.")).into(),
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
                MfltkError::Layout(format!("StatCard height must be > 0, got {height}.")).into(),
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
