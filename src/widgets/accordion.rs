use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::flex::PaddingEdges;
use crate::widgets::image::{build_icon_svg_markup, draw_tinted_icon};
use crate::widgets::menu::ContextMenu;
use crate::widgets::{
    is_keyboard_focus_event, request_widget_redraw, set_constraints_col_span, set_constraints_flex,
    set_constraints_visible, set_widget_tooltip, ChildElement, ContainerFrame, ContainerNode,
    LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

const COLLAPSIBLE_HEADER_H: i32 = 40;

pub struct AccordionController {
    pub multiple: bool,
    pub sections: RefCell<Vec<(u64, Weak<RefCell<CollapsibleNode>>)>>,
}

impl AccordionController {
    pub fn register(&self, id: u64, node: &Rc<RefCell<CollapsibleNode>>) -> bool {
        let mut secs = self.sections.borrow_mut();
        let any_already_open = secs
            .iter()
            .filter_map(|(_, w)| w.upgrade())
            .any(|n| n.borrow().is_open);
        secs.push((id, Rc::downgrade(node)));
        any_already_open
    }

    pub fn notify_opened(&self, opened_id: u64) {
        if self.multiple {
            return;
        }
        let siblings: Vec<Rc<RefCell<CollapsibleNode>>> = {
            let secs = self.sections.borrow();
            secs.iter()
                .filter(|(id, _)| *id != opened_id)
                .filter_map(|(_, w)| w.upgrade())
                .collect()
        };
        for sib in siblings {
            CollapsibleNode::set_open_silent(&sib, false);
        }
    }
}

pub struct CollapsibleNode {
    pub container_id: u64,
    pub widget_id: String,
    pub title: String,
    pub icon: Option<String>,
    pub is_open: bool,
    pub hovered: bool,
    pub focused: bool,
    pub padding: PaddingEdges,
    pub gap: i32,
    pub outer_group: fltk::group::Group,
    pub header_btn: fltk::widget::Widget,
    pub body_group: fltk::group::Group,
    pub lifecycle: Rc<WindowLifecycle>,
    pub parent: ContainerFrame,
    pub accordion_ctrl: Option<Rc<AccordionController>>,
    pub self_constraints: Rc<RefCell<LayoutConstraints>>,
    pub children: Vec<ChildElement>,
    pub entered: bool,
    pub on_change: Option<Py<PyAny>>,
}

impl CollapsibleNode {
    pub fn measure_height_for_width(this: &Rc<RefCell<Self>>, avail_w: i32) -> i32 {
        let (is_open, padding, gap, children) = {
            let b = this.borrow();
            (b.is_open, b.padding, b.gap, b.children.clone())
        };
        if !is_open {
            return COLLAPSIBLE_HEADER_H;
        }
        let inner_w = (avail_w - padding.left - padding.right).max(1);
        let mut vis_count = 0usize;
        let mut sum_h = 0i32;
        for ch in &children {
            let c = ch.constraints().borrow();
            if !c.visible {
                continue;
            }
            let cw = c.explicit_width.unwrap_or(inner_w).min(inner_w).max(1);
            sum_h += c.effective_height_for_width(cw);
            vis_count += 1;
        }
        let gaps = if vis_count > 1 {
            gap * ((vis_count as i32) - 1)
        } else {
            0
        };
        COLLAPSIBLE_HEADER_H + 1 + padding.top + sum_h + gaps + padding.bottom
    }

    pub fn sync_intrinsic(this: &Rc<RefCell<Self>>) {
        let h = Self::measure_height_for_width(this, 320);
        let mut max_w = 220i32;
        {
            let b = this.borrow();
            for ch in &b.children {
                let c = ch.constraints().borrow();
                if c.visible {
                    max_w = max_w.max(c.effective_width() + b.padding.left + b.padding.right);
                }
            }
            let mut sc = b.self_constraints.borrow_mut();
            sc.intrinsic_width = max_w;
            sc.intrinsic_height = h;
        }
    }

    pub fn set_open_silent(this: &Rc<RefCell<Self>>, open: bool) {
        let mut body_grp = {
            let mut b = this.borrow_mut();
            if b.is_open == open {
                return;
            }
            b.is_open = open;
            b.body_group.clone()
        };
        if !body_grp.was_deleted() {
            if open {
                body_grp.show();
            } else {
                body_grp.hide();
            }
        }
        Self::sync_intrinsic(this);
    }

    pub fn toggle_or_set(this: &Rc<RefCell<Self>>, new_open: bool, emit_cb: bool) {
        let (cid, acc_ctrl, parent, outer_w) = {
            let b = this.borrow();
            if b.is_open == new_open {
                return;
            }
            (
                b.container_id,
                b.accordion_ctrl.clone(),
                b.parent.clone(),
                b.outer_group.as_base_widget(),
            )
        };
        if new_open {
            if let Some(ref ctrl) = acc_ctrl {
                ctrl.notify_opened(cid);
            }
        }
        Self::set_open_silent(this, new_open);
        parent.request_relayout();
        request_widget_redraw(&outer_w);

        if emit_cb {
            let extracted = Python::with_gil(|py| {
                let b = this.borrow();
                b.on_change
                    .as_ref()
                    .map(|cb| (cb.clone_ref(py), b.widget_id.clone(), b.is_open))
            });
            if let Some((cb, wid, checked)) = extracted {
                let ev = Event::new(wid, "change", None, None).with_bool(checked);
                runtime::dispatch_event(&cb, ev);
            }
        }
    }

    pub fn add_child(this: &Rc<RefCell<Self>>, child: ChildElement) -> MfltkResult<()> {
        let (mut body_grp, is_open) = {
            let mut b = this.borrow_mut();
            if b.lifecycle.is_closed() || b.outer_group.was_deleted() {
                return Err(MfltkError::Lifecycle(
                    "Cannot add child widget to a destroyed Collapsible.".to_string(),
                ));
            }
            let bg = b.body_group.clone();
            let op = b.is_open;
            b.children.push(child.clone());
            (bg, op)
        };
        let mut fltk_ch = child.fltk_widget();
        if !is_open {
            fltk_ch.hide();
        }
        body_grp.add(&fltk_ch);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        Self::sync_intrinsic(this);
        Ok(())
    }

    pub fn layout_in_rect(this: &Rc<RefCell<Self>>, x: i32, y: i32, w: i32, h: i32) {
        let (
            is_open,
            padding,
            gap,
            mut outer_grp,
            mut header_btn,
            mut body_grp,
            children,
            closed,
        ) = {
            let b = this.borrow();
            (
                b.is_open,
                b.padding,
                b.gap,
                b.outer_group.clone(),
                b.header_btn.clone(),
                b.body_group.clone(),
                b.children.clone(),
                b.lifecycle.is_closed() || b.outer_group.was_deleted(),
            )
        };
        if closed || w <= 0 || h <= 0 {
            return;
        }

        outer_grp.resize(x, y, w, h);
        header_btn.resize(x, y, w, COLLAPSIBLE_HEADER_H.min(h));

        if !is_open || h <= COLLAPSIBLE_HEADER_H + 1 {
            for ch in &children {
                ch.set_native_visible(false);
            }
            body_grp.hide();
        } else {
            let body_y = y + COLLAPSIBLE_HEADER_H + 1;
            let body_h = (h - COLLAPSIBLE_HEADER_H - 1).max(1);
            body_grp.resize(x, body_y, w, body_h);
            body_grp.show();

            let inner_x = x + padding.left;
            let inner_w = (w - padding.left - padding.right).max(1);
            let mut cursor_y = body_y + padding.top;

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
        }
        outer_grp.init_sizes();
        outer_grp.redraw();
    }
}

struct CollapsibleContainerHandle(Rc<RefCell<CollapsibleNode>>);

impl ContainerNode for CollapsibleContainerHandle {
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
        self.0.borrow().outer_group.as_base_widget()
    }

    fn layout_in_rect(&self, x: i32, y: i32, w: i32, h: i32) {
        CollapsibleNode::layout_in_rect(&self.0, x, y, w, h);
    }

    fn add_child(&self, child: ChildElement) -> MfltkResult<()> {
        CollapsibleNode::add_child(&self.0, child)
    }

    fn request_relayout(&self) {
        CollapsibleNode::sync_intrinsic(&self.0);
        let (parent, closed) = {
            let b = self.0.borrow();
            (
                b.parent.clone(),
                b.lifecycle.is_closed() || b.outer_group.was_deleted(),
            )
        };
        if !closed {
            parent.request_relayout();
        }
    }
}

