use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::{
    request_widget_redraw, ChildElement, ContainerFrame, ContainerNode, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::enums::{Cursor, Event as FltkEvent, FrameType};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

const DIVIDER_SIZE: i32 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplitDirection {
    Horizontal,
    Vertical,
}

impl SplitDirection {
    fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim() {
            "horizontal" | "row" | "h" => Ok(Self::Horizontal),
            "vertical" | "column" | "v" => Ok(Self::Vertical),
            other => Err(MfltkError::Layout(format!(
                "Invalid SplitPane direction '{other}': expected 'horizontal' or 'vertical'."
            ))),
        }
    }
}

pub struct SplitNode {
    pub container_id: u64,
    pub widget_id: String,
    pub direction: SplitDirection,
    pub ratio: f64,
    pub default_ratio: f64,
    pub saved_uncollapsed_ratio: f64,
    pub collapsible: bool,
    pub collapsed_side: Option<u8>,
    pub min_pane_size: i32,
    pub hovered: bool,
    pub dragging: bool,
    pub surface_is_card: bool,
    pub outer_group: fltk::group::Group,
    pub divider: fltk::widget::Widget,
    pub lifecycle: Rc<WindowLifecycle>,
    pub parent: ContainerFrame,
    pub self_constraints: Rc<RefCell<LayoutConstraints>>,
    pub children: Vec<ChildElement>,
    pub on_change: Option<Py<PyAny>>,
    pub entered: bool,
}

impl SplitNode {
    pub fn add_child(this: &Rc<RefCell<Self>>, child: ChildElement) -> MfltkResult<()> {
        let mut outer = {
            let mut borrow = this.borrow_mut();
            if borrow.lifecycle.is_closed() || borrow.outer_group.was_deleted() {
                return Err(MfltkError::Lifecycle(
                    "Cannot add child to a destroyed SplitPane.".to_string(),
                ));
            }
            if borrow.children.len() >= 2 {
                return Err(MfltkError::Layout(
                    "SplitPane accepts at most 2 direct child panes (e.g. two Card/Flex/Scroll containers)."
                        .to_string(),
                ));
            }
            let grp = borrow.outer_group.clone();
            borrow.children.push(child.clone());
            grp
        };
        let fltk_child = child.fltk_widget();
        outer.add(&fltk_child);
        // Ensure divider stays on top in event/draw order.
        let div = this.borrow().divider.clone();
        outer.add(&div);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        Ok(())
    }

    pub fn apply_current_split(this: &Rc<RefCell<Self>>) {
        let rect = {
            let b = this.borrow();
            (
                b.outer_group.x(),
                b.outer_group.y(),
                b.outer_group.w(),
                b.outer_group.h(),
            )
        };
        Self::layout_in_rect(this, rect.0, rect.1, rect.2, rect.3);
    }

