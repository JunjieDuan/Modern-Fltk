use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::{
    request_widget_redraw, set_constraints_col_span, set_constraints_visible, set_widget_tooltip,
    ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::draw;
use fltk::enums::{Align, Font, FrameType};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeVariant {
    Default,
    Secondary,
    Outline,
    Success,
    Warning,
    Danger,
}

impl BadgeVariant {
    fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim() {
            "default" | "primary" => Ok(Self::Default),
            "secondary" => Ok(Self::Secondary),
            "outline" => Ok(Self::Outline),
            "success" => Ok(Self::Success),
            "warning" => Ok(Self::Warning),
            "danger" | "destructive" => Ok(Self::Danger),
            other => Err(MfltkError::General(format!(
                "Invalid Badge variant '{other}': expected 'default', 'secondary', 'outline', 'success', 'warning', or 'danger'."
            ))),
        }
    }
}

struct BadgeState {
    text: String,
    variant: BadgeVariant,
    radius: Option<i32>,
    parent_is_card: bool,
}

fn measure_badge(text: &str) -> (i32, i32) {
    draw::set_font(Font::HelveticaBold, 12);
    let (mw, _) = draw::measure(text, false);
    let tw = if mw > 0 {
        mw
    } else {
        (text.chars().count() as i32) * 7
    };
    ((tw + 20).max(36), 24)
}

/// Compact pill status Badge styled via semantic Design Tokens.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Badge {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<BadgeState>>,
    i18n_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_hook: Cell<bool>,
}

impl Badge {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Badge '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Badge {
    #[new]
    #[pyo3(signature = (text, variant="default"))]
    pub fn new(text: &str, variant: &str) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parsed = BadgeVariant::parse(variant)?;
        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("badge")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let (iw, ih) = measure_badge(text);
        let mut fltk_widget = fltk::widget::Widget::default().with_size(iw, ih);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(BadgeState {
            text: text.to_string(),
            variant: parsed,
            radius: None,
            parent_is_card,
        }));

        let state_for_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let palette = runtime::current_theme_unchecked();
            let (txt, variant, custom_r, is_card) = {
                let st = state_for_draw.borrow();
                (st.text.clone(), st.variant, st.radius, st.parent_is_card)
            };
            let outer_surface = if is_card {
                palette.card
            } else {
                palette.background
            };
            primitives::clear_surface(w.x(), w.y(), w.w(), w.h(), outer_surface);

            let (bg, fg, border) = match variant {
                BadgeVariant::Default => (palette.primary, palette.primary_foreground, None),
                BadgeVariant::Secondary => {
                    (palette.secondary, palette.secondary_foreground, Some(palette.border))
                }
                BadgeVariant::Outline => (outer_surface, palette.foreground, Some(palette.border)),
                BadgeVariant::Success => (palette.success, palette.success_foreground, None),
                BadgeVariant::Warning => (palette.warning, palette.warning_foreground, None),
                BadgeVariant::Danger => (palette.danger, palette.danger_foreground, None),
            };

            primitives::draw_rounded_box(
                w.x(),
                w.y(),
                w.w(),
                w.h(),
                custom_r.unwrap_or(w.h() / 2),
                bg,
                border,
            );
            primitives::draw_label_text(
                &txt,
                w.x() + 6,
                w.y(),
                (w.w() - 12).max(0),
                w.h(),
                Font::HelveticaBold,
                12,
                fg,
                Align::Center | Align::Inside | Align::Clip,
            );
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
            i18n_slot: Rc::new(RefCell::new(None)),
            i18n_hook: Cell::new(false),
        })
    }

    pub fn text<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_slot.borrow_mut() = None;
            this.state.borrow_mut().text = text.to_string();
            let (iw, _ih) = measure_badge(text);
            this.constraints.borrow_mut().intrinsic_width = iw;
            this.parent.request_relayout();
            this.fltk_widget.clone().redraw();
        }
        Ok(slf)
    }

    pub fn set_text<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        Self::text(slf, text)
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
            let c_rc = Rc::clone(&this.constraints);
            let p_clone = this.parent.clone();
            let w_clone = this.fltk_widget.clone();
            crate::i18n::bind_widget_i18n(
                this.lifecycle.window_id,
                &this.i18n_slot,
                &this.i18n_hook,
                binding,
                move |txt| {
                    st_rc.borrow_mut().text = txt.clone();
                    let (iw, _) = measure_badge(&txt);
                    c_rc.borrow_mut().intrinsic_width = iw;
                    p_clone.request_relayout();
                    request_widget_redraw(&w_clone);
                },
            )?;
        }
        Ok(slf)
    }

    pub fn variant<'py>(slf: Bound<'py, Self>, variant: &str) -> PyResult<Bound<'py, Self>> {
        let parsed = BadgeVariant::parse(variant)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().variant = parsed;
            this.fltk_widget.clone().redraw();
        }
        Ok(slf)
    }

    pub fn radius<'py>(slf: Bound<'py, Self>, radius: i32) -> PyResult<Bound<'py, Self>> {
        if radius < 0 {
            return Err(MfltkError::Layout(format!(
                "Badge radius must be >= 0, got {radius}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().radius = Some(radius);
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