/// Expandable/collapsible card panel container usable standalone or inside an `Accordion`.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Collapsible {
    node: Rc<RefCell<CollapsibleNode>>,
    i18n_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_hook: Cell<bool>,
}

impl Collapsible {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        let b = self.node.borrow();
        if b.lifecycle.is_closed() || b.outer_group.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Collapsible '{}' belongs to a closed window or has been destroyed.",
                b.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Collapsible {
    #[new]
    #[pyo3(signature = (title, open=false, icon=None, padding=None, gap=10))]
    pub fn new(
        title: &str,
        open: bool,
        icon: Option<&str>,
        padding: Option<&Bound<'_, PyAny>>,
        gap: i32,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if gap < 0 {
            return Err(
                MfltkError::Layout(format!("Collapsible gap cannot be negative, got {gap}.")).into(),
            );
        }
        let pad_edges = match padding {
            Some(p) => PaddingEdges::extract_py(Some(p))?,
            None => PaddingEdges::uniform(16)?,
        };
        if let Some(ic) = icon {
            let pal = runtime::current_theme()?;
            let _ = build_icon_svg_markup(ic, pal.foreground)?;
        }

        let parent = runtime::current_container()?;
        let (container_id, widget_id) = runtime::next_entity_id("collapsible")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();
        let accordion_ctrl = parent.as_accordion_controller();

        let mut outer_group = fltk::group::Group::new(0, 0, 280, COLLAPSIBLE_HEADER_H, None);
        outer_group.set_frame(FrameType::NoBox);
        outer_group.super_draw(false);
        outer_group.make_resizable(false);
        outer_group.set_clip_children(true);
        outer_group.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut header_btn = fltk::widget::Widget::new(0, 0, 280, COLLAPSIBLE_HEADER_H, None);
        header_btn.set_frame(FrameType::NoBox);
        header_btn.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        outer_group.add(&header_btn);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut body_group = fltk::group::Group::new(0, COLLAPSIBLE_HEADER_H, 280, 1, None);
        body_group.set_frame(FrameType::NoBox);
        body_group.super_draw(false);
        body_group.make_resizable(false);
        body_group.set_clip_children(true);
        body_group.end();
        if !open {
            body_group.hide();
        }
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        outer_group.add(&body_group);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let self_constraints = Rc::new(RefCell::new(LayoutConstraints::new(
            280,
            COLLAPSIBLE_HEADER_H,
            false,
            true,
        )));

        let node = Rc::new(RefCell::new(CollapsibleNode {
            container_id,
            widget_id,
            title: title.to_string(),
            icon: icon.map(|s| s.trim().to_string()),
            is_open: open,
            hovered: false,
            focused: false,
            padding: pad_edges,
            gap,
            outer_group: outer_group.clone(),
            header_btn: header_btn.clone(),
            body_group: body_group.clone(),
            lifecycle: Rc::clone(&lifecycle),
            parent: parent.clone(),
            accordion_ctrl: accordion_ctrl.clone(),
            self_constraints: Rc::clone(&self_constraints),
            children: Vec::new(),
            entered: false,
            on_change: None,
        }));

        if let Some(ref ctrl) = accordion_ctrl {
            let sibling_already_open = ctrl.register(container_id, &node);
            if !ctrl.multiple && sibling_already_open && open {
                CollapsibleNode::set_open_silent(&node, false);
            }
        }

        let weak_for_hfw = Rc::downgrade(&node);
        self_constraints.borrow_mut().height_for_width = Some(Rc::new(move |avail_w: i32| {
            if let Some(strong) = weak_for_hfw.upgrade() {
                CollapsibleNode::measure_height_for_width(&strong, avail_w)
            } else {
                COLLAPSIBLE_HEADER_H
            }
        }));

        let weak_for_outer_draw = Rc::downgrade(&node);
        outer_group.draw(move |grp| {
            let full_redraw = grp.damage_type() != fltk::enums::Damage::Child;
            if full_redraw {
                let pal = runtime::current_theme_unchecked();
                let outer_surface = if parent_is_card {
                    pal.card
                } else {
                    pal.background
                };
                primitives::clear_surface(grp.x(), grp.y(), grp.w(), grp.h(), outer_surface);
                primitives::draw_rounded_box(
                    grp.x(),
                    grp.y(),
                    grp.w(),
                    grp.h(),
                    pal.radius_medium,
                    pal.card,
                    Some(pal.border),
                );
                let is_open = weak_for_outer_draw
                    .upgrade()
                    .is_some_and(|s| s.borrow().is_open);
                if is_open && grp.h() > COLLAPSIBLE_HEADER_H + 1 {
                    fltk::draw::draw_rect_fill(
                        grp.x() + 1,
                        grp.y() + COLLAPSIBLE_HEADER_H,
                        (grp.w() - 2).max(1),
                        1,
                        pal.border.to_fltk(),
                    );
                }
            }
            grp.draw_children();
        });

        body_group.draw(|bg| {
            bg.draw_children();
        });

        let weak_for_hdr_draw = Rc::downgrade(&node);
        header_btn.draw(move |hb| {
            let Some(strong) = weak_for_hdr_draw.upgrade() else {
                return;
            };
            let pal = runtime::current_theme_unchecked();
            let (title_txt, icon_opt, is_open, is_hovered, is_focused) = {
                let b = strong.borrow();
                (
                    b.title.clone(),
                    b.icon.clone(),
                    b.is_open,
                    b.hovered,
                    b.focused,
                )
            };

            if is_hovered {
                primitives::draw_rounded_box(
                    hb.x() + 3,
                    hb.y() + 3,
                    (hb.w() - 6).max(1),
                    (hb.h() - 6).max(1),
                    pal.radius_small,
                    pal.muted,
                    None,
                );
            }
            if is_focused {
                primitives::draw_focus_ring(
                    hb.x() + 1,
                    hb.y() + 1,
                    (hb.w() - 2).max(1),
                    (hb.h() - 2).max(1),
                    pal.radius_small,
                    pal.focus_ring,
                );
            }

            let mut text_x = hb.x() + 14;
            if let Some(ref ic) = icon_opt {
                draw_tinted_icon(
                    ic,
                    text_x,
                    hb.y() + (hb.h() - 16) / 2,
                    16,
                    pal.muted_foreground,
                );
                text_x += 24;
            }

            let text_w = (hb.x() + hb.w() - 34 - text_x).max(16);
            primitives::draw_label_text(
                &title_txt,
                text_x,
                hb.y(),
                text_w,
                hb.h(),
                Font::HelveticaBold,
                14,
                pal.foreground,
                Align::Left | Align::Inside | Align::Clip,
            );

            let cx = hb.x() + hb.w() - 18;
            let cy = hb.y() + hb.h() / 2;
            if is_open {
                primitives::draw_chevron_down(cx, cy, 4, pal.muted_foreground);
            } else {
                primitives::draw_chevron_right(cx, cy, 4, pal.muted_foreground);
            }
        });

        let weak_for_hdr_handle = Rc::downgrade(&node);
        let lc_for_handle = Rc::clone(&lifecycle);
        header_btn.handle(move |hb, ev| {
            if lc_for_handle.is_closed() {
                return false;
            }
            let Some(strong) = weak_for_hdr_handle.upgrade() else {
                return false;
            };
            match ev {
                FltkEvent::Enter => {
                    strong.borrow_mut().hovered = true;
                    if let Some(mut win) = hb.window() {
                        win.set_cursor(Cursor::Hand);
                    }
                    request_widget_redraw(hb);
                    true
                }
                FltkEvent::Leave => {
                    strong.borrow_mut().hovered = false;
                    if let Some(mut win) = hb.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    request_widget_redraw(hb);
                    true
                }
                FltkEvent::Focus => {
                    strong.borrow_mut().focused = is_keyboard_focus_event();
                    request_widget_redraw(hb);
                    true
                }
                FltkEvent::Unfocus => {
                    strong.borrow_mut().focused = false;
                    request_widget_redraw(hb);
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    let next = !strong.borrow().is_open;
                    CollapsibleNode::toggle_or_set(&strong, next, true);
                    true
                }
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    if key == Key::Enter || key == Key::from_char(' ') {
                        let next = !strong.borrow().is_open;
                        CollapsibleNode::toggle_or_set(&strong, next, true);
                        return true;
                    }
                    false
                }
                _ => false,
            }
        });

        let node_for_cleanup = Rc::clone(&node);
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if let Ok(mut b) = node_for_cleanup.try_borrow_mut() {
                b.on_change = None;
            }
        })?;

        let handle: Rc<dyn ContainerNode> = Rc::new(CollapsibleContainerHandle(Rc::clone(&node)));
        parent.add_child(ChildElement::Container {
            node: handle,
            constraints: self_constraints,
        })?;

        Ok(Self {
            node,
            i18n_slot: Rc::new(RefCell::new(None)),
            i18n_hook: Cell::new(false),
        })
    }

    fn __enter__<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut b = this.node.borrow_mut();
            if b.entered {
                return Err(MfltkError::Layout(
                    "Collapsible context is already active on the container stack.".to_string(),
                )
                .into());
            }
            b.entered = true;
        }
        let handle: Rc<dyn ContainerNode> =
            Rc::new(CollapsibleContainerHandle(Rc::clone(&slf.borrow().node)));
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
        let cid = {
            let mut b = self.node.borrow_mut();
            b.entered = false;
            b.container_id
        };
        runtime::pop_expected_container(cid)?;
        if exc_type.is_none() {
            CollapsibleNode::sync_intrinsic(&self.node);
            let parent = self.node.borrow().parent.clone();
            parent.request_relayout();
        }
        Ok(false)
    }

    #[getter]
    pub fn is_open(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.node.borrow().is_open)
    }

    #[pyo3(signature = (open=true))]
    pub fn set_open<'py>(slf: Bound<'py, Self>, open: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            CollapsibleNode::toggle_or_set(&this.node, open, false);
        }
        Ok(slf)
    }

    pub fn toggle<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let next = !this.node.borrow().is_open;
            CollapsibleNode::toggle_or_set(&this.node, next, false);
        }
        Ok(slf)
    }

    pub fn title<'py>(slf: Bound<'py, Self>, title: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_slot.borrow_mut() = None;
            let hdr = {
                let mut b = this.node.borrow_mut();
                b.title = title.to_string();
                b.header_btn.clone()
            };
            request_widget_redraw(&hdr);
        }
        Ok(slf)
    }

    pub fn set_title<'py>(slf: Bound<'py, Self>, title: &str) -> PyResult<Bound<'py, Self>> {
        Self::title(slf, title)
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
            let win_id = this.node.borrow().lifecycle.window_id;
            let weak_node = Rc::downgrade(&this.node);
            crate::i18n::bind_widget_i18n(
                win_id,
                &this.i18n_slot,
                &this.i18n_hook,
                binding,
                move |txt| {
                    if let Some(strong) = weak_node.upgrade() {
                        let hdr = {
                            let Ok(mut b) = strong.try_borrow_mut() else {
                                return;
                            };
                            b.title = txt;
                            b.header_btn.clone()
                        };
                        request_widget_redraw(&hdr);
                    }
                },
            )?;
        }
        Ok(slf)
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
                    "Collapsible.on_change expects a callable accepting an Event parameter."
                        .to_string(),
                )
                .into());
            }
            this.node.borrow_mut().on_change = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(MfltkError::Layout(format!(
                "Collapsible width must be > 0, got {width}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (sc, parent) = {
                let b = this.node.borrow();
                (Rc::clone(&b.self_constraints), b.parent.clone())
            };
            sc.borrow_mut().explicit_width = Some(width);
            parent.request_relayout();
        }
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (sc, w, parent) = {
                let b = this.node.borrow();
                (
                    Rc::clone(&b.self_constraints),
                    b.outer_group.as_base_widget(),
                    b.parent.clone(),
                )
            };
            set_constraints_visible(&sc, &w, &parent, visible);
        }
        Ok(slf)
    }

    pub fn tooltip<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let hdr = this.node.borrow().header_btn.clone();
            set_widget_tooltip(&hdr, text);
        }
        Ok(slf)
    }

    pub fn flex<'py>(slf: Bound<'py, Self>, weight: f32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (sc, parent) = {
                let b = this.node.borrow();
                (Rc::clone(&b.self_constraints), b.parent.clone())
            };
            set_constraints_flex(&sc, &parent, weight)?;
        }
        Ok(slf)
    }

    pub fn col_span<'py>(slf: Bound<'py, Self>, span: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (sc, parent) = {
                let b = this.node.borrow();
                (Rc::clone(&b.self_constraints), b.parent.clone())
            };
            set_constraints_col_span(&sc, &parent, span)?;
        }
        Ok(slf)
    }

    pub fn context_menu<'py>(
        slf: Bound<'py, Self>,
        menu: &ContextMenu,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (wid, w) = {
                let b = this.node.borrow();
                (b.lifecycle.window_id, b.outer_group.as_base_widget())
            };
            runtime::register_widget_context_menu(wid, w, menu.clone())?;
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
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.node.borrow().widget_id.clone())
    }
}