    pub fn layout_in_rect(this: &Rc<RefCell<Self>>, x: i32, y: i32, w: i32, h: i32) {
        let (direction, ratio, collapsed_side, min_pane, mut outer, mut div, children, is_closed) =
        {
            let borrow = this.borrow();
            (
                borrow.direction,
                borrow.ratio,
                borrow.collapsed_side,
                borrow.min_pane_size,
                borrow.outer_group.clone(),
                borrow.divider.clone(),
                borrow.children.clone(),
                borrow.lifecycle.is_closed() || borrow.outer_group.was_deleted(),
            )
        };
        if is_closed || w <= 0 || h <= 0 {
            return;
        }
        outer.resize(x, y, w, h);

        if children.is_empty() {
            div.hide();
            return;
        }
        if children.len() == 1 {
            div.hide();
            children[0].set_native_visible(true);
            children[0].apply_rect(x, y, w, h);
            return;
        }

        div.show();
        match direction {
            SplitDirection::Horizontal => {
                let avail = (w - DIVIDER_SIZE).max(2);
                match collapsed_side {
                    Some(0) => {
                        children[0].set_native_visible(false);
                        children[1].set_native_visible(true);
                        div.resize(x, y, DIVIDER_SIZE, h);
                        children[1].apply_rect(x + DIVIDER_SIZE, y, avail, h);
                    }
                    Some(_) => {
                        children[0].set_native_visible(true);
                        children[1].set_native_visible(false);
                        children[0].apply_rect(x, y, avail, h);
                        div.resize(x + avail, y, DIVIDER_SIZE, h);
                    }
                    None => {
                        children[0].set_native_visible(true);
                        children[1].set_native_visible(true);
                        let eff_min = min_pane.min(avail / 2);
                        let first_w = (((avail as f64) * ratio).round() as i32)
                            .clamp(eff_min, (avail - eff_min).max(eff_min));
                        let second_w = (avail - first_w).max(0);
                        children[0].apply_rect(x, y, first_w, h);
                        div.resize(x + first_w, y, DIVIDER_SIZE, h);
                        children[1].apply_rect(x + first_w + DIVIDER_SIZE, y, second_w, h);
                    }
                }
            }
            SplitDirection::Vertical => {
                let avail = (h - DIVIDER_SIZE).max(2);
                match collapsed_side {
                    Some(0) => {
                        children[0].set_native_visible(false);
                        children[1].set_native_visible(true);
                        div.resize(x, y, w, DIVIDER_SIZE);
                        children[1].apply_rect(x, y + DIVIDER_SIZE, w, avail);
                    }
                    Some(_) => {
                        children[0].set_native_visible(true);
                        children[1].set_native_visible(false);
                        children[0].apply_rect(x, y, w, avail);
                        div.resize(x, y + avail, w, DIVIDER_SIZE);
                    }
                    None => {
                        children[0].set_native_visible(true);
                        children[1].set_native_visible(true);
                        let eff_min = min_pane.min(avail / 2);
                        let first_h = (((avail as f64) * ratio).round() as i32)
                            .clamp(eff_min, (avail - eff_min).max(eff_min));
                        let second_h = (avail - first_h).max(0);
                        children[0].apply_rect(x, y, w, first_h);
                        div.resize(x, y + first_h, w, DIVIDER_SIZE);
                        children[1].apply_rect(x, y + first_h + DIVIDER_SIZE, w, second_h);
                    }
                }
            }
        }
        request_widget_redraw(&outer.as_base_widget());
    }
}

struct SplitContainerHandle(Rc<RefCell<SplitNode>>);

impl ContainerNode for SplitContainerHandle {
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
        self.0.borrow().outer_group.as_base_widget()
    }

    fn layout_in_rect(&self, x: i32, y: i32, w: i32, h: i32) {
        SplitNode::layout_in_rect(&self.0, x, y, w, h);
    }

    fn add_child(&self, child: ChildElement) -> MfltkResult<()> {
        SplitNode::add_child(&self.0, child)
    }

    fn request_relayout(&self) {
        let (parent, closed) = {
            let b = self.0.borrow();
            (
                b.parent.clone(),
                b.lifecycle.is_closed() || b.outer_group.was_deleted(),
            )
        };
        if !closed {
            SplitNode::apply_current_split(&self.0);
            parent.request_relayout();
        }
    }
}

/// Interactive draggable two-pane split layout (`horizontal` left/right or `vertical` top/bottom).
#[pyclass(module = "modernfltk", unsendable)]
pub struct SplitPane {
    node: Rc<RefCell<SplitNode>>,
}

