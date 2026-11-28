use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::theme::{ColorSpec, SemanticColor};
use crate::widgets::button::extract_color_spec;
use crate::widgets::image::{builtin_icon_paths, draw_tinted_icon};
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
use std::path::Path;
use std::rc::Rc;

// ============================================================================
// 1. EmptyState
// ============================================================================

struct EmptyStateData {
    widget_id: String,
    title: String,
    description: String,
    icon: Option<String>,
    action_label: Option<String>,
    btn_hovered: bool,
    btn_pressed: bool,
    parent_is_card: bool,
    on_action: Option<Py<PyAny>>,
}

impl EmptyStateData {
    fn natural_height(&self) -> i32 {
        let mut h = 36;
        if self.icon.is_some() {
            h += 58;
        }
        h += 24;
        if !self.description.trim().is_empty() {
            h += 34;
        }
        if self.action_label.as_ref().is_some_and(|s| !s.is_empty()) {
            h += 44;
        }
        h.max(120)
    }

    fn action_btn_rect(&self, wx: i32, wy: i32, ww: i32, wh: i32) -> Option<(i32, i32, i32, i32)> {
        let lbl = self.action_label.as_ref().filter(|s| !s.is_empty())?;
        draw::set_font(Font::HelveticaBold, 13);
        let (mw, _) = draw::measure(lbl, false);
        let bw = (mw.max((lbl.chars().count() as i32) * 8) + 28).clamp(88, (ww - 32).max(88));
        let bh = 34;
        let content_h = self.natural_height() - 16;
        let start_y = wy + ((wh - content_h) / 2).max(12);
        let by = (start_y + content_h - bh).min(wy + wh - bh - 10).max(wy + 8);
        let bx = wx + (ww - bw) / 2;
        Some((bx, by, bw, bh))
    }
}

/// Centered placeholder `EmptyState` view for empty tables, zero search results, or onboarding screens,
/// featuring a soft circular icon badge, title, muted description, optional primary action button, and i18n.
#[pyclass(module = "modernfltk", unsendable)]
pub struct EmptyState {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<EmptyStateData>>,
    i18n_title_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_desc_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_act_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_hook: Cell<bool>,
}

impl EmptyState {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "EmptyState '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }

    fn sync_height_and_redraw(&self) {
        let nh = self.state.borrow().natural_height();
        if self.constraints.borrow().intrinsic_height != nh {
            self.constraints.borrow_mut().intrinsic_height = nh;
            self.parent.request_relayout();
        }
        request_widget_redraw(&self.fltk_widget);
    }
}

