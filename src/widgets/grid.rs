use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::flex::PaddingEdges;
use crate::widgets::{
    request_widget_redraw, ChildElement, ContainerFrame, ContainerNode, LayoutConstraints,
};
use fltk::enums::FrameType;
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

pub struct GridNode {
    pub container_id: u64,
    pub widget_id: String,
    pub columns: usize,
    pub column_weights: Option<Vec<f32>>,
    pub row_gap: i32,
    pub col_gap: i32,
    pub padding: PaddingEdges,
    pub surface_is_card: bool,
    pub fltk_group: fltk::group::Group,
    pub lifecycle: Rc<WindowLifecycle>,
    pub parent: ContainerFrame,
    pub self_constraints: Rc<RefCell<LayoutConstraints>>,
    pub children: Vec<ChildElement>,
    pub entered: bool,
}

struct PlacedGridCell {
    child: ChildElement,
    row: usize,
    col_start: usize,
    col_span: usize,
}

fn pack_grid_rows(children: &[ChildElement], cols: usize) -> (Vec<PlacedGridCell>, usize) {
    let mut placed = Vec::with_capacity(children.len());
    let mut cur_row = 0usize;
    let mut cur_col = 0usize;

    for child in children {
        let span = child.constraints().borrow().col_span.clamp(1, cols);
        if cur_col + span > cols && cur_col > 0 {
            cur_row += 1;
            cur_col = 0;
        }
        placed.push(PlacedGridCell {
            child: child.clone(),
            row: cur_row,
            col_start: cur_col,
            col_span: span,
        });
        cur_col += span;
        if cur_col >= cols {
            cur_row += 1;
            cur_col = 0;
        }
    }
    let num_rows = if placed.is_empty() {
        0
    } else if cur_col == 0 {
        cur_row
    } else {
        cur_row + 1
    };
    (placed, num_rows)
}

impl GridNode {
    pub fn sync_intrinsic_size(this: &Rc<RefCell<Self>>) {
        let (cols, row_gap, col_gap, padding, children, self_constraints) = {
            let borrow = this.borrow();
            (
                borrow.columns.max(1),
                borrow.row_gap,
                borrow.col_gap,
                borrow.padding,
                borrow.children.clone(),
                Rc::clone(&borrow.self_constraints),
            )
        };

        let visible: Vec<ChildElement> = children
            .into_iter()
            .filter(|ch| ch.constraints().borrow().visible)
            .collect();

        if visible.is_empty() {
            let mut sc = self_constraints.borrow_mut();
            sc.intrinsic_width = (padding.left + padding.right + 24).max(24);
            sc.intrinsic_height = (padding.top + padding.bottom + 24).max(24);
            return;
        }

        let (placed, num_rows) = pack_grid_rows(&visible, cols);
        let mut row_heights = vec![0i32; num_rows];
        let mut max_col_w = 0i32;

        for cell in &placed {
            let c = cell.child.constraints().borrow();
            row_heights[cell.row] = row_heights[cell.row].max(c.effective_height());
            let unit_w = c.effective_width() / (cell.col_span as i32).max(1);
            max_col_w = max_col_w.max(unit_w);
        }

        let total_h: i32 = row_heights.iter().sum();
        let total_row_gaps = if num_rows > 1 {
            row_gap * ((num_rows as i32) - 1)
        } else {
            0
        };
        let total_col_gaps = if cols > 1 {
            col_gap * ((cols as i32) - 1)
        } else {
            0
        };

        let mut sc = self_constraints.borrow_mut();
        sc.intrinsic_width =
            (padding.left + padding.right + max_col_w * (cols as i32) + total_col_gaps).max(24);
        sc.intrinsic_height = (padding.top + padding.bottom + total_h + total_row_gaps).max(24);
    }

    pub fn add_child(this: &Rc<RefCell<Self>>, child: ChildElement) -> MfltkResult<()> {
        let mut fltk_group = {
            let mut borrow = this.borrow_mut();
            if borrow.lifecycle.is_closed() || borrow.fltk_group.was_deleted() {
                return Err(MfltkError::Lifecycle(
                    "Cannot add child widget to a destroyed Grid container.".to_string(),
                ));
            }
            let grp = borrow.fltk_group.clone();
            borrow.children.push(child.clone());
            grp
        };
        let fltk_child = child.fltk_widget();
        fltk_group.add(&fltk_child);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        Self::sync_intrinsic_size(this);
        Ok(())
    }

