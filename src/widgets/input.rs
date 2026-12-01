use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::theme::ThemeTokens;
use crate::widgets::menu::ContextMenu;
use crate::widgets::{
    request_widget_redraw, set_constraints_col_span, set_constraints_flex, set_constraints_visible,
    set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::enums::{Align, CallbackTrigger, Event as FltkEvent, Font, FrameType, Key};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Clone)]
enum NativeLineInput {
    Normal(fltk::input::Input),
    Secret(fltk::input::SecretInput),
}

impl NativeLineInput {
    fn value(&self) -> String {
        match self {
            Self::Normal(inp) => inp.value(),
            Self::Secret(inp) => inp.value(),
        }
    }

    fn set_value(&mut self, val: &str) {
        match self {
            Self::Normal(inp) => inp.set_value(val),
            Self::Secret(inp) => inp.set_value(val),
        }
    }

    fn set_readonly(&mut self, ro: bool) {
        match self {
            Self::Normal(inp) => inp.set_readonly(ro),
            Self::Secret(inp) => inp.set_readonly(ro),
        }
    }

    fn set_active(&mut self, active: bool) {
        match self {
            Self::Normal(inp) => {
                if active {
                    inp.activate();
                } else {
                    inp.deactivate();
                }
            }
            Self::Secret(inp) => {
                if active {
                    inp.activate();
                } else {
                    inp.deactivate();
                }
            }
        }
    }

    fn has_focus(&self) -> bool {
        match self {
            Self::Normal(inp) => inp.has_focus(),
            Self::Secret(inp) => inp.has_focus(),
        }
    }

    fn resize(&mut self, x: i32, y: i32, w: i32, h: i32) {
        match self {
            Self::Normal(inp) => inp.resize(x, y, w, h),
            Self::Secret(inp) => inp.resize(x, y, w, h),
        }
    }

    fn apply_theme(&mut self, palette: &ThemeTokens, disabled: bool, mono: bool) {
        let bg = if disabled {
            palette.disabled_bg
        } else {
            palette.input_bg
        };
        let fg = if disabled {
            palette.disabled_foreground
        } else {
            palette.foreground
        };
        let font = if mono { Font::Courier } else { Font::Helvetica };
        let sel_bg = palette.text_selection_bg().to_fltk();
        match self {
            Self::Normal(inp) => {
                inp.set_frame(FrameType::FlatBox);
                inp.set_color(bg.to_fltk());
                inp.set_text_color(fg.to_fltk());
                inp.set_cursor_color(palette.foreground.to_fltk());
                inp.set_selection_color(sel_bg);
                inp.set_text_font(font);
                inp.set_text_size(14);
            }
            Self::Secret(inp) => {
                inp.set_frame(FrameType::FlatBox);
                inp.set_color(bg.to_fltk());
                inp.set_text_color(fg.to_fltk());
                inp.set_cursor_color(palette.foreground.to_fltk());
                inp.set_selection_color(sel_bg);
                inp.set_text_font(font);
                inp.set_text_size(14);
            }
        }
    }

    fn as_base_widget(&self) -> fltk::widget::Widget {
        match self {
            Self::Normal(inp) => inp.as_base_widget(),
            Self::Secret(inp) => inp.as_base_widget(),
        }
    }
}

struct InputState {
    widget_id: String,
    placeholder: String,
    radius: Option<i32>,
    invalid: bool,
    disabled: bool,
    readonly: bool,
    mono: bool,
    parent_is_card: bool,
    on_change: Option<Py<PyAny>>,
    on_submit: Option<Py<PyAny>>,
}

/// Modern single-line text or password input control with placeholder, focus ring, and callbacks.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Input {
    widget_id: String,
    outer_group: fltk::group::Group,
    inner_input: NativeLineInput,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<InputState>>,
    i18n_placeholder_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_placeholder_hook: Cell<bool>,
}

impl Input {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.outer_group.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Input '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Input {
    #[new]
    #[pyo3(signature = (value="", placeholder="", password=false, readonly=false, mono=false))]
    pub fn new(
        value: &str,
        placeholder: &str,
        password: bool,
        readonly: bool,
        mono: bool,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("input")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();
        let palette = runtime::current_theme()?;

        let iw = 220;
        let ih = 36;

        let mut outer_group = fltk::group::Group::default().with_size(iw, ih);
        outer_group.set_frame(FrameType::NoBox);
        outer_group.super_draw(false);
        outer_group.make_resizable(false);
        outer_group.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut inner_input = if password {
            let mut inp = fltk::input::SecretInput::new(10, 5, iw - 20, ih - 10, None);
            inp.set_value(value);
            inp.set_readonly(readonly);
            inp.set_trigger(CallbackTrigger::Changed);
            NativeLineInput::Secret(inp)
        } else {
            let mut inp = fltk::input::Input::new(10, 5, iw - 20, ih - 10, None);
            inp.set_value(value);
            inp.set_readonly(readonly);
            inp.set_trigger(CallbackTrigger::Changed);
            NativeLineInput::Normal(inp)
        };
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        inner_input.apply_theme(&palette, false, mono);
        outer_group.add(&inner_input.as_base_widget());
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(InputState {
            widget_id: widget_id.clone(),
            placeholder: placeholder.to_string(),
            radius: None,
            invalid: false,
            disabled: false,
            readonly,
            mono,
            parent_is_card,
            on_change: None,
            on_submit: None,
        }));