impl SplitPane {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        let b = self.node.borrow();
        if b.lifecycle.is_closed() || b.outer_group.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "SplitPane '{}' belongs to a closed window or has been destroyed.",
                b.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl SplitPane {
    #[new]
    #[pyo3(signature = (direction="horizontal", ratio=0.35, min_pane_size=80, fill=true, width=None, height=None, collapsible=false))]
    pub fn new(
        direction: &str,
        ratio: f64,
        min_pane_size: i32,
        fill: bool,
        width: Option<i32>,
        height: Option<i32>,
        collapsible: bool,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parsed_dir = SplitDirection::parse(direction)?;
        if !ratio.is_finite() || !(0.05..=0.95).contains(&ratio) {
            return Err(MfltkError::Layout(format!(
                "SplitPane ratio must be between 0.05 and 0.95, got {ratio}."
            ))
            .into());
        }
        if min_pane_size < 20 {
            return Err(MfltkError::Layout(format!(
                "SplitPane min_pane_size must be >= 20, got {min_pane_size}."
            ))
            .into());
        }

        let parent = runtime::current_container()?;
        let (container_id, widget_id) = runtime::next_entity_id("split-pane")?;
        let lifecycle = parent.lifecycle();
        let surface_is_card = parent.surface_is_card();

        let mut outer_group = fltk::group::Group::default_fill();
        outer_group.set_frame(FrameType::NoBox);
        outer_group.make_resizable(false);
        outer_group.set_clip_children(true);
        outer_group.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut divider = fltk::widget::Widget::default().with_size(DIVIDER_SIZE, DIVIDER_SIZE);
        divider.set_frame(FrameType::NoBox);
        outer_group.add(&divider);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let self_constraints = Rc::new(RefCell::new(
            LayoutConstraints::new(width.unwrap_or(320), height.unwrap_or(220), fill, true)
                .with_explicit_size(width, height),
        ));

        let node = Rc::new(RefCell::new(SplitNode {
            container_id,
            widget_id,
            direction: parsed_dir,
            ratio,
            default_ratio: ratio,
            saved_uncollapsed_ratio: ratio,
            collapsible,
            collapsed_side: None,
            min_pane_size,
            hovered: false,
            dragging: false,
            surface_is_card,
            outer_group,
            divider: divider.clone(),
            lifecycle: Rc::clone(&lifecycle),
            parent: parent.clone(),
            self_constraints: Rc::clone(&self_constraints),
            children: Vec::new(),
            on_change: None,
            entered: false,
        }));

        let node_for_draw = Rc::clone(&node);
        divider.draw(move |d| {
            let palette = runtime::current_theme_unchecked();
            let (dir, active, is_card) = {
                let n = node_for_draw.borrow();
                (n.direction, n.hovered || n.dragging, n.surface_is_card)
            };
            let bg = if is_card {
                palette.card
            } else {
                palette.background
            };
            primitives::clear_surface(d.x(), d.y(), d.w(), d.h(), bg);
            let bar_col = if active {
                palette.primary
            } else {
                palette.border
            };
            let grip_col = if active {
                palette.primary
            } else {
                palette.muted_foreground
            };
            match dir {
                SplitDirection::Horizontal => {
                    let bx = d.x() + (d.w() - 2) / 2;
                    fltk::draw::draw_rect_fill(bx, d.y(), 2, d.h(), bar_col.to_fltk());
                    if d.h() >= 36 {
                        let gh = 22;
                        let gy = d.y() + (d.h() - gh) / 2;
                        primitives::draw_rounded_box(
                            d.x() + (d.w() - 4) / 2,
                            gy,
                            4,
                            gh,
                            2,
                            grip_col,
                            None,
                        );
                    }
                }
                SplitDirection::Vertical => {
                    let by = d.y() + (d.h() - 2) / 2;
                    fltk::draw::draw_rect_fill(d.x(), by, d.w(), 2, bar_col.to_fltk());
                    if d.w() >= 36 {
                        let gw = 22;
                        let gx = d.x() + (d.w() - gw) / 2;
                        primitives::draw_rounded_box(
                            gx,
                            d.y() + (d.h() - 4) / 2,
                            gw,
                            4,
                            2,
                            grip_col,
                            None,
                        );
                    }
                }
            }
        });

        let node_for_handle = Rc::clone(&node);
        let lifecycle_for_handle = Rc::clone(&lifecycle);
        divider.handle(move |d, ev| {
            if lifecycle_for_handle.is_closed() {
                return false;
            }
            let cursor_for_dir = match node_for_handle.borrow().direction {
                SplitDirection::Horizontal => Cursor::WE,
                SplitDirection::Vertical => Cursor::NS,
            };
            match ev {
                FltkEvent::Enter => {
                    node_for_handle.borrow_mut().hovered = true;
                    if let Some(mut win) = d.window() {
                        win.set_cursor(cursor_for_dir);
                    }
                    d.redraw();
                    true
                }
                FltkEvent::Leave => {
                    if !node_for_handle.borrow().dragging {
                        node_for_handle.borrow_mut().hovered = false;
                        if let Some(mut win) = d.window() {
                            win.set_cursor(Cursor::Default);
                        }
                        d.redraw();
                    }
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    if runtime::ev_clicks() {
                        // Double-click splitter bar: expand if collapsed, else reset to default_ratio!
                        let maybe_cb = {
                            let mut n = node_for_handle.borrow_mut();
                            n.dragging = false;
                            let target_r = if n.collapsed_side.take().is_some() {
                                n.saved_uncollapsed_ratio
                            } else {
                                n.default_ratio
                            };
                            n.ratio = target_r;
                            n.saved_uncollapsed_ratio = target_r;
                            Python::with_gil(|py| {
                                n.on_change
                                    .as_ref()
                                    .map(|cb| (cb.clone_ref(py), n.widget_id.clone(), target_r))
                            })
                        };
                        SplitNode::apply_current_split(&node_for_handle);
                        if let Some((cb, wid, r)) = maybe_cb {
                            let ev_obj =
                                Event::new(wid, "change", Some(mx), Some(my)).with_float(r);
                            runtime::dispatch_event(&cb, ev_obj);
                        }
                        return true;
                    }
                    node_for_handle.borrow_mut().dragging = true;
                    d.redraw();
                    true
                }
                FltkEvent::Drag => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let maybe_cb = {
                        let mut n = node_for_handle.borrow_mut();
                        if !n.dragging {
                            return false;
                        }
                        let (rx, ry, rw, rh) = (
                            n.outer_group.x(),
                            n.outer_group.y(),
                            n.outer_group.w(),
                            n.outer_group.h(),
                        );
                        let (rel, total) = match n.direction {
                            SplitDirection::Horizontal => (mx - rx, rw.max(1)),
                            SplitDirection::Vertical => (my - ry, rh.max(1)),
                        };
                        let reported_ratio = if n.collapsible && rel <= 26 {
                            n.collapsed_side = Some(0);
                            0.0
                        } else if n.collapsible && rel >= total - 26 {
                            n.collapsed_side = Some(1);
                            1.0
                        } else {
                            n.collapsed_side = None;
                            let new_ratio = (rel as f64 / (total as f64)).clamp(0.08, 0.92);
                            n.ratio = new_ratio;
                            n.saved_uncollapsed_ratio = new_ratio;
                            new_ratio
                        };
                        Python::with_gil(|py| {
                            n.on_change.as_ref().map(|cb| {
                                (cb.clone_ref(py), n.widget_id.clone(), reported_ratio)
                            })
                        })
                    };
                    SplitNode::apply_current_split(&node_for_handle);
                    if let Some((cb, wid, r)) = maybe_cb {
                        let ev_obj = Event::new(wid, "change", Some(mx), Some(my)).with_float(r);
                        runtime::dispatch_event(&cb, ev_obj);
                    }
                    true
                }
                FltkEvent::Released => {
                    {
                        let mut n = node_for_handle.borrow_mut();
                        n.dragging = false;
                        n.hovered = false;
                    }
                    if let Some(mut win) = d.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    d.redraw();
                    true
                }
                _ => false,
            }
        });

        let node_for_cleanup = Rc::clone(&node);
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if let Ok(mut n) = node_for_cleanup.try_borrow_mut() {
                n.on_change = None;
            }
        })?;

        let handle: Rc<dyn ContainerNode> = Rc::new(SplitContainerHandle(Rc::clone(&node)));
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
                    "SplitPane context is already active.".to_string(),
                )
                .into());
            }
            node.entered = true;
        }
        let handle: Rc<dyn ContainerNode> =
            Rc::new(SplitContainerHandle(Rc::clone(&slf.borrow().node)));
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
            let mut n = self.node.borrow_mut();
            n.entered = false;
            n.container_id
        };
        runtime::pop_expected_container(container_id)?;
        if exc_type.is_none() {
            let parent = self.node.borrow().parent.clone();
            parent.request_relayout();
        }
        Ok(false)
    }

    #[getter]
    pub fn ratio(&self) -> PyResult<f64> {
        self.ensure_alive()?;
        let n = self.node.borrow();
        Ok(match n.collapsed_side {
            Some(0) => 0.0,
            Some(_) => 1.0,
            None => n.ratio,
        })
    }

    pub fn set_ratio<'py>(slf: Bound<'py, Self>, ratio: f64) -> PyResult<Bound<'py, Self>> {
        if !ratio.is_finite() || !(0.05..=0.95).contains(&ratio) {
            return Err(MfltkError::Layout(format!(
                "SplitPane ratio must be between 0.05 and 0.95, got {ratio}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut n = this.node.borrow_mut();
                n.collapsed_side = None;
                n.ratio = ratio;
                n.saved_uncollapsed_ratio = ratio;
            }
            SplitNode::apply_current_split(&this.node);
        }
        Ok(slf)
    }

    #[pyo3(signature = (enabled=true))]
    pub fn collapsible<'py>(slf: Bound<'py, Self>, enabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.node.borrow_mut().collapsible = enabled;
        }
        Ok(slf)
    }

    #[pyo3(signature = (side="first"))]
    pub fn collapse<'py>(slf: Bound<'py, Self>, side: &str) -> PyResult<Bound<'py, Self>> {
        let side_idx = match side.trim().to_ascii_lowercase().as_str() {
            "first" | "left" | "top" | "0" => 0u8,
            "second" | "right" | "bottom" | "1" => 1u8,
            other => {
                return Err(MfltkError::Layout(format!(
                    "Invalid SplitPane.collapse side '{other}': expected 'first' or 'second'."
                ))
                .into());
            }
        };
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut n = this.node.borrow_mut();
                if n.collapsed_side.is_none() {
                    n.saved_uncollapsed_ratio = n.ratio;
                }
                n.collapsed_side = Some(side_idx);
            }
            SplitNode::apply_current_split(&this.node);
        }
        Ok(slf)
    }

    pub fn expand<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut n = this.node.borrow_mut();
                if n.collapsed_side.take().is_some() {
                    n.ratio = n.saved_uncollapsed_ratio;
                }
            }
            SplitNode::apply_current_split(&this.node);
        }
        Ok(slf)
    }

    pub fn reset<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut n = this.node.borrow_mut();
                n.collapsed_side = None;
                let def_r = n.default_ratio;
                n.ratio = def_r;
                n.saved_uncollapsed_ratio = def_r;
            }
            SplitNode::apply_current_split(&this.node);
        }
        Ok(slf)
    }

    #[getter]
    pub fn is_collapsed(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.node.borrow().collapsed_side.is_some())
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
                    "SplitPane.on_change expects a callable accepting an Event parameter."
                        .to_string(),
                )
                .into());
            }
            this.node.borrow_mut().on_change = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let g = &self.node.borrow().outer_group;
        Ok((g.x(), g.y(), g.w(), g.h()))
    }

    #[getter]
    pub fn divider_bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let d = &self.node.borrow().divider;
        Ok((d.x(), d.y(), d.w(), d.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.node.borrow().widget_id.clone())
    }
}