#[pymethods]
impl EmptyState {
    #[new]
    #[pyo3(signature = (title, description="", icon="inbox", action_label=None))]
    pub fn new(
        title: &str,
        description: &str,
        icon: Option<&str>,
        action_label: Option<&str>,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let valid_icon = match icon.map(str::trim).filter(|s| !s.is_empty()) {
            Some(ic) => {
                if !ic.starts_with("<svg") && builtin_icon_paths(ic).is_none() {
                    return Err(MfltkError::General(format!(
                        "Unknown EmptyState icon '{ic}'."
                    ))
                    .into());
                }
                Some(ic.to_string())
            }
            None => None,
        };

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("empty-state")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let st_init = EmptyStateData {
            widget_id: widget_id.clone(),
            title: title.to_string(),
            description: description.to_string(),
            icon: valid_icon,
            action_label: action_label.map(str::to_string),
            btn_hovered: false,
            btn_pressed: false,
            parent_is_card,
            on_action: None,
        };
        let iw = 280;
        let ih = st_init.natural_height();
        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, ih, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(st_init));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let pal = runtime::current_theme_unchecked();
            let (title_s, desc_s, icon_opt, act_opt, hov, prs, is_card, btn_rect, nat_h) = {
                let st = st_draw.borrow();
                (
                    st.title.clone(),
                    st.description.clone(),
                    st.icon.clone(),
                    st.action_label.clone(),
                    st.btn_hovered,
                    st.btn_pressed,
                    st.parent_is_card,
                    st.action_btn_rect(w.x(), w.y(), w.w(), w.h()),
                    st.natural_height(),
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

            let content_h = nat_h - 16;
            let mut cy = w.y() + ((w.h() - content_h) / 2).max(14);

            if let Some(ref ic) = icon_opt {
                let disc_d = 46;
                let dx = w.x() + (w.w() - disc_d) / 2;
                primitives::draw_circle_disc(dx, cy, disc_d, pal.muted, Some((pal.border, 1)));
                draw_tinted_icon(ic, dx + (disc_d - 20) / 2, cy + (disc_d - 20) / 2, 20, pal.muted_foreground);
                cy += disc_d + 12;
            }

            primitives::draw_label_text(
                &title_s,
                w.x() + 16,
                cy,
                (w.w() - 32).max(16),
                22,
                Font::HelveticaBold,
                15,
                pal.foreground,
                Align::Center | Align::Inside | Align::Clip,
            );
            cy += 24;

            if !desc_s.trim().is_empty() {
                primitives::draw_label_text(
                    &desc_s,
                    w.x() + 24,
                    cy,
                    (w.w() - 48).max(16),
                    34,
                    Font::Helvetica,
                    13,
                    pal.muted_foreground,
                    Align::Top | Align::Inside | Align::Wrap,
                );
            }

            if let (Some(lbl), Some((bx, by, bw, bh))) = (act_opt.filter(|s| !s.is_empty()), btn_rect) {
                let bg = if prs {
                    pal.primary_pressed
                } else if hov {
                    pal.primary_hover
                } else {
                    pal.primary
                };
                primitives::draw_elevated_rounded_box(
                    bx,
                    by,
                    bw,
                    bh,
                    pal.radius_small,
                    bg,
                    None,
                    if prs { None } else { pal.subtle_shadow },
                );
                primitives::draw_label_text(
                    &lbl,
                    bx + 8,
                    by + if prs { 1 } else { 0 },
                    (bw - 16).max(8),
                    bh,
                    Font::HelveticaBold,
                    13,
                    pal.primary_foreground,
                    Align::Center | Align::Inside | Align::Clip,
                );
            }
        });

