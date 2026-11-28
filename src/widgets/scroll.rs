use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::theme::ThemeTokens;
use crate::widgets::flex::PaddingEdges;
use crate::widgets::{ChildElement, ContainerFrame, ContainerNode, LayoutConstraints};
use fltk::enums::FrameType;
use fltk::group::ScrollType;
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

fn style_scrollbars(scroll: &mut fltk::group::Scroll, palette: &ThemeTokens, is_card: bool) {
    let surface = if is_card { palette.card } else { palette.background };
    scroll.set_color(surface.to_fltk());
    scroll.set_scrollbar_size(10);

    let mut vbar = scroll.scrollbar();
    vbar.set_frame(FrameType::FlatBox);
    vbar.set_color(surface.to_fltk());
    vbar.set_slider_frame(FrameType::RFlatBox);
    vbar.set_selection_color(palette.muted_foreground.to_fltk());

    let mut hbar = scroll.hscrollbar();
    hbar.set_frame(FrameType::FlatBox);
    hbar.set_color(surface.to_fltk());
    hbar.set_slider_frame(FrameType::RFlatBox);
    hbar.set_selection_color(palette.muted_foreground.to_fltk());
}

pub struct ScrollNode {
    pub container_id: u64,
    pub widget_id: String,
    pub scroll_type: ScrollType,
    pub padding: PaddingEdges,
    pub gap: i32,
    pub surface_is_card: bool,
    pub fltk_scroll: fltk::group::Scroll,
    pub top_anchor: fltk::frame::Frame,
    pub bottom_anchor: fltk::frame::Frame,
    pub lifecycle: Rc<WindowLifecycle>,
    pub parent: ContainerFrame,
    pub self_constraints: Rc<RefCell<LayoutConstraints>>,
    pub children: Vec<ChildElement>,
    pub entered: bool,
}

impl ScrollNode {
    pub fn add_child(this: &Rc<RefCell<Self>>, child: ChildElement) -> MfltkResult<()> {
        let (mut fltk_scroll, top_anc, bot_anc) = {
            let mut borrow = this.borrow_mut();
            if borrow.lifecycle.is_closed() || borrow.fltk_scroll.was_deleted() {
                return Err(MfltkError::Lifecycle(
                    "Cannot add child widget to a destroyed Scroll container.".to_string(),
                ));
            }
            let sc = borrow.fltk_scroll.clone();
            let t_anc = borrow.top_anchor.clone();
            let b_anc = borrow.bottom_anchor.clone();
            borrow.children.push(child.clone());
            (sc, t_anc, b_anc)
        };
        let fltk_child = child.fltk_widget();
        fltk_scroll.insert(&top_anc, 0);
        fltk_scroll.add(&fltk_child);
        // Keep bottom_anchor at the end of children so Fl_Scroll includes bottom padding in scroll extent.
        fltk_scroll.add(&bot_anc);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        Ok(())
    }

    pub fn notify_relayout(this: &Rc<RefCell<Self>>) {
        let (parent, closed) = {
            let borrow = this.borrow();
            (
                borrow.parent.clone(),
                borrow.lifecycle.is_closed() || borrow.fltk_scroll.was_deleted(),
            )
        };
        if !closed {
            parent.request_relayout();
        }
    }

