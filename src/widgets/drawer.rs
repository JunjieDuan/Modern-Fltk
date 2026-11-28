use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::flex::PaddingEdges;
use crate::widgets::image::draw_tinted_icon;
use crate::widgets::{ChildElement, ContainerFrame, ContainerNode};
use fltk::app::MouseButton;
use fltk::draw;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawerSide {
    Right,
    Left,
    Top,
    Bottom,
}

impl DrawerSide {
    pub fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "right" => Ok(Self::Right),
            "left" => Ok(Self::Left),
            "top" => Ok(Self::Top),
            "bottom" => Ok(Self::Bottom),
            other => Err(MfltkError::Layout(format!(
                "Invalid Drawer side '{other}': expected 'right', 'left', 'top', or 'bottom'."
            ))),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Left => "left",
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }

    pub fn code(self) -> u8 {
        match self {
            Self::Right => 0,
            Self::Left => 1,
            Self::Top => 2,
            Self::Bottom => 3,
        }
    }
}

pub struct DrawerNode {
    pub container_id: u64,
    pub widget_id: String,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub side: DrawerSide,
    pub size: i32,
    pub padding: PaddingEdges,
    pub gap: i32,
    pub closable: bool,
    pub cover_titlebar: bool,
    pub is_open: bool,
    pub last_rect: (i32, i32, i32, i32),
    pub panel_group: fltk::group::Group,
    pub header_widget: fltk::widget::Widget,
    pub lifecycle: Rc<WindowLifecycle>,
    pub children: Vec<ChildElement>,
    pub entered: bool,
    pub self_weak: Weak<RefCell<DrawerNode>>,
    pub on_open: Option<Py<PyAny>>,
    pub on_close: Option<Py<PyAny>>,
}

impl DrawerNode {
    pub fn header_height(&self) -> i32 {
        let has_title = self.title.as_ref().is_some_and(|s| !s.is_empty());
        let has_sub = self.subtitle.as_ref().is_some_and(|s| !s.is_empty());
        match (has_title, has_sub, self.closable) {
            (true, true, _) => 66,
            (true, false, _) | (false, true, _) => 48,
            (false, false, true) => 40,
            (false, false, false) => 0,
        }
    }

    pub fn compute_docked_rect(
        &self,
        win_w: i32,
        win_h: i32,
        border_inset: i32,
        top_chrome_inset: i32,
    ) -> (i32, i32, i32, i32) {
        let b = border_inset.max(0);
        let top_y = if self.cover_titlebar {
            b
        } else {
            top_chrome_inset.max(b)
        };
        let avail_x = b;
        let avail_w = (win_w - b * 2).max(64);
        let avail_h = (win_h - top_y - b).max(64);

        match self.side {
            DrawerSide::Right => {
                let dw = self.size.clamp(120.min(avail_w), avail_w);
                (avail_x + avail_w - dw, top_y, dw, avail_h)
            }
            DrawerSide::Left => {
                let dw = self.size.clamp(120.min(avail_w), avail_w);
                (avail_x, top_y, dw, avail_h)
            }
            DrawerSide::Top => {
                let dh = self.size.clamp(96.min(avail_h), avail_h);
                (avail_x, top_y, avail_w, dh)
            }
            DrawerSide::Bottom => {
                let dh = self.size.clamp(96.min(avail_h), avail_h);
                (avail_x, top_y + avail_h - dh, avail_w, dh)
            }
        }
    }

