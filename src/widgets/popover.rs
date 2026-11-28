use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::flex::PaddingEdges;
use crate::widgets::overlay::compute_overlay_rect;
use crate::widgets::{ChildElement, ContainerFrame, ContainerNode};
use fltk::enums::FrameType;
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

pub struct PopoverNode {
    pub container_id: u64,
    pub widget_id: String,
    pub width: i32,
    pub explicit_height: Option<i32>,
    pub padding: PaddingEdges,
    pub gap: i32,
    pub is_open: bool,
    pub last_rect: Option<(i32, i32, i32, i32)>,
    pub panel_group: fltk::group::Group,
    pub lifecycle: Rc<WindowLifecycle>,
    pub children: Vec<ChildElement>,
    pub entered: bool,
}

impl PopoverNode {
    pub fn compute_natural_height(&self) -> i32 {
        if let Some(eh) = self.explicit_height {
            return eh;
        }
        let inner_w = (self.width - self.padding.left - self.padding.right).max(1);
        let mut vis_count = 0usize;
        let mut sum_h = 0i32;
        for ch in &self.children {
            let c = ch.constraints().borrow();
            if !c.visible {
                continue;
            }
            let cw = c.explicit_width.unwrap_or(inner_w).min(inner_w).max(1);
            sum_h += c.effective_height_for_width(cw);
            vis_count += 1;
        }
        let gaps = if vis_count > 1 {
            self.gap * ((vis_count as i32) - 1)
        } else {
            0
        };
        (self.padding.top + sum_h + gaps + self.padding.bottom).max(48)
    }

    pub fn layout_panel(this: &Rc<RefCell<Self>>, x: i32, y: i32, w: i32, h: i32) {
        let (padding, gap, mut grp, children, closed) = {
            let mut b = this.borrow_mut();
            b.last_rect = Some((x, y, w, h));
            (
                b.padding,
                b.gap,
                b.panel_group.clone(),
                b.children.clone(),
                b.lifecycle.is_closed() || b.panel_group.was_deleted(),
            )
        };
        if closed || w <= 0 || h <= 0 {
            return;
        }
        grp.resize(x, y, w, h);
        let inner_x = x + padding.left;
        let inner_w = (w - padding.left - padding.right).max(1);
        let mut cursor_y = y + padding.top;

        for ch in &children {
            let is_vis = ch.constraints().borrow().visible;
            ch.set_native_visible(is_vis);
            if !is_vis {
                continue;
            }
            let (cw, ch_h) = {
                let c = ch.constraints().borrow();
                let tw = c.explicit_width.unwrap_or(inner_w).min(inner_w).max(1);
                (tw, c.effective_height_for_width(tw))
            };
            ch.apply_rect(inner_x, cursor_y, cw, ch_h);
            cursor_y += ch_h + gap;
        }
        grp.init_sizes();
        grp.redraw();
    }

    pub fn open_anchored(this: &Rc<RefCell<Self>>, ax: i32, ay: i32, aw: i32, ah: i32) {
        let (win_id, pref_w, pref_h, panel_widget) = {
            let b = this.borrow();
            if b.lifecycle.is_closed() || b.panel_group.was_deleted() {
                return;
            }
            (
                b.lifecycle.window_id,
                b.width,
                b.compute_natural_height(),
                b.panel_group.as_base_widget(),
            )
        };

        let Some((overlay_host, win_w, win_h)) = runtime::window_overlay_and_size(win_id) else {
            return;
        };

        let rect = compute_overlay_rect(ax, ay, aw, ah, pref_w, pref_h, win_w, win_h);
        Self::layout_panel(this, rect.0, rect.1, rect.2, rect.3);
        this.borrow_mut().is_open = true;

        let weak_dismiss = Rc::downgrade(this);
        overlay_host.open_hosted_panel(
            rect,
            win_w,
            win_h,
            panel_widget,
            true,
            Some(Rc::new(move || {
                if let Some(strong) = weak_dismiss.upgrade() {
                    strong.borrow_mut().is_open = false;
                }
            })),
        );
    }
}

struct PopoverContainerHandle(Rc<RefCell<PopoverNode>>);

impl ContainerNode for PopoverContainerHandle {
    fn container_id(&self) -> u64 {
        self.0.borrow().container_id
    }

    fn lifecycle(&self) -> Rc<WindowLifecycle> {
        Rc::clone(&self.0.borrow().lifecycle)
    }

    fn surface_is_card(&self) -> bool {
        true
    }

    fn fltk_widget(&self) -> fltk::widget::Widget {
        self.0.borrow().panel_group.as_base_widget()
    }

    fn layout_in_rect(&self, x: i32, y: i32, w: i32, h: i32) {
        PopoverNode::layout_panel(&self.0, x, y, w, h);
    }

    fn add_child(&self, child: ChildElement) -> MfltkResult<()> {
        let mut grp = {
            let mut b = self.0.borrow_mut();
            if b.lifecycle.is_closed() || b.panel_group.was_deleted() {
                return Err(MfltkError::Lifecycle(
                    "Cannot add child widget to a destroyed Popover.".to_string(),
                ));
            }
            let g = b.panel_group.clone();
            b.children.push(child.clone());
            g
        };
        grp.add(&child.fltk_widget());
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        Ok(())
    }

    fn request_relayout(&self) {
        let maybe_rect = {
            let b = self.0.borrow();
            if b.is_open && !b.lifecycle.is_closed() && !b.panel_group.was_deleted() {
                b.last_rect
            } else {
                None
            }
        };
        if let Some((rx, ry, rw, _rh)) = maybe_rect {
            let new_h = self.0.borrow().compute_natural_height();
            PopoverNode::layout_panel(&self.0, rx, ry, rw, new_h);
        }
    }
}