struct AccordionNode {
    container_id: u64,
    widget_id: String,
    gap: i32,
    controller: Rc<AccordionController>,
    fltk_group: fltk::group::Group,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    self_constraints: Rc<RefCell<LayoutConstraints>>,
    children: Vec<ChildElement>,
    entered: bool,
}

impl AccordionNode {
    fn measure_height_for_width(this: &Rc<RefCell<Self>>, avail_w: i32) -> i32 {
        let (gap, children) = {
            let b = this.borrow();
            (b.gap, b.children.clone())
        };
        let mut vis_count = 0usize;
        let mut sum_h = 0i32;
        for ch in &children {
            let c = ch.constraints().borrow();
            if !c.visible {
                continue;
            }
            let cw = c.explicit_width.unwrap_or(avail_w).min(avail_w).max(1);
            sum_h += c.effective_height_for_width(cw);
            vis_count += 1;
        }
        let gaps = if vis_count > 1 {
            gap * ((vis_count as i32) - 1)
        } else {
            0
        };
        (sum_h + gaps).max(COLLAPSIBLE_HEADER_H)
    }

    fn sync_intrinsic(this: &Rc<RefCell<Self>>) {
        let h = Self::measure_height_for_width(this, 320);
        let b = this.borrow();
        b.self_constraints.borrow_mut().intrinsic_height = h;
    }