    pub fn layout_in_rect(this: &Rc<RefCell<Self>>, x: i32, y: i32, w: i32, h: i32) {
        let (
            scroll_type,
            padding,
            gap,
            mut fltk_scroll,
            mut top_anchor,
            mut bottom_anchor,
            children,
            is_card,
            is_closed,
        ) = {
            let borrow = this.borrow();
            (
                borrow.scroll_type,
                borrow.padding,
                borrow.gap,
                borrow.fltk_scroll.clone(),
                borrow.top_anchor.clone(),
                borrow.bottom_anchor.clone(),
                borrow.children.clone(),
                borrow.surface_is_card,
                borrow.lifecycle.is_closed() || borrow.fltk_scroll.was_deleted(),
            )
        };
        if is_closed || w <= 0 || h <= 0 {
            return;
        }

        let palette = runtime::current_theme_unchecked();
        style_scrollbars(&mut fltk_scroll, &palette, is_card);
        fltk_scroll.resize(x, y, w, h);

        let mut visible: Vec<ChildElement> = Vec::with_capacity(children.len());
        for ch in &children {
            let is_vis = ch.constraints().borrow().visible;
            ch.set_native_visible(is_vis);
            if is_vis {
                visible.push(ch.clone());
            }
        }

        let n = visible.len();
        let total_gaps = if n > 1 { gap * ((n as i32) - 1) } else { 0 };
        let approx_w = (w - padding.left - padding.right - 12).max(1);
        let mut natural_content_h = padding.top + padding.bottom + total_gaps;
        let mut max_child_w = 0i32;
        for ch in &visible {
            let c = ch.constraints().borrow();
            natural_content_h += c.effective_height_for_width(approx_w);
            max_child_w = max_child_w.max(c.effective_width());
        }

        let needs_vscroll = natural_content_h > h && !matches!(scroll_type, ScrollType::Horizontal);
        let scrollbar_reserve = if needs_vscroll { 12 } else { 0 };
        let avail_w = (w - padding.left - padding.right - scrollbar_reserve).max(1);

        // Recompute exact content height with final avail_w.
        natural_content_h = padding.top + padding.bottom + total_gaps;
        for ch in &visible {
            let c = ch.constraints().borrow();
            let tw = c.explicit_width.unwrap_or(avail_w).min(avail_w).max(1);
            natural_content_h += c.effective_height_for_width(tw);
        }

        let max_scroll_y = (natural_content_h - h).max(0);
        let max_scroll_x = (padding.left + padding.right + max_child_w - w).max(0);

        let scroll_x = if matches!(scroll_type, ScrollType::Vertical) {
            0
        } else {
            fltk_scroll.xposition().clamp(0, max_scroll_x)
        };
        let scroll_y = if matches!(scroll_type, ScrollType::Horizontal) {
            0
        } else {
            fltk_scroll.yposition().clamp(0, max_scroll_y)
        };

        if fltk_scroll.xposition() != scroll_x || fltk_scroll.yposition() != scroll_y {
            fltk_scroll.scroll_to(scroll_x, scroll_y);
        }

        let base_x = x - scroll_x;
        let base_y = y - scroll_y;

        // Pin top_anchor at exact logical (0, 0) of scroll content so Fl_Scroll::recalc_scrollbars
        // never computes negative xposition_/yposition_ when padding > 0!
        if !top_anchor.was_deleted() {
            top_anchor.resize(base_x, base_y, 1, 1);
        }

        let origin_x = base_x + padding.left;
        let mut cursor_y = base_y + padding.top;

        for ch in &visible {
            let (target_w, ch_h) = {
                let c = ch.constraints().borrow();
                let tw = c.explicit_width.unwrap_or(avail_w).min(avail_w).max(1);
                (tw, c.effective_height_for_width(tw))
            };
            ch.apply_rect(origin_x, cursor_y, target_w, ch_h);
            cursor_y += ch_h + gap;
        }

        let end_y = if n > 0 {
            cursor_y - gap + padding.bottom - 1
        } else {
            base_y + padding.top + padding.bottom
        };
        if !bottom_anchor.was_deleted() {
            bottom_anchor.resize(base_x, end_y.max(base_y), 1, 1);
        }
        fltk_scroll.init_sizes();
        fltk_scroll.redraw();
    }
}

struct ScrollContainerHandle(Rc<RefCell<ScrollNode>>);

impl ContainerNode for ScrollContainerHandle {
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
        self.0.borrow().fltk_scroll.as_base_widget()
    }

    fn layout_in_rect(&self, x: i32, y: i32, w: i32, h: i32) {
        ScrollNode::layout_in_rect(&self.0, x, y, w, h);
    }

    fn add_child(&self, child: ChildElement) -> MfltkResult<()> {
        ScrollNode::add_child(&self.0, child)
    }

    fn request_relayout(&self) {
        ScrollNode::notify_relayout(&self.0);
    }
}

