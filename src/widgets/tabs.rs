use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::flex::{FlexAlign, FlexContainerHandle, FlexDirection, FlexJustify, FlexNode, PaddingEdges};
use crate::widgets::{
    is_keyboard_focus_event, request_widget_redraw, ChildElement, ContainerFrame, ContainerNode,
    LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const DEFAULT_TAB_BAR_HEIGHT: i32 = 36;
const DEFAULT_TAB_BAR_GAP: i32 = 10;
const DEFAULT_TAB_PAD_X: i32 = 16;

fn compute_tab_segments(
    titles: &[String],
    bx: i32,
    bw: i32,
    full_width: bool,
    tab_pad_x: i32,
) -> (i32, Vec<(i32, i32)>) {
    let count = titles.len();
    if count == 0 || bw <= 8 {
        return (bw.max(0), Vec::new());
    }
    let inset = 4;
    let avail_track = (bw - inset * 2).max(count as i32);
    if full_width {
        let seg_w = avail_track / (count as i32);
        let mut out = Vec::with_capacity(count);
        for idx in 0..count {
            let sx = bx + inset + (idx as i32) * seg_w;
            let sw = if idx + 1 == count {
                bx + bw - inset - sx
            } else {
                seg_w
            };
            out.push((sx, sw.max(1)));
        }
        return (bw, out);
    }

    fltk::draw::set_font(Font::HelveticaBold, 13);
    let mut natural_widths = Vec::with_capacity(count);
    let mut total_natural = 0i32;
    for t in titles {
        let (mw, _) = fltk::draw::measure(t, false);
        let fallback = (t.chars().count() as i32) * 9;
        let tw = (if mw > 0 { mw } else { fallback } + tab_pad_x * 2).max(52);
        natural_widths.push(tw);
        total_natural += tw;
    }

    if total_natural <= avail_track {
        let mut cx = bx + inset;
        let mut out = Vec::with_capacity(count);
        for nw in natural_widths {
            out.push((cx, nw));
            cx += nw;
        }
        let list_w = (total_natural + inset * 2).min(bw);
        (list_w, out)
    } else {
        let mut cx = bx + inset;
        let mut out = Vec::with_capacity(count);
        for (idx, nw) in natural_widths.iter().enumerate() {
            let sw = if idx + 1 == count {
                (bx + bw - inset - cx).max(1)
            } else {
                (((i64::from(*nw) * i64::from(avail_track)) / i64::from(total_natural.max(1)))
                    as i32)
                    .max(1)
            };
            out.push((cx, sw));
            cx += sw;
        }
        (bw, out)
    }
}

struct TabEntry {
    title: String,
    panel: Rc<RefCell<FlexNode>>,
}

struct TabsState {
    container_id: u64,
    widget_id: String,
    active_index: usize,
    hovered_index: Option<usize>,
    focused: bool,
    full_width: bool,
    tab_bar_height: i32,
    tab_bar_gap: i32,
    tab_pad_x: i32,
    radius: Option<i32>,
    surface_is_card: bool,
    outer_group: fltk::group::Group,
    header_bar: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    self_constraints: Rc<RefCell<LayoutConstraints>>,
    tabs: Vec<TabEntry>,
    on_change: Option<Py<PyAny>>,
    entered: bool,
}

pub struct TabsController {
    state: Rc<RefCell<TabsState>>,
}

impl TabsController {
    fn sync_panel_visibility_and_layout(&self) {
        let (tabs_snapshot, active_idx, bar_h, bar_gap, outer_grp, mut header_bar, is_closed) = {
            let st = self.state.borrow();
            (
                st.tabs
                    .iter()
                    .map(|t| Rc::clone(&t.panel))
                    .collect::<Vec<_>>(),
                st.active_index,
                st.tab_bar_height,
                st.tab_bar_gap,
                st.outer_group.clone(),
                st.header_bar.clone(),
                st.lifecycle.is_closed() || st.outer_group.was_deleted(),
            )
        };
        if is_closed {
            return;
        }
        // CRITICAL: Always read live coordinates from `outer_grp` rather than any cached `last_rect`,
        // because an ancestor `Fl_Scroll::scroll_to()` translates `outer_grp.x()/y()` natively without
        // invoking `ContainerNode::layout_in_rect`!
        let (x, y, w, h) = (
            outer_grp.x(),
            outer_grp.y(),
            outer_grp.w(),
            outer_grp.h(),
        );
        if w > 0 && h > 0 && !header_bar.was_deleted() {
            header_bar.resize(x, y, w, bar_h.min(h));
        }
        let content_y = y + bar_h + bar_gap;
        let content_h = (h - bar_h - bar_gap).max(0);

        for (idx, panel_rc) in tabs_snapshot.iter().enumerate() {
            let mut fltk_grp = panel_rc.borrow().fltk_group.clone();
            if idx == active_idx {
                fltk_grp.show();
                if w > 0 && content_h > 0 {
                    FlexNode::layout_in_rect(panel_rc, x, content_y, w, content_h);
                }
            } else {
                fltk_grp.hide();
            }
        }
        if !outer_grp.was_deleted() {
            let mut og = outer_grp.clone();
            og.init_sizes();
            request_widget_redraw(&outer_grp.as_base_widget());
        }
    }

    fn select_tab(&self, new_index: usize, emit_callback: bool) -> MfltkResult<()> {
        let maybe_cb = {
            let mut st = self.state.borrow_mut();
            if new_index >= st.tabs.len() {
                return Err(MfltkError::Layout(format!(
                    "Tab index {new_index} out of range (count = {}).",
                    st.tabs.len()
                )));
            }
            let changed = st.active_index != new_index;
            st.active_index = new_index;
            if emit_callback && changed {
                let title = st.tabs[new_index].title.clone();
                let wid = st.widget_id.clone();
                Python::with_gil(|py| {
                    st.on_change
                        .as_ref()
                        .map(|cb| (cb.clone_ref(py), wid, title))
                })
            } else {
                None
            }
        };

        self.sync_panel_visibility_and_layout();

        if let Some((cb, wid, title)) = maybe_cb {
            let ev = Event::new(wid, "change", None, None)
                .with_text(title)
                .with_index(Some(new_index));
            runtime::dispatch_event(&cb, ev);
        }
        Ok(())
    }

    fn register_tab_page(
        self: &Rc<Self>,
        title: &str,
        padding: PaddingEdges,
        gap: i32,
        align: FlexAlign,
        justify: FlexJustify,
    ) -> MfltkResult<(Rc<RefCell<FlexNode>>, usize)> {
        let (lifecycle, surface_is_card, mut outer_group, tab_idx, is_active) = {
            let st = self.state.borrow();
            if st.lifecycle.is_closed() || st.outer_group.was_deleted() {
                return Err(MfltkError::Lifecycle(
                    "Cannot add Tab to a destroyed Tabs container.".to_string(),
                ));
            }
            let idx = st.tabs.len();
            (
                Rc::clone(&st.lifecycle),
                st.surface_is_card,
                st.outer_group.clone(),
                idx,
                idx == st.active_index,
            )
        };

        let (panel_id, panel_wid) = runtime::next_entity_id("tab")?;
        let mut fltk_group = fltk::group::Group::default_fill();
        fltk_group.set_frame(FrameType::NoBox);
        fltk_group.make_resizable(false);
        fltk_group.set_clip_children(true);
        if !is_active {
            fltk_group.hide();
        }
        fltk_group.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        outer_group.add(&fltk_group);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let self_constraints = Rc::new(RefCell::new(LayoutConstraints::new(240, 120, true, true)));

        let parent_frame = ContainerFrame::Generic(Rc::clone(self) as Rc<dyn ContainerNode>);
        let panel_node = Rc::new(RefCell::new(FlexNode {
            container_id: panel_id,
            widget_id: panel_wid,
            direction: FlexDirection::Column,
            padding,
            gap,
            align,
            justify,
            card_radius: None,
            surface_is_card,
            fltk_group,
            lifecycle,
            parent: parent_frame,
            self_constraints,
            children: Vec::new(),
            entered: false,
        }));

        {
            let mut st = self.state.borrow_mut();
            st.tabs.push(TabEntry {
                title: title.to_string(),
                panel: Rc::clone(&panel_node),
            });
            if tab_idx == st.active_index {
                st.header_bar.clone().redraw();
            }
        }

        Ok((panel_node, tab_idx))
    }

    fn set_tab_title(&self, index: usize, title: &str) -> MfltkResult<()> {
        let mut bar = {
            let mut st = self.state.borrow_mut();
            if index >= st.tabs.len() {
                return Err(MfltkError::Layout(format!(
                    "Tab index {index} out of range (count = {}).",
                    st.tabs.len()
                )));
            }
            st.tabs[index].title = title.to_string();
            st.header_bar.clone()
        };
        if !bar.was_deleted() {
            bar.redraw();
        }
        Ok(())
    }
}

impl ContainerNode for TabsController {
    fn container_id(&self) -> u64 {
        self.state.borrow().container_id
    }

    fn lifecycle(&self) -> Rc<WindowLifecycle> {
        Rc::clone(&self.state.borrow().lifecycle)
    }

    fn surface_is_card(&self) -> bool {
        self.state.borrow().surface_is_card
    }

    fn as_tabs_controller(&self) -> Option<Rc<TabsController>> {
        // Reconstruct via inner shared state so Tab can attach cleanly.
        Some(Rc::new(TabsController {
            state: Rc::clone(&self.state),
        }))
    }

    fn fltk_widget(&self) -> fltk::widget::Widget {
        self.state.borrow().outer_group.as_base_widget()
    }

    fn layout_in_rect(&self, x: i32, y: i32, w: i32, h: i32) {
        let (mut outer_group, mut header_bar, bar_h, is_closed) = {
            let st = self.state.borrow();
            (
                st.outer_group.clone(),
                st.header_bar.clone(),
                st.tab_bar_height,
                st.lifecycle.is_closed() || st.outer_group.was_deleted(),
            )
        };
        if is_closed || w <= 0 || h <= 0 {
            return;
        }
        outer_group.resize(x, y, w, h);
        header_bar.resize(x, y, w, bar_h.min(h));
        self.sync_panel_visibility_and_layout();
    }

    fn add_child(&self, _child: ChildElement) -> MfltkResult<()> {
        Err(MfltkError::Layout(
            "Direct widgets inside 'with Tabs(...):' are not allowed; wrap each tab's content in 'with Tab(\"Title\"):'."
                .to_string(),
        ))
    }

    fn request_relayout(&self) {
        let (parent, is_closed) = {
            let st = self.state.borrow();
            (
                st.parent.clone(),
                st.lifecycle.is_closed() || st.outer_group.was_deleted(),
            )
        };
        if !is_closed {
            self.sync_panel_visibility_and_layout();
            parent.request_relayout();
        }
    }
}

/// Shadcn-inspired segmented tab bar & panel container.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Tabs {
    controller: Rc<TabsController>,
}