    fn layout_in_rect(this: &Rc<RefCell<Self>>, x: i32, y: i32, w: i32, h: i32) {
        let (gap, mut grp, children, closed) = {
            let b = this.borrow();
            (
                b.gap,
                b.fltk_group.clone(),
                b.children.clone(),
                b.lifecycle.is_closed() || b.fltk_group.was_deleted(),
            )
        };
        if closed || w <= 0 || h <= 0 {
            return;
        }
        grp.resize(x, y, w, h);
        let mut cursor_y = y;
        for ch in &children {
            let is_vis = ch.constraints().borrow().visible;
            ch.set_native_visible(is_vis);
            if !is_vis {
                continue;
            }
            let (cw, ch_h) = {
                let c = ch.constraints().borrow();
                let tw = c.explicit_width.unwrap_or(w).min(w).max(1);
                (tw, c.effective_height_for_width(tw))
            };
            ch.apply_rect(x, cursor_y, cw, ch_h);
            cursor_y += ch_h + gap;
        }
        grp.init_sizes();
        grp.redraw();
    }
}

struct AccordionContainerHandle(Rc<RefCell<AccordionNode>>);

impl ContainerNode for AccordionContainerHandle {
    fn container_id(&self) -> u64 {
        self.0.borrow().container_id
    }