    pub fn notify_relayout(this: &Rc<RefCell<Self>>) {
        Self::sync_intrinsic_size(this);
        let (parent, closed) = {
            let borrow = this.borrow();
            (
                borrow.parent.clone(),
                borrow.lifecycle.is_closed() || borrow.fltk_group.was_deleted(),
            )
        };
        if !closed {
            parent.request_relayout();
        }
    }

    pub fn layout_in_rect(this: &Rc<RefCell<Self>>, x: i32, y: i32, w: i32, h: i32) {
        let (
            cols,
            col_weights,
            row_gap,
            col_gap,
            padding,
            mut fltk_group,
            children,
            fill_self,
            is_closed,
        ) = {
            let borrow = this.borrow();
            let fill_self = borrow.self_constraints.borrow().fill_main;
            (
                borrow.columns.max(1),
                borrow.column_weights.clone(),
                borrow.row_gap,
                borrow.col_gap,
                borrow.padding,
                borrow.fltk_group.clone(),
                borrow.children.clone(),
                fill_self,
                borrow.lifecycle.is_closed() || borrow.fltk_group.was_deleted(),
            )
        };
        if is_closed || w <= 0 || h <= 0 {
            return;
        }

        fltk_group.resize(x, y, w, h);

        let mut visible: Vec<ChildElement> = Vec::with_capacity(children.len());
        for child in &children {
            let is_vis = child.constraints().borrow().visible;
            child.set_native_visible(is_vis);
            if is_vis {
                visible.push(child.clone());
            }
        }
        if visible.is_empty() {
            return;
        }

        let content_x = x + padding.left;
        let content_y = y + padding.top;
        let content_w = (w - padding.left - padding.right).max(0);
        let content_h = (h - padding.top - padding.bottom).max(0);

        let total_col_gaps = if cols > 1 {
            col_gap * ((cols as i32) - 1)
        } else {
            0
        };
        let avail_cols_w = (content_w - total_col_gaps).max(0);

        let mut col_widths = vec![0i32; cols];
        if let Some(weights) = col_weights.filter(|cw| cw.len() == cols) {
            let sum_w: f32 = weights.iter().map(|v| v.max(0.01)).sum();
            let mut used = 0i32;
            for c_idx in 0..cols {
                if c_idx + 1 == cols {
                    col_widths[c_idx] = (avail_cols_w - used).max(1);
                } else {
                    let cw =
                        ((avail_cols_w as f32) * (weights[c_idx].max(0.01) / sum_w)).round() as i32;
                    col_widths[c_idx] = cw.max(1);
                    used += col_widths[c_idx];
                }
            }
        } else {
            let each = avail_cols_w / (cols as i32);
            for (c_idx, cw_slot) in col_widths.iter_mut().enumerate().take(cols) {
                *cw_slot = if c_idx + 1 == cols {
                    (avail_cols_w - each * (c_idx as i32)).max(0)
                } else {
                    each.max(0)
                };
            }
        }

        let mut col_x_offsets = vec![content_x; cols];
        let mut running_x = content_x;
        for (xo, &cw) in col_x_offsets.iter_mut().zip(col_widths.iter()) {
            *xo = running_x;
            running_x += cw + col_gap;
        }

        let (placed, num_rows) = pack_grid_rows(&visible, cols);
        if num_rows == 0 {
            return;
        }
        let total_row_gaps = if num_rows > 1 {
            row_gap * ((num_rows as i32) - 1)
        } else {
            0
        };

        let mut row_heights = vec![24i32; num_rows];
        let mut row_wants_fill = vec![false; num_rows];
        for cell in &placed {
            let span_end = (cell.col_start + cell.col_span).min(cols);
            let span_cols_w: i32 = col_widths[cell.col_start..span_end].iter().sum();
            let span_gaps_w = col_gap * (((span_end - cell.col_start) as i32) - 1).max(0);
            let cell_w = (span_cols_w + span_gaps_w).max(1);

            let c = cell.child.constraints().borrow();
            row_heights[cell.row] = row_heights[cell.row].max(c.effective_height_for_width(cell_w));
            if c.fill_main && c.explicit_height.is_none() {
                row_wants_fill[cell.row] = true;
            }
        }

        let natural_sum: i32 = row_heights.iter().sum();
        let flex_row_indices: Vec<usize> = row_wants_fill
            .iter()
            .enumerate()
            .filter_map(|(i, &f)| if f { Some(i) } else { None })
            .collect();

        let slack = (content_h - natural_sum - total_row_gaps).max(0);
        if slack > 0 {
            if !flex_row_indices.is_empty() {
                let add_each = slack / (flex_row_indices.len() as i32);
                for &idx in &flex_row_indices {
                    row_heights[idx] += add_each;
                }
            } else if fill_self {
                let add_each = slack / (num_rows as i32);
                for rh in &mut row_heights {
                    *rh += add_each;
                }
            }
        }

        let mut row_y_offsets = vec![content_y; num_rows];
        let mut running_y = content_y;
        for r_idx in 0..num_rows {
            row_y_offsets[r_idx] = running_y;
            running_y += row_heights[r_idx] + row_gap;
        }

        for cell in &placed {
            let cx = col_x_offsets[cell.col_start];
            let cy = row_y_offsets[cell.row];
            let rh = row_heights[cell.row];
            let span_end = (cell.col_start + cell.col_span).min(cols);
            let span_cols_w: i32 = col_widths[cell.col_start..span_end].iter().sum();
            let span_gaps_w = col_gap * (((span_end - cell.col_start) as i32) - 1).max(0);
            let cell_w = (span_cols_w + span_gaps_w).max(0);

            let (target_w, target_h) = {
                let c = cell.child.constraints().borrow();
                let tw = c.clamp_width(c.explicit_width.unwrap_or(cell_w)).min(cell_w.max(1));
                let th = c.clamp_height(c.explicit_height.unwrap_or(rh)).min(rh.max(1));
                (tw.max(0), th.max(0))
            };
            cell.child.apply_rect(cx, cy, target_w, target_h);
        }
    }