impl Tabs {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        let st = self.controller.state.borrow();
        if st.lifecycle.is_closed() || st.outer_group.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Tabs '{}' belongs to a closed window or has been destroyed.",
                st.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Tabs {
    #[new]
    #[pyo3(signature = (active=0, fill=true, width=None, height=None, full_width=false))]
    pub fn new(
        active: usize,
        fill: bool,
        width: Option<i32>,
        height: Option<i32>,
        full_width: bool,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;

        if let Some(w) = width {
            if w <= 0 {
                return Err(MfltkError::Layout(format!("Tabs width must be > 0, got {w}.")).into());
            }
        }
        if let Some(h) = height {
            if h <= 0 {
                return Err(
                    MfltkError::Layout(format!("Tabs height must be > 0, got {h}.")).into(),
                );
            }
        }

        let (container_id, widget_id) = runtime::next_entity_id("tabs")?;
        let lifecycle = parent.lifecycle();
        let surface_is_card = parent.surface_is_card();

        let mut outer_group = fltk::group::Group::default_fill();
        outer_group.set_frame(FrameType::NoBox);
        outer_group.make_resizable(false);
        outer_group.set_clip_children(true);
        outer_group.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut header_bar = fltk::widget::Widget::default().with_size(240, DEFAULT_TAB_BAR_HEIGHT);
        header_bar.set_frame(FrameType::NoBox);
        header_bar.visible_focus(true);
        outer_group.add(&header_bar);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let self_constraints = Rc::new(RefCell::new(
            LayoutConstraints::new(width.unwrap_or(320), height.unwrap_or(220), fill, true)
                .with_explicit_size(width, height),
        ));

        let state = Rc::new(RefCell::new(TabsState {
            container_id,
            widget_id,
            active_index: active,
            hovered_index: None,
            focused: false,
            full_width,
            tab_bar_height: DEFAULT_TAB_BAR_HEIGHT,
            tab_bar_gap: DEFAULT_TAB_BAR_GAP,
            tab_pad_x: DEFAULT_TAB_PAD_X,
            radius: None,
            surface_is_card,
            outer_group,
            header_bar: header_bar.clone(),
            lifecycle: Rc::clone(&lifecycle),
            parent: parent.clone(),
            self_constraints: Rc::clone(&self_constraints),
            tabs: Vec::new(),
            on_change: None,
            entered: false,
        }));

        let controller = Rc::new(TabsController {
            state: Rc::clone(&state),
        });

        let state_for_draw = Rc::clone(&state);
        header_bar.draw(move |bar| {
            let palette = runtime::current_theme_unchecked();
            let (titles, active_idx, hovered_idx, is_focused, is_full_w, pad_x, custom_r, is_card) = {
                let st = state_for_draw.borrow();
                (
                    st.tabs.iter().map(|t| t.title.clone()).collect::<Vec<_>>(),
                    st.active_index,
                    st.hovered_index,
                    st.focused,
                    st.full_width,
                    st.tab_pad_x,
                    st.radius,
                    st.surface_is_card,
                )
            };

            let outer_surface = if is_card {
                palette.card
            } else {
                palette.background
            };
            primitives::clear_surface(bar.x(), bar.y(), bar.w(), bar.h(), outer_surface);

            if titles.is_empty() {
                return;
            }
            let (list_w, segs) =
                compute_tab_segments(&titles, bar.x(), bar.w(), is_full_w, pad_x);
            let outer_r = custom_r.unwrap_or(palette.radius_medium);
            let inner_r = custom_r
                .map(|r| (r - 2).max(0))
                .unwrap_or(palette.radius_small);

            primitives::draw_rounded_box(
                bar.x(),
                bar.y(),
                list_w.max(1),
                bar.h(),
                outer_r,
                palette.muted,
                Some(palette.border),
            );

            let inset = 4;
            let sy = bar.y() + inset;
            let sh = (bar.h() - inset * 2).max(1);

            for (idx, (title, &(sx, sw))) in titles.iter().zip(segs.iter()).enumerate() {
                if idx == active_idx {
                    primitives::draw_rounded_box(
                        sx,
                        sy,
                        sw,
                        sh,
                        inner_r,
                        palette.card,
                        Some(palette.border),
                    );
                    if is_focused {
                        primitives::draw_focus_ring(
                            sx,
                            sy,
                            sw,
                            sh,
                            inner_r,
                            palette.focus_ring,
                        );
                    }
                    primitives::draw_label_text(
                        title,
                        sx + 6,
                        sy,
                        (sw - 12).max(0),
                        sh,
                        Font::HelveticaBold,
                        13,
                        palette.foreground,
                        Align::Center | Align::Inside | Align::Clip,
                    );
                } else {
                    let fg = if hovered_idx == Some(idx) {
                        palette.foreground
                    } else {
                        palette.muted_foreground
                    };
                    primitives::draw_label_text(
                        title,
                        sx + 6,
                        sy,
                        (sw - 12).max(0),
                        sh,
                        Font::Helvetica,
                        13,
                        fg,
                        Align::Center | Align::Inside | Align::Clip,
                    );
                }
            }
        });

        let ctrl_for_handle = Rc::clone(&controller);
        let lifecycle_for_handle = Rc::clone(&lifecycle);
        header_bar.handle(move |bar, ev| {
            if lifecycle_for_handle.is_closed() {
                return false;
            }
            let (bx, bw) = (bar.x(), bar.w());
            let hit_tab = |mx: i32, st: &TabsState| -> Option<usize> {
                let titles: Vec<String> = st.tabs.iter().map(|t| t.title.clone()).collect();
                let (_, segs) =
                    compute_tab_segments(&titles, bx, bw, st.full_width, st.tab_pad_x);
                segs.iter()
                    .position(|&(sx, sw)| mx >= sx && mx < sx + sw)
            };

            match ev {
                FltkEvent::Enter => {
                    true
                }
                FltkEvent::Move => {
                    let mx = runtime::ev_x();
                    let (changed, hit_any) = {
                        let mut st = ctrl_for_handle.state.borrow_mut();
                        let hit = hit_tab(mx, &st);
                        let ch = st.hovered_index != hit;
                        st.hovered_index = hit;
                        (ch, hit.is_some())
                    };
                    if let Some(mut win) = bar.window() {
                        win.set_cursor(if hit_any { Cursor::Hand } else { Cursor::Default });
                    }
                    if changed {
                        bar.redraw();
                    }
                    true
                }
                FltkEvent::Leave => {
                    ctrl_for_handle.state.borrow_mut().hovered_index = None;
                    if let Some(mut win) = bar.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    bar.redraw();
                    true
                }
                FltkEvent::Focus => {
                    ctrl_for_handle.state.borrow_mut().focused = is_keyboard_focus_event();
                    request_widget_redraw(bar);
                    true
                }
                FltkEvent::Unfocus => {
                    ctrl_for_handle.state.borrow_mut().focused = false;
                    request_widget_redraw(bar);
                    true
                }
                FltkEvent::Push => {
                    if runtime::ev_mouse_button() != MouseButton::Left {
                        return false;
                    }
                    let _ = bar.take_focus();
                    let hit = {
                        let st = ctrl_for_handle.state.borrow();
                        hit_tab(runtime::ev_x(), &st)
                    };
                    if let Some(idx) = hit {
                        let _ = ctrl_for_handle.select_tab(idx, true);
                    }
                    true
                }
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    let next_idx = {
                        let st = ctrl_for_handle.state.borrow();
                        let count = st.tabs.len();
                        if count == 0 {
                            None
                        } else if key == Key::Right {
                            Some((st.active_index + 1) % count)
                        } else if key == Key::Left {
                            Some((st.active_index + count - 1) % count)
                        } else {
                            None
                        }
                    };
                    if let Some(idx) = next_idx {
                        let _ = ctrl_for_handle.select_tab(idx, true);
                        return true;
                    }
                    false
                }
                _ => false,
            }
        });

        let state_for_cleanup = Rc::clone(&state);
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if let Ok(mut st) = state_for_cleanup.try_borrow_mut() {
                st.on_change = None;
            }
        })?;

        let handle: Rc<dyn ContainerNode> = Rc::clone(&controller) as Rc<dyn ContainerNode>;
        parent.add_child(ChildElement::Container {
            node: handle,
            constraints: self_constraints,
        })?;

        Ok(Self { controller })
    }

    fn __enter__<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.controller.state.borrow_mut();
            if st.entered {
                return Err(MfltkError::Layout(
                    "Tabs context has already been entered and cannot be entered again.".to_string(),
                )
                .into());
            }
            st.entered = true;
        }
        let handle: Rc<dyn ContainerNode> =
            Rc::clone(&slf.borrow().controller) as Rc<dyn ContainerNode>;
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
        let container_id = self.controller.state.borrow().container_id;
        runtime::pop_expected_container(container_id)?;
        if exc_type.is_none() {
            {
                let mut st = self.controller.state.borrow_mut();
                if !st.tabs.is_empty() && st.active_index >= st.tabs.len() {
                    st.active_index = 0;
                }
            }
            self.controller.request_relayout();
        }
        Ok(false)
    }

    #[getter]
    pub fn active(&self) -> PyResult<usize> {
        self.ensure_alive()?;
        Ok(self.controller.state.borrow().active_index)
    }

    #[getter]
    pub fn active_title(&self) -> PyResult<Option<String>> {
        self.ensure_alive()?;
        let st = self.controller.state.borrow();
        Ok(st.tabs.get(st.active_index).map(|t| t.title.clone()))
    }

    pub fn set_active<'py>(slf: Bound<'py, Self>, index: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.controller.select_tab(index, false)?;
        }
        Ok(slf)
    }

    pub fn set_tab_title<'py>(
        slf: Bound<'py, Self>,
        index: usize,
        title: &str,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.controller.set_tab_title(index, title)?;
        }
        Ok(slf)
    }

    #[pyo3(signature = (full_width=true))]
    pub fn full_width<'py>(slf: Bound<'py, Self>, full_width: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut bar = {
                let mut st = this.controller.state.borrow_mut();
                st.full_width = full_width;
                st.header_bar.clone()
            };
            bar.redraw();
        }
        Ok(slf)
    }

    pub fn tab_padding<'py>(slf: Bound<'py, Self>, pad_x: i32) -> PyResult<Bound<'py, Self>> {
        if pad_x < 0 {
            return Err(MfltkError::Layout(format!(
                "Tabs tab_padding must be >= 0, got {pad_x}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut bar = {
                let mut st = this.controller.state.borrow_mut();
                st.tab_pad_x = pad_x;
                st.header_bar.clone()
            };
            bar.redraw();
        }
        Ok(slf)
    }

    pub fn tab_height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if height < 24 {
            return Err(MfltkError::Layout(format!(
                "Tabs tab_height must be >= 24, got {height}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.controller.state.borrow_mut().tab_bar_height = height;
            this.controller.sync_panel_visibility_and_layout();
        }
        Ok(slf)
    }

    pub fn gap<'py>(slf: Bound<'py, Self>, gap: i32) -> PyResult<Bound<'py, Self>> {
        if gap < 0 {
            return Err(MfltkError::Layout(format!("Tabs gap must be >= 0, got {gap}.")).into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.controller.state.borrow_mut().tab_bar_gap = gap;
            this.controller.sync_panel_visibility_and_layout();
        }
        Ok(slf)
    }

    pub fn radius<'py>(slf: Bound<'py, Self>, radius: i32) -> PyResult<Bound<'py, Self>> {
        if radius < 0 {
            return Err(
                MfltkError::Layout(format!("Tabs radius must be >= 0, got {radius}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut bar = {
                let mut st = this.controller.state.borrow_mut();
                st.radius = Some(radius);
                st.header_bar.clone()
            };
            bar.redraw();
        }
        Ok(slf)
    }

    pub fn tab_bounds(&self, index: usize) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let st = self.controller.state.borrow();
        if index >= st.tabs.len() {
            return Err(MfltkError::Layout(format!(
                "Tab index {index} out of range (count = {}).",
                st.tabs.len()
            ))
            .into());
        }
        let titles: Vec<String> = st.tabs.iter().map(|t| t.title.clone()).collect();
        let (_, segs) = compute_tab_segments(
            &titles,
            st.header_bar.x(),
            st.header_bar.w(),
            st.full_width,
            st.tab_pad_x,
        );
        let (sx, sw) = segs[index];
        let inset = 4;
        Ok((
            sx,
            st.header_bar.y() + inset,
            sw,
            (st.header_bar.h() - inset * 2).max(1),
        ))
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
                    "Tabs.on_change expects a callable accepting an Event parameter.".to_string(),
                )
                .into());
            }
            this.controller.state.borrow_mut().on_change = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(MfltkError::Layout(format!("Tabs width must be > 0, got {width}.")).into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let rc = Rc::clone(&this.controller.state.borrow().self_constraints);
            rc.borrow_mut().explicit_width = Some(width);
            this.controller.request_relayout();
        }
        Ok(slf)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if height <= 0 {
            return Err(
                MfltkError::Layout(format!("Tabs height must be > 0, got {height}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let rc = Rc::clone(&this.controller.state.borrow().self_constraints);
            rc.borrow_mut().explicit_height = Some(height);
            this.controller.request_relayout();
        }
        Ok(slf)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let g = &self.controller.state.borrow().outer_group;
        Ok((g.x(), g.y(), g.w(), g.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.controller.state.borrow().widget_id.clone())
    }
}

/// Individual tab page context created inside `with Tabs(...):`.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Tab {
    node: Rc<RefCell<FlexNode>>,
    tabs_ctrl: Rc<TabsController>,
    tab_index: usize,
    i18n_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_hook: Cell<bool>,
}

impl Tab {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        let borrow = self.node.borrow();
        if borrow.lifecycle.is_closed() || borrow.fltk_group.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Tab '{}' belongs to a closed window or has been destroyed.",
                borrow.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Tab {
    #[new]
    #[pyo3(signature = (title, padding=None, gap=12, align="stretch", justify="start"))]
    pub fn new(
        title: &str,
        padding: Option<&Bound<'_, PyAny>>,
        gap: i32,
        align: &str,
        justify: &str,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;
        let Some(tabs_ctrl) = parent.as_tabs_controller() else {
            return Err(MfltkError::Layout(
                "Tab must be created directly inside an active 'with Tabs(...):' context."
                    .to_string(),
            )
            .into());
        };
        if gap < 0 {
            return Err(MfltkError::Layout(format!("Tab gap cannot be negative, got {gap}.")).into());
        }
        let pad_edges = if padding.is_some() {
            PaddingEdges::extract_py(padding)?
        } else {
            PaddingEdges::uniform(12)?
        };
        let parsed_align = FlexAlign::parse(align)?;
        let parsed_justify = FlexJustify::parse(justify)?;

        let (node, tab_index) =
            tabs_ctrl.register_tab_page(title, pad_edges, gap, parsed_align, parsed_justify)?;
        Ok(Self {
            node,
            tabs_ctrl,
            tab_index,
            i18n_slot: Rc::new(RefCell::new(None)),
            i18n_hook: Cell::new(false),
        })
    }

    pub fn title<'py>(slf: Bound<'py, Self>, title: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_slot.borrow_mut() = None;
            this.tabs_ctrl.set_tab_title(this.tab_index, title)?;
        }
        Ok(slf)
    }

    pub fn set_title<'py>(slf: Bound<'py, Self>, title: &str) -> PyResult<Bound<'py, Self>> {
        Self::title(slf, title)
    }

    pub fn padding<'py>(
        slf: Bound<'py, Self>,
        value: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let edges = PaddingEdges::extract_py(Some(value))?;
            this.node.borrow_mut().padding = edges;
            FlexNode::notify_parent_or_self_relayout(&this.node);
        }
        Ok(slf)
    }

    pub fn gap<'py>(slf: Bound<'py, Self>, gap: i32) -> PyResult<Bound<'py, Self>> {
        if gap < 0 {
            return Err(MfltkError::Layout(format!("Tab gap cannot be negative, got {gap}.")).into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.node.borrow_mut().gap = gap;
            FlexNode::notify_parent_or_self_relayout(&this.node);
        }
        Ok(slf)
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
            let ctrl = Rc::clone(&this.tabs_ctrl);
            let idx = this.tab_index;
            crate::i18n::bind_widget_i18n(
                win_id,
                &this.i18n_slot,
                &this.i18n_hook,
                binding,
                move |txt| {
                    let _ = ctrl.set_tab_title(idx, &txt);
                },
            )?;
        }
        Ok(slf)
    }

    fn __enter__<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut node = this.node.borrow_mut();
            if node.entered {
                return Err(MfltkError::Layout(
                    "Tab context has already been entered and cannot be entered again.".to_string(),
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
        let container_id = self.node.borrow().container_id;
        runtime::pop_expected_container(container_id)?;
        if exc_type.is_none() {
            FlexNode::notify_parent_or_self_relayout(&self.node);
        }
        Ok(false)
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
