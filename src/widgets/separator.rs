use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::{ChildElement, ContainerFrame, LayoutConstraints};
use fltk::draw;
use fltk::enums::FrameType;
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

/// 1px semantic divider line (`horizontal` or `vertical`) styled with the active `border` token.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Separator {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
}

impl Separator {
    fn create(vertical: bool) -> MfltkResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("separator")?;
        let lifecycle = parent.lifecycle();

        let (iw, ih) = if vertical { (1, 20) } else { (40, 1) };
        let mut fltk_widget = fltk::widget::Widget::default().with_size(iw, ih);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        fltk_widget.draw(move |w| {
            let palette = runtime::current_theme_unchecked();
            draw::draw_rect_fill(w.x(), w.y(), w.w(), w.h(), palette.border.to_fltk());
        });

        let mut constraints = LayoutConstraints::new(iw, ih, false, true);
        if vertical {
            constraints.explicit_width = Some(1);
        } else {
            constraints.explicit_height = Some(1);
        }
        let constraints = Rc::new(RefCell::new(constraints));

        parent.add_child(ChildElement::leaf(
            fltk_widget.clone(),
            constraints,
        ))?;

        Ok(Self {
            widget_id,
            fltk_widget,
            lifecycle,
        })
    }

    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Separator '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Separator {
    #[new]
    #[pyo3(signature = (orientation="horizontal"))]
    pub fn new(orientation: &str) -> PyResult<Self> {
        let vertical = match orientation.trim() {
            "horizontal" | "h" => false,
            "vertical" | "v" => true,
            other => {
                return Err(MfltkError::Layout(format!(
                    "Invalid Separator orientation '{other}': expected 'horizontal' or 'vertical'."
                ))
                .into());
            }
        };
        Ok(Self::create(vertical)?)
    }

    #[staticmethod]
    pub fn horizontal() -> PyResult<Self> {
        Ok(Self::create(false)?)
    }

    #[staticmethod]
    pub fn vertical() -> PyResult<Self> {
        Ok(Self::create(true)?)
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

/// Flexible or fixed-size invisible layout spacer.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Spacer {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
}

impl Spacer {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Spacer '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Spacer {
    #[new]
    #[pyo3(signature = (size=None))]
    pub fn new(size: Option<i32>) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if let Some(sz) = size {
            if sz < 0 {
                return Err(MfltkError::Layout(format!(
                    "Spacer size must be >= 0, got {sz}."
                ))
                .into());
            }
        }
        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("spacer")?;
        let lifecycle = parent.lifecycle();

        let dim = size.unwrap_or(1).max(1);
        let mut fltk_widget = fltk::widget::Widget::default().with_size(dim, dim);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk_widget.draw(|_w| {});
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let constraints = Rc::new(RefCell::new(
            LayoutConstraints::new(dim, dim, size.is_none(), false).with_explicit_size(size, size),
        ));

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
        })
    }

    pub fn size<'py>(slf: Bound<'py, Self>, size: i32) -> PyResult<Bound<'py, Self>> {
        if size < 0 {
            return Err(MfltkError::Layout(format!(
                "Spacer size must be >= 0, got {size}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut c = this.constraints.borrow_mut();
            c.explicit_width = Some(size);
            c.explicit_height = Some(size);
            c.fill_main = false;
            drop(c);
            this.parent.request_relayout();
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