fn extract_anchor_bounds(anchor: &Bound<'_, PyAny>) -> MfltkResult<(i32, i32, i32, i32)> {
    let bounds_attr = anchor.getattr("bounds").map_err(|_| {
        MfltkError::Layout(
            "Popover anchor must be a ModernFltk widget exposing a '.bounds' property.".to_string(),
        )
    })?;
    bounds_attr.extract::<(i32, i32, i32, i32)>().map_err(|_| {
        MfltkError::Layout(
            "Invalid widget '.bounds' value; expected (x, y, width, height) tuple.".to_string(),
        )
    })
}

/// Anchored floating rounded Popover container capable of hosting arbitrary ModernFltk widgets.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Popover {
    node: Rc<RefCell<PopoverNode>>,
}

impl Popover {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        let b = self.node.borrow();
        if b.lifecycle.is_closed() || b.panel_group.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Popover '{}' belongs to a closed window or has been destroyed.",
                b.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Popover {
    #[new]
    #[pyo3(signature = (width=260, height=None, padding=None, gap=10))]
    pub fn new(
        width: i32,
        height: Option<i32>,
        padding: Option<&Bound<'_, PyAny>>,
        gap: i32,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("Popover width must be > 0, got {width}.")).into(),
            );
        }
        if let Some(h) = height {
            if h <= 0 {
                return Err(
                    MfltkError::Layout(format!("Popover height must be > 0, got {h}.")).into(),
                );
            }
        }
        if gap < 0 {
            return Err(
                MfltkError::Layout(format!("Popover gap cannot be negative, got {gap}.")).into(),
            );
        }
        let pad_edges = match padding {
            Some(p) => PaddingEdges::extract_py(Some(p))?,
            None => PaddingEdges::uniform(16)?,
        };

        let host_frame = runtime::current_container()?;
        let (container_id, widget_id) = runtime::next_entity_id("popover")?;
        let lifecycle = host_frame.lifecycle();

        let mut panel_group = fltk::group::Group::new(0, 0, width, height.unwrap_or(120), None);
        panel_group.set_frame(FrameType::NoBox);
        panel_group.super_draw(false);
        panel_group.make_resizable(false);
        panel_group.set_clip_children(true);
        panel_group.hide();
        panel_group.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        panel_group.draw(|grp| {
            grp.draw_children();
        });

        let grp_for_cleanup = panel_group.clone();
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if !grp_for_cleanup.was_deleted() && grp_for_cleanup.parent().is_none() {
                fltk::group::Group::delete(grp_for_cleanup);
            }
        })?;

        let node = Rc::new(RefCell::new(PopoverNode {
            container_id,
            widget_id,
            width,
            explicit_height: height,
            padding: pad_edges,
            gap,
            is_open: false,
            last_rect: None,
            panel_group,
            lifecycle,
            children: Vec::new(),
            entered: false,
        }));

        Ok(Self { node })
    }

    fn __enter__<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut b = this.node.borrow_mut();
            if b.entered {
                return Err(MfltkError::Layout(
                    "Popover context is already active on the container stack.".to_string(),
                )
                .into());
            }
            b.entered = true;
        }
        let handle: Rc<dyn ContainerNode> =
            Rc::new(PopoverContainerHandle(Rc::clone(&slf.borrow().node)));
        runtime::push_container(ContainerFrame::Generic(handle))?;
        Ok(slf)
    }

    #[pyo3(signature = (_exc_type=None, _exc_value=None, _traceback=None))]
    fn __exit__(
        &self,
        _exc_type: Option<&Bound<'_, PyAny>>,
        _exc_value: Option<&Bound<'_, PyAny>>,
        _traceback: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        let cid = {
            let mut b = self.node.borrow_mut();
            b.entered = false;
            b.container_id
        };
        runtime::pop_expected_container(cid)?;
        Ok(false)
    }

    pub fn open_at<'py>(
        slf: Bound<'py, Self>,
        anchor: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        let (ax, ay, aw, ah) = extract_anchor_bounds(anchor)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            PopoverNode::open_anchored(&this.node, ax, ay, aw, ah);
        }
        Ok(slf)
    }

    pub fn toggle_at<'py>(
        slf: Bound<'py, Self>,
        anchor: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        let (ax, ay, aw, ah) = extract_anchor_bounds(anchor)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let currently_open = this.node.borrow().is_open;
            if currently_open {
                let win_id = this.node.borrow().lifecycle.window_id;
                if let Some((ov, _, _)) = runtime::window_overlay_and_size(win_id) {
                    ov.dismiss_popup();
                }
            } else {
                PopoverNode::open_anchored(&this.node, ax, ay, aw, ah);
            }
        }
        Ok(slf)
    }

    pub fn open_xy<'py>(slf: Bound<'py, Self>, x: i32, y: i32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            PopoverNode::open_anchored(&this.node, x, y, 1, 0);
        }
        Ok(slf)
    }

    pub fn close<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (is_open, win_id) = {
                let b = this.node.borrow();
                (b.is_open, b.lifecycle.window_id)
            };
            if is_open {
                if let Some((ov, _, _)) = runtime::window_overlay_and_size(win_id) {
                    ov.dismiss_popup();
                }
            }
        }
        Ok(slf)
    }

    #[getter]
    pub fn is_open(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.node.borrow().is_open)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let g = &self.node.borrow().panel_group;
        Ok((g.x(), g.y(), g.w(), g.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.node.borrow().widget_id.clone())
    }
}
