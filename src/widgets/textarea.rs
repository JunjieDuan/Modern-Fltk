use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::theme::ThemeTokens;
use crate::widgets::{
    request_widget_redraw, set_constraints_col_span, set_constraints_flex, set_constraints_visible,
    set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::enums::{Align, CallbackTrigger, Event as FltkEvent, Font, FrameType};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

fn style_multiline(
    inp: &mut fltk::input::MultilineInput,
    palette: &ThemeTokens,
    disabled: bool,
    mono: bool,
) {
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
    inp.set_frame(FrameType::FlatBox);
    inp.set_color(bg.to_fltk());
    inp.set_text_color(fg.to_fltk());
    inp.set_cursor_color(palette.foreground.to_fltk());
    inp.set_selection_color(palette.text_selection_bg().to_fltk());
    inp.set_text_font(if mono { Font::Courier } else { Font::Helvetica });
    inp.set_text_size(14);
}

struct TextareaState {
    widget_id: String,
    placeholder: String,
    invalid: bool,
    disabled: bool,
    mono: bool,
    parent_is_card: bool,
    on_change: Option<Py<PyAny>>,
}

/// Multi-line text editing control with rounded Design Token border, placeholder, and focus ring.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Textarea {
    widget_id: String,
    outer_group: fltk::group::Group,
    inner_input: fltk::input::MultilineInput,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<TextareaState>>,
    i18n_placeholder_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_placeholder_hook: Cell<bool>,
}

impl Textarea {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.outer_group.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Textarea '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Textarea {
    #[new]
    #[pyo3(signature = (value="", placeholder="", readonly=false, wrap=true, mono=false))]
    pub fn new(
        value: &str,
        placeholder: &str,
        readonly: bool,
        wrap: bool,
        mono: bool,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("textarea")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();
        let palette = runtime::current_theme()?;

        let iw = 240;
        let ih = 96;

        let mut outer_group = fltk::group::Group::default().with_size(iw, ih);
        outer_group.set_frame(FrameType::NoBox);
        outer_group.super_draw(false);
        outer_group.make_resizable(false);
        outer_group.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut inner_input = fltk::input::MultilineInput::new(10, 8, iw - 20, ih - 16, None);
        inner_input.set_value(value);
        inner_input.set_readonly(readonly);
        inner_input.set_wrap(wrap);
        inner_input.set_trigger(CallbackTrigger::Changed);
        style_multiline(&mut inner_input, &palette, false, mono);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        outer_group.add(&inner_input);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(TextareaState {
            widget_id: widget_id.clone(),
            placeholder: placeholder.to_string(),
            invalid: false,
            disabled: false,
            mono,
            parent_is_card,
            on_change: None,
        }));

        let state_for_draw = Rc::clone(&state);
        let inp_for_draw = inner_input.clone();
        outer_group.draw(move |grp| {
            let palette = runtime::current_theme_unchecked();
            let (placeholder_txt, is_invalid, is_disabled, is_card) = {
                let st = state_for_draw.borrow();
                (st.placeholder.clone(), st.invalid, st.disabled, st.parent_is_card)
            };
            let outer_surface = if is_card {
                palette.card
            } else {
                palette.background
            };
            primitives::clear_surface(grp.x(), grp.y(), grp.w(), grp.h(), outer_surface);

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
                palette.radius_small,
                fill,
                Some(border),
            );

            let focused = inp_for_draw.has_focus() && !is_disabled;
            if focused {
                primitives::draw_focus_ring_with_fill(
                    grp.x(),
                    grp.y(),
                    grp.w(),
                    grp.h(),
                    palette.radius_small,
                    if is_invalid {
                        palette.danger
                    } else {
                        palette.focus_ring
                    },
                    fill,
                );
            }

            let mut inp_child = inp_for_draw.clone();
            if !inp_child.was_deleted() {
                grp.draw_child(&mut inp_child);
            }

            if !focused && inp_for_draw.value().is_empty() && !placeholder_txt.is_empty() {
                primitives::draw_label_text(
                    &placeholder_txt,
                    grp.x() + 12,
                    grp.y() + 8,
                    (grp.w() - 24).max(0),
                    (grp.h() - 16).max(0),
                    Font::Helvetica,
                    14,
                    palette.muted_foreground,
                    Align::TopLeft | Align::Inside | Align::Wrap,
                );
            }
        });

        let st_for_cb = Rc::clone(&state);
        let inp_for_cb = inner_input.clone();
        inner_input.set_callback(move |_w| {
            let val = inp_for_cb.value();
            let extracted = Python::with_gil(|py| {
                let st = st_for_cb.borrow();
                st.on_change
                    .as_ref()
                    .map(|cb| (cb.clone_ref(py), st.widget_id.clone()))
            });
            if let Some((cb, wid)) = extracted {
                let ev = Event::new(wid, "change", None, None).with_text(val);
                runtime::dispatch_event(&cb, ev);
            }
        });

        let grp_for_focus = outer_group.clone();
        inner_input.handle(move |_w, ev| {
            if matches!(ev, FltkEvent::Focus | FltkEvent::Unfocus) {
                request_widget_redraw(&grp_for_focus.as_base_widget());
            }
            false
        });

        let mut inp_for_theme = inner_input.clone();
        let state_for_theme = Rc::clone(&state);
        runtime::register_window_refresh_hook(lifecycle.window_id, move |tokens| {
            if !inp_for_theme.was_deleted() {
                let (disabled, mono) = {
                    let st = state_for_theme.borrow();
                    (st.disabled, st.mono)
                };
                style_multiline(&mut inp_for_theme, tokens, disabled, mono);
            }
        })?;

        let state_for_cleanup = Rc::clone(&state);
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if let Ok(mut st) = state_for_cleanup.try_borrow_mut() {
                st.on_change = None;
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

        let inp_for_relayout = inner_input.clone();
        parent.add_child(ChildElement::leaf_with_hook(
            outer_group.as_base_widget(),
            Rc::clone(&constraints),
            move |x, y, w, h| {
                let mut inp = inp_for_relayout.clone();
                if !inp.was_deleted() {
                    inp.resize(x + 10, y + 8, (w - 20).max(1), (h - 16).max(1));
                }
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
            this.outer_group.clone().redraw();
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
            let mut inp = this.inner_input.clone();
            inp.set_readonly(readonly);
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
            if disabled {
                inp.deactivate();
            } else {
                inp.activate();
            }
            style_multiline(&mut inp, &palette, disabled, mono);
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
            style_multiline(&mut inp, &palette, disabled, enabled);
            this.outer_group.clone().redraw();
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("Textarea width must be > 0, got {width}.")).into(),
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
                MfltkError::Layout(format!("Textarea height must be > 0, got {height}.")).into(),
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
                    "Textarea.on_change expects a callable accepting an Event parameter."
                        .to_string(),
                )
                .into());
            }
            this.state.borrow_mut().on_change = Some(callback.clone().unbind());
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