        let state_for_draw = Rc::clone(&state);
        let input_for_draw = inner_input.clone();
        outer_group.draw(move |grp| {
            let palette = runtime::current_theme_unchecked();
            let (placeholder_txt, custom_r, is_invalid, is_disabled, is_card) = {
                let st = state_for_draw.borrow();
                (
                    st.placeholder.clone(),
                    st.radius,
                    st.invalid,
                    st.disabled,
                    st.parent_is_card,
                )
            };
            let outer_surface = if is_card {
                palette.card
            } else {
                palette.background
            };
            primitives::clear_surface(grp.x(), grp.y(), grp.w(), grp.h(), outer_surface);

            let r = custom_r.unwrap_or(palette.radius_small);
            let fill = if is_disabled {
                palette.disabled_bg
            } else {
                palette.input_bg
            };
            let border = if is_disabled {
                palette.disabled_border
            } else if is_invalid {
                palette.danger
            } else {
                palette.border
            };
            primitives::draw_rounded_box(
                grp.x(),
                grp.y(),
                grp.w(),
                grp.h(),
                r,
                fill,
                Some(border),
            );

            let focused = input_for_draw.has_focus() && !is_disabled;
            if focused {
                primitives::draw_focus_ring_with_fill(
                    grp.x(),
                    grp.y(),
                    grp.w(),
                    grp.h(),
                    r,
                    if is_invalid {
                        palette.danger
                    } else {
                        palette.focus_ring
                    },
                    fill,
                );
            }

            // Force full child draw so partial Fl_Input_::minimal_update never leaves unselected
            // characters wiped out after repainting outer_group's rounded fill!
            let mut inner_w = input_for_draw.as_base_widget();
            if !inner_w.was_deleted() {
                grp.draw_child(&mut inner_w);
            }

            if !focused && input_for_draw.value().is_empty() && !placeholder_txt.is_empty() {
                primitives::draw_label_text(
                    &placeholder_txt,
                    grp.x() + 12,
                    grp.y(),
                    (grp.w() - 24).max(0),
                    grp.h(),
                    Font::Helvetica,
                    14,
                    palette.muted_foreground,
                    Align::Left | Align::Inside | Align::Clip,
                );
            }
        });