    fn lifecycle(&self) -> Rc<WindowLifecycle> {
        Rc::clone(&self.0.borrow().lifecycle)
    }

    fn surface_is_card(&self) -> bool {
        false
    }

    fn as_accordion_controller(&self) -> Option<Rc<AccordionController>> {
        Some(Rc::clone(&self.0.borrow().controller))
    }

    fn fltk_widget(&self) -> fltk::widget::Widget {
        self.0.borrow().fltk_group.as_base_widget()
    }

    fn layout_in_rect(&self, x: i32, y: i32, w: i32, h: i32) {
        AccordionNode::layout_in_rect(&self.0, x, y, w, h);
    }

    fn add_child(&self, child: ChildElement) -> MfltkResult<()> {
        let mut grp = {
            let mut b = self.0.borrow_mut();
            if b.lifecycle.is_closed() || b.fltk_group.was_deleted() {
                return Err(MfltkError::Lifecycle(
                    "Cannot add child to a destroyed Accordion.".to_string(),
                ));
            }
            let g = b.fltk_group.clone();
            b.children.push(child.clone());
            g
        };
        grp.add(&child.fltk_widget());
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        AccordionNode::sync_intrinsic(&self.0);
        Ok(())
    }

    fn request_relayout(&self) {
        AccordionNode::sync_intrinsic(&self.0);
        let (parent, closed) = {
            let b = self.0.borrow();
            (
                b.parent.clone(),
                b.lifecycle.is_closed() || b.fltk_group.was_deleted(),
            )
        };
        if !closed {
            parent.request_relayout();
        }
    }
}

