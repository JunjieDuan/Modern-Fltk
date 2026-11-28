use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::{
    set_constraints_col_span, set_constraints_flex, set_constraints_visible, set_widget_tooltip,
    ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::enums::FrameType;
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

struct ProgressState {
    value: f64,
    max: f64,
    radius: Option<i32>,
    parent_is_card: bool,
}

impl ProgressState {
    fn ratio(&self) -> f64 {
        if self.max <= f64::EPSILON {
            0.0
        } else {
            (self.value / self.max).clamp(0.0, 1.0)
        }
    }
}

/// Sleek pill-shaped ProgressBar styled via active Design Tokens.
#[pyclass(module = "modernfltk", unsendable)]
pub struct ProgressBar {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<ProgressState>>,
}

impl ProgressBar {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "ProgressBar '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl ProgressBar {
    #[new]
    #[pyo3(signature = (value=0.0, max=100.0))]
    pub fn new(value: f64, max: f64) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if !value.is_finite() || !max.is_finite() || max <= 0.0 {
            return Err(MfltkError::Layout(
                "ProgressBar requires finite value and max > 0.".to_string(),
            )
            .into());
        }

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("progress-bar")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let iw = 220;
        let ih = 12;
        let mut fltk_widget = fltk::widget::Widget::default().with_size(iw, ih);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(ProgressState {
            value: value.clamp(0.0, max),
            max,
            radius: None,
            parent_is_card,
        }));

        let state_for_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let palette = runtime::current_theme_unchecked();
            let (ratio, custom_r, is_card) = {
                let st = state_for_draw.borrow();
                (st.ratio(), st.radius, st.parent_is_card)
            };
            let outer_surface = if is_card {
                palette.card
            } else {
                palette.background
            };
            primitives::clear_surface(w.x(), w.y(), w.w(), w.h(), outer_surface);

            let bar_h = w.h().clamp(6, 16);
            let by = w.y() + (w.h() - bar_h) / 2;
            let r = custom_r.unwrap_or(bar_h / 2);
            primitives::draw_rounded_box(
                w.x(),
                by,
                w.w(),
                bar_h,
                r,
                palette.secondary,
                None,
            );

            let fill_w = ((w.w() as f64) * ratio).round() as i32;
            if fill_w > 0 {
                let min_cap_w = (r * 2).min(w.w());
                let draw_w = fill_w.max(min_cap_w);
                primitives::draw_rounded_box(
                    w.x(),
                    by,
                    draw_w,
                    bar_h,
                    r,
                    palette.primary,
                    None,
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
        })
    }

    #[getter]
    pub fn value(&self) -> PyResult<f64> {
        self.ensure_alive()?;
        Ok(self.state.borrow().value)
    }

    pub fn set_value<'py>(slf: Bound<'py, Self>, value: f64) -> PyResult<Bound<'py, Self>> {
        if !value.is_finite() {
            return Err(
                MfltkError::General("ProgressBar value must be finite.".to_string()).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            st.value = value.clamp(0.0, st.max);
            drop(st);
            this.fltk_widget.clone().redraw();
        }
        Ok(slf)
    }

    pub fn max<'py>(slf: Bound<'py, Self>, max: f64) -> PyResult<Bound<'py, Self>> {
        if !max.is_finite() || max <= 0.0 {
            return Err(
                MfltkError::Layout("ProgressBar max must be finite and > 0.".to_string()).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            st.max = max;
            st.value = st.value.clamp(0.0, max);
            drop(st);
            this.fltk_widget.clone().redraw();
        }
        Ok(slf)
    }

    pub fn radius<'py>(slf: Bound<'py, Self>, radius: i32) -> PyResult<Bound<'py, Self>> {
        if radius < 0 {
            return Err(MfltkError::Layout(format!(
                "ProgressBar radius must be >= 0, got {radius}."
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

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("ProgressBar width must be > 0, got {width}.")).into(),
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
                MfltkError::Layout(format!("ProgressBar height must be > 0, got {height}.")).into(),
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