        let state_for_cb = Rc::clone(&state);
        let input_for_cb = inner_input.clone();
        let outer_for_cb = outer_group.clone();
        let wire_callbacks = |native: &mut NativeLineInput| {
            let st_change = Rc::clone(&state_for_cb);
            let inp_change = input_for_cb.clone();
            let grp_change = outer_for_cb.clone();
            let mut base_wid = native.as_base_widget();
            base_wid.set_callback(move |_w| {
                request_widget_redraw(&grp_change.as_base_widget());
                let val = inp_change.value();
                let extracted = Python::with_gil(|py| {
                    let st = st_change.borrow();
                    st.on_change
                        .as_ref()
                        .map(|cb| (cb.clone_ref(py), st.widget_id.clone()))
                });
                if let Some((cb, wid)) = extracted {
                    let ev = Event::new(wid, "change", None, None).with_text(val);
                    runtime::dispatch_event(&cb, ev);
                }
            });

            let st_handle = Rc::clone(&state_for_cb);
            let inp_handle = input_for_cb.clone();
            let handle_line_key = move |w_inp: &mut dyn InputExt, grp_ref: &fltk::group::Group, ev: FltkEvent| -> bool {
                match ev {
                    FltkEvent::Focus | FltkEvent::Unfocus => {
                        request_widget_redraw(&grp_ref.as_base_widget());
                        false
                    }
                    FltkEvent::KeyDown => {
                        let key = runtime::ev_key();
                        if key == Key::Enter || key == Key::KPEnter {
                            let val = inp_handle.value();
                            let extracted = Python::with_gil(|py| {
                                let st = st_handle.borrow();
                                st.on_submit
                                    .as_ref()
                                    .map(|cb| (cb.clone_ref(py), st.widget_id.clone()))
                            });
                            if let Some((cb, wid)) = extracted {
                                let event_obj =
                                    Event::new(wid, "submit", None, None).with_text(val);
                                runtime::dispatch_event(&cb, event_obj);
                                return true;
                            }
                            return runtime::is_simulating_event();
                        }
                        if !runtime::is_simulating_event() {
                            return false;
                        }
                        // Safe synthetic key handling for headless `Window.simulate_key(...)`
                        // (prevents C++ `Fl_Input_::handle_key()` from reading NULL `Fl::e_text`).
                        if w_inp.readonly() {
                            return true;
                        }
                        let mods = runtime::ev_state();
                        let ctrl = (mods.bits()
                            & (fltk::enums::Shortcut::Ctrl.bits()
                                | fltk::enums::Shortcut::Command.bits()))
                            != 0;
                        let shift = (mods.bits() & fltk::enums::Shortcut::Shift.bits()) != 0;
                        let mut cur = w_inp.value();
                        if ctrl {
                            let kb = key.bits();
                            if kb == i32::from(b'c') || kb == i32::from(b'C') {
                                let _ = runtime::clipboard_set_text(&cur);
                            } else if kb == i32::from(b'a') || kb == i32::from(b'A') {
                                let _ = w_inp.set_position(cur.len() as i32);
                                let _ = w_inp.set_mark(0);
                            }
                            return true;
                        }
                        let mut changed = false;
                        if key == Key::BackSpace {
                            if cur.pop().is_some() {
                                w_inp.set_value(&cur);
                                let _ = w_inp.set_position(cur.len() as i32);
                                changed = true;
                            }
                        } else {
                            let raw_bits = key.bits();
                            if (0x20..=0x7E).contains(&raw_bits) {
                                let mut ch = char::from(raw_bits as u8);
                                if shift && ch.is_ascii_lowercase() {
                                    ch = ch.to_ascii_uppercase();
                                }
                                cur.push(ch);
                                w_inp.set_value(&cur);
                                let _ = w_inp.set_position(cur.len() as i32);
                                changed = true;
                            }
                        }
                        if changed {
                            request_widget_redraw(&grp_ref.as_base_widget());
                            let extracted = Python::with_gil(|py| {
                                let st = st_handle.borrow();
                                st.on_change
                                    .as_ref()
                                    .map(|cb| (cb.clone_ref(py), st.widget_id.clone()))
                            });
                            if let Some((cb, wid)) = extracted {
                                let ev_obj = Event::new(wid, "change", None, None).with_text(cur);
                                runtime::dispatch_event(&cb, ev_obj);
                            }
                        }
                        true
                    }
                    _ => false,
                }
            };
            match native {
                NativeLineInput::Normal(inp) => {
                    inp.super_handle_first(false);
                    let grp_clone = outer_for_cb.clone();
                    let h_fn = handle_line_key;
                    inp.handle(move |w, ev| h_fn(w, &grp_clone, ev));
                }
                NativeLineInput::Secret(inp) => {
                    inp.super_handle_first(false);
                    let grp_secret = outer_for_cb.clone();
                    let h_fn = handle_line_key;
                    inp.handle(move |w, ev| h_fn(w, &grp_secret, ev));
                }
            }
        };
        wire_callbacks(&mut inner_input);

        let mut input_for_theme = inner_input.clone();
        let state_for_theme = Rc::clone(&state);
        runtime::register_window_refresh_hook(lifecycle.window_id, move |tokens| {
            let (disabled, mono) = {
                let st = state_for_theme.borrow();
                (st.disabled, st.mono)
            };
            input_for_theme.apply_theme(tokens, disabled, mono);
        })?;