    pub fn clear_children(this: &Rc<RefCell<Self>>) -> MfltkResult<()> {
        let mut fltk_group = {
            let mut borrow = this.borrow_mut();
            if borrow.entered {
                return Err(MfltkError::Layout(
                    "Cannot call clear() while this Grid context is active.".to_string(),
                ));
            }
            borrow.children.clear();
            borrow.fltk_group.clone()
        };
        if !fltk_group.was_deleted() {
            fltk_group.clear();
            request_widget_redraw(&fltk_group.as_base_widget());
        }
        Self::notify_relayout(this);
        Ok(())
    }
}

struct GridContainerHandle(Rc<RefCell<GridNode>>);

impl ContainerNode for GridContainerHandle {
    fn container_id(&self) -> u64 {
        self.0.borrow().container_id
    }

    fn lifecycle(&self) -> Rc<WindowLifecycle> {
        Rc::clone(&self.0.borrow().lifecycle)
    }

    fn surface_is_card(&self) -> bool {
        self.0.borrow().surface_is_card
    }

    fn fltk_widget(&self) -> fltk::widget::Widget {
        self.0.borrow().fltk_group.as_base_widget()
    }

    fn layout_in_rect(&self, x: i32, y: i32, w: i32, h: i32) {
        GridNode::layout_in_rect(&self.0, x, y, w, h);
    }

    fn add_child(&self, child: ChildElement) -> MfltkResult<()> {
        GridNode::add_child(&self.0, child)
    }

    fn request_relayout(&self) {
        GridNode::notify_relayout(&self.0);
    }
}

/// Declarative multi-column 2D layout container.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Grid {
    node: Rc<RefCell<GridNode>>,
}

