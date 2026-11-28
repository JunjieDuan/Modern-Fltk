use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::theme::{ColorSpec, RgbColor, SemanticColor};
use crate::widgets::{
    set_constraints_col_span, set_constraints_flex, set_constraints_visible, set_widget_tooltip,
    ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::{self, MouseButton};
use fltk::enums::{Cursor, Event as FltkEvent, FrameType};
use fltk::image::{JpegImage, PngImage, RgbImage, SharedImage, SvgImage};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

/// Returns the inner SVG path body (24x24 viewBox) for built-in Lucide-style vector icons.
pub fn builtin_icon_paths(name: &str) -> Option<&'static str> {
    match name.trim() {
        "check" => Some(r#"<polyline points="20 6 9 17 4 12"/>"#),
        "close" | "x" => Some(r#"<line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/>"#),
        "plus" => Some(r#"<line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/>"#),
        "minus" => Some(r#"<line x1="5" y1="12" x2="19" y2="12"/>"#),
        "search" => Some(r#"<circle cx="11" cy="11" r="8"/><line x1="21" y1="21" x2="16.65" y2="16.65"/>"#),
        "settings" => Some(r#"<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.6.77 1.02 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>"#),
        "folder" => Some(r#"<path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/>"#),
        "file" => Some(r#"<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/>"#),
        "save" => Some(r#"<path d="M19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11l5 5v11a2 2 0 0 1-2 2z"/><polyline points="17 21 17 13 7 13 7 21"/><polyline points="7 3 7 8 15 8"/>"#),
        "trash" => Some(r#"<polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/><path d="M10 11v6"/><path d="M14 11v6"/>"#),
        "refresh" => Some(r#"<polyline points="23 4 23 10 17 10"/><polyline points="1 20 1 14 7 14"/><path d="M3.51 9a9 9 0 0 1 14.85-3.36L23 10M1 14l4.64 4.36A9 9 0 0 0 20.49 15"/>"#),
        "info" => Some(r#"<circle cx="12" cy="12" r="10"/><line x1="12" y1="16" x2="12" y2="12"/><line x1="12" y1="8" x2="12.01" y2="8"/>"#),
        "warning" | "alert" => Some(r#"<path d="M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"/><line x1="12" y1="9" x2="12" y2="13"/><line x1="12" y1="17" x2="12.01" y2="17"/>"#),
        "sun" => Some(r#"<circle cx="12" cy="12" r="5"/><line x1="12" y1="1" x2="12" y2="3"/><line x1="12" y1="21" x2="12" y2="23"/><line x1="4.22" y1="4.22" x2="5.64" y2="5.64"/><line x1="18.36" y1="18.36" x2="19.78" y2="19.78"/><line x1="1" y1="12" x2="3" y2="12"/><line x1="21" y1="12" x2="23" y2="12"/>"#),
        "moon" => Some(r#"<path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/>"#),
        "chevron-left" => Some(r#"<polyline points="15 18 9 12 15 6"/>"#),
        "chevron-right" => Some(r#"<polyline points="9 18 15 12 9 6"/>"#),
        "chevron-up" => Some(r#"<polyline points="18 15 12 9 6 15"/>"#),
        "chevron-down" => Some(r#"<polyline points="6 9 12 15 18 9"/>"#),
        "bell" => Some(r#"<path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9"/><path d="M13.73 21a2 2 0 0 1-3.46 0"/>"#),
        "panel-left" => Some(r#"<rect x="3" y="3" width="18" height="18" rx="2" ry="2"/><line x1="9" y1="3" x2="9" y2="21"/>"#),
        "menu" => Some(r#"<line x1="3" y1="12" x2="21" y2="12"/><line x1="3" y1="6" x2="21" y2="6"/><line x1="3" y1="18" x2="21" y2="18"/>"#),
        "code" => Some(r#"<polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/>"#),
        "terminal" => Some(r#"<polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/>"#),
        "tag" => Some(r#"<path d="M20.59 13.41l-7.17 7.17a2 2 0 0 1-2.83 0L2 12V2h10l8.59 8.59a2 2 0 0 1 0 2.82z"/><line x1="7" y1="7" x2="7.01" y2="7"/>"#),
        "home" => Some(r#"<path d="M3 9l9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><polyline points="9 22 9 12 15 12 15 22"/>"#),
        "layers" => Some(r#"<polygon points="12 2 2 7 12 12 22 7 12 2"/><polyline points="2 17 12 22 22 17"/><polyline points="2 12 12 17 22 12"/>"#),
        "play" => Some(r#"<polygon points="5 3 19 12 5 21 5 3"/>"#),
        "download" => Some(r#"<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/>"#),
        "upload" => Some(r#"<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="17 8 12 3 7 8"/><line x1="12" y1="3" x2="12" y2="15"/>"#),
        "user" => Some(r#"<path d="M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2"/><circle cx="12" cy="7" r="4"/>"#),
        "star" => Some(r#"<polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/>"#),
        "copy" => Some(r#"<rect x="9" y="9" width="13" height="13" rx="2" ry="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>"#),
        "calendar" => Some(r#"<rect x="3" y="4" width="18" height="18" rx="2" ry="2"/><line x1="16" y1="2" x2="16" y2="6"/><line x1="8" y1="2" x2="8" y2="6"/><line x1="3" y1="10" x2="21" y2="10"/>"#),
        "palette" => Some(r#"<circle cx="13.5" cy="6.5" r=".5"/><circle cx="17.5" cy="10.5" r=".5"/><circle cx="8.5" cy="7.5" r=".5"/><circle cx="6.5" cy="12.5" r=".5"/><path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.93 0 1.65-.75 1.65-1.69 0-.43-.18-.83-.44-1.12-.29-.29-.44-.65-.44-1.13a1.64 1.64 0 0 1 1.67-1.67h1.99c3.05 0 5.55-2.5 5.55-5.55C21.96 6.01 17.46 2 12 2z"/>"#),
        "filter" => Some(r#"<polygon points="22 3 2 3 10 12.46 10 19 14 21 14 12.46 22 3"/>"#),
        "globe" => Some(r#"<circle cx="12" cy="12" r="10"/><line x1="2" y1="12" x2="22" y2="12"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/>"#),
        "lock" => Some(r#"<rect x="3" y="11" width="18" height="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>"#),
        "edit" => Some(r#"<path d="M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7"/><path d="M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z"/>"#),
        "eye" => Some(r#"<path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/><circle cx="12" cy="12" r="3"/>"#),
        "activity" => Some(r#"<polyline points="22 12 18 12 15 21 9 3 6 12 2 12"/>"#),
        "cpu" => Some(r#"<rect x="4" y="4" width="16" height="16" rx="2" ry="2"/><rect x="9" y="9" width="6" height="6"/><line x1="9" y1="1" x2="9" y2="4"/><line x1="15" y1="1" x2="15" y2="4"/><line x1="9" y1="20" x2="9" y2="23"/><line x1="15" y1="20" x2="15" y2="23"/><line x1="20" y1="9" x2="23" y2="9"/><line x1="20" y1="14" x2="23" y2="14"/><line x1="1" y1="9" x2="4" y2="9"/><line x1="1" y1="14" x2="4" y2="14"/>"#),
        "server" => Some(r#"<rect x="2" y="2" width="20" height="8" rx="2" ry="2"/><rect x="2" y="14" width="20" height="8" rx="2" ry="2"/><line x1="6" y1="6" x2="6.01" y2="6"/><line x1="6" y1="18" x2="6.01" y2="18"/>"#),
        "zap" => Some(r#"<polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/>"#),
        "database" => Some(r#"<ellipse cx="12" cy="5" rx="9" ry="3"/><path d="M21 12c0 1.66-4 3-9 3s-9-1.34-9-3"/><path d="M3 5v14c0 1.66 4 3 9 3s9-1.34 9-3V5"/>"#),
        "clock" => Some(r#"<circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/>"#),
        "inbox" => Some(r#"<polyline points="22 12 16 12 14 15 10 15 8 12 2 12"/><path d="M5.45 5.11L2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"/>"#),
        _ => None,
    }
}

pub const AVAILABLE_ICONS: &[&str] = &[
    "check",
    "close",
    "plus",
    "minus",
    "search",
    "settings",
    "folder",
    "file",
    "save",
    "trash",
    "refresh",
    "info",
    "warning",
    "sun",
    "moon",
    "chevron-left",
    "chevron-right",
    "chevron-up",
    "chevron-down",
    "bell",
    "panel-left",
    "menu",
    "code",
    "terminal",
    "tag",
    "home",
    "layers",
    "play",
    "download",
    "upload",
    "user",
    "star",
    "copy",
    "calendar",
    "palette",
    "filter",
    "globe",
    "lock",
    "edit",
    "eye",
    "activity",
    "cpu",
    "server",
    "zap",
    "database",
    "clock",
    "inbox",
];

pub fn build_icon_svg_markup(icon_or_svg: &str, color: RgbColor) -> MfltkResult<String> {
    let trimmed = icon_or_svg.trim();
    let hex = color.to_hex();
    if trimmed.starts_with("<svg") {
        return Ok(trimmed.replace("currentColor", &hex));
    }
    let body = builtin_icon_paths(trimmed).ok_or_else(|| {
        MfltkError::General(format!(
            "Unknown icon '{trimmed}': pass a built-in icon name ({}) or inline '<svg>...</svg>'.",
            AVAILABLE_ICONS.join(", ")
        ))
    })?;
    Ok(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="{hex}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"#
    ))
}

pub fn draw_tinted_icon(icon_or_svg: &str, x: i32, y: i32, size: i32, color: RgbColor) {
    if size <= 0 {
        return;
    }
    if let Ok(svg_markup) = build_icon_svg_markup(icon_or_svg, color) {
        if let Ok(mut svg) = SvgImage::from_data(&svg_markup) {
            svg.scale(size, size, true, true);
            svg.draw(x, y, size, size);
        }
    }
}

pub fn load_window_rgb_icon(source: &str, tint: RgbColor) -> MfltkResult<RgbImage> {
    let trimmed = source.trim();
    if trimmed.starts_with("<svg") || builtin_icon_paths(trimmed).is_some() {
        let markup = build_icon_svg_markup(trimmed, tint)?;
        let mut svg = SvgImage::from_data(&markup)
            .map_err(|e| MfltkError::General(format!("Failed to parse icon SVG: {e}")))?;
        svg.scale(32, 32, true, true);
        svg.normalize();
        return svg
            .to_rgb()
            .map_err(|e| MfltkError::General(format!("Failed to rasterize SVG icon: {e}")));
    }
    if trimmed.to_ascii_lowercase().ends_with(".svg") {
        let mut svg = SvgImage::load(Path::new(trimmed))
            .map_err(|e| MfltkError::General(format!("Failed to load SVG icon '{trimmed}': {e}")))?;
        svg.scale(32, 32, true, true);
        svg.normalize();
        return svg
            .to_rgb()
            .map_err(|e| MfltkError::General(format!("Failed to rasterize SVG icon: {e}")));
    }
    let img = SharedImage::load(Path::new(trimmed))
        .map_err(|e| MfltkError::General(format!("Failed to load window icon '{trimmed}': {e}")))?;
    img.to_rgb()
        .map_err(|e| MfltkError::General(format!("Failed to convert window icon to RGB: {e}")))
}

/// Loads any built-in vector icon name, inline `<svg>`, `.svg` file, or raster image file
/// and converts it into a 32-bit RGBA pixel buffer `(rgba_bytes, width, height)` for `SystemTray`.
pub fn load_rgba_icon_bytes(source: &str, tint: RgbColor) -> MfltkResult<(Vec<u8>, u32, u32)> {
    let rgb_img = load_window_rgb_icon(source, tint)?;
    let w = rgb_img.data_w();
    let h = rgb_img.data_h();
    if w <= 0 || h <= 0 {
        return Err(MfltkError::General(
            "Icon image resolved to invalid zero dimensions.".to_string(),
        ));
    }
    let depth = match rgb_img.depth() {
        fltk::enums::ColorDepth::L8 => 1,
        fltk::enums::ColorDepth::La8 => 2,
        fltk::enums::ColorDepth::Rgb8 => 3,
        fltk::enums::ColorDepth::Rgba8 => 4,
    };
    let raw = rgb_img.to_rgb_data();
    let px_count = (w as usize).saturating_mul(h as usize);
    let mut rgba = Vec::with_capacity(px_count * 4);

    match depth {
        4 if raw.len() >= px_count * 4 => {
            rgba.extend_from_slice(&raw[..px_count * 4]);
        }
        3 if raw.len() >= px_count * 3 => {
            for chunk in raw[..px_count * 3].chunks_exact(3) {
                rgba.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
        }
        2 if raw.len() >= px_count * 2 => {
            for chunk in raw[..px_count * 2].chunks_exact(2) {
                rgba.extend_from_slice(&[chunk[0], chunk[0], chunk[0], chunk[1]]);
            }
        }
        1 if raw.len() >= px_count => {
            for &lum in &raw[..px_count] {
                rgba.extend_from_slice(&[lum, lum, lum, 255]);
            }
        }
        _ => {
            return Err(MfltkError::General(format!(
                "Unsupported icon color depth ({depth} bytes/pixel)."
            )));
        }
    }
    Ok((rgba, w as u32, h as u32))
}

struct IconState {
    name: String,
    size: i32,
    color_spec: ColorSpec,
    parent_is_card: bool,
}

/// Crisp vector Icon widget supporting 23+ built-in Lucide-style icons or inline `<svg>` markup.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Icon {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<IconState>>,
}

impl Icon {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Icon '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Icon {
    #[new]
    #[pyo3(signature = (name, size=18, color=None))]
    pub fn new(name: &str, size: i32, color: Option<&Bound<'_, PyAny>>) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if !(8..=256).contains(&size) {
            return Err(
                MfltkError::Layout(format!("Icon size must be between 8 and 256, got {size}."))
                    .into(),
            );
        }
        let palette = runtime::current_theme()?;
        let _ = build_icon_svg_markup(name, palette.foreground)?;
        let color_spec = match color {
            Some(c) => crate::widgets::button::extract_color_spec(c)?,
            None => ColorSpec::Semantic(SemanticColor::Foreground),
        };

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("icon")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let mut fltk_widget = fltk::widget::Widget::default().with_size(size + 4, size + 4);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(IconState {
            name: name.to_string(),
            size,
            color_spec,
            parent_is_card,
        }));

        let state_for_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let palette = runtime::current_theme_unchecked();
            let (icon_name, sz, cspec, is_card) = {
                let st = state_for_draw.borrow();
                (st.name.clone(), st.size, st.color_spec, st.parent_is_card)
            };
            let bg = if is_card {
                palette.card
            } else {
                palette.background
            };
            primitives::clear_surface(w.x(), w.y(), w.w(), w.h(), bg);
            let fg = cspec.resolve(&palette);
            let ix = w.x() + (w.w() - sz) / 2;
            let iy = w.y() + (w.h() - sz) / 2;
            draw_tinted_icon(&icon_name, ix, iy, sz, fg);
        });

        let constraints = Rc::new(RefCell::new(LayoutConstraints::new(
            size + 4,
            size + 4,
            false,
            false,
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

    #[staticmethod]
    pub fn available_icons() -> Vec<&'static str> {
        AVAILABLE_ICONS.to_vec()
    }

    pub fn name<'py>(slf: Bound<'py, Self>, name: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let palette = runtime::current_theme()?;
            let _ = build_icon_svg_markup(name, palette.foreground)?;
            this.state.borrow_mut().name = name.to_string();
            this.fltk_widget.clone().redraw();
        }
        Ok(slf)
    }

    pub fn size<'py>(slf: Bound<'py, Self>, size: i32) -> PyResult<Bound<'py, Self>> {
        if !(8..=256).contains(&size) {
            return Err(
                MfltkError::Layout(format!("Icon size must be between 8 and 256, got {size}."))
                    .into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().size = size;
            {
                let mut c = this.constraints.borrow_mut();
                c.intrinsic_width = size + 4;
                c.intrinsic_height = size + 4;
            }
            this.parent.request_relayout();
            this.fltk_widget.clone().redraw();
        }
        Ok(slf)
    }

    pub fn color<'py>(
        slf: Bound<'py, Self>,
        color: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        let spec = crate::widgets::button::extract_color_spec(color)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().color_spec = spec;
            this.fltk_widget.clone().redraw();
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
enum ImageFit {
    Contain,
    Fill,
    None,
}

impl ImageFit {
    fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim() {
            "contain" => Ok(Self::Contain),
            "fill" | "stretch" => Ok(Self::Fill),
            "none" | "center" => Ok(Self::None),
            other => Err(MfltkError::Layout(format!(
                "Invalid Image fit '{other}': expected 'contain', 'fill', or 'none'."
            ))),
        }
    }
}

struct ImageState {
    widget_id: String,
    rgb: RgbImage,
    orig_w: i32,
    orig_h: i32,
    fit: ImageFit,
    parent_is_card: bool,
    on_click: Option<Py<PyAny>>,
}

/// Raster & SVG Image display widget supporting file paths, inline SVG strings, and PNG/JPEG bytes.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Image {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<ImageState>>,
}

impl Image {
    fn from_rgb_image(rgb: RgbImage, fit: ImageFit) -> MfltkResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("image")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let iw = rgb.data_w().max(24);
        let ih = rgb.data_h().max(24);

        let mut fltk_widget = fltk::widget::Widget::default().with_size(iw, ih);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(ImageState {
            widget_id: widget_id.clone(),
            rgb,
            orig_w: iw,
            orig_h: ih,
            fit,
            parent_is_card,
            on_click: None,
        }));

        let state_for_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let palette = runtime::current_theme_unchecked();
            let (mut img_copy, orig_w, orig_h, fit_mode, is_card) = {
                let st = state_for_draw.borrow();
                (
                    st.rgb.copy(),
                    st.orig_w.max(1),
                    st.orig_h.max(1),
                    st.fit,
                    st.parent_is_card,
                )
            };
            let bg = if is_card {
                palette.card
            } else {
                palette.background
            };
            primitives::clear_surface(w.x(), w.y(), w.w(), w.h(), bg);

            if w.w() <= 0 || w.h() <= 0 {
                return;
            }
            let (dw, dh) = match fit_mode {
                ImageFit::Fill => (w.w(), w.h()),
                ImageFit::None => (orig_w.min(w.w()), orig_h.min(w.h())),
                ImageFit::Contain => {
                    let scale =
                        ((w.w() as f64) / (orig_w as f64)).min((w.h() as f64) / (orig_h as f64));
                    (
                        ((orig_w as f64) * scale).round().max(1.0) as i32,
                        ((orig_h as f64) * scale).round().max(1.0) as i32,
                    )
                }
            };
            img_copy.scale(dw, dh, false, true);
            let dx = w.x() + (w.w() - dw) / 2;
            let dy = w.y() + (w.h() - dh) / 2;
            img_copy.draw(dx, dy, dw, dh);
        });

        let state_for_handle = Rc::clone(&state);
        let lifecycle_for_handle = Rc::clone(&lifecycle);
        fltk_widget.handle(move |w, ev| {
            if lifecycle_for_handle.is_closed() {
                return false;
            }
            let has_cb = state_for_handle.borrow().on_click.is_some();
            if !has_cb {
                return false;
            }
            match ev {
                FltkEvent::Enter => {
                    if let Some(mut win) = w.window() {
                        win.set_cursor(Cursor::Hand);
                    }
                    true
                }
                FltkEvent::Leave => {
                    if let Some(mut win) = w.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    true
                }
                FltkEvent::Push if app::event_mouse_button() == MouseButton::Left => {
                    let mx = app::event_x();
                    let my = app::event_y();
                    let extracted = Python::with_gil(|py| {
                        let st = state_for_handle.borrow();
                        st.on_click
                            .as_ref()
                            .map(|cb| (cb.clone_ref(py), st.widget_id.clone()))
                    });
                    if let Some((cb, wid)) = extracted {
                        runtime::dispatch_event_callback(&cb, &wid, "click", Some(mx), Some(my));
                    }
                    true
                }
                _ => false,
            }
        });

        let state_for_cleanup = Rc::clone(&state);
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if let Ok(mut st) = state_for_cleanup.try_borrow_mut() {
                st.on_click = None;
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
        })
    }

    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Image '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Image {
    #[new]
    #[pyo3(signature = (path, fit="contain"))]
    pub fn new(path: &str, fit: &str) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parsed_fit = ImageFit::parse(fit)?;
        if path.trim().to_ascii_lowercase().ends_with(".svg") {
            let mut svg = SvgImage::load(Path::new(path))
                .map_err(|e| MfltkError::General(format!("Failed to load SVG '{path}': {e}")))?;
            svg.normalize();
            let rgb = svg
                .to_rgb()
                .map_err(|e| MfltkError::General(format!("Failed to decode SVG '{path}': {e}")))?;
            return Ok(Self::from_rgb_image(rgb, parsed_fit)?);
        }
        let shared = SharedImage::load(Path::new(path))
            .map_err(|e| MfltkError::General(format!("Failed to load Image '{path}': {e}")))?;
        let rgb = shared
            .to_rgb()
            .map_err(|e| MfltkError::General(format!("Failed to decode Image '{path}': {e}")))?;
        Ok(Self::from_rgb_image(rgb, parsed_fit)?)
    }

    #[staticmethod]
    #[pyo3(signature = (svg_markup, width=64, height=64, fit="contain"))]
    pub fn from_svg(svg_markup: &str, width: i32, height: i32, fit: &str) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if width <= 0 || height <= 0 {
            return Err(
                MfltkError::Layout("Image.from_svg width and height must be > 0.".to_string())
                    .into(),
            );
        }
        let parsed_fit = ImageFit::parse(fit)?;
        let mut svg = SvgImage::from_data(svg_markup)
            .map_err(|e| MfltkError::General(format!("Invalid SVG markup: {e}")))?;
        svg.scale(width, height, true, true);
        svg.normalize();
        let rgb = svg
            .to_rgb()
            .map_err(|e| MfltkError::General(format!("Failed to rasterize SVG: {e}")))?;
        Ok(Self::from_rgb_image(rgb, parsed_fit)?)
    }

    #[staticmethod]
    #[pyo3(signature = (data, format="png", fit="contain"))]
    pub fn from_bytes(data: &[u8], format: &str, fit: &str) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parsed_fit = ImageFit::parse(fit)?;
        let rgb = match format.trim().to_ascii_lowercase().as_str() {
            "png" => PngImage::from_data(data)
                .map_err(|e| MfltkError::General(format!("Invalid PNG bytes: {e}")))?
                .to_rgb()
                .map_err(|e| MfltkError::General(format!("PNG decode failed: {e}")))?,
            "jpg" | "jpeg" => JpegImage::from_data(data)
                .map_err(|e| MfltkError::General(format!("Invalid JPEG bytes: {e}")))?
                .to_rgb()
                .map_err(|e| MfltkError::General(format!("JPEG decode failed: {e}")))?,
            other => {
                return Err(MfltkError::General(format!(
                    "Unsupported Image.from_bytes format '{other}': expected 'png' or 'jpeg'."
                ))
                .into());
            }
        };
        Ok(Self::from_rgb_image(rgb, parsed_fit)?)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(MfltkError::Layout(format!("Image width must be > 0, got {width}.")).into());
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
                MfltkError::Layout(format!("Image height must be > 0, got {height}.")).into(),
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

    pub fn on_click<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "Image.on_click expects a callable accepting an Event parameter.".to_string(),
                )
                .into());
            }
            this.state.borrow_mut().on_click = Some(callback.clone().unbind());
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
