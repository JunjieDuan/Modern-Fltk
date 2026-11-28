use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::theme::{ColorSpec, RgbColor, ThemeTokens};
use crate::widgets::flex::PaddingEdges;
use crate::widgets::image::{build_icon_svg_markup, draw_tinted_icon};
use crate::widgets::menu::ContextMenu;
use crate::widgets::{
    is_keyboard_focus_event, request_widget_redraw, set_constraints_col_span, set_constraints_flex,
    set_constraints_visible, set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::draw;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Helper shared by widgets to accept either a semantic/hex string or a `Color` instance.
pub fn extract_color_spec(obj: &Bound<'_, PyAny>) -> MfltkResult<ColorSpec> {
    if let Ok(s) = obj.extract::<String>() {
        return ColorSpec::parse_str(&s);
    }
    if let Ok(col) = obj.extract::<PyRef<'_, crate::PyColor>>() {
        return Ok(col.spec);
    }
    Err(MfltkError::General(
        "Invalid color value: expected a Color object, semantic token name, or '#RRGGBB' string."
            .to_string(),
    ))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Outline,
    Ghost,
    Danger,
}

impl ButtonVariant {
    pub fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim() {
            "primary" | "default" => Ok(Self::Primary),
            "secondary" => Ok(Self::Secondary),
            "outline" => Ok(Self::Outline),
            "ghost" => Ok(Self::Ghost),
            "danger" | "destructive" => Ok(Self::Danger),
            other => Err(MfltkError::General(format!(
                "Invalid button variant '{other}': expected 'primary', 'secondary', 'outline', 'ghost', or 'danger'."
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVisualState {
    Normal,
    Hover,
    Pressed,
    Disabled,
}

struct ButtonStyleColors {
    bg: RgbColor,
    fg: RgbColor,
    border: Option<RgbColor>,
}

fn resolve_button_colors(
    variant: ButtonVariant,
    visual_state: ButtonVisualState,
    palette: &ThemeTokens,
    parent_surface: RgbColor,
) -> ButtonStyleColors {
    if visual_state == ButtonVisualState::Disabled {
        return ButtonStyleColors {
            bg: palette.disabled_bg,
            fg: palette.disabled_foreground,
            border: Some(palette.disabled_border),
        };
    }

    match variant {
        ButtonVariant::Primary => {
            let bg = match visual_state {
                ButtonVisualState::Normal | ButtonVisualState::Disabled => palette.primary,
                ButtonVisualState::Hover => palette.primary_hover,
                ButtonVisualState::Pressed => palette.primary_pressed,
            };
            ButtonStyleColors {
                bg,
                fg: palette.primary_foreground,
                border: None,
            }
        }
        ButtonVariant::Secondary => {
            let bg = match visual_state {
                ButtonVisualState::Normal | ButtonVisualState::Disabled => palette.secondary,
                ButtonVisualState::Hover => palette.secondary_hover,
                ButtonVisualState::Pressed => palette.secondary_pressed,
            };
            ButtonStyleColors {
                bg,
                fg: palette.secondary_foreground,
                border: Some(palette.border),
            }
        }
        ButtonVariant::Outline => {
            let bg = match visual_state {
                ButtonVisualState::Normal | ButtonVisualState::Disabled => parent_surface,
                ButtonVisualState::Hover => palette.muted,
                ButtonVisualState::Pressed => palette.secondary_pressed,
            };
            ButtonStyleColors {
                bg,
                fg: palette.foreground,
                border: Some(palette.border),
            }
        }
        ButtonVariant::Ghost => {
            let bg = match visual_state {
                ButtonVisualState::Normal | ButtonVisualState::Disabled => parent_surface,
                ButtonVisualState::Hover => palette.muted,
                ButtonVisualState::Pressed => palette.secondary_hover,
            };
            ButtonStyleColors {
                bg,
                fg: palette.foreground,
                border: None,
            }
        }
        ButtonVariant::Danger => {
            let bg = match visual_state {
                ButtonVisualState::Normal | ButtonVisualState::Disabled => palette.danger,
                ButtonVisualState::Hover => palette.danger_hover,
                ButtonVisualState::Pressed => palette.danger_pressed,
            };
            ButtonStyleColors {
                bg,
                fg: palette.danger_foreground,
                border: None,
            }
        }
    }
}

struct ButtonState {
    widget_id: String,
    label: String,
    icon: Option<String>,
    variant: ButtonVariant,
    padding: PaddingEdges,
    radius: Option<i32>,
    hovered: bool,
    pressed: bool,
    focused: bool,
    disabled: bool,
    parent_is_card: bool,
    on_click: Option<Py<PyAny>>,
}

impl ButtonState {
    fn visual_state(&self) -> ButtonVisualState {
        if self.disabled {
            ButtonVisualState::Disabled
        } else if self.pressed {
            ButtonVisualState::Pressed
        } else if self.hovered {
            ButtonVisualState::Hover
        } else {
            ButtonVisualState::Normal
        }
    }
}

const DEFAULT_BTN_PAD: PaddingEdges = PaddingEdges {
    left: 12,
    top: 8,
    right: 12,
    bottom: 8,
};

fn measure_button_intrinsic(label: &str, has_icon: bool, pad: PaddingEdges) -> (i32, i32) {
    let h = (20 + pad.top + pad.bottom).max(24);
    if label.is_empty() && has_icon {
        let sq = (16 + pad.left + pad.right).max(28);
        return (sq, h);
    }
    draw::set_font(Font::HelveticaBold, 14);
    let (mw, _) = draw::measure(label, false);
    let icon_extra = if has_icon { 22 } else { 0 };
    let pad_w = pad.left + pad.right;
    let min_w = (pad_w + 24).min(48);
    let fallback_w = ((label.chars().count() as i32) * 9) + pad_w + icon_extra;
    let w = if mw > 0 {
        (mw + pad_w + icon_extra).max(min_w)
    } else {
        fallback_w.max(min_w)
    };
    (w, h)
}

#[derive(Clone)]
struct ButtonCore {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<ButtonState>>,
    i18n_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_hook: Rc<Cell<bool>>,
}

impl ButtonCore {
    fn create(
        label: &str,
        variant: ButtonVariant,
        icon: Option<&str>,
        id_prefix: &str,
    ) -> MfltkResult<Self> {
        runtime::ensure_gui_thread()?;
        let palette = runtime::current_theme()?;
        if let Some(ic) = icon {
            let _ = build_icon_svg_markup(ic, palette.foreground)?;
        }

        let parent = runtime::current_container()?;
        let (_num_id, widget_id) = runtime::next_entity_id(id_prefix)?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let (iw, ih) = measure_button_intrinsic(label, icon.is_some(), DEFAULT_BTN_PAD);
        let mut fltk_widget = fltk::widget::Widget::default().with_size(iw, ih);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk_widget.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(ButtonState {
            widget_id: widget_id.clone(),
            label: label.to_string(),
            icon: icon.map(str::to_string),
            variant,
            padding: DEFAULT_BTN_PAD,
            radius: None,
            hovered: false,
            pressed: false,
            focused: false,
            disabled: false,
            parent_is_card,
            on_click: None,
        }));

        let state_for_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let palette = runtime::current_theme_unchecked();
            let (label_text, icon_opt, variant, pad, custom_r, vstate, is_focused, is_disabled, is_card) = {
                let st = state_for_draw.borrow();
                (
                    st.label.clone(),
                    st.icon.clone(),
                    st.variant,
                    st.padding,
                    st.radius,
                    st.visual_state(),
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

            let btn_radius = custom_r.unwrap_or(palette.radius_small);
            let colors = resolve_button_colors(variant, vstate, &palette, outer_surface);
            let shadow = if variant == ButtonVariant::Ghost {
                None
            } else {
                match vstate {
                    ButtonVisualState::Normal | ButtonVisualState::Hover => palette.subtle_shadow,
                    ButtonVisualState::Pressed | ButtonVisualState::Disabled => None,
                }
            };
            primitives::draw_elevated_rounded_box(
                w.x(),
                w.y(),
                w.w(),
                w.h(),
                btn_radius,
                colors.bg,
                colors.border,
                shadow,
            );

            if is_focused && !is_disabled {
                primitives::draw_focus_ring_with_fill(
                    w.x(),
                    w.y(),
                    w.w(),
                    w.h(),
                    btn_radius,
                    palette.focus_ring,
                    colors.bg,
                );
            }

            let text_y = if vstate == ButtonVisualState::Pressed {
                w.y() + 1
            } else {
                w.y()
            };
            let min_side = pad.left.clamp(4, 8);

            if let Some(ref ic_name) = icon_opt {
                let icon_sz = 16;
                if label_text.is_empty() {
                    let ix = w.x() + (w.w() - icon_sz) / 2;
                    let iy = text_y + (w.h() - icon_sz) / 2;
                    draw_tinted_icon(ic_name, ix, iy, icon_sz, colors.fg);
                } else {
                    draw::set_font(Font::HelveticaBold, 14);
                    let (tw, _) = draw::measure(&label_text, false);
                    let total_w = icon_sz + 6 + tw;
                    let start_x = (w.x() + (w.w() - total_w) / 2).max(w.x() + min_side);
                    let iy = text_y + (w.h() - icon_sz) / 2;
                    draw_tinted_icon(ic_name, start_x, iy, icon_sz, colors.fg);
                    let tx = start_x + icon_sz + 6;
                    let avail_tw = (w.x() + w.w() - min_side - tx).max(0);
                    primitives::draw_label_text(
                        &label_text,
                        tx,
                        text_y,
                        avail_tw,
                        w.h(),
                        Font::HelveticaBold,
                        14,
                        colors.fg,
                        Align::Left | Align::Inside | Align::Clip,
                    );
                }
            } else {
                primitives::draw_label_text(
                    &label_text,
                    w.x() + min_side,
                    text_y,
                    (w.w() - min_side * 2).max(0),
                    w.h(),
                    Font::HelveticaBold,
                    14,
                    colors.fg,
                    Align::Center | Align::Inside | Align::Clip,
                );
            }
        });

        let state_for_handle = Rc::clone(&state);
        let lifecycle_for_handle = Rc::clone(&lifecycle);
        fltk_widget.handle(move |w, ev| {
            if lifecycle_for_handle.is_closed() {
                return false;
            }
            match ev {
                FltkEvent::Enter => {
                    let is_disabled = {
                        let mut st = state_for_handle.borrow_mut();
                        if st.disabled {
                            true
                        } else {
                            st.hovered = true;
                            false
                        }
                    };
                    if !is_disabled {
                        if let Some(mut win) = w.window() {
                            win.set_cursor(Cursor::Hand);
                        }
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Leave => {
                    {
                        let mut st = state_for_handle.borrow_mut();
                        st.hovered = false;
                        st.pressed = false;
                    }
                    if let Some(mut win) = w.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    request_widget_redraw(w);
                    true
                }
                FltkEvent::Focus => {
                    let can_focus = {
                        let mut st = state_for_handle.borrow_mut();
                        if st.disabled {
                            false
                        } else {
                            st.focused = is_keyboard_focus_event();
                            true
                        }
                    };
                    if can_focus {
                        request_widget_redraw(w);
                    }
                    can_focus
                }
                FltkEvent::Unfocus => {
                    {
                        let mut st = state_for_handle.borrow_mut();
                        st.focused = false;
                        st.pressed = false;
                    }
                    request_widget_redraw(w);
                    true
                }
                FltkEvent::Push => {
                    if runtime::ev_mouse_button() != MouseButton::Left {
                        return false;
                    }
                    let activated = {
                        let mut st = state_for_handle.borrow_mut();
                        if st.disabled {
                            false
                        } else {
                            st.pressed = true;
                            st.focused = false;
                            true
                        }
                    };
                    if activated {
                        let _ = w.take_focus();
                        request_widget_redraw(w);
                    }
                    activated
                }
                FltkEvent::Released => {
                    if runtime::ev_mouse_button() != MouseButton::Left {
                        return false;
                    }
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let inside =
                        mx >= w.x() && mx <= w.x() + w.w() && my >= w.y() && my <= w.y() + w.h();

                    let should_fire = {
                        let mut st = state_for_handle.borrow_mut();
                        let was_pressed = st.pressed;
                        st.pressed = false;
                        st.hovered = inside && !st.disabled;
                        was_pressed && inside && !st.disabled
                    };
                    request_widget_redraw(w);

                    if should_fire {
                        fire_click_from_state(&state_for_handle, Some(mx), Some(my));
                    }
                    true
                }
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    if key == Key::Enter || key == Key::from_char(' ') {
                        let can_fire = !state_for_handle.borrow().disabled;
                        if can_fire {
                            fire_click_from_state(&state_for_handle, None, None);
                            return true;
                        }
                    }
                    false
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

        let st_refresh = Rc::clone(&state);
        let c_refresh = Rc::clone(&constraints);
        runtime::register_window_refresh_hook(lifecycle.window_id, move |_tokens| {
            let (lbl, has_ic, pad) = {
                let st = st_refresh.borrow();
                (st.label.clone(), st.icon.is_some(), st.padding)
            };
            let (new_iw, new_ih) = measure_button_intrinsic(&lbl, has_ic, pad);
            let mut c = c_refresh.borrow_mut();
            c.intrinsic_width = new_iw;
            c.intrinsic_height = new_ih;
        })?;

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
            i18n_hook: Rc::new(Cell::new(false)),
        })
    }

    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Button '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }

    fn set_label(&self, label: &str) -> MfltkResult<()> {
        self.ensure_alive()?;
        *self.i18n_slot.borrow_mut() = None;
        let (has_icon, pad) = {
            let mut st = self.state.borrow_mut();
            st.label = label.to_string();
            (st.icon.is_some(), st.padding)
        };
        let (iw, ih) = measure_button_intrinsic(label, has_icon, pad);
        {
            let mut c = self.constraints.borrow_mut();
            c.intrinsic_width = iw;
            c.intrinsic_height = ih;
        }
        self.parent.request_relayout();
        let mut w = self.fltk_widget.clone();
        if !w.was_deleted() {
            w.redraw();
        }
        Ok(())
    }

    fn bind_i18n(&self, binding: crate::i18n::I18nBinding) -> MfltkResult<()> {
        self.ensure_alive()?;
        let st_rc = Rc::clone(&self.state);
        let c_rc = Rc::clone(&self.constraints);
        let p_clone = self.parent.clone();
        let w_clone = self.fltk_widget.clone();
        crate::i18n::bind_widget_i18n(
            self.lifecycle.window_id,
            &self.i18n_slot,
            &self.i18n_hook,
            binding,
            move |txt| {
                let (has_icon, pad) = {
                    let mut st = st_rc.borrow_mut();
                    st.label = txt.clone();
                    (st.icon.is_some(), st.padding)
                };
                let (iw, ih) = measure_button_intrinsic(&txt, has_icon, pad);
                {
                    let mut c = c_rc.borrow_mut();
                    c.intrinsic_width = iw;
                    c.intrinsic_height = ih;
                }
                p_clone.request_relayout();
                request_widget_redraw(&w_clone);
            },
        )
    }

    fn set_icon(&self, icon: Option<&str>) -> MfltkResult<()> {
        self.ensure_alive()?;
        let palette = runtime::current_theme()?;
        if let Some(ic) = icon {
            let _ = build_icon_svg_markup(ic, palette.foreground)?;
        }
        let (label, pad) = {
            let mut st = self.state.borrow_mut();
            st.icon = icon.map(str::to_string);
            (st.label.clone(), st.padding)
        };
        let (iw, ih) = measure_button_intrinsic(&label, icon.is_some(), pad);
        {
            let mut c = self.constraints.borrow_mut();
            c.intrinsic_width = iw;
            c.intrinsic_height = ih;
        }
        self.parent.request_relayout();
        let mut w = self.fltk_widget.clone();
        if !w.was_deleted() {
            w.redraw();
        }
        Ok(())
    }

    fn set_padding(&self, value: &Bound<'_, PyAny>) -> MfltkResult<()> {
        self.ensure_alive()?;
        let pad = PaddingEdges::extract_py(Some(value))?;
        let (label, has_icon) = {
            let mut st = self.state.borrow_mut();
            st.padding = pad;
            (st.label.clone(), st.icon.is_some())
        };
        let (iw, ih) = measure_button_intrinsic(&label, has_icon, pad);
        {
            let mut c = self.constraints.borrow_mut();
            c.intrinsic_width = iw;
            c.intrinsic_height = ih;
        }
        self.parent.request_relayout();
        request_widget_redraw(&self.fltk_widget);
        Ok(())
    }

    fn set_radius(&self, radius: i32) -> MfltkResult<()> {
        if radius < 0 {
            return Err(MfltkError::Layout(format!(
                "Button radius must be >= 0, got {radius}."
            )));
        }
        self.ensure_alive()?;
        self.state.borrow_mut().radius = Some(radius);
        request_widget_redraw(&self.fltk_widget);
        Ok(())
    }

    fn set_width(&self, width: i32) -> MfltkResult<()> {
        if width <= 0 {
            return Err(MfltkError::Layout(format!(
                "Button width must be > 0, got {width}."
            )));
        }
        self.ensure_alive()?;
        self.constraints.borrow_mut().explicit_width = Some(width);
        self.parent.request_relayout();
        Ok(())
    }

    fn set_height(&self, height: i32) -> MfltkResult<()> {
        if height <= 0 {
            return Err(MfltkError::Layout(format!(
                "Button height must be > 0, got {height}."
            )));
        }
        self.ensure_alive()?;
        self.constraints.borrow_mut().explicit_height = Some(height);
        self.parent.request_relayout();
        Ok(())
    }

    fn set_disabled(&self, disabled: bool) -> MfltkResult<()> {
        self.ensure_alive()?;
        {
            let mut st = self.state.borrow_mut();
            st.disabled = disabled;
            if disabled {
                st.hovered = false;
                st.pressed = false;
                st.focused = false;
            }
        }
        let mut w = self.fltk_widget.clone();
        if !w.was_deleted() {
            w.redraw();
        }
        Ok(())
    }

    fn set_on_click(&self, callback: &Bound<'_, PyAny>) -> MfltkResult<()> {
        self.ensure_alive()?;
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "Button.on_click expects a callable object taking a single Event parameter."
                    .to_string(),
            ));
        }
        self.state.borrow_mut().on_click = Some(callback.clone().unbind());
        Ok(())
    }

    fn trigger_click(&self) -> MfltkResult<()> {
        self.ensure_alive()?;
        let is_disabled = self.state.borrow().disabled;
        if !is_disabled {
            fire_click_from_state(&self.state, None, None);
        }
        Ok(())
    }
}

fn fire_click_from_state(
    state: &Rc<RefCell<ButtonState>>,
    mouse_x: Option<i32>,
    mouse_y: Option<i32>,
) {
    let extracted = Python::with_gil(|py| {
        let st = state.borrow();
        st.on_click
            .as_ref()
            .map(|cb| (cb.clone_ref(py), st.widget_id.clone()))
    });

    if let Some((cb_clone, wid)) = extracted {
        runtime::dispatch_event_callback(&cb_clone, &wid, "click", mouse_x, mouse_y);
    }
}

/// General semantic button supporting `'primary'`, `'secondary'`, or `'danger'` variants.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Button {
    core: ButtonCore,
}

#[pymethods]
impl Button {
    #[new]
    #[pyo3(signature = (label, variant="primary", icon=None))]
    pub fn new(label: &str, variant: &str, icon: Option<&str>) -> PyResult<Self> {
        let parsed = ButtonVariant::parse(variant)?;
        let core = ButtonCore::create(label, parsed, icon, "button")?;
        Ok(Self { core })
    }

    pub fn label<'py>(slf: Bound<'py, Self>, label: &str) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_label(label)?;
        Ok(slf)
    }

    pub fn set_text<'py>(slf: Bound<'py, Self>, label: &str) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_label(label)?;
        Ok(slf)
    }

    #[pyo3(signature = (key, **kwargs))]
    pub fn i18n<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let binding = crate::i18n::I18nBinding::new(key, crate::i18n::extract_i18n_kwargs(kwargs));
        slf.borrow().core.bind_i18n(binding)?;
        Ok(slf)
    }

    #[getter]
    pub fn text(&self) -> PyResult<String> {
        self.core.ensure_alive()?;
        Ok(self.core.state.borrow().label.clone())
    }

    #[pyo3(signature = (icon=None))]
    pub fn icon<'py>(slf: Bound<'py, Self>, icon: Option<&str>) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_icon(icon)?;
        Ok(slf)
    }

    pub fn padding<'py>(
        slf: Bound<'py, Self>,
        value: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_padding(value)?;
        Ok(slf)
    }

    pub fn radius<'py>(slf: Bound<'py, Self>, radius: i32) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_radius(radius)?;
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_width(width)?;
        Ok(slf)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_height(height)?;
        Ok(slf)
    }

    #[pyo3(signature = (disabled=true))]
    pub fn disabled<'py>(slf: Bound<'py, Self>, disabled: bool) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_disabled(disabled)?;
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_constraints_visible(
                &this.core.constraints,
                &this.core.fltk_widget,
                &this.core.parent,
                visible,
            );
        }
        Ok(slf)
    }

    pub fn tooltip<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_widget_tooltip(&this.core.fltk_widget, text);
        }
        Ok(slf)
    }

    pub fn flex<'py>(slf: Bound<'py, Self>, weight: f32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_constraints_flex(&this.core.constraints, &this.core.parent, weight)?;
        }
        Ok(slf)
    }

    pub fn col_span<'py>(slf: Bound<'py, Self>, span: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_constraints_col_span(&this.core.constraints, &this.core.parent, span)?;
        }
        Ok(slf)
    }

    pub fn context_menu<'py>(
        slf: Bound<'py, Self>,
        menu: &ContextMenu,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            runtime::register_widget_context_menu(
                this.core.lifecycle.window_id,
                this.core.fltk_widget.clone(),
                menu.clone(),
            )?;
        }
        Ok(slf)
    }

    pub fn on_click<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_on_click(callback)?;
        Ok(slf)
    }

    pub fn click(&self) -> PyResult<()> {
        self.core.trigger_click()?;
        Ok(())
    }

    #[getter]
    pub fn is_disabled(&self) -> PyResult<bool> {
        self.core.ensure_alive()?;
        Ok(self.core.state.borrow().disabled)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.core.ensure_alive()?;
        let w = &self.core.fltk_widget;
        Ok((w.x(), w.y(), w.w(), w.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.core.ensure_alive()?;
        Ok(self.core.widget_id.clone())
    }

    fn __repr__(&self) -> String {
        format!("Button(id={:?})", self.core.widget_id)
    }
}

/// High-emphasis primary action button styled via active Design Tokens.
#[pyclass(module = "modernfltk", unsendable)]
pub struct PrimaryButton {
    core: ButtonCore,
}

#[pymethods]
impl PrimaryButton {
    #[new]
    #[pyo3(signature = (label, icon=None))]
    pub fn new(label: &str, icon: Option<&str>) -> PyResult<Self> {
        let core = ButtonCore::create(label, ButtonVariant::Primary, icon, "primary-button")?;
        Ok(Self { core })
    }

    pub fn label<'py>(slf: Bound<'py, Self>, label: &str) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_label(label)?;
        Ok(slf)
    }

    pub fn set_text<'py>(slf: Bound<'py, Self>, label: &str) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_label(label)?;
        Ok(slf)
    }

    #[pyo3(signature = (key, **kwargs))]
    pub fn i18n<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let binding = crate::i18n::I18nBinding::new(key, crate::i18n::extract_i18n_kwargs(kwargs));
        slf.borrow().core.bind_i18n(binding)?;
        Ok(slf)
    }

    #[getter]
    pub fn text(&self) -> PyResult<String> {
        self.core.ensure_alive()?;
        Ok(self.core.state.borrow().label.clone())
    }

    #[pyo3(signature = (icon=None))]
    pub fn icon<'py>(slf: Bound<'py, Self>, icon: Option<&str>) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_icon(icon)?;
        Ok(slf)
    }

    pub fn padding<'py>(
        slf: Bound<'py, Self>,
        value: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_padding(value)?;
        Ok(slf)
    }

    pub fn radius<'py>(slf: Bound<'py, Self>, radius: i32) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_radius(radius)?;
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_width(width)?;
        Ok(slf)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_height(height)?;
        Ok(slf)
    }

    #[pyo3(signature = (disabled=true))]
    pub fn disabled<'py>(slf: Bound<'py, Self>, disabled: bool) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_disabled(disabled)?;
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_constraints_visible(
                &this.core.constraints,
                &this.core.fltk_widget,
                &this.core.parent,
                visible,
            );
        }
        Ok(slf)
    }

    pub fn tooltip<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_widget_tooltip(&this.core.fltk_widget, text);
        }
        Ok(slf)
    }

    pub fn flex<'py>(slf: Bound<'py, Self>, weight: f32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_constraints_flex(&this.core.constraints, &this.core.parent, weight)?;
        }
        Ok(slf)
    }

    pub fn col_span<'py>(slf: Bound<'py, Self>, span: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_constraints_col_span(&this.core.constraints, &this.core.parent, span)?;
        }
        Ok(slf)
    }

    pub fn context_menu<'py>(
        slf: Bound<'py, Self>,
        menu: &ContextMenu,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            runtime::register_widget_context_menu(
                this.core.lifecycle.window_id,
                this.core.fltk_widget.clone(),
                menu.clone(),
            )?;
        }
        Ok(slf)
    }

    pub fn on_click<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_on_click(callback)?;
        Ok(slf)
    }

    pub fn click(&self) -> PyResult<()> {
        self.core.trigger_click()?;
        Ok(())
    }

    #[getter]
    pub fn is_disabled(&self) -> PyResult<bool> {
        self.core.ensure_alive()?;
        Ok(self.core.state.borrow().disabled)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.core.ensure_alive()?;
        let w = &self.core.fltk_widget;
        Ok((w.x(), w.y(), w.w(), w.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.core.ensure_alive()?;
        Ok(self.core.widget_id.clone())
    }

    fn __repr__(&self) -> String {
        format!("PrimaryButton(id={:?})", self.core.widget_id)
    }
}

/// Subtle bordered secondary action button styled via active Design Tokens.
#[pyclass(module = "modernfltk", unsendable)]
pub struct SecondaryButton {
    core: ButtonCore,
}

#[pymethods]
impl SecondaryButton {
    #[new]
    #[pyo3(signature = (label, icon=None))]
    pub fn new(label: &str, icon: Option<&str>) -> PyResult<Self> {
        let core = ButtonCore::create(label, ButtonVariant::Secondary, icon, "secondary-button")?;
        Ok(Self { core })
    }

    pub fn label<'py>(slf: Bound<'py, Self>, label: &str) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_label(label)?;
        Ok(slf)
    }

    pub fn set_text<'py>(slf: Bound<'py, Self>, label: &str) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_label(label)?;
        Ok(slf)
    }

    #[pyo3(signature = (key, **kwargs))]
    pub fn i18n<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let binding = crate::i18n::I18nBinding::new(key, crate::i18n::extract_i18n_kwargs(kwargs));
        slf.borrow().core.bind_i18n(binding)?;
        Ok(slf)
    }

    #[getter]
    pub fn text(&self) -> PyResult<String> {
        self.core.ensure_alive()?;
        Ok(self.core.state.borrow().label.clone())
    }

    #[pyo3(signature = (icon=None))]
    pub fn icon<'py>(slf: Bound<'py, Self>, icon: Option<&str>) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_icon(icon)?;
        Ok(slf)
    }

    pub fn padding<'py>(
        slf: Bound<'py, Self>,
        value: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_padding(value)?;
        Ok(slf)
    }

    pub fn radius<'py>(slf: Bound<'py, Self>, radius: i32) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_radius(radius)?;
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_width(width)?;
        Ok(slf)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_height(height)?;
        Ok(slf)
    }

    #[pyo3(signature = (disabled=true))]
    pub fn disabled<'py>(slf: Bound<'py, Self>, disabled: bool) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_disabled(disabled)?;
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_constraints_visible(
                &this.core.constraints,
                &this.core.fltk_widget,
                &this.core.parent,
                visible,
            );
        }
        Ok(slf)
    }

    pub fn tooltip<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_widget_tooltip(&this.core.fltk_widget, text);
        }
        Ok(slf)
    }

    pub fn flex<'py>(slf: Bound<'py, Self>, weight: f32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_constraints_flex(&this.core.constraints, &this.core.parent, weight)?;
        }
        Ok(slf)
    }

    pub fn col_span<'py>(slf: Bound<'py, Self>, span: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_constraints_col_span(&this.core.constraints, &this.core.parent, span)?;
        }
        Ok(slf)
    }

    pub fn context_menu<'py>(
        slf: Bound<'py, Self>,
        menu: &ContextMenu,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            runtime::register_widget_context_menu(
                this.core.lifecycle.window_id,
                this.core.fltk_widget.clone(),
                menu.clone(),
            )?;
        }
        Ok(slf)
    }

    pub fn on_click<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_on_click(callback)?;
        Ok(slf)
    }

    pub fn click(&self) -> PyResult<()> {
        self.core.trigger_click()?;
        Ok(())
    }

    #[getter]
    pub fn is_disabled(&self) -> PyResult<bool> {
        self.core.ensure_alive()?;
        Ok(self.core.state.borrow().disabled)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.core.ensure_alive()?;
        let w = &self.core.fltk_widget;
        Ok((w.x(), w.y(), w.w(), w.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.core.ensure_alive()?;
        Ok(self.core.widget_id.clone())
    }

    fn __repr__(&self) -> String {
        format!("SecondaryButton(id={:?})", self.core.widget_id)
    }
}
