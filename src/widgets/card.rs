use crate::error::{MfltkError, MfltkResult};
use crate::runtime;
use crate::widgets::flex::{Flex, FlexAlign, FlexContainerHandle, FlexDirection, FlexJustify, FlexNode, PaddingEdges};
use crate::widgets::{ContainerFrame, ContainerNode};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

/// Elevated surface Card container styled via Design Tokens (`card`, `border`, `radius_medium`).
#[pyclass(module = "modernfltk", unsendable)]
pub struct Card {
    node: Rc<RefCell<FlexNode>>,
}

impl Card {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        let borrow = self.node.borrow();
        if borrow.lifecycle.is_closed() || borrow.fltk_group.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Card '{}' belongs to a closed window or has been destroyed.",
                borrow.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Card {
    #[new]
    #[pyo3(signature = (padding=None, gap=12, align="stretch", justify="start", fill=false, width=None, height=None, direction="column"))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        padding: Option<&Bound<'_, PyAny>>,
        gap: i32,
        align: &str,
        justify: &str,
        fill: bool,
        width: Option<i32>,
        height: Option<i32>,
        direction: &str,
    ) -> PyResult<Self> {
        let dir = match direction.trim() {
            "column" | "col" => FlexDirection::Column,
            "row" => FlexDirection::Row,
            other => {
                return Err(MfltkError::Layout(format!(
                    "Invalid Card direction '{other}': expected 'column' or 'row'."
                ))
                .into());
            }
        };
        let node = Flex::create_internal(dir, padding, gap, align, justify, fill, width, height, true)?;
        if padding.is_none() {
            node.borrow_mut().padding = PaddingEdges::uniform(20)?;
            FlexNode::sync_intrinsic_size(&node);
        }
        Ok(Self { node })
    }

    fn __enter__<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut node = this.node.borrow_mut();
            if node.entered {
                return Err(MfltkError::Layout(
                    "Card context is already active on the container stack.".to_string(),
                )
                .into());
            }
            node.entered = true;
        }
        let handle: Rc<dyn ContainerNode> =
            Rc::new(FlexContainerHandle(Rc::clone(&slf.borrow().node)));
        runtime::push_container(ContainerFrame::Generic(handle))?;
        Ok(slf)
    }

    #[pyo3(signature = (exc_type=None, _exc_value=None, _traceback=None))]
    fn __exit__(
        &self,
        exc_type: Option<&Bound<'_, PyAny>>,
        _exc_value: Option<&Bound<'_, PyAny>>,
        _traceback: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        let container_id = {
            let mut node = self.node.borrow_mut();
            node.entered = false;
            node.container_id
        };
        runtime::pop_expected_container(container_id)?;
        if exc_type.is_none() {
            FlexNode::notify_parent_or_self_relayout(&self.node);
        }
        Ok(false)
    }

    pub fn clear<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            FlexNode::clear_children(&this.node)?;
        }
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let rc = Rc::clone(&this.node.borrow().self_constraints);
            rc.borrow_mut().visible = visible;
            FlexNode::notify_parent_or_self_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn col_span<'py>(slf: Bound<'py, Self>, span: usize) -> PyResult<Bound<'py, Self>> {
        if span == 0 {
            return Err(MfltkError::Layout("col_span must be >= 1.".to_string()).into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let rc = Rc::clone(&this.node.borrow().self_constraints);
            rc.borrow_mut().col_span = span;
            FlexNode::notify_parent_or_self_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn flex<'py>(slf: Bound<'py, Self>, weight: f32) -> PyResult<Bound<'py, Self>> {
        if !weight.is_finite() || weight < 0.0 {
            return Err(MfltkError::Layout(format!(
                "Card flex weight must be finite and >= 0, got {weight}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let rc = Rc::clone(&this.node.borrow().self_constraints);
            {
                let mut c = rc.borrow_mut();
                c.flex_grow = weight;
                c.fill_main = weight > 0.0;
            }
            FlexNode::notify_parent_or_self_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn padding<'py>(
        slf: Bound<'py, Self>,
        value: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        let edges = PaddingEdges::extract_py(Some(value))?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.node.borrow_mut().padding = edges;
            FlexNode::notify_parent_or_self_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn gap<'py>(slf: Bound<'py, Self>, gap: i32) -> PyResult<Bound<'py, Self>> {
        if gap < 0 {
            return Err(MfltkError::Layout(format!(
                "Card gap cannot be negative, got {gap}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.node.borrow_mut().gap = gap;
            FlexNode::notify_parent_or_self_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn radius<'py>(slf: Bound<'py, Self>, radius: i32) -> PyResult<Bound<'py, Self>> {
        if radius < 0 {
            return Err(MfltkError::Layout(format!(
                "Card radius must be >= 0, got {radius}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut grp = {
                let mut n = this.node.borrow_mut();
                n.card_radius = Some(radius);
                n.fltk_group.clone()
            };
            grp.redraw();
        }
        Ok(slf)
    }

    pub fn align<'py>(slf: Bound<'py, Self>, align: &str) -> PyResult<Bound<'py, Self>> {
        let parsed = FlexAlign::parse(align)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.node.borrow_mut().align = parsed;
            FlexNode::notify_parent_or_self_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn justify<'py>(slf: Bound<'py, Self>, justify: &str) -> PyResult<Bound<'py, Self>> {
        let parsed = FlexJustify::parse(justify)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.node.borrow_mut().justify = parsed;
            FlexNode::notify_parent_or_self_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn fill<'py>(slf: Bound<'py, Self>, fill: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let constraints_rc = Rc::clone(&this.node.borrow().self_constraints);
            constraints_rc.borrow_mut().fill_main = fill;
            FlexNode::notify_parent_or_self_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(MfltkError::Layout(format!(
                "Card width must be > 0, got {width}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let constraints_rc = Rc::clone(&this.node.borrow().self_constraints);
            constraints_rc.borrow_mut().explicit_width = Some(width);
            FlexNode::notify_parent_or_self_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if height <= 0 {
            return Err(MfltkError::Layout(format!(
                "Card height must be > 0, got {height}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let constraints_rc = Rc::clone(&this.node.borrow().self_constraints);
            constraints_rc.borrow_mut().explicit_height = Some(height);
            FlexNode::notify_parent_or_self_relayout(&this.node);
        }
        Ok(slf)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let g = &self.node.borrow().fltk_group;
        Ok((g.x(), g.y(), g.w(), g.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.node.borrow().widget_id.clone())
    }

    fn __repr__(&self) -> String {
        format!("Card(id={:?})", self.node.borrow().widget_id)
    }
}