        let state_for_cleanup = Rc::clone(&state);
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if let Ok(mut st) = state_for_cleanup.try_borrow_mut() {
                st.on_change = None;
                st.on_submit = None;
            }
        })?;

        let mut lc = LayoutConstraints::new(iw, ih, false, true);
        let st_inv = Rc::clone(&state);
        let grp_inv = outer_group.clone();
        lc.set_invalid_hook = Some(Rc::new(move |inv| {
            st_inv.borrow_mut().invalid = inv;
            request_widget_redraw(&grp_inv.as_base_widget());
        }));
        let constraints = Rc::new(RefCell::new(lc));

        let input_for_relayout = inner_input.clone();
        parent.add_child(ChildElement::leaf_with_hook(
            outer_group.as_base_widget(),
            Rc::clone(&constraints),
            move |x, y, w, h| {
                let ix = x + 10;
                let iy = y + 5;
                let iw = (w - 20).max(1);
                let ih = (h - 10).max(1);
                input_for_relayout.clone().resize(ix, iy, iw, ih);
            },
        ))?;

        Ok(Self {
            widget_id,
            outer_group,
            inner_input,
            lifecycle,
            parent,
            constraints,
            state,
            i18n_placeholder_slot: Rc::new(RefCell::new(None)),
            i18n_placeholder_hook: Cell::new(false),
        })
    }

    #[getter]
    pub fn value(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.inner_input.value())
    }

    pub fn set_value<'py>(slf: Bound<'py, Self>, value: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut inp = this.inner_input.clone();
            inp.set_value(value);
            let mut grp = this.outer_group.clone();
            grp.redraw();
        }
        Ok(slf)
    }

    pub fn placeholder<'py>(
        slf: Bound<'py, Self>,
        placeholder: &str,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_placeholder_slot.borrow_mut() = None;
            this.state.borrow_mut().placeholder = placeholder.to_string();
            this.outer_group.clone().redraw();
        }
        Ok(slf)
    }

    pub fn set_placeholder<'py>(
        slf: Bound<'py, Self>,
        placeholder: &str,
    ) -> PyResult<Bound<'py, Self>> {
        Self::placeholder(slf, placeholder)
    }

    #[pyo3(signature = (key, **kwargs))]
    pub fn i18n_placeholder<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let binding = crate::i18n::I18nBinding::new(key, crate::i18n::extract_i18n_kwargs(kwargs));
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let st_rc = Rc::clone(&this.state);
            let grp_clone = this.outer_group.clone();
            crate::i18n::bind_widget_i18n(
                this.lifecycle.window_id,
                &this.i18n_placeholder_slot,
                &this.i18n_placeholder_hook,
                binding,
                move |txt| {
                    st_rc.borrow_mut().placeholder = txt;
                    request_widget_redraw(&grp_clone.as_base_widget());
                },
            )?;
        }
        Ok(slf)
    }

    #[pyo3(signature = (readonly=true))]
    pub fn readonly<'py>(slf: Bound<'py, Self>, readonly: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().readonly = readonly;
            let mut inp = this.inner_input.clone();
            inp.set_readonly(readonly);
        }
        Ok(slf)
    }

    #[pyo3(signature = (disabled=true))]
    pub fn disabled<'py>(slf: Bound<'py, Self>, disabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mono = {
                let mut st = this.state.borrow_mut();
                st.disabled = disabled;
                st.mono
            };
            let palette = runtime::current_theme()?;
            let mut inp = this.inner_input.clone();
            inp.set_active(!disabled);
            inp.apply_theme(&palette, disabled, mono);
            this.outer_group.clone().redraw();
        }
        Ok(slf)
    }

    #[pyo3(signature = (enabled=true))]
    pub fn mono<'py>(slf: Bound<'py, Self>, enabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let disabled = {
                let mut st = this.state.borrow_mut();
                st.mono = enabled;
                st.disabled
            };
            let palette = runtime::current_theme()?;
            let mut inp = this.inner_input.clone();
            inp.apply_theme(&palette, disabled, enabled);
            this.outer_group.clone().redraw();
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(MfltkError::Layout(format!("Input width must be > 0, got {width}.")).into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.constraints.borrow_mut().explicit_width = Some(width);
            this.parent.request_relayout();
        }
        Ok(slf)
    }

    pub fn radius<'py>(slf: Bound<'py, Self>, radius: i32) -> PyResult<Bound<'py, Self>> {
        if radius < 0 {
            return Err(
                MfltkError::Layout(format!("Input radius must be >= 0, got {radius}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().radius = Some(radius);
            request_widget_redraw(&this.outer_group.as_base_widget());
        }
        Ok(slf)
    }

    #[pyo3(signature = (invalid=true))]
    pub fn invalid<'py>(slf: Bound<'py, Self>, invalid: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().invalid = invalid;
            request_widget_redraw(&this.outer_group.as_base_widget());
        }
        Ok(slf)
    }

    #[getter]
    pub fn is_invalid(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.state.borrow().invalid)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if height <= 0 {
            return Err(
                MfltkError::Layout(format!("Input height must be > 0, got {height}.")).into(),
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
                    "Input.on_change expects a callable accepting an Event parameter.".to_string(),
                )
                .into());
            }
            this.state.borrow_mut().on_change = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn on_submit<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "Input.on_submit expects a callable accepting an Event parameter.".to_string(),
                )
                .into());
            }
            this.state.borrow_mut().on_submit = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_visible(
                &this.constraints,
                &this.outer_group.as_base_widget(),
                &this.parent,
                visible,
            );
        }
        Ok(slf)
    }

    pub fn tooltip<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_widget_tooltip(&this.inner_input.as_base_widget(), text);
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
                this.outer_group.as_base_widget(),
                menu.clone(),
            )?;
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
        let g = &self.outer_group;
        Ok((g.x(), g.y(), g.w(), g.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.widget_id.clone())
    }
}