    pub fn layout_panel(this: &Rc<RefCell<Self>>, x: i32, y: i32, w: i32, h: i32) {
        let (hh, padding, gap, mut grp, mut hdr, children, closed) = {
            let mut b = this.borrow_mut();
            b.last_rect = (x, y, w, h);
            let hh_val = b.header_height();
            (
                hh_val,
                b.padding,
                b.gap,
                b.panel_group.clone(),
                b.header_widget.clone(),
                b.children.clone(),
                b.lifecycle.is_closed() || b.panel_group.was_deleted(),
            )
        };
        if closed || w <= 0 || h <= 0 {
            return;
        }

        grp.resize(x, y, w, h);
        if hh > 0 {
            hdr.resize(x, y, w, hh.min(h));
            hdr.show();
        } else {
            hdr.hide();
        }

        let body_x = x + padding.left;
        let body_y = y + hh + padding.top;
        let body_w = (w - padding.left - padding.right).max(1);
        let body_h = (h - hh - padding.top - padding.bottom).max(1);

        let mut visible: Vec<ChildElement> = Vec::with_capacity(children.len());
        for ch in &children {
            let is_vis = ch.constraints().borrow().visible;
            ch.set_native_visible(is_vis);
            if is_vis {
                visible.push(ch.clone());
            }
        }

        if !visible.is_empty() {
            let total_gaps = gap * ((visible.len().saturating_sub(1)) as i32);
            let mut fixed_sum = 0i32;
            let mut total_grow = 0.0f32;
            let mut measured_fixed: Vec<(i32, Option<f32>, i32)> = Vec::with_capacity(visible.len());

            for ch in &visible {
                let c = ch.constraints().borrow();
                let target_w = if let Some(ew) = c.explicit_width {
                    c.clamp_width(ew).min(body_w)
                } else if c.stretch_cross_by_default {
                    c.clamp_width(body_w).min(body_w)
                } else {
                    c.effective_width().min(body_w)
                };

                if let Some(eh) = c.explicit_height {
                    let fh = c.clamp_height(eh);
                    fixed_sum += fh;
                    measured_fixed.push((target_w, None, fh));
                } else if c.flex_grow > 0.0 {
                    total_grow += c.flex_grow;
                    measured_fixed.push((target_w, Some(c.flex_grow), 0));
                } else {
                    let fh = c.effective_height_for_width(target_w);
                    fixed_sum += fh;
                    measured_fixed.push((target_w, None, fh));
                }
            }

            let leftover = (body_h - fixed_sum - total_gaps).max(0);
            let mut cursor_y = body_y;
            for (ch, (tw, grow_opt, fixed_h)) in visible.iter().zip(measured_fixed) {
                let th = if let Some(grow) = grow_opt {
                    let share = if total_grow > 0.0 {
                        ((leftover as f32) * (grow / total_grow)).round() as i32
                    } else {
                        0
                    };
                    ch.constraints().borrow().clamp_height(share.max(1))
                } else {
                    fixed_h
                };
                ch.apply_rect(body_x, cursor_y, tw.max(1), th.max(1));
                cursor_y += th.max(1) + gap;
            }
        }

        grp.init_sizes();
        grp.redraw();
    }

    pub fn open_drawer(this: &Rc<RefCell<Self>>) {
        let (win_id, panel_widget, side_code, already_open) = {
            let b = this.borrow();
            if b.lifecycle.is_closed() || b.panel_group.was_deleted() {
                return;
            }
            (
                b.lifecycle.window_id,
                fltk::widget::Widget::from_dyn_widget(&b.panel_group),
                b.side.code(),
                b.is_open,
            )
        };
        let Some(panel_w) = panel_widget else {
            return;
        };
        let Some((overlay_host, win_w, win_h)) = runtime::window_overlay_and_size(win_id) else {
            return;
        };

        let (border_inset, top_inset) = overlay_host.chrome_insets();
        let rect = {
            let b = this.borrow();
            b.compute_docked_rect(win_w, win_h, border_inset, top_inset)
        };

        Self::layout_panel(this, rect.0, rect.1, rect.2, rect.3);
        this.borrow_mut().is_open = true;

        let weak_resize = Rc::downgrade(this);
        let ov_for_insets = overlay_host.clone();
        let on_resize = Rc::new(move |nw: i32, nh: i32| -> (i32, i32, i32, i32) {
            if let Some(strong) = weak_resize.upgrade() {
                let (bi, ti) = ov_for_insets.chrome_insets();
                let r = strong.borrow().compute_docked_rect(nw, nh, bi, ti);
                Self::layout_panel(&strong, r.0, r.1, r.2, r.3);
                r
            } else {
                (0, 0, 1, 1)
            }
        });

        let weak_dismiss = Rc::downgrade(this);
        let on_dismiss = Rc::new(move || {
            if let Some(strong) = weak_dismiss.upgrade() {
                let cb_info = {
                    let mut b = strong.borrow_mut();
                    let was_open = b.is_open;
                    b.is_open = false;
                    if was_open {
                        Python::with_gil(|py| {
                            b.on_close
                                .as_ref()
                                .map(|c| (c.clone_ref(py), b.widget_id.clone()))
                        })
                    } else {
                        None
                    }
                };
                if let Some((cb, wid)) = cb_info {
                    runtime::dispatch_event(&cb, Event::new(wid, "close", None, None));
                }
            }
        });

        overlay_host.open_sheet(
            rect,
            win_w,
            win_h,
            panel_w,
            side_code,
            on_resize,
            Some(on_dismiss),
        );

        if !already_open {
            let open_cb = Python::with_gil(|py| {
                let b = this.borrow();
                b.on_open
                    .as_ref()
                    .map(|c| (c.clone_ref(py), b.widget_id.clone()))
            });
            if let Some((cb, wid)) = open_cb {
                runtime::dispatch_event(&cb, Event::new(wid, "open", None, None));
            }
        }
    }