        let st_handle = Rc::clone(&state);
        let lc_handle = Rc::clone(&lifecycle);
        fltk_widget.handle(move |w, ev| {
            if lc_handle.is_closed() {
                return false;
            }
            let hit_btn = |mx: i32, my: i32, st: &EmptyStateData| -> bool {
                st.action_btn_rect(w.x(), w.y(), w.w(), w.h())
                    .is_some_and(|(bx, by, bw, bh)| {
                        mx >= bx && mx < bx + bw && my >= by && my < by + bh
                    })
            };

            match ev {
                FltkEvent::Enter | FltkEvent::Move => {
                    let (changed, over) = {
                        let mut st = st_handle.borrow_mut();
                        let hit = hit_btn(runtime::ev_x(), runtime::ev_y(), &st);
                        let diff = st.btn_hovered != hit;
                        st.btn_hovered = hit;
                        (diff, hit)
                    };
                    if let Some(mut win) = w.window() {
                        win.set_cursor(if over { Cursor::Hand } else { Cursor::Default });
                    }
                    if changed {
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Leave => {
                    let changed = {
                        let mut st = st_handle.borrow_mut();
                        let diff = st.btn_hovered || st.btn_pressed;
                        st.btn_hovered = false;
                        st.btn_pressed = false;
                        diff
                    };
                    if let Some(mut win) = w.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    if changed {
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    let hit = {
                        let mut st = st_handle.borrow_mut();
                        let h = hit_btn(runtime::ev_x(), runtime::ev_y(), &st);
                        st.btn_pressed = h;
                        h
                    };
                    if hit {
                        request_widget_redraw(w);
                    }
                    hit
                }
                FltkEvent::Released if runtime::ev_mouse_button() == MouseButton::Left => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let fire = {
                        let mut st = st_handle.borrow_mut();
                        let was = st.btn_pressed;
                        let inside = hit_btn(mx, my, &st);
                        st.btn_pressed = false;
                        st.btn_hovered = inside;
                        was && inside
                    };
                    request_widget_redraw(w);
                    if fire {
                        let extracted = Python::with_gil(|py| {
                            let st = st_handle.borrow();
                            st.on_action
                                .as_ref()
                                .map(|cb| (cb.clone_ref(py), st.widget_id.clone()))
                        });
                        if let Some((cb, wid)) = extracted {
                            let ev_obj = Event::new(wid, "action", Some(mx), Some(my));
                            runtime::dispatch_event(&cb, ev_obj);
                        }
                    }
                    true
                }
                _ => false,
            }
        });

        let st_cleanup = Rc::clone(&state);
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if let Ok(mut st) = st_cleanup.try_borrow_mut() {
                st.on_action = None;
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
            i18n_desc_slot: Rc::new(RefCell::new(None)),
            i18n_act_slot: Rc::new(RefCell::new(None)),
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

    pub fn set_description<'py>(
        slf: Bound<'py, Self>,
        description: &str,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_desc_slot.borrow_mut() = None;
            this.state.borrow_mut().description = description.to_string();
            this.sync_height_and_redraw();
        }
        Ok(slf)
    }

    #[pyo3(signature = (action_label=None))]
    pub fn set_action_label<'py>(
        slf: Bound<'py, Self>,
        action_label: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_act_slot.borrow_mut() = None;
            this.state.borrow_mut().action_label = action_label.map(str::to_string);
            this.sync_height_and_redraw();
        }
        Ok(slf)
    }

    #[pyo3(signature = (title_key, desc_key=None, action_key=None, **kwargs))]
    pub fn i18n<'py>(
        slf: Bound<'py, Self>,
        title_key: &str,
        desc_key: Option<&str>,
        action_key: Option<&str>,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let params = crate::i18n::extract_i18n_kwargs(kwargs);
        let t_bind = crate::i18n::I18nBinding::new(title_key, params.clone());
        let d_bind = desc_key.map(|k| crate::i18n::I18nBinding::new(k, params.clone()));
        let a_bind = action_key.map(|k| crate::i18n::I18nBinding::new(k, params));
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let it = t_bind.resolve();
            let id = d_bind.as_ref().map(crate::i18n::I18nBinding::resolve);
            let ia = a_bind.as_ref().map(crate::i18n::I18nBinding::resolve);
            *this.i18n_title_slot.borrow_mut() = Some(t_bind);
            *this.i18n_desc_slot.borrow_mut() = d_bind;
            *this.i18n_act_slot.borrow_mut() = a_bind;
            {
                let mut st = this.state.borrow_mut();
                st.title = it;
                if let Some(d) = id {
                    st.description = d;
                }
                if let Some(a) = ia {
                    st.action_label = Some(a);
                }
            }
            this.sync_height_and_redraw();

            if !this.i18n_hook.replace(true) {
                let ts = Rc::clone(&this.i18n_title_slot);
                let ds = Rc::clone(&this.i18n_desc_slot);
                let acts = Rc::clone(&this.i18n_act_slot);
                let st_rc = Rc::clone(&this.state);
                let c_rc = Rc::clone(&this.constraints);
                let p_clone = this.parent.clone();
                let w_clone = this.fltk_widget.clone();
                runtime::register_window_locale_hook(this.lifecycle.window_id, move |_loc| {
                    let nt = ts.borrow().as_ref().map(crate::i18n::I18nBinding::resolve);
                    let nd = ds.borrow().as_ref().map(crate::i18n::I18nBinding::resolve);
                    let na = acts.borrow().as_ref().map(crate::i18n::I18nBinding::resolve);
                    let nh = {
                        let mut st = st_rc.borrow_mut();
                        if let Some(t) = nt {
                            st.title = t;
                        }
                        if let Some(d) = nd {
                            st.description = d;
                        }
                        if let Some(a) = na {
                            st.action_label = Some(a);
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

    pub fn on_action<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "EmptyState.on_action expects a callable accepting an Event parameter.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().on_action = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("EmptyState width must be > 0, got {width}.")).into(),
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
                MfltkError::Layout(format!("EmptyState height must be > 0, got {height}.")).into(),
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

// ============================================================================
// 2. Avatar
// ============================================================================

#[derive(Clone, Copy, PartialEq, Eq)]
enum AvatarShape {
    Circle,
    Square,
}

impl AvatarShape {
    fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "circle" | "round" => Ok(Self::Circle),
            "square" | "rounded" => Ok(Self::Square),
            other => Err(MfltkError::General(format!(
                "Invalid Avatar shape '{other}': expected 'circle' or 'square'."
            ))),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AvatarStatus {
    Online,
    Busy,
    Away,
    Offline,
}

impl AvatarStatus {
    fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "online" | "active" | "healthy" => Ok(Self::Online),
            "busy" | "dnd" | "error" => Ok(Self::Busy),
            "away" | "idle" | "warning" => Ok(Self::Away),
            "offline" | "inactive" => Ok(Self::Offline),
            other => Err(MfltkError::General(format!(
                "Invalid Avatar status '{other}': expected 'online', 'busy', 'away', or 'offline'."
            ))),
        }
    }
}

fn extract_avatar_initials(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "?".to_string();
    }
    let words: Vec<&str> = trimmed.split_whitespace().collect();
    if words.len() >= 2 {
        let mut out = String::new();
        if let Some(c1) = words[0].chars().next() {
            for u in c1.to_uppercase() {
                out.push(u);
            }
        }
        if let Some(c2) = words[1].chars().next() {
            for u in c2.to_uppercase() {
                out.push(u);
            }
        }
        return out;
    }
    let mut chars = trimmed.chars();
    let Some(first) = chars.next() else {
        return "?".to_string();
    };
    if !first.is_ascii() {
        return first.to_string();
    }
    let mut out: String = first.to_uppercase().collect();
    if let Some(second) = chars.next().filter(|c| c.is_ascii_alphanumeric()) {
        for u in second.to_uppercase() {
            out.push(u);
        }
    }
    out
}

fn load_avatar_rgb(path_or_svg: &str, size: i32) -> MfltkResult<fltk::image::RgbImage> {
    let trimmed = path_or_svg.trim();
    if trimmed.starts_with("<svg") {
        let mut svg = fltk::image::SvgImage::from_data(trimmed)
            .map_err(|e| MfltkError::General(format!("Invalid Avatar SVG: {e}")))?;
        svg.scale(size, size, true, true);
        svg.normalize();
        return svg
            .to_rgb()
            .map_err(|e| MfltkError::General(format!("Failed to rasterize Avatar SVG: {e}")));
    }
    let p = Path::new(trimmed);
    if !p.is_file() {
        return Err(MfltkError::General(format!(
            "Avatar image file does not exist: '{trimmed}'."
        )));
    }
    let mut img = fltk::image::SharedImage::load(p).map_err(|e| {
        MfltkError::General(format!("Failed to load Avatar image '{trimmed}': {e}"))
    })?;
    img.scale(size, size, false, true);
    img.to_rgb()
        .map_err(|e| MfltkError::General(format!("Failed to convert Avatar image: {e}")))
}

struct AvatarState {
    text: String,
    cached_img: Option<fltk::image::RgbImage>,
    size: i32,
    shape: AvatarShape,
    status: Option<AvatarStatus>,
    color_spec: ColorSpec,
    parent_is_card: bool,
}

/// User or service `Avatar` badge supporting initials, local PNG/JPG/SVG images, `'circle'` / `'square'`
/// geometry, and bottom-right `'online'` / `'busy'` / `'away'` / `'offline'` presence dots.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Avatar {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<AvatarState>>,
}

impl Avatar {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Avatar '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Avatar {
    #[new]
    #[pyo3(signature = (text="", image=None, size=36, shape="circle", status=None, color=None))]
    pub fn new(
        text: &str,
        image: Option<&str>,
        size: i32,
        shape: &str,
        status: Option<&str>,
        color: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if !(16..=160).contains(&size) {
            return Err(MfltkError::Layout(format!(
                "Avatar size must be between 16 and 160 logical pixels, got {size}."
            ))
            .into());
        }
        let parsed_shape = AvatarShape::parse(shape)?;
        let parsed_status = status
            .filter(|s| !s.trim().is_empty())
            .map(AvatarStatus::parse)
            .transpose()?;
        let cspec = match color {
            Some(c) => extract_color_spec(c)?,
            None => ColorSpec::Semantic(SemanticColor::Secondary),
        };
        let cached_img = match image.filter(|s| !s.trim().is_empty()) {
            Some(src) => Some(load_avatar_rgb(src, size)?),
            None => None,
        };

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("avatar")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let mut fltk_widget = fltk::widget::Widget::new(0, 0, size, size, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(AvatarState {
            text: text.to_string(),
            cached_img,
            size,
            shape: parsed_shape,
            status: parsed_status,
            color_spec: cspec,
            parent_is_card,
        }));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let pal = runtime::current_theme_unchecked();
            let (txt, mut img_opt, sz, shp, stat_opt, cspec, is_card) = {
                let st = st_draw.borrow();
                (
                    st.text.clone(),
                    st.cached_img.clone(),
                    st.size,
                    st.shape,
                    st.status,
                    st.color_spec,
                    st.parent_is_card,
                )
            };

            let outer = if is_card { pal.card } else { pal.background };
            primitives::clear_surface(w.x(), w.y(), w.w(), w.h(), outer);

            let d = sz.min(w.w()).min(w.h()).max(12);
            let ax = w.x() + (w.w() - d) / 2;
            let ay = w.y() + (w.h() - d) / 2;
            let fill = cspec.resolve(&pal);

            if let Some(ref mut img) = img_opt {
                if img.w() != d || img.h() != d {
                    img.scale(d, d, false, true);
                }
                img.draw(ax, ay, d, d);
            } else {
                match shp {
                    AvatarShape::Circle => {
                        primitives::draw_circle_disc(ax, ay, d, fill, Some((pal.border, 1)));
                    }
                    AvatarShape::Square => {
                        primitives::draw_rounded_box(
                            ax,
                            ay,
                            d,
                            d,
                            (d / 4).clamp(4, 10),
                            fill,
                            Some(pal.border),
                        );
                    }
                }
                let initials = extract_avatar_initials(&txt);
                let fg = if cspec == ColorSpec::Semantic(SemanticColor::Primary) {
                    pal.primary_foreground
                } else {
                    pal.foreground
                };
                let font_sz = ((d * 38) / 100).clamp(10, 40);
                primitives::draw_label_text(
                    &initials,
                    ax,
                    ay,
                    d,
                    d,
                    Font::HelveticaBold,
                    font_sz,
                    fg,
                    Align::Center | Align::Inside,
                );
            }

            if let Some(st_val) = stat_opt {
                let dot_d = ((d * 28) / 100).clamp(8, 14);
                let dot_col = match st_val {
                    AvatarStatus::Online => pal.success,
                    AvatarStatus::Busy => pal.danger,
                    AvatarStatus::Away => pal.warning,
                    AvatarStatus::Offline => pal.muted_foreground,
                };
                let dx = ax + d - dot_d;
                let dy = ay + d - dot_d;
                primitives::draw_circle_disc(dx - 1, dy - 1, dot_d + 2, outer, None);
                primitives::draw_circle_disc(dx, dy, dot_d, dot_col, None);
            }
        });

        let constraints = Rc::new(RefCell::new(LayoutConstraints::new(size, size, false, false)));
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

    pub fn set_text<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().text = text.to_string();
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[pyo3(signature = (status=None))]
    pub fn set_status<'py>(
        slf: Bound<'py, Self>,
        status: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        let parsed = status
            .filter(|s| !s.trim().is_empty())
            .map(AvatarStatus::parse)
            .transpose()?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().status = parsed;
            request_widget_redraw(&this.fltk_widget);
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

// ============================================================================
// 3. Kbd (Keyboard Shortcut Keycap Badge)
// ============================================================================

struct KbdState {
    keys: String,
    parent_is_card: bool,
}

fn measure_kbd_intrinsic(spec: &str) -> (i32, i32) {
    let parts: Vec<&str> = spec
        .split('+')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        return (22, 22);
    }
    let kbd_font = crate::widgets::text::FontWeight::Medium.to_fltk_font();
    draw::set_font(kbd_font, 11);
    let mut total_w = 2i32;
    for (i, part) in parts.iter().enumerate() {
        let (mw, _) = draw::measure(part, false);
        let kw = (mw + 12).max(20);
        total_w += kw;
        if i + 1 < parts.len() {
            total_w += 3;
        }
    }
    (total_w, 22)
}

/// Clean Shadcn/Linear-style keyboard shortcut badge (`Kbd("Ctrl+K")`).
#[pyclass(module = "modernfltk", unsendable)]
pub struct Kbd {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<KbdState>>,
}

impl Kbd {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Kbd '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Kbd {
    #[new]
    pub fn new(keys: &str) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("kbd")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let (iw, ih) = measure_kbd_intrinsic(keys);
        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, ih, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(KbdState {
            keys: keys.to_string(),
            parent_is_card,
        }));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let pal = runtime::current_theme_unchecked();
            let (spec, is_card) = {
                let st = st_draw.borrow();
                (st.keys.clone(), st.parent_is_card)
            };
            let outer = if is_card { pal.card } else { pal.background };
            primitives::clear_surface(w.x(), w.y(), w.w(), w.h(), outer);

            let parts: Vec<&str> = spec
                .split('+')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            let kbd_font = crate::widgets::text::FontWeight::Medium.to_fltk_font();
            draw::set_font(kbd_font, 11);
            let cap_h = 20;
            let cap_y = w.y() + (w.h() - cap_h) / 2;
            let pill_bg = pal.secondary.blend(pal.card, 96);
            let mut cur_x = w.x() + 1;

            for part in parts {
                let (mw, _) = draw::measure(part, false);
                let kw = (mw + 12).max(20);
                primitives::draw_rounded_box(
                    cur_x,
                    cap_y,
                    kw,
                    cap_h,
                    4,
                    pill_bg,
                    Some(pal.border),
                );
                primitives::draw_label_text(
                    part,
                    cur_x + 2,
                    cap_y,
                    (kw - 4).max(4),
                    cap_h,
                    kbd_font,
                    11,
                    pal.muted_foreground,
                    Align::Center | Align::Inside,
                );
                cur_x += kw + 3;
            }
        });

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

    pub fn set_keys<'py>(slf: Bound<'py, Self>, keys: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().keys = keys.to_string();
            let (iw, ih) = measure_kbd_intrinsic(keys);
            {
                let mut c = this.constraints.borrow_mut();
                c.intrinsic_width = iw;
                c.intrinsic_height = ih;
            }
            this.parent.request_relayout();
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[getter]
    pub fn keys(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.state.borrow().keys.clone())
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