impl Grid {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        let borrow = self.node.borrow();
        if borrow.lifecycle.is_closed() || borrow.fltk_group.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Grid '{}' belongs to a closed window or has been destroyed.",
                borrow.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Grid {
    #[new]
    #[pyo3(signature = (columns=2, gap=12, row_gap=None, col_gap=None, padding=None, fill=false, width=None, height=None, column_weights=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        columns: i32,
        gap: i32,
        row_gap: Option<i32>,
        col_gap: Option<i32>,
        padding: Option<&Bound<'_, PyAny>>,
        fill: bool,
        width: Option<i32>,
        height: Option<i32>,
        column_weights: Option<Vec<f32>>,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;

        if columns <= 0 {
            return Err(MfltkError::Layout(format!(
                "Grid columns must be >= 1, got {columns}."
            ))
            .into());
        }
        if let Some(ref cw) = column_weights {
            if cw.len() != (columns as usize) || cw.iter().any(|w| !w.is_finite() || *w <= 0.0) {
                return Err(MfltkError::Layout(format!(
                    "Grid column_weights must have length {columns} with positive finite weights."
                ))
                .into());
            }
        }
        let rg = row_gap.unwrap_or(gap);
        let cg = col_gap.unwrap_or(gap);
        if gap < 0 || rg < 0 || cg < 0 {
            return Err(MfltkError::Layout(
                "Grid gap, row_gap, and col_gap must be >= 0.".to_string(),
            )
            .into());
        }
        let pad_edges = PaddingEdges::extract_py(padding)?;
        if let Some(w) = width {
            if w <= 0 {
                return Err(MfltkError::Layout(format!("Grid width must be > 0, got {w}.")).into());
            }
        }
        if let Some(h) = height {
            if h <= 0 {
                return Err(
                    MfltkError::Layout(format!("Grid height must be > 0, got {h}.")).into(),
                );
            }
        }

        let (container_id, widget_id) = runtime::next_entity_id("grid")?;
        let lifecycle = parent.lifecycle();
        let surface_is_card = parent.surface_is_card();

        let mut fltk_group = fltk::group::Group::default_fill();
        fltk_group.set_frame(FrameType::NoBox);
        fltk_group.make_resizable(false);
        fltk_group.set_clip_children(true);
        fltk_group.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let self_constraints = Rc::new(RefCell::new(
            LayoutConstraints::new(width.unwrap_or(160), height.unwrap_or(64), fill, true)
                .with_explicit_size(width, height),
        ));

        let node = Rc::new(RefCell::new(GridNode {
            container_id,
            widget_id,
            columns: columns as usize,
            column_weights,
            row_gap: rg,
            col_gap: cg,
            padding: pad_edges,
            surface_is_card,
            fltk_group,
            lifecycle,
            parent: parent.clone(),
            self_constraints: Rc::clone(&self_constraints),
            children: Vec::new(),
            entered: false,
        }));

        let handle: Rc<dyn ContainerNode> = Rc::new(GridContainerHandle(Rc::clone(&node)));
        parent.add_child(ChildElement::Container {
            node: handle,
            constraints: self_constraints,
        })?;

        Ok(Self { node })
    }

    fn __enter__<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut node = this.node.borrow_mut();
            if node.entered {
                return Err(MfltkError::Layout(
                    "Grid context is already active on the container stack.".to_string(),
                )
                .into());
            }
            node.entered = true;
        }
        let handle: Rc<dyn ContainerNode> =
            Rc::new(GridContainerHandle(Rc::clone(&slf.borrow().node)));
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
            GridNode::notify_relayout(&self.node);
        }
        Ok(false)
    }

    pub fn column_weights<'py>(
        slf: Bound<'py, Self>,
        weights: Vec<f32>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let cols = this.node.borrow().columns;
            if weights.len() != cols || weights.iter().any(|w| !w.is_finite() || *w <= 0.0) {
                return Err(MfltkError::Layout(format!(
                    "Grid column_weights must have length {cols} with positive finite weights."
                ))
                .into());
            }
            this.node.borrow_mut().column_weights = Some(weights);
            GridNode::notify_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn clear<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            GridNode::clear_children(&this.node)?;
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
            GridNode::notify_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn columns<'py>(slf: Bound<'py, Self>, columns: i32) -> PyResult<Bound<'py, Self>> {
        if columns <= 0 {
            return Err(MfltkError::Layout(format!(
                "Grid columns must be >= 1, got {columns}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.node.borrow_mut().columns = columns as usize;
            GridNode::notify_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn gap<'py>(slf: Bound<'py, Self>, gap: i32) -> PyResult<Bound<'py, Self>> {
        if gap < 0 {
            return Err(MfltkError::Layout(format!(
                "Grid gap cannot be negative, got {gap}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut n = this.node.borrow_mut();
                n.row_gap = gap;
                n.col_gap = gap;
            }
            GridNode::notify_relayout(&this.node);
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
            GridNode::notify_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn fill<'py>(slf: Bound<'py, Self>, fill: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let rc = Rc::clone(&this.node.borrow().self_constraints);
            rc.borrow_mut().fill_main = fill;
            GridNode::notify_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(MfltkError::Layout(format!("Grid width must be > 0, got {width}.")).into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let rc = Rc::clone(&this.node.borrow().self_constraints);
            rc.borrow_mut().explicit_width = Some(width);
            GridNode::notify_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if height <= 0 {
            return Err(
                MfltkError::Layout(format!("Grid height must be > 0, got {height}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let rc = Rc::clone(&this.node.borrow().self_constraints);
            rc.borrow_mut().explicit_height = Some(height);
            GridNode::notify_relayout(&this.node);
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
        let b = self.node.borrow();
        format!("Grid(id={:?}, columns={})", b.widget_id, b.columns)
    }
}