    pub fn close_drawer(this: &Rc<RefCell<Self>>) {
        let (is_open, win_id) = {
            let b = this.borrow();
            (b.is_open, b.lifecycle.window_id)
        };
        if is_open {
            if let Some((ov, _, _)) = runtime::window_overlay_and_size(win_id) {
                ov.dismiss();
            } else {
                this.borrow_mut().is_open = false;
            }
        }
    }
}

impl ContainerNode for RefCell<DrawerNode> {
    fn container_id(&self) -> u64 {
        self.borrow().container_id
    }

    fn lifecycle(&self) -> Rc<WindowLifecycle> {
        Rc::clone(&self.borrow().lifecycle)
    }

    fn surface_is_card(&self) -> bool {
        true
    }

    fn fltk_widget(&self) -> fltk::widget::Widget {
        fltk::widget::Widget::from_dyn_widget(&self.borrow().panel_group)
            .unwrap_or_else(|| fltk::widget::Widget::new(0, 0, 0, 0, None))
    }

    fn layout_in_rect(&self, _x: i32, _y: i32, _w: i32, _h: i32) {}

    fn add_child(&self, child: ChildElement) -> MfltkResult<()> {
        let mut grp = {
            let mut b = self.borrow_mut();
            if b.lifecycle.is_closed() || b.panel_group.was_deleted() {
                return Err(MfltkError::Lifecycle(
                    "Cannot add child to a closed Drawer.".to_string(),
                ));
            }
            b.children.push(child.clone());
            b.panel_group.clone()
        };
        let fw = child.fltk_widget();
        grp.add(&fw);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        Ok(())
    }

    fn request_relayout(&self) {
        let (is_open, rect, weak) = {
            let b = self.borrow();
            (b.is_open, b.last_rect, Weak::clone(&b.self_weak))
        };
        if is_open {
            if let Some(strong) = weak.upgrade() {
                DrawerNode::layout_panel(&strong, rect.0, rect.1, rect.2, rect.3);
                if let Some(mut win) = strong.borrow().panel_group.window() {
                    win.redraw();
                }
            }
        }
    }
}

/// Slide-out Sheet / Drawer overlay container docking flush to `'right'`, `'left'`, `'top'`, or
/// `'bottom'` of the owning `Window`, supporting nested `Select`/`DatePicker` popups without self-dismissal.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Drawer {
    node: Rc<RefCell<DrawerNode>>,
    i18n_title_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_sub_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_hook: Cell<bool>,
}

impl Drawer {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        let b = self.node.borrow();
        b.lifecycle.ensure_open(&b.widget_id)?;
        if b.panel_group.was_deleted() {
            return Err(MfltkError::Lifecycle(
                "Underlying Drawer panel was already deleted.".to_string(),
            ));
        }
        Ok(())
    }
}

