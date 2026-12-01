use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::{
    request_widget_redraw, ChildElement, ContainerFrame, ContainerNode, LayoutConstraints,
};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlexDirection {
    Row,
    Column,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlexAlign {
    Stretch,
    Start,
    Center,
    End,
}

impl FlexAlign {
    pub fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim() {
            "stretch" => Ok(Self::Stretch),
            "start" => Ok(Self::Start),
            "center" => Ok(Self::Center),
            "end" => Ok(Self::End),
            other => Err(MfltkError::Layout(format!(
                "Invalid Flex align '{other}': expected one of 'stretch', 'start', 'center', 'end'."
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlexJustify {
    Start,
    Center,
    End,
    SpaceBetween,
}

impl FlexJustify {
    pub fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim() {
            "start" => Ok(Self::Start),
            "center" => Ok(Self::Center),
            "end" => Ok(Self::End),
            "space-between" | "space_between" => Ok(Self::SpaceBetween),
            other => Err(MfltkError::Layout(format!(
                "Invalid Flex justify '{other}': expected one of 'start', 'center', 'end', 'space-between'."
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PaddingEdges {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl PaddingEdges {
    pub fn uniform(v: i32) -> MfltkResult<Self> {
        if v < 0 {
            return Err(MfltkError::Layout(format!(
                "Flex padding cannot be negative, got {v}."
            )));
        }
        Ok(Self {
            left: v,
            top: v,
            right: v,
            bottom: v,
        })
    }

    pub fn extract_py(obj: Option<&Bound<'_, PyAny>>) -> MfltkResult<Self> {
        let Some(val) = obj else {
            return Self::uniform(0);
        };
        if let Ok(single) = val.extract::<i32>() {
            return Self::uniform(single);
        }
        if let Ok((v, h)) = val.extract::<(i32, i32)>() {
            if v < 0 || h < 0 {
                return Err(MfltkError::Layout(format!(
                    "Flex padding tuple cannot contain negative values, got ({v}, {h})."
                )));
            }
            return Ok(Self {
                left: h,
                top: v,
                right: h,
                bottom: v,
            });
        }
        if let Ok((left, top, right, bottom)) = val.extract::<(i32, i32, i32, i32)>() {
            if left < 0 || top < 0 || right < 0 || bottom < 0 {
                return Err(MfltkError::Layout(format!(
                    "Flex padding tuple cannot contain negative values, got ({left}, {top}, {right}, {bottom})."
                )));
            }
            return Ok(Self {
                left,
                top,
                right,
                bottom,
            });
        }
        Err(MfltkError::Layout(
            "Invalid padding: expected non-negative int, (vertical, horizontal), or (left, top, right, bottom)."
                .to_string(),
        ))
    }
}

pub struct FlexNode {
    pub container_id: u64,
    pub widget_id: String,
    pub direction: FlexDirection,
    pub padding: PaddingEdges,
    pub gap: i32,
    pub align: FlexAlign,
    pub justify: FlexJustify,
    pub card_radius: Option<i32>,
    pub surface_is_card: bool,
    pub fltk_group: fltk::group::Group,
    pub lifecycle: Rc<WindowLifecycle>,
    pub parent: ContainerFrame,
    pub self_constraints: Rc<RefCell<LayoutConstraints>>,
    pub children: Vec<ChildElement>,
    pub entered: bool,
}

impl FlexNode {
    pub fn add_child(this: &Rc<RefCell<Self>>, child: ChildElement) -> MfltkResult<()> {
        let mut fltk_group = {
            let mut borrow = this.borrow_mut();
            if borrow.lifecycle.is_closed() || borrow.fltk_group.was_deleted() {
                return Err(MfltkError::Lifecycle(
                    "Cannot add child widget to a destroyed Flex container.".to_string(),
                ));
            }
            let grp_clone = borrow.fltk_group.clone();
            borrow.children.push(child.clone());
            grp_clone
        };

        let fltk_child = child.fltk_widget();
        fltk_group.add(&fltk_child);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        Self::sync_intrinsic_size(this);
        Ok(())
    }

    pub fn sync_intrinsic_size(this: &Rc<RefCell<Self>>) {
        let (direction, padding, gap, children, self_constraints) = {
            let borrow = this.borrow();
            (
                borrow.direction,
                borrow.padding,
                borrow.gap,
                borrow.children.clone(),
                Rc::clone(&borrow.self_constraints),
            )
        };
        let visible_children: Vec<&ChildElement> = children
            .iter()
            .filter(|ch| ch.constraints().borrow().visible)
            .collect();
        let n = visible_children.len();
        let total_gaps = if n > 1 { gap * ((n as i32) - 1) } else { 0 };
        let (iw, ih) = match direction {
            FlexDirection::Column => {
                let mut sum_h = 0i32;
                let mut max_w = 0i32;
                for ch in &visible_children {
                    let c = ch.constraints().borrow();
                    sum_h += c.effective_height();
                    max_w = max_w.max(c.effective_width());
                }
                (
                    (padding.left + padding.right + max_w).max(24),
                    (padding.top + padding.bottom + sum_h + total_gaps).max(24),
                )
            }
            FlexDirection::Row => {
                let mut sum_w = 0i32;
                let mut max_h = 0i32;
                for ch in &visible_children {
                    let c = ch.constraints().borrow();
                    sum_w += c.effective_width();
                    max_h = max_h.max(c.effective_height());
                }
                (
                    (padding.left + padding.right + sum_w + total_gaps).max(24),
                    (padding.top + padding.bottom + max_h).max(24),
                )
            }
        };
        let mut sc = self_constraints.borrow_mut();
        sc.intrinsic_width = iw;
        sc.intrinsic_height = ih;
    }

    pub fn notify_parent_or_self_relayout(this: &Rc<RefCell<Self>>) {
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

    /// Lays out visible children along the main axis (supporting proportional `flex_grow` weights,
    /// `min`/`max` clamping, `justify`, and cross-axis `align`) inside a `resizable(None)` `Group`
    /// so ancestor `Scroll` translation never triggers C++ `Fl_Flex::layout()` scrambling.
    pub fn layout_in_rect(this: &Rc<RefCell<Self>>, x: i32, y: i32, w: i32, h: i32) {
        let (direction, padding, gap, align, justify, mut fltk_group, children, is_closed) = {
            let borrow = this.borrow();
            (
                borrow.direction,
                borrow.padding,
                borrow.gap,
                borrow.align,
                borrow.justify,
                borrow.fltk_group.clone(),
                borrow.children.clone(),
                borrow.lifecycle.is_closed() || borrow.fltk_group.was_deleted(),
            )
        };
        if is_closed || w <= 0 || h <= 0 {
            return;
        }

        fltk_group.resize(x, y, w, h);

        let content_x = x + padding.left;
        let content_y = y + padding.top;
        let content_w = (w - padding.left - padding.right).max(0);
        let content_h = (h - padding.top - padding.bottom).max(0);

        let mut visible_children: Vec<ChildElement> = Vec::with_capacity(children.len());
        for child in &children {
            let is_vis = child.constraints().borrow().visible;
            child.set_native_visible(is_vis);
            if is_vis {
                visible_children.push(child.clone());
            }
        }

        let n = visible_children.len();
        if n == 0 {
            return;
        }

        let total_gaps = gap * ((n as i32) - 1).max(0);
        let content_main = match direction {
            FlexDirection::Column => content_h,
            FlexDirection::Row => content_w,
        };

        let mut fixed_main_sum = 0i32;
        let mut total_flex_weight = 0.0f32;
        let mut item_weights: Vec<Option<f32>> = Vec::with_capacity(n);
        let mut main_sizes: Vec<i32> = vec![0; n];

        for (idx, child) in visible_children.iter().enumerate() {
            let c = child.constraints().borrow();
            let fixed_main = match direction {
                FlexDirection::Column => {
                    if let Some(eh) = c.explicit_height {
                        Some(c.clamp_height(eh))
                    } else if !c.fill_main && c.flex_grow <= 0.0 {
                        Some(c.effective_height_for_width(content_w))
                    } else {
                        None
                    }
                }
                FlexDirection::Row => {
                    if let Some(ew) = c.explicit_width {
                        Some(c.clamp_width(ew))
                    } else if !c.fill_main && c.flex_grow <= 0.0 {
                        Some(c.effective_width())
                    } else {
                        None
                    }
                }
            };

            if let Some(sz) = fixed_main {
                main_sizes[idx] = sz;
                fixed_main_sum += sz;
                item_weights.push(None);
            } else {
                let weight = if c.flex_grow > 0.0 { c.flex_grow } else { 1.0 };
                total_flex_weight += weight;
                item_weights.push(Some(weight));
            }
        }

        let remaining_main = (content_main - fixed_main_sum - total_gaps).max(0);
        if total_flex_weight > 0.0 {
            let mut allocated = 0i32;
            let mut last_flex_idx = None;
            for (idx, maybe_w) in item_weights.iter().enumerate() {
                if let Some(weight) = maybe_w {
                    last_flex_idx = Some(idx);
                    let raw_share =
                        ((remaining_main as f32) * (*weight / total_flex_weight)).round() as i32;
                    let c = visible_children[idx].constraints().borrow();
                    let clamped = match direction {
                        FlexDirection::Column => c.clamp_height(raw_share),
                        FlexDirection::Row => c.clamp_width(raw_share),
                    };
                    main_sizes[idx] = clamped;
                    allocated += clamped;
                }
            }
            if let Some(last_idx) = last_flex_idx {
                let diff = remaining_main - allocated;
                if diff != 0 {
                    let c = visible_children[last_idx].constraints().borrow();
                    let adjusted = (main_sizes[last_idx] + diff).max(1);
                    main_sizes[last_idx] = match direction {
                        FlexDirection::Column => c.clamp_height(adjusted),
                        FlexDirection::Row => c.clamp_width(adjusted),
                    };
                }
            }
        }

        let used_main: i32 = main_sizes.iter().sum::<i32>() + total_gaps;
        let extra_main = if total_flex_weight == 0.0 {
            (content_main - used_main).max(0)
        } else {
            0
        };

        let mut cursor_main = match direction {
            FlexDirection::Column => content_y,
            FlexDirection::Row => content_x,
        };
        match justify {
            FlexJustify::Start | FlexJustify::SpaceBetween => {}
            FlexJustify::End => cursor_main += extra_main,
            FlexJustify::Center => cursor_main += extra_main / 2,
        }

        for (idx, child) in visible_children.iter().enumerate() {
            if child.fltk_widget().was_deleted() {
                continue;
            }
            let between_add = if justify == FlexJustify::SpaceBetween && extra_main > 0 && n > 1 {
                let prev_shift = if idx == 0 {
                    0
                } else {
                    (extra_main * ((idx - 1) as i32)) / ((n as i32) - 1)
                };
                let cur_shift = (extra_main * (idx as i32)) / ((n as i32) - 1);
                cur_shift - prev_shift
            } else {
                0
            };
            cursor_main += between_add;

            let main_sz = main_sizes[idx].max(0);
            let (cx, cy, cw, ch) = {
                let c = child.constraints().borrow();
                match direction {
                    FlexDirection::Column => {
                        let raw_w = match align {
                            FlexAlign::Stretch => c.explicit_width.unwrap_or(content_w),
                            FlexAlign::Start | FlexAlign::Center | FlexAlign::End => {
                                if c.stretch_cross_by_default && c.explicit_width.is_none() {
                                    content_w
                                } else {
                                    c.effective_width().min(content_w)
                                }
                            }
                        };
                        let final_w = c.clamp_width(raw_w).min(content_w.max(1)).max(0);
                        let final_x = match align {
                            FlexAlign::Stretch | FlexAlign::Start => content_x,
                            FlexAlign::Center => content_x + (content_w - final_w) / 2,
                            FlexAlign::End => content_x + content_w - final_w,
                        };
                        (final_x, cursor_main, final_w, main_sz)
                    }
                    FlexDirection::Row => {
                        let is_container = matches!(child, ChildElement::Container { .. });
                        let can_stretch_h =
                            is_container || c.stretch_in_row || c.explicit_height.is_some();
                        let raw_h = match align {
                            FlexAlign::Stretch if can_stretch_h => {
                                c.explicit_height.unwrap_or(content_h)
                            }
                            FlexAlign::Stretch
                            | FlexAlign::Start
                            | FlexAlign::Center
                            | FlexAlign::End => c.effective_height().min(content_h),
                        };
                        let final_h = c.clamp_height(raw_h).min(content_h.max(1)).max(0);
                        let final_y = match align {
                            FlexAlign::Stretch if can_stretch_h => content_y,
                            FlexAlign::Stretch | FlexAlign::Center => {
                                content_y + (content_h - final_h) / 2
                            }
                            FlexAlign::Start => content_y,
                            FlexAlign::End => content_y + content_h - final_h,
                        };
                        (cursor_main, final_y, main_sz, final_h)
                    }
                }
            };

            child.apply_rect(cx, cy, cw, ch);
            cursor_main += main_sz + gap;
        }
    }

    pub fn clear_children(this: &Rc<RefCell<Self>>) -> MfltkResult<()> {
        let mut fltk_group = {
            let mut borrow = this.borrow_mut();
            if borrow.entered {
                return Err(MfltkError::Layout(
                    "Cannot call clear() while this container context is currently active."
                        .to_string(),
                ));
            }
            borrow.children.clear();
            borrow.fltk_group.clone()
        };
        if !fltk_group.was_deleted() {
            fltk_group.clear();
            request_widget_redraw(&fltk_group.as_base_widget());
        }
        Self::notify_parent_or_self_relayout(this);
        Ok(())
    }
}

pub struct FlexContainerHandle(pub Rc<RefCell<FlexNode>>);

impl ContainerNode for FlexContainerHandle {
    fn container_id(&self) -> u64 {
        self.0.borrow().container_id
    }

    fn lifecycle(&self) -> Rc<WindowLifecycle> {
        Rc::clone(&self.0.borrow().lifecycle)
    }

    fn surface_is_card(&self) -> bool {
        self.0.borrow().surface_is_card
    }

    fn inherited_text_align(&self) -> Option<crate::widgets::text::TextAlign> {
        let borrow = self.0.borrow();
        if borrow.direction == FlexDirection::Column {
            match borrow.align {
                FlexAlign::Center => Some(crate::widgets::text::TextAlign::Center),
                FlexAlign::End => Some(crate::widgets::text::TextAlign::Right),
                FlexAlign::Start | FlexAlign::Stretch => None,
            }
        } else {
            None
        }
    }

    fn fltk_widget(&self) -> fltk::widget::Widget {
        self.0.borrow().fltk_group.as_base_widget()
    }

    fn layout_in_rect(&self, x: i32, y: i32, w: i32, h: i32) {
        FlexNode::layout_in_rect(&self.0, x, y, w, h);
    }

    fn add_child(&self, child: ChildElement) -> MfltkResult<()> {
        FlexNode::add_child(&self.0, child)
    }

    fn request_relayout(&self) {
        FlexNode::notify_parent_or_self_relayout(&self.0);
    }
}

/// Declarative linear layout container wrapping `fltk::group::Flex`.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Flex {
    node: Rc<RefCell<FlexNode>>,
}

impl Flex {
    #[allow(clippy::too_many_arguments)]
    fn create_with_direction(
        direction: FlexDirection,
        padding: Option<&Bound<'_, PyAny>>,
        gap: i32,
        align: &str,
        justify: &str,
        fill: bool,
        width: Option<i32>,
        height: Option<i32>,
        card: bool,
    ) -> MfltkResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;

        let pad_edges = PaddingEdges::extract_py(padding)?;
        if gap < 0 {
            return Err(MfltkError::Layout(format!(
                "Flex gap cannot be negative, got {gap}."
            )));
        }
        let parsed_align = FlexAlign::parse(align)?;
        let parsed_justify = FlexJustify::parse(justify)?;

        if let Some(w) = width {
            if w <= 0 {
                return Err(MfltkError::Layout(format!(
                    "Flex width must be > 0, got {w}."
                )));
            }
        }
        if let Some(h) = height {
            if h <= 0 {
                return Err(MfltkError::Layout(format!(
                    "Flex height must be > 0, got {h}."
                )));
            }
        }

        let (container_id, widget_id) = runtime::next_entity_id("flex")?;
        let lifecycle = parent.lifecycle();

        let mut fltk_group = fltk::group::Group::default_fill();
        fltk_group.set_frame(fltk::enums::FrameType::NoBox);
        fltk_group.make_resizable(false);
        fltk_group.set_clip_children(true);
        fltk_group.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let self_constraints = Rc::new(RefCell::new(
            LayoutConstraints::new(
                width.unwrap_or(120),
                height.unwrap_or(64),
                fill,
                true,
            )
            .with_explicit_size(width, height),
        ));

        let surface_is_card = card || parent.surface_is_card();
        let parent_is_card = parent.surface_is_card();

        let node = Rc::new(RefCell::new(FlexNode {
            container_id,
            widget_id,
            direction,
            padding: pad_edges,
            gap,
            align: parsed_align,
            justify: parsed_justify,
            card_radius: None,
            surface_is_card,
            fltk_group: fltk_group.clone(),
            lifecycle,
            parent: parent.clone(),
            self_constraints: Rc::clone(&self_constraints),
            children: Vec::new(),
            entered: false,
        }));

        if card {
            fltk_group.super_draw(false);
            let weak_card = Rc::downgrade(&node);
            fltk_group.draw(move |f| {
                let palette = runtime::current_theme_unchecked();
                let outer_bg = if parent_is_card {
                    palette.card
                } else {
                    palette.background
                };
                let full_redraw = f.damage_type() != fltk::enums::Damage::Child;
                if full_redraw {
                    let custom_r = weak_card
                        .upgrade()
                        .and_then(|s| s.try_borrow().ok().and_then(|b| b.card_radius));
                    primitives::clear_surface(f.x(), f.y(), f.w(), f.h(), outer_bg);
                    primitives::draw_elevated_rounded_box(
                        f.x(),
                        f.y(),
                        f.w(),
                        f.h(),
                        custom_r.unwrap_or(palette.radius_medium),
                        palette.card,
                        Some(palette.border),
                        palette.subtle_shadow,
                    );
                }
                primitives::set_ambient_surface(palette.card);
                f.draw_children();
                primitives::set_ambient_surface(outer_bg);
            });
        }

        let handle: Rc<dyn ContainerNode> = Rc::new(FlexContainerHandle(Rc::clone(&node)));
        parent.add_child(ChildElement::Container {
            node: handle,
            constraints: self_constraints,
        })?;

        Ok(Self { node })
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn create_internal(
        direction: FlexDirection,
        padding: Option<&Bound<'_, PyAny>>,
        gap: i32,
        align: &str,
        justify: &str,
        fill: bool,
        width: Option<i32>,
        height: Option<i32>,
        card: bool,
    ) -> MfltkResult<Rc<RefCell<FlexNode>>> {
        let created = Self::create_with_direction(
            direction, padding, gap, align, justify, fill, width, height, card,
        )?;
        Ok(created.node)
    }

    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        let borrow = self.node.borrow();
        if borrow.lifecycle.is_closed() || borrow.fltk_group.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Flex '{}' belongs to a closed window or has been destroyed.",
                borrow.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Flex {
    #[staticmethod]
    #[pyo3(signature = (padding=None, gap=0, align="stretch", justify="start", fill=true, width=None, height=None, card=false))]
    #[allow(clippy::too_many_arguments)]
    pub fn row(
        padding: Option<&Bound<'_, PyAny>>,
        gap: i32,
        align: &str,
        justify: &str,
        fill: bool,
        width: Option<i32>,
        height: Option<i32>,
        card: bool,
    ) -> PyResult<Self> {
        Ok(Self::create_with_direction(
            FlexDirection::Row,
            padding,
            gap,
            align,
            justify,
            fill,
            width,
            height,
            card,
        )?)
    }

    #[staticmethod]
    #[pyo3(signature = (padding=None, gap=0, align="stretch", justify="start", fill=true, width=None, height=None, card=false))]
    #[allow(clippy::too_many_arguments)]
    pub fn column(
        padding: Option<&Bound<'_, PyAny>>,
        gap: i32,
        align: &str,
        justify: &str,
        fill: bool,
        width: Option<i32>,
        height: Option<i32>,
        card: bool,
    ) -> PyResult<Self> {
        Ok(Self::create_with_direction(
            FlexDirection::Column,
            padding,
            gap,
            align,
            justify,
            fill,
            width,
            height,
            card,
        )?)
    }

    fn __enter__<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut node = this.node.borrow_mut();
            if node.entered {
                return Err(MfltkError::Layout(
                    "Flex context is already active on the container stack.".to_string(),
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

    #[allow(clippy::self_named_constructors)]
    pub fn flex<'py>(slf: Bound<'py, Self>, weight: f32) -> PyResult<Bound<'py, Self>> {
        if !weight.is_finite() || weight < 0.0 {
            return Err(MfltkError::Layout(format!(
                "Flex weight must be finite and >= 0, got {weight}."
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
                "Flex gap cannot be negative, got {gap}."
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
                "Flex width must be > 0, got {width}."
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
                "Flex height must be > 0, got {height}."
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
        let borrow = self.node.borrow();
        format!(
            "Flex(id={:?}, direction={:?})",
            borrow.widget_id, borrow.direction
        )
    }
}