/// Vertical Accordion container coordinating single-open (`multiple=False`) or multi-open `Collapsible` sections.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Accordion {
    node: Rc<RefCell<AccordionNode>>,
}

impl Accordion {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        let b = self.node.borrow();
        if b.lifecycle.is_closed() || b.fltk_group.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Accordion '{}' belongs to a closed window or has been destroyed.",
                b.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Accordion {
    #[new]
    #[pyo3(signature = (multiple=false, gap=8, width=None))]
    pub fn new(multiple: bool, gap: i32, width: Option<i32>) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if gap < 0 {
            return Err(
                MfltkError::Layout(format!("Accordion gap cannot be negative, got {gap}.")).into(),
            );
        }
        if let Some(w) = width {
            if w <= 0 {
                return Err(
                    MfltkError::Layout(format!("Accordion width must be > 0, got {w}.")).into(),
                );
            }
        }

        let parent = runtime::current_container()?;
        let (container_id, widget_id) = runtime::next_entity_id("accordion")?;
        let lifecycle = parent.lifecycle();

        let mut fltk_group = fltk::group::Group::new(0, 0, width.unwrap_or(280), 40, None);
        fltk_group.set_frame(FrameType::NoBox);
        fltk_group.super_draw(false);
        fltk_group.make_resizable(false);
        fltk_group.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        fltk_group.draw(|g| {
            g.draw_children();
        });

        let mut c_init = LayoutConstraints::new(width.unwrap_or(280), 40, false, true)
            .with_explicit_size(width, None);

        let controller = Rc::new(AccordionController {
            multiple,
            sections: RefCell::new(Vec::new()),
        });

        let self_constraints = Rc::new(RefCell::new(LayoutConstraints::new(280, 40, false, true)));
        let node = Rc::new(RefCell::new(AccordionNode {
            container_id,
            widget_id,
            gap,
            controller,
            fltk_group,
            lifecycle,
            parent: parent.clone(),
            self_constraints: Rc::clone(&self_constraints),
            children: Vec::new(),
            entered: false,
        }));

        let weak_for_hfw = Rc::downgrade(&node);
        c_init.height_for_width = Some(Rc::new(move |avail_w: i32| {
            if let Some(strong) = weak_for_hfw.upgrade() {
                AccordionNode::measure_height_for_width(&strong, avail_w)
            } else {
                COLLAPSIBLE_HEADER_H
            }
        }));
        *self_constraints.borrow_mut() = c_init;

        let handle: Rc<dyn ContainerNode> = Rc::new(AccordionContainerHandle(Rc::clone(&node)));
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
            let mut b = this.node.borrow_mut();
            if b.entered {
                return Err(MfltkError::Layout(
                    "Accordion context is already active on the container stack.".to_string(),
                )
                .into());
            }
            b.entered = true;
        }
        let handle: Rc<dyn ContainerNode> =
            Rc::new(AccordionContainerHandle(Rc::clone(&slf.borrow().node)));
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
        let cid = {
            let mut b = self.node.borrow_mut();
            b.entered = false;
            b.container_id
        };
        runtime::pop_expected_container(cid)?;
        if exc_type.is_none() {
            AccordionNode::sync_intrinsic(&self.node);
            let parent = self.node.borrow().parent.clone();
            parent.request_relayout();
        }
        Ok(false)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("Accordion width must be > 0, got {width}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (sc, parent) = {
                let b = this.node.borrow();
                (Rc::clone(&b.self_constraints), b.parent.clone())
            };
            sc.borrow_mut().explicit_width = Some(width);
            parent.request_relayout();
        }
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (sc, w, parent) = {
                let b = this.node.borrow();
                (
                    Rc::clone(&b.self_constraints),
                    b.fltk_group.as_base_widget(),
                    b.parent.clone(),
                )
            };
            set_constraints_visible(&sc, &w, &parent, visible);
        }
        Ok(slf)
    }

    pub fn flex<'py>(slf: Bound<'py, Self>, weight: f32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (sc, parent) = {
                let b = this.node.borrow();
                (Rc::clone(&b.self_constraints), b.parent.clone())
            };
            set_constraints_flex(&sc, &parent, weight)?;
        }
        Ok(slf)
    }

    pub fn col_span<'py>(slf: Bound<'py, Self>, span: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (sc, parent) = {
                let b = this.node.borrow();
                (Rc::clone(&b.self_constraints), b.parent.clone())
            };
            set_constraints_col_span(&sc, &parent, span)?;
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
}