/// Scrollable container viewport with themed slim scrollbars.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Scroll {
    node: Rc<RefCell<ScrollNode>>,
}

impl Scroll {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        let borrow = self.node.borrow();
        if borrow.lifecycle.is_closed() || borrow.fltk_scroll.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Scroll '{}' belongs to a closed window or has been destroyed.",
                borrow.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Scroll {
    #[new]
    #[pyo3(signature = (direction="vertical", padding=None, gap=12, fill=true, width=None, height=None))]
    pub fn new(
        direction: &str,
        padding: Option<&Bound<'_, PyAny>>,
        gap: i32,
        fill: bool,
        width: Option<i32>,
        height: Option<i32>,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;

        let scroll_type = match direction.trim() {
            "vertical" | "y" => ScrollType::Vertical,
            "horizontal" | "x" => ScrollType::Horizontal,
            "both" => ScrollType::Both,
            other => {
                return Err(MfltkError::Layout(format!(
                    "Invalid Scroll direction '{other}': expected 'vertical', 'horizontal', or 'both'."
                ))
                .into());
            }
        };
        if gap < 0 {
            return Err(
                MfltkError::Layout(format!("Scroll gap cannot be negative, got {gap}.")).into(),
            );
        }
        let pad_edges = PaddingEdges::extract_py(padding)?;
        if let Some(w) = width {
            if w <= 0 {
                return Err(
                    MfltkError::Layout(format!("Scroll width must be > 0, got {w}.")).into(),
                );
            }
        }
        if let Some(h) = height {
            if h <= 0 {
                return Err(
                    MfltkError::Layout(format!("Scroll height must be > 0, got {h}.")).into(),
                );
            }
        }

        let (container_id, widget_id) = runtime::next_entity_id("scroll")?;
        let lifecycle = parent.lifecycle();
        let surface_is_card = parent.surface_is_card();
        let palette = runtime::current_theme()?;

        let mut fltk_scroll = fltk::group::Scroll::default_fill();
        fltk_scroll.set_type(scroll_type);
        fltk_scroll.set_frame(FrameType::FlatBox);
        fltk_scroll.set_clip_children(true);
        style_scrollbars(&mut fltk_scroll, &palette, surface_is_card);
        fltk_scroll.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut top_anchor = fltk::frame::Frame::new(0, 0, 1, 1, None);
        top_anchor.set_frame(FrameType::NoBox);
        top_anchor.draw(|_| {});
        fltk_scroll.add(&top_anchor);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut bottom_anchor = fltk::frame::Frame::new(0, 0, 1, 1, None);
        bottom_anchor.set_frame(FrameType::NoBox);
        bottom_anchor.draw(|_| {});
        fltk_scroll.add(&bottom_anchor);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        fltk_scroll.draw(move |s| {
            let pal = runtime::current_theme_unchecked();
            let surface = if surface_is_card { pal.card } else { pal.background };
            let vbar = s.scrollbar();
            let hbar = s.hscrollbar();
            crate::drawing::primitives::paint_capsule_scrollbar_pair(
                &vbar,
                &hbar,
                surface,
                pal.border,
                pal.muted_foreground,
            );
        });

        let mut scroll_for_theme = fltk_scroll.clone();
        runtime::register_window_refresh_hook(lifecycle.window_id, move |tokens| {
            if !scroll_for_theme.was_deleted() {
                style_scrollbars(&mut scroll_for_theme, tokens, surface_is_card);
            }
        })?;

        let self_constraints = Rc::new(RefCell::new(
            LayoutConstraints::new(width.unwrap_or(240), height.unwrap_or(180), fill, true)
                .with_explicit_size(width, height),
        ));

        let node = Rc::new(RefCell::new(ScrollNode {
            container_id,
            widget_id,
            scroll_type,
            padding: pad_edges,
            gap,
            surface_is_card,
            fltk_scroll: fltk_scroll.clone(),
            top_anchor,
            bottom_anchor,
            lifecycle,
            parent: parent.clone(),
            self_constraints: Rc::clone(&self_constraints),
            children: Vec::new(),
            entered: false,
        }));

        let weak_for_sim = Rc::downgrade(&node);
        fltk_scroll.handle(move |s, ev| {
            if !runtime::is_simulating_event() {
                return false;
            }
            if ev == fltk::enums::Event::MouseWheel {
                let Some(strong) = weak_for_sim.upgrade() else {
                    return false;
                };
                let step = match runtime::ev_dy() {
                    fltk::app::MouseWheel::Down => 48,
                    fltk::app::MouseWheel::Up => -48,
                    _ => 0,
                };
                if step != 0 {
                    let max_sy = {
                        let b = strong.borrow();
                        let content_h = (b.bottom_anchor.y() - b.top_anchor.y() + 1).max(0);
                        (content_h - s.h()).max(0)
                    };
                    let next_y = (s.yposition() + step).clamp(0, max_sy);
                    s.scroll_to(s.xposition(), next_y);
                    s.redraw();
                    return true;
                }
            }
            false
        });

        let handle: Rc<dyn ContainerNode> = Rc::new(ScrollContainerHandle(Rc::clone(&node)));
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
                    "Scroll context is already active on the container stack.".to_string(),
                )
                .into());
            }
            node.entered = true;
        }
        let handle: Rc<dyn ContainerNode> =
            Rc::new(ScrollContainerHandle(Rc::clone(&slf.borrow().node)));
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
            ScrollNode::notify_relayout(&self.node);
        }
        Ok(false)
    }

    pub fn clear<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (mut sc, top_anc, bot_anc) = {
                let mut n = this.node.borrow_mut();
                if n.entered {
                    return Err(MfltkError::Layout(
                        "Cannot call clear() while Scroll context is active.".to_string(),
                    )
                    .into());
                }
                n.children.clear();
                (
                    n.fltk_scroll.clone(),
                    n.top_anchor.clone(),
                    n.bottom_anchor.clone(),
                )
            };
            if !sc.was_deleted() {
                while sc.children() > 0 {
                    if let Some(child) = sc.child(0) {
                        sc.remove(&child);
                    } else {
                        break;
                    }
                }
                sc.add(&top_anc);
                sc.add(&bot_anc);
                fltk::group::Group::set_current(None::<&fltk::group::Group>);
                sc.scroll_to(0, 0);
                sc.redraw();
            }
            ScrollNode::notify_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn scroll_to<'py>(slf: Bound<'py, Self>, x: i32, y: i32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut sc = this.node.borrow().fltk_scroll.clone();
            sc.scroll_to(x.max(0), y.max(0));
            sc.redraw();
        }
        Ok(slf)
    }

    pub fn scroll_to_top<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        Self::scroll_to(slf, 0, 0)
    }

    pub fn scroll_to_bottom<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        let max_sy = {
            let this = slf.borrow();
            this.ensure_alive()?;
            let b = this.node.borrow();
            let content_h = (b.bottom_anchor.y() - b.top_anchor.y() + 1).max(0);
            (content_h - b.fltk_scroll.h()).max(0)
        };
        let cur_x = slf.borrow().node.borrow().fltk_scroll.xposition();
        Self::scroll_to(slf, cur_x, max_sy)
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
            ScrollNode::notify_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn gap<'py>(slf: Bound<'py, Self>, gap: i32) -> PyResult<Bound<'py, Self>> {
        if gap < 0 {
            return Err(
                MfltkError::Layout(format!("Scroll gap cannot be negative, got {gap}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.node.borrow_mut().gap = gap;
            ScrollNode::notify_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("Scroll width must be > 0, got {width}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let rc = Rc::clone(&this.node.borrow().self_constraints);
            rc.borrow_mut().explicit_width = Some(width);
            ScrollNode::notify_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if height <= 0 {
            return Err(
                MfltkError::Layout(format!("Scroll height must be > 0, got {height}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let rc = Rc::clone(&this.node.borrow().self_constraints);
            rc.borrow_mut().explicit_height = Some(height);
            ScrollNode::notify_relayout(&this.node);
        }
        Ok(slf)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let s = &self.node.borrow().fltk_scroll;
        Ok((s.x(), s.y(), s.w(), s.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.node.borrow().widget_id.clone())
    }
}
