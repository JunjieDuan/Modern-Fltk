use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::{
    request_widget_redraw, set_constraints_col_span, set_constraints_visible, set_widget_tooltip,
    ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::enums::{Align, Font, FrameType};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AlertVariant {
    Default,
    Success,
    Warning,
    Danger,
}

impl AlertVariant {
    fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim() {
            "default" | "info" => Ok(Self::Default),
            "success" => Ok(Self::Success),
            "warning" => Ok(Self::Warning),
            "danger" | "destructive" | "error" => Ok(Self::Danger),
            other => Err(MfltkError::General(format!(
                "Invalid Alert variant '{other}': expected 'default', 'info', 'success', 'warning', or 'danger'."
            ))),
        }
    }
}

struct AlertState {
    title: String,
    description: String,
    variant: AlertVariant,
    parent_is_card: bool,
}

fn compute_alert_height(description: &str) -> i32 {
    if description.trim().is_empty() {
        44
    } else {
        68
    }
}

/// Shadcn-inspired callout Alert banner with accent indicator, title, and muted description.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Alert {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<AlertState>>,
    i18n_title_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_desc_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_hook: Cell<bool>,
}

impl Alert {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Alert '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Alert {
    #[new]
    #[pyo3(signature = (title, description="", variant="default"))]
    pub fn new(title: &str, description: &str, variant: &str) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parsed = AlertVariant::parse(variant)?;
        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("alert")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let iw = 280;
        let ih = compute_alert_height(description);
        let mut fltk_widget = fltk::widget::Widget::default().with_size(iw, ih);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(AlertState {
            title: title.to_string(),
            description: description.to_string(),
            variant: parsed,
            parent_is_card,
        }));

        let state_for_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let palette = runtime::current_theme_unchecked();
            let (title_txt, desc_txt, variant, is_card) = {
                let st = state_for_draw.borrow();
                (
                    st.title.clone(),
                    st.description.clone(),
                    st.variant,
                    st.parent_is_card,
                )
            };

            let outer_surface = if is_card {
                palette.card
            } else {
                palette.background
            };
            primitives::clear_surface(w.x(), w.y(), w.w(), w.h(), outer_surface);

            let accent = match variant {
                AlertVariant::Default => palette.primary,
                AlertVariant::Success => palette.success,
                AlertVariant::Warning => palette.warning,
                AlertVariant::Danger => palette.danger,
            };

            primitives::draw_rounded_box(
                w.x(),
                w.y(),
                w.w(),
                w.h(),
                palette.radius_medium,
                palette.card,
                Some(palette.border),
            );

            // Left semantic accent pill inside the alert card.
            primitives::draw_rounded_box(
                w.x() + 8,
                w.y() + 10,
                4,
                (w.h() - 20).max(8),
                2,
                accent,
                None,
            );

            let tx = w.x() + 22;
            let tw = (w.w() - 34).max(0);
            if desc_txt.trim().is_empty() {
                primitives::draw_label_text(
                    &title_txt,
                    tx,
                    w.y(),
                    tw,
                    w.h(),
                    Font::HelveticaBold,
                    14,
                    palette.foreground,
                    Align::Left | Align::Inside | Align::Clip,
                );
            } else {
                primitives::draw_label_text(
                    &title_txt,
                    tx,
                    w.y() + 10,
                    tw,
                    20,
                    Font::HelveticaBold,
                    14,
                    palette.foreground,
                    Align::Left | Align::Inside | Align::Clip,
                );
                primitives::draw_label_text(
                    &desc_txt,
                    tx,
                    w.y() + 32,
                    tw,
                    (w.h() - 40).max(16),
                    Font::Helvetica,
                    13,
                    palette.muted_foreground,
                    Align::TopLeft | Align::Inside | Align::Wrap,
                );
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
            i18n_title_slot: Rc::new(RefCell::new(None)),
            i18n_desc_slot: Rc::new(RefCell::new(None)),
            i18n_hook: Cell::new(false),
        })
    }

    pub fn title<'py>(slf: Bound<'py, Self>, title: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_title_slot.borrow_mut() = None;
            this.state.borrow_mut().title = title.to_string();
            this.fltk_widget.clone().redraw();
        }
        Ok(slf)
    }

    pub fn set_title<'py>(slf: Bound<'py, Self>, title: &str) -> PyResult<Bound<'py, Self>> {
        Self::title(slf, title)
    }

    pub fn description<'py>(
        slf: Bound<'py, Self>,
        description: &str,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_desc_slot.borrow_mut() = None;
            this.state.borrow_mut().description = description.to_string();
            this.constraints.borrow_mut().intrinsic_height = compute_alert_height(description);
            this.parent.request_relayout();
            this.fltk_widget.clone().redraw();
        }
        Ok(slf)
    }

    pub fn set_description<'py>(
        slf: Bound<'py, Self>,
        description: &str,
    ) -> PyResult<Bound<'py, Self>> {
        Self::description(slf, description)
    }

    #[pyo3(signature = (title_key, desc_key=None, **kwargs))]
    pub fn i18n<'py>(
        slf: Bound<'py, Self>,
        title_key: &str,
        desc_key: Option<&str>,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let params = crate::i18n::extract_i18n_kwargs(kwargs);
        let t_bind = crate::i18n::I18nBinding::new(title_key, params.clone());
        let d_bind = desc_key.map(|dk| crate::i18n::I18nBinding::new(dk, params));
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let init_t = t_bind.resolve();
            let init_d = d_bind.as_ref().map(crate::i18n::I18nBinding::resolve);
            *this.i18n_title_slot.borrow_mut() = Some(t_bind);
            *this.i18n_desc_slot.borrow_mut() = d_bind;
            {
                let mut st = this.state.borrow_mut();
                st.title = init_t;
                if let Some(ref d) = init_d {
                    st.description = d.clone();
                }
            }
            if let Some(ref d) = init_d {
                this.constraints.borrow_mut().intrinsic_height = compute_alert_height(d);
                this.parent.request_relayout();
            }
            request_widget_redraw(&this.fltk_widget);

            if !this.i18n_hook.replace(true) {
                let t_slot = Rc::clone(&this.i18n_title_slot);
                let d_slot = Rc::clone(&this.i18n_desc_slot);
                let st_rc = Rc::clone(&this.state);
                let c_rc = Rc::clone(&this.constraints);
                let p_clone = this.parent.clone();
                let w_clone = this.fltk_widget.clone();
                runtime::register_window_locale_hook(this.lifecycle.window_id, move |_loc| {
                    let next_t = t_slot.borrow().as_ref().map(crate::i18n::I18nBinding::resolve);
                    let next_d = d_slot.borrow().as_ref().map(crate::i18n::I18nBinding::resolve);
                    let mut changed = false;
                    {
                        let mut st = st_rc.borrow_mut();
                        if let Some(t) = next_t {
                            st.title = t;
                            changed = true;
                        }
                        if let Some(ref d) = next_d {
                            st.description = d.clone();
                            changed = true;
                        }
                    }
                    if let Some(ref d) = next_d {
                        c_rc.borrow_mut().intrinsic_height = compute_alert_height(d);
                        p_clone.request_relayout();
                    }
                    if changed {
                        request_widget_redraw(&w_clone);
                    }
                })?;
            }
        }
        Ok(slf)
    }

    pub fn variant<'py>(slf: Bound<'py, Self>, variant: &str) -> PyResult<Bound<'py, Self>> {
        let parsed = AlertVariant::parse(variant)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().variant = parsed;
            this.fltk_widget.clone().redraw();
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(MfltkError::Layout(format!("Alert width must be > 0, got {width}.")).into());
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
                MfltkError::Layout(format!("Alert height must be > 0, got {height}.")).into(),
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