#[pymethods]
impl Drawer {
    #[new]
    #[pyo3(signature = (title=None, subtitle=None, side="right", size=360, padding=None, gap=12, closable=true, cover_titlebar=false))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        title: Option<&str>,
        subtitle: Option<&str>,
        side: &str,
        size: i32,
        padding: Option<&Bound<'_, PyAny>>,
        gap: i32,
        closable: bool,
        cover_titlebar: bool,
    ) -> PyResult<Self> {
        let parent = runtime::require_active_container("Drawer")?;
        if size < 96 {
            return Err(MfltkError::Layout(format!(
                "Drawer size must be >= 96 logical pixels, got {size}."
            ))
            .into());
        }
        if gap < 0 {
            return Err(MfltkError::Layout(format!("Drawer gap must be >= 0, got {gap}.")).into());
        }
        let parsed_side = DrawerSide::parse(side)?;
        let parsed_padding = match padding {
            Some(p) => PaddingEdges::extract_py(Some(p))?,
            None => PaddingEdges::uniform(20)?,
        };

        let (container_id, widget_id) = runtime::next_entity_id("drawer")?;
        let lifecycle = parent.lifecycle();

        let mut panel_group = fltk::group::Group::new(0, 0, size, 320, None);
        panel_group.set_frame(FrameType::NoBox);
        panel_group.make_resizable(false);
        panel_group.hide();
        panel_group.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut header_widget = fltk::widget::Widget::new(0, 0, size, 48, None);
        header_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        panel_group.add(&header_widget);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let node = Rc::new(RefCell::new(DrawerNode {
            container_id,
            widget_id,
            title: title.map(str::to_string),
            subtitle: subtitle.map(str::to_string),
            side: parsed_side,
            size,
            padding: parsed_padding,
            gap,
            closable,
            cover_titlebar,
            is_open: false,
            last_rect: (0, 0, size, 320),
            panel_group: panel_group.clone(),
            header_widget: header_widget.clone(),
            lifecycle: Rc::clone(&lifecycle),
            children: Vec::new(),
            entered: false,
            self_weak: Weak::new(),
            on_open: None,
            on_close: None,
        }));
        node.borrow_mut().self_weak = Rc::downgrade(&node);

        let close_hovered = Rc::new(Cell::new(false));
        let weak_hdr_draw = Rc::downgrade(&node);
        let ch_draw = Rc::clone(&close_hovered);
        header_widget.draw(move |hw| {
            let Some(strong) = weak_hdr_draw.upgrade() else {
                return;
            };
            let palette = runtime::current_theme_unchecked();
            let (title_opt, sub_opt, closable_flag) = {
                let b = strong.borrow();
                (b.title.clone(), b.subtitle.clone(), b.closable)
            };
            let (hx, hy, hw_w, hh) = (hw.x(), hw.y(), hw.w(), hw.h());
            if hw_w <= 8 || hh <= 4 {
                return;
            }

            let right_reserve = if closable_flag { 44 } else { 16 };
            let text_w = (hw_w - 20 - right_reserve).max(16);

            let has_title = title_opt.as_ref().is_some_and(|s| !s.is_empty());
            let has_sub = sub_opt.as_ref().is_some_and(|s| !s.is_empty());

            if let Some(ref t) = title_opt {
                if !t.is_empty() {
                    let ty = if has_sub { hy + 12 } else { hy };
                    let th = if has_sub { 24 } else { hh };
                    primitives::draw_label_text(
                        t,
                        hx + 20,
                        ty,
                        text_w,
                        th,
                        Font::HelveticaBold,
                        15,
                        palette.foreground,
                        Align::Left | Align::Inside | Align::Clip,
                    );
                }
            }
            if let Some(ref sub) = sub_opt {
                if !sub.is_empty() {
                    let sy = if has_title { hy + 36 } else { hy };
                    let sh = if has_title { 20 } else { hh };
                    primitives::draw_label_text(
                        sub,
                        hx + 20,
                        sy,
                        text_w,
                        sh,
                        Font::Helvetica,
                        12,
                        palette.muted_foreground,
                        Align::Left | Align::Inside | Align::Clip,
                    );
                }
            }

            if closable_flag {
                let bx = hx + hw_w - 38;
                let by = hy + (hh - 28).max(8) / 2;
                if ch_draw.get() {
                    primitives::draw_rounded_box(
                        bx,
                        by,
                        28,
                        28,
                        palette.radius_small,
                        palette.secondary,
                        None,
                    );
                }
                draw_tinted_icon(
                    "close",
                    bx + 6,
                    by + 6,
                    16,
                    if ch_draw.get() {
                        palette.foreground
                    } else {
                        palette.muted_foreground
                    },
                );
            }

            draw::draw_rect_fill(
                hx,
                hy + hh - 1,
                hw_w,
                1,
                palette.border.to_fltk(),
            );
        });

        let weak_hdr_handle = Rc::downgrade(&node);
        let ch_handle = Rc::clone(&close_hovered);
        header_widget.handle(move |hw, ev| {
            let Some(strong) = weak_hdr_handle.upgrade() else {
                return false;
            };
            let is_closable = strong.borrow().closable;
            if !is_closable {
                return false;
            }
            let bx = hw.x() + hw.w() - 38;
            let by = hw.y() + (hw.h() - 28).max(8) / 2;
            let mx = runtime::ev_x();
            let my = runtime::ev_y();
            let hit = mx >= bx && mx < bx + 28 && my >= by && my < by + 28;

            match ev {
                FltkEvent::Enter => true,
                FltkEvent::Leave => {
                    if ch_handle.replace(false) {
                        hw.redraw();
                        if let Some(mut win) = hw.window() {
                            win.set_cursor(Cursor::Default);
                            win.redraw();
                        }
                    }
                    true
                }
                FltkEvent::Move => {
                    if ch_handle.replace(hit) != hit {
                        hw.redraw();
                        if let Some(mut win) = hw.window() {
                            win.set_cursor(if hit { Cursor::Hand } else { Cursor::Default });
                            win.redraw();
                        }
                    }
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left && hit => {
                    ch_handle.set(false);
                    DrawerNode::close_drawer(&strong);
                    true
                }
                _ => false,
            }
        });

        let win_id = lifecycle.window_id;
        let weak_cleanup = Rc::downgrade(&node);
        runtime::register_window_cleanup_hook(win_id, move || {
            if let Some(strong) = weak_cleanup.upgrade() {
                if let Ok(mut b) = strong.try_borrow_mut() {
                    b.on_open = None;
                    b.on_close = None;
                    b.is_open = false;
                    if !b.panel_group.was_deleted() && b.panel_group.parent().is_none() {
                        fltk::group::Group::delete(b.panel_group.clone());
                    }
                }
            }
        })?;

        Ok(Self {
            node,
            i18n_title_slot: Rc::new(RefCell::new(None)),
            i18n_sub_slot: Rc::new(RefCell::new(None)),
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
                    "Drawer context has already been entered and cannot be entered again."
                        .to_string(),
                )
                .into());
            }
            b.entered = true;
        }
        let concrete_rc = Rc::clone(&slf.borrow().node);
        let dyn_node: Rc<dyn ContainerNode> = concrete_rc;
        runtime::push_container(ContainerFrame::Generic(dyn_node))?;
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
        let cid = self.node.borrow().container_id;
        runtime::pop_expected_container(cid)?;
        Ok(false)
    }

    pub fn open<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            DrawerNode::open_drawer(&this.node);
        }
        Ok(slf)
    }

    pub fn close<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            DrawerNode::close_drawer(&this.node);
        }
        Ok(slf)
    }

    pub fn toggle<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if this.node.borrow().is_open {
                DrawerNode::close_drawer(&this.node);
            } else {
                DrawerNode::open_drawer(&this.node);
            }
        }
        Ok(slf)
    }

    #[pyo3(signature = (title=None))]
    pub fn set_title<'py>(
        slf: Bound<'py, Self>,
        title: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_title_slot.borrow_mut() = None;
            let (is_open, rect) = {
                let mut b = this.node.borrow_mut();
                b.title = title.map(str::to_string);
                (b.is_open, b.last_rect)
            };
            if is_open {
                DrawerNode::layout_panel(&this.node, rect.0, rect.1, rect.2, rect.3);
            }
        }
        Ok(slf)
    }

    #[pyo3(signature = (subtitle=None))]
    pub fn set_subtitle<'py>(
        slf: Bound<'py, Self>,
        subtitle: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_sub_slot.borrow_mut() = None;
            let (is_open, rect) = {
                let mut b = this.node.borrow_mut();
                b.subtitle = subtitle.map(str::to_string);
                (b.is_open, b.last_rect)
            };
            if is_open {
                DrawerNode::layout_panel(&this.node, rect.0, rect.1, rect.2, rect.3);
            }
        }
        Ok(slf)
    }

    #[pyo3(signature = (title_key, subtitle_key=None, **kwargs))]
    pub fn i18n<'py>(
        slf: Bound<'py, Self>,
        title_key: &str,
        subtitle_key: Option<&str>,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let params = crate::i18n::extract_i18n_kwargs(kwargs);
        let t_bind = crate::i18n::I18nBinding::new(title_key, params.clone());
        let s_bind = subtitle_key.map(|sk| crate::i18n::I18nBinding::new(sk, params));
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let init_t = t_bind.resolve();
            let init_s = s_bind.as_ref().map(crate::i18n::I18nBinding::resolve);
            *this.i18n_title_slot.borrow_mut() = Some(t_bind);
            *this.i18n_sub_slot.borrow_mut() = s_bind;
            let (win_id, is_open, rect) = {
                let mut b = this.node.borrow_mut();
                b.title = Some(init_t);
                if let Some(s) = init_s {
                    b.subtitle = Some(s);
                }
                (b.lifecycle.window_id, b.is_open, b.last_rect)
            };
            if is_open {
                DrawerNode::layout_panel(&this.node, rect.0, rect.1, rect.2, rect.3);
            }
            if !this.i18n_hook.replace(true) {
                let t_slot = Rc::clone(&this.i18n_title_slot);
                let s_slot = Rc::clone(&this.i18n_sub_slot);
                let weak_node = Rc::downgrade(&this.node);
                runtime::register_window_locale_hook(win_id, move |_loc| {
                    let Some(strong) = weak_node.upgrade() else {
                        return;
                    };
                    let next_t = t_slot.borrow().as_ref().map(crate::i18n::I18nBinding::resolve);
                    let next_s = s_slot.borrow().as_ref().map(crate::i18n::I18nBinding::resolve);
                    let (open_now, r_now) = {
                        let Ok(mut b) = strong.try_borrow_mut() else {
                            return;
                        };
                        if let Some(t) = next_t {
                            b.title = Some(t);
                        }
                        if let Some(s) = next_s {
                            b.subtitle = Some(s);
                        }
                        (b.is_open, b.last_rect)
                    };
                    if open_now {
                        DrawerNode::layout_panel(&strong, r_now.0, r_now.1, r_now.2, r_now.3);
                    }
                })?;
            }
        }
        Ok(slf)
    }

    pub fn set_size<'py>(slf: Bound<'py, Self>, size: i32) -> PyResult<Bound<'py, Self>> {
        if size < 96 {
            return Err(MfltkError::Layout(format!(
                "Drawer size must be >= 96 logical pixels, got {size}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let was_open = {
                let mut b = this.node.borrow_mut();
                b.size = size;
                b.is_open
            };
            if was_open {
                DrawerNode::open_drawer(&this.node);
            }
        }
        Ok(slf)
    }

    pub fn on_open<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "Drawer.on_open expects a callable accepting an Event parameter.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.node.borrow_mut().on_open = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn on_close<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "Drawer.on_close expects a callable accepting an Event parameter.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.node.borrow_mut().on_close = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    #[getter]
    pub fn is_open(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.node.borrow().is_open)
    }

    #[getter]
    pub fn side(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.node.borrow().side.as_str().to_string())
    }

    #[getter]
    pub fn size(&self) -> PyResult<i32> {
        self.ensure_alive()?;
        Ok(self.node.borrow().size)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let b = self.node.borrow();
        if b.is_open {
            Ok((
                b.panel_group.x(),
                b.panel_group.y(),
                b.panel_group.w(),
                b.panel_group.h(),
            ))
        } else {
            Ok((0, 0, 0, 0))
        }
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.node.borrow().widget_id.clone())
    }
}
