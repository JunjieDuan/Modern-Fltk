use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::image::draw_tinted_icon;
use crate::widgets::{
    is_keyboard_focus_event, request_widget_redraw, set_constraints_col_span, set_constraints_flex,
    set_constraints_visible, set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::draw;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

// ============================================================================
// 1. Breadcrumb
// ============================================================================

#[derive(Clone)]
struct CrumbSlot {
    orig_index: Option<usize>, // None = collapsed "..."
    label: String,
    x: i32,
    w: i32,
}

struct BreadcrumbState {
    widget_id: String,
    items: Vec<String>,
    separator: Option<String>,
    hovered_orig_idx: Option<usize>,
    disabled: bool,
    on_click: Option<Py<PyAny>>,
}

fn measure_crumb_text(text: &str, bold: bool) -> i32 {
    draw::set_font(
        if bold {
            Font::HelveticaBold
        } else {
            Font::Helvetica
        },
        13,
    );
    let (w, _) = draw::measure(text, false);
    if w > 0 {
        w + 12
    } else {
        ((text.chars().count() as i32) * 8) + 12
    }
}

fn compute_crumb_slots(st: &BreadcrumbState, wx: i32, ww: i32) -> Vec<CrumbSlot> {
    let n = st.items.len();
    if n == 0 {
        return Vec::new();
    }
    let sep_w = 20;
    let raw_widths: Vec<i32> = st
        .items
        .iter()
        .enumerate()
        .map(|(i, s)| measure_crumb_text(s, i + 1 == n))
        .collect();
    let full_w: i32 = raw_widths.iter().sum::<i32>() + sep_w * ((n.saturating_sub(1)) as i32);

    let mut entries: Vec<(Option<usize>, String, i32)> = Vec::new();
    if full_w <= ww || n <= 2 {
        for (i, s) in st.items.iter().enumerate() {
            entries.push((Some(i), s.clone(), raw_widths[i]));
        }
    } else {
        // Collapse middle segments from index 1 outward until fitting inside `ww`
        let dots_w = measure_crumb_text("...", false);
        entries.push((Some(0), st.items[0].clone(), raw_widths[0]));
        entries.push((None, "...".to_string(), dots_w));
        let mut tail_start = n - 1;
        while tail_start > 1 {
            let prev_idx = tail_start - 1;
            let cand_sum: i32 = raw_widths[0]
                + dots_w
                + raw_widths[prev_idx..n].iter().sum::<i32>()
                + sep_w * ((1 + (n - prev_idx)) as i32);
            if cand_sum <= ww {
                tail_start = prev_idx;
            } else {
                break;
            }
        }
        for (i, &rw) in raw_widths.iter().enumerate().take(n).skip(tail_start) {
            entries.push((Some(i), st.items[i].clone(), rw));
        }
    }

    let mut slots = Vec::with_capacity(entries.len());
    let mut cx = wx;
    for (orig_opt, lbl, sw) in entries {
        let clamped_w = sw.min((wx + ww - cx).max(16));
        slots.push(CrumbSlot {
            orig_index: orig_opt,
            label: lbl,
            x: cx,
            w: clamped_w,
        });
        cx += clamped_w + sep_w;
    }
    slots
}

fn estimate_breadcrumb_intrinsic_width(items: &[String]) -> i32 {
    if items.is_empty() {
        return 120;
    }
    let sum: i32 = items
        .iter()
        .enumerate()
        .map(|(i, s)| measure_crumb_text(s, i + 1 == items.len()))
        .sum();
    (sum + 20 * ((items.len().saturating_sub(1)) as i32) + 8).max(80)
}

/// Hierarchical path navigation bar (`Home > Cluster > Node-04`) with clickable ancestor items,
/// bold active leaf, vector chevron separators, and automatic ellipsis overflow compression.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Breadcrumb {
    fltk_widget: fltk::widget::Widget,
    state: Rc<RefCell<BreadcrumbState>>,
    constraints: Rc<RefCell<LayoutConstraints>>,
    parent: ContainerFrame,
    lifecycle: Rc<WindowLifecycle>,
}

impl Breadcrumb {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        self.lifecycle.ensure_open(&self.state.borrow().widget_id)?;
        if self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(
                "Underlying Breadcrumb widget was already deleted.".to_string(),
            ));
        }
        Ok(())
    }
}

#[pymethods]
impl Breadcrumb {
    #[new]
    #[pyo3(signature = (items, separator=None))]
    pub fn new(items: Vec<String>, separator: Option<&str>) -> PyResult<Self> {
        let parent = runtime::require_active_container("Breadcrumb")?;
        if items.is_empty() {
            return Err(MfltkError::General(
                "Breadcrumb requires at least 1 path segment.".to_string(),
            )
            .into());
        }

        let (_id, widget_id) = runtime::next_entity_id("breadcrumb")?;
        let lifecycle = parent.lifecycle();
        let intrinsic_w = estimate_breadcrumb_intrinsic_width(&items);
        let intrinsic_h = 30;

        let mut fltk_widget = fltk::widget::Widget::new(0, 0, intrinsic_w, intrinsic_h, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let constraints = Rc::new(RefCell::new(LayoutConstraints::new(
            intrinsic_w,
            intrinsic_h,
            false,
            true,
        )));

        let state = Rc::new(RefCell::new(BreadcrumbState {
            widget_id,
            items,
            separator: separator.map(str::to_string),
            hovered_orig_idx: None,
            disabled: false,
            on_click: None,
        }));

        let parent_is_card = parent.surface_is_card();
        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let palette = runtime::current_theme_unchecked();
            let st = st_draw.borrow();
            let (wx, wy, ww, wh) = (w.x(), w.y(), w.w(), w.h());
            if ww <= 4 || wh <= 4 {
                return;
            }
            let outer_bg = if parent_is_card {
                palette.card
            } else {
                palette.background
            };
            primitives::clear_surface(wx, wy, ww, wh, outer_bg);
            draw::push_clip(wx, wy, ww, wh);
            let slots = compute_crumb_slots(&st, wx, ww);
            let last_orig = st.items.len().saturating_sub(1);

            for (pos, slot) in slots.iter().enumerate() {
                let is_last = slot.orig_index == Some(last_orig);
                let is_clickable = slot.orig_index.is_some() && !is_last && !st.disabled;
                let is_hov = is_clickable && st.hovered_orig_idx == slot.orig_index;

                if is_hov {
                    let pill_h = 26.min(wh);
                    primitives::draw_rounded_box(
                        slot.x,
                        wy + (wh - pill_h) / 2,
                        slot.w,
                        pill_h,
                        palette.radius_small,
                        palette.secondary,
                        None,
                    );
                }

                let fg = if st.disabled {
                    palette.disabled_foreground
                } else if is_last || is_hov {
                    palette.foreground
                } else {
                    palette.muted_foreground
                };

                primitives::draw_label_text(
                    &slot.label,
                    slot.x + 6,
                    wy,
                    (slot.w - 12).max(8),
                    wh,
                    if is_last {
                        Font::HelveticaBold
                    } else {
                        Font::Helvetica
                    },
                    13,
                    fg,
                    Align::Left | Align::Inside | Align::Clip,
                );

                if pos + 1 < slots.len() {
                    let sep_x = slot.x + slot.w;
                    if let Some(ref custom_sep) = st.separator {
                        primitives::draw_label_text(
                            custom_sep,
                            sep_x,
                            wy,
                            20,
                            wh,
                            Font::Helvetica,
                            12,
                            palette.muted_foreground,
                            Align::Center | Align::Inside,
                        );
                    } else {
                        draw_tinted_icon(
                            "chevron-right",
                            sep_x + 3,
                            wy + (wh - 14) / 2,
                            14,
                            palette.muted_foreground,
                        );
                    }
                }
            }
            draw::pop_clip();
        });

        let st_handle = Rc::clone(&state);
        fltk_widget.handle(move |w, ev| {
            if st_handle.borrow().disabled {
                return false;
            }
            let (wx, wy, ww, wh) = (w.x(), w.y(), w.w(), w.h());
            match ev {
                FltkEvent::Enter => true,
                FltkEvent::Leave => {
                    let changed = st_handle.borrow_mut().hovered_orig_idx.take().is_some();
                    if let Some(mut win) = w.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    if changed {
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Move => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let hit = if my >= wy && my < wy + wh {
                        let st = st_handle.borrow();
                        let last_orig = st.items.len().saturating_sub(1);
                        let slots = compute_crumb_slots(&st, wx, ww);
                        slots.into_iter().find_map(|s| {
                            if mx >= s.x
                                && mx < s.x + s.w
                                && s.orig_index.is_some()
                                && s.orig_index != Some(last_orig)
                            {
                                s.orig_index
                            } else {
                                None
                            }
                        })
                    } else {
                        None
                    };
                    let changed = {
                        let mut st = st_handle.borrow_mut();
                        let diff = st.hovered_orig_idx != hit;
                        st.hovered_orig_idx = hit;
                        diff
                    };
                    if let Some(mut win) = w.window() {
                        win.set_cursor(if hit.is_some() {
                            Cursor::Hand
                        } else {
                            Cursor::Default
                        });
                    }
                    if changed {
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let clicked = {
                        let st = st_handle.borrow();
                        let last_orig = st.items.len().saturating_sub(1);
                        let slots = compute_crumb_slots(&st, wx, ww);
                        let matched = slots.into_iter().find_map(|s| {
                            if my >= wy
                                && my < wy + wh
                                && mx >= s.x
                                && mx < s.x + s.w
                                && s.orig_index.is_some()
                                && s.orig_index != Some(last_orig)
                            {
                                s.orig_index
                            } else {
                                None
                            }
                        });
                        matched.and_then(|idx| {
                            let label = st.items.get(idx)?.clone();
                            Python::with_gil(|py| {
                                Some((
                                    idx,
                                    label,
                                    st.on_click.as_ref().map(|c| c.clone_ref(py)),
                                    st.widget_id.clone(),
                                ))
                            })
                        })
                    };
                    if let Some((idx, lbl, Some(cb), wid)) = clicked {
                        let mut ev_obj =
                            Event::new(wid, "click", Some(mx), Some(my)).with_index(Some(idx));
                        ev_obj.payload = crate::event::EventPayload::Text(lbl);
                        runtime::dispatch_event(&cb, ev_obj);
                        return true;
                    }
                    false
                }
                _ => false,
            }
        });

        parent.add_child(ChildElement::leaf(
            fltk_widget.clone(),
            Rc::clone(&constraints),
        ))?;

        let win_id = lifecycle.window_id;
        let w_ref = fltk_widget.clone();
        runtime::register_window_refresh_hook(win_id, move |_tokens| {
            if !w_ref.was_deleted() {
                request_widget_redraw(&w_ref);
            }
        })?;
        let st_clean = Rc::clone(&state);
        runtime::register_window_cleanup_hook(win_id, move || {
            if let Ok(mut st) = st_clean.try_borrow_mut() {
                st.on_click = None;
            }
        })?;

        Ok(Self {
            fltk_widget,
            state,
            constraints,
            parent,
            lifecycle,
        })
    }

    pub fn set_items<'py>(slf: Bound<'py, Self>, items: Vec<String>) -> PyResult<Bound<'py, Self>> {
        if items.is_empty() {
            return Err(MfltkError::General(
                "Breadcrumb.set_items requires at least 1 segment.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let new_iw = estimate_breadcrumb_intrinsic_width(&items);
            {
                let mut st = this.state.borrow_mut();
                st.items = items;
                st.hovered_orig_idx = None;
            }
            this.constraints.borrow_mut().intrinsic_width = new_iw;
            this.parent.request_relayout();
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn on_click<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "Breadcrumb.on_click expects a callable accepting an Event parameter.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().on_click = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("Breadcrumb width must be > 0, got {width}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.constraints.borrow_mut().explicit_width = Some(width);
            this.parent.request_relayout();
        }
        Ok(slf)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if height <= 0 {
            return Err(
                MfltkError::Layout(format!("Breadcrumb height must be > 0, got {height}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.constraints.borrow_mut().explicit_height = Some(height);
            this.parent.request_relayout();
        }
        Ok(slf)
    }

    #[pyo3(signature = (weight=1.0))]
    pub fn flex<'py>(slf: Bound<'py, Self>, weight: f32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_flex(&this.constraints, &this.parent, weight)?;
        }
        Ok(slf)
    }

    pub fn col_span<'py>(slf: Bound<'py, Self>, span: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_col_span(&this.constraints, &this.parent, span)?;
        }
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_visible(&this.constraints, &this.fltk_widget, &this.parent, visible);
        }
        Ok(slf)
    }

    #[pyo3(signature = (disabled=true))]
    pub fn disabled<'py>(slf: Bound<'py, Self>, disabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().disabled = disabled;
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn tooltip<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_widget_tooltip(&this.fltk_widget, text);
        }
        Ok(slf)
    }

    pub fn context_menu<'py>(
        slf: Bound<'py, Self>,
        menu: &crate::widgets::menu::ContextMenu,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            runtime::register_widget_context_menu(
                this.lifecycle.window_id,
                this.fltk_widget.clone(),
                menu.clone(),
            )?;
        }
        Ok(slf)
    }

    #[getter]
    pub fn items(&self) -> PyResult<Vec<String>> {
        self.ensure_alive()?;
        Ok(self.state.borrow().items.clone())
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
        Ok(self.state.borrow().widget_id.clone())
    }
}

// ============================================================================
// 2. Pagination
// ============================================================================

const PAGE_BTN_H: i32 = 32;
const PAGE_BTN_GAP: i32 = 4;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PageSlot {
    Prev,
    Page(usize),
    Ellipsis,
    Next,
}

struct PaginationState {
    widget_id: String,
    total: usize,
    page_size: usize,
    page: usize,
    hovered_slot: Option<usize>,
    keyboard_focused: bool,
    disabled: bool,
    on_change: Option<Py<PyAny>>,
}

impl PaginationState {
    fn page_count(&self) -> usize {
        if self.total == 0 {
            1
        } else {
            self.total.div_ceil(self.page_size.max(1))
        }
    }

    fn build_slots(&self) -> Vec<(PageSlot, i32)> {
        let pc = self.page_count();
        let cur = self.page.clamp(1, pc);
        let mut raw = Vec::with_capacity(9);
        raw.push(PageSlot::Prev);

        if pc <= 7 {
            for p in 1..=pc {
                raw.push(PageSlot::Page(p));
            }
        } else if cur <= 4 {
            for p in 1..=5 {
                raw.push(PageSlot::Page(p));
            }
            raw.push(PageSlot::Ellipsis);
            raw.push(PageSlot::Page(pc));
        } else if cur >= pc - 3 {
            raw.push(PageSlot::Page(1));
            raw.push(PageSlot::Ellipsis);
            for p in (pc - 4)..=pc {
                raw.push(PageSlot::Page(p));
            }
        } else {
            raw.push(PageSlot::Page(1));
            raw.push(PageSlot::Ellipsis);
            raw.push(PageSlot::Page(cur - 1));
            raw.push(PageSlot::Page(cur));
            raw.push(PageSlot::Page(cur + 1));
            raw.push(PageSlot::Ellipsis);
            raw.push(PageSlot::Page(pc));
        }
        raw.push(PageSlot::Next);

        raw.into_iter()
            .map(|s| {
                let w = match s {
                    PageSlot::Prev | PageSlot::Next => 32,
                    PageSlot::Ellipsis => 28,
                    PageSlot::Page(p) => {
                        let digits = p.to_string().len() as i32;
                        (digits * 8 + 18).max(32)
                    }
                };
                (s, w)
            })
            .collect()
    }

    fn intrinsic_width(&self) -> i32 {
        let slots = self.build_slots();
        let sum: i32 = slots.iter().map(|(_, w)| *w).sum();
        sum + PAGE_BTN_GAP * ((slots.len().saturating_sub(1)) as i32) + 4
    }

    fn slot_interactive(&self, slot: PageSlot) -> Option<usize> {
        let pc = self.page_count();
        match slot {
            PageSlot::Prev if self.page > 1 => Some(self.page - 1),
            PageSlot::Next if self.page < pc => Some(self.page + 1),
            PageSlot::Page(p) => Some(p),
            _ => None,
        }
    }
}

/// Smart 7-slot ellipsis page navigator (`[<] [1] [...] [4] [5] [6] [...] [50] [>]`) supporting
/// arbitrary page counts without layout overflow, keyboard arrow navigation, and `on_change`.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Pagination {
    fltk_widget: fltk::widget::Widget,
    state: Rc<RefCell<PaginationState>>,
    constraints: Rc<RefCell<LayoutConstraints>>,
    parent: ContainerFrame,
    lifecycle: Rc<WindowLifecycle>,
}

impl Pagination {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        self.lifecycle.ensure_open(&self.state.borrow().widget_id)?;
        if self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(
                "Underlying Pagination widget was already deleted.".to_string(),
            ));
        }
        Ok(())
    }
}

#[pymethods]
impl Pagination {
    #[new]
    #[pyo3(signature = (total, page_size=20, page=1))]
    pub fn new(total: i64, page_size: i64, page: i64) -> PyResult<Self> {
        let parent = runtime::require_active_container("Pagination")?;
        if total < 0 {
            return Err(
                MfltkError::General(format!("Pagination total must be >= 0, got {total}.")).into(),
            );
        }
        if page_size < 1 {
            return Err(MfltkError::General(format!(
                "Pagination page_size must be >= 1, got {page_size}."
            ))
            .into());
        }
        if page < 1 {
            return Err(
                MfltkError::General(format!("Pagination page must be >= 1, got {page}.")).into(),
            );
        }

        let (_id, widget_id) = runtime::next_entity_id("pagination")?;
        let lifecycle = parent.lifecycle();

        let mut init_state = PaginationState {
            widget_id,
            total: total as usize,
            page_size: page_size as usize,
            page: page as usize,
            hovered_slot: None,
            keyboard_focused: false,
            disabled: false,
            on_change: None,
        };
        init_state.page = init_state.page.clamp(1, init_state.page_count());
        let iw = init_state.intrinsic_width();
        let ih = 36;

        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, ih, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk_widget.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let constraints = Rc::new(RefCell::new(LayoutConstraints::new(iw, ih, false, false)));
        let state = Rc::new(RefCell::new(init_state));

        let parent_is_card = parent.surface_is_card();
        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let palette = runtime::current_theme_unchecked();
            let st = st_draw.borrow();
            let (wx, wy, ww, wh) = (w.x(), w.y(), w.w(), w.h());
            if ww <= 4 || wh <= 4 {
                return;
            }
            let outer_bg = if parent_is_card {
                palette.card
            } else {
                palette.background
            };
            primitives::clear_surface(wx, wy, ww, wh, outer_bg);
            draw::push_clip(wx, wy, ww, wh);
            let slots = st.build_slots();
            let by = wy + (wh - PAGE_BTN_H) / 2;
            let mut cx = wx + 2;

            for (idx, &(slot, sw)) in slots.iter().enumerate() {
                let interactive_target = if st.disabled {
                    None
                } else {
                    st.slot_interactive(slot)
                };
                let is_hov = st.hovered_slot == Some(idx) && interactive_target.is_some();

                match slot {
                    PageSlot::Ellipsis => {
                        primitives::draw_label_text(
                            "...",
                            cx,
                            by,
                            sw,
                            PAGE_BTN_H,
                            Font::HelveticaBold,
                            13,
                            palette.muted_foreground,
                            Align::Center | Align::Inside,
                        );
                    }
                    PageSlot::Page(p) => {
                        let is_cur = p == st.page;
                        let bg = if is_cur {
                            palette.primary
                        } else if is_hov {
                            palette.secondary
                        } else {
                            palette.card
                        };
                        let border_opt = if is_cur { None } else { Some(palette.border) };
                        let fg = if st.disabled {
                            palette.disabled_foreground
                        } else if is_cur {
                            palette.primary_foreground
                        } else {
                            palette.foreground
                        };
                        primitives::draw_rounded_box(
                            cx,
                            by,
                            sw,
                            PAGE_BTN_H,
                            palette.radius_small,
                            bg,
                            border_opt,
                        );
                        primitives::draw_label_text(
                            &p.to_string(),
                            cx,
                            by,
                            sw,
                            PAGE_BTN_H,
                            if is_cur {
                                Font::HelveticaBold
                            } else {
                                Font::Helvetica
                            },
                            13,
                            fg,
                            Align::Center | Align::Inside,
                        );
                    }
                    PageSlot::Prev | PageSlot::Next => {
                        let enabled = interactive_target.is_some();
                        let bg = if is_hov && enabled {
                            palette.secondary
                        } else {
                            palette.card
                        };
                        primitives::draw_rounded_box(
                            cx,
                            by,
                            sw,
                            PAGE_BTN_H,
                            palette.radius_small,
                            bg,
                            Some(palette.border),
                        );
                        let icon_name = if slot == PageSlot::Prev {
                            "chevron-left"
                        } else {
                            "chevron-right"
                        };
                        draw_tinted_icon(
                            icon_name,
                            cx + (sw - 15) / 2,
                            by + (PAGE_BTN_H - 15) / 2,
                            15,
                            if enabled {
                                palette.foreground
                            } else {
                                palette.disabled_foreground
                            },
                        );
                    }
                }
                cx += sw + PAGE_BTN_GAP;
            }

            if st.keyboard_focused && !st.disabled {
                primitives::draw_focus_ring(
                    wx,
                    wy,
                    ww,
                    wh,
                    palette.radius_small,
                    palette.focus_ring,
                );
            }
            draw::pop_clip();
        });

        let st_handle = Rc::clone(&state);
        let con_handle = Rc::clone(&constraints);
        let par_handle = parent.clone();
        fltk_widget.handle(move |w, ev| {
            if st_handle.borrow().disabled {
                return false;
            }
            let (wx, wy, _ww, wh) = (w.x(), w.y(), w.w(), w.h());
            let by = wy + (wh - PAGE_BTN_H) / 2;

            let hit_slot_at = |st: &PaginationState, mx: i32, my: i32| -> Option<(usize, PageSlot)> {
                if my < by || my >= by + PAGE_BTN_H {
                    return None;
                }
                let slots = st.build_slots();
                let mut cx = wx + 2;
                for (idx, (slot, sw)) in slots.into_iter().enumerate() {
                    if mx >= cx && mx < cx + sw {
                        return Some((idx, slot));
                    }
                    cx += sw + PAGE_BTN_GAP;
                }
                None
            };

            match ev {
                FltkEvent::Enter => true,
                FltkEvent::Leave => {
                    let changed = st_handle.borrow_mut().hovered_slot.take().is_some();
                    if let Some(mut win) = w.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    if changed {
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Move => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let (changed, hand) = {
                        let mut st = st_handle.borrow_mut();
                        let hit = hit_slot_at(&st, mx, my);
                        let valid_idx = hit.and_then(|(idx, sl)| {
                            st.slot_interactive(sl).map(|_| idx)
                        });
                        let diff = st.hovered_slot != valid_idx;
                        st.hovered_slot = valid_idx;
                        (diff, valid_idx.is_some())
                    };
                    if let Some(mut win) = w.window() {
                        win.set_cursor(if hand { Cursor::Hand } else { Cursor::Default });
                    }
                    if changed {
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    st_handle.borrow_mut().keyboard_focused = false;
                    let _ = w.take_focus();
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let change_action = {
                        let mut st = st_handle.borrow_mut();
                        let target_opt = hit_slot_at(&st, mx, my)
                            .and_then(|(_, sl)| st.slot_interactive(sl));
                        if let Some(next_p) = target_opt {
                            if next_p != st.page {
                                st.page = next_p;
                                let new_iw = st.intrinsic_width();
                                Python::with_gil(|py| {
                                    Some((
                                        next_p,
                                        new_iw,
                                        st.on_change.as_ref().map(|c| c.clone_ref(py)),
                                        st.widget_id.clone(),
                                    ))
                                })
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    };
                    if let Some((np, new_iw, maybe_cb, wid)) = change_action {
                        if con_handle.borrow().intrinsic_width != new_iw {
                            con_handle.borrow_mut().intrinsic_width = new_iw;
                            par_handle.request_relayout();
                        }
                        request_widget_redraw(w);
                        if let Some(cb) = maybe_cb {
                            let mut ev_obj = Event::new(wid, "change", Some(mx), Some(my))
                                .with_index(Some(np));
                            ev_obj.payload = crate::event::EventPayload::Int(np as i64);
                            runtime::dispatch_event(&cb, ev_obj);
                        }
                    }
                    true
                }
                FltkEvent::Focus => {
                    if is_keyboard_focus_event() {
                        st_handle.borrow_mut().keyboard_focused = true;
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Unfocus => {
                    st_handle.borrow_mut().keyboard_focused = false;
                    request_widget_redraw(w);
                    true
                }
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    let next_opt = {
                        let st = st_handle.borrow();
                        let pc = st.page_count();
                        if key == Key::Left && st.page > 1 {
                            Some(st.page - 1)
                        } else if key == Key::Right && st.page < pc {
                            Some(st.page + 1)
                        } else if key == Key::Home && st.page > 1 {
                            Some(1)
                        } else if key == Key::End && st.page < pc {
                            Some(pc)
                        } else {
                            None
                        }
                    };
                    if let Some(np) = next_opt {
                        let (new_iw, maybe_cb, wid) = {
                            let mut st = st_handle.borrow_mut();
                            st.page = np;
                            let iw = st.intrinsic_width();
                            Python::with_gil(|py| {
                                (
                                    iw,
                                    st.on_change.as_ref().map(|c| c.clone_ref(py)),
                                    st.widget_id.clone(),
                                )
                            })
                        };
                        if con_handle.borrow().intrinsic_width != new_iw {
                            con_handle.borrow_mut().intrinsic_width = new_iw;
                            par_handle.request_relayout();
                        }
                        request_widget_redraw(w);
                        if let Some(cb) = maybe_cb {
                            let mut ev_obj =
                                Event::new(wid, "change", None, None).with_index(Some(np));
                            ev_obj.payload = crate::event::EventPayload::Int(np as i64);
                            runtime::dispatch_event(&cb, ev_obj);
                        }
                        return true;
                    }
                    false
                }
                _ => false,
            }
        });

        parent.add_child(ChildElement::leaf(
            fltk_widget.clone(),
            Rc::clone(&constraints),
        ))?;

        let win_id = lifecycle.window_id;
        let w_ref = fltk_widget.clone();
        runtime::register_window_refresh_hook(win_id, move |_tokens| {
            if !w_ref.was_deleted() {
                request_widget_redraw(&w_ref);
            }
        })?;
        let st_clean = Rc::clone(&state);
        runtime::register_window_cleanup_hook(win_id, move || {
            if let Ok(mut st) = st_clean.try_borrow_mut() {
                st.on_change = None;
            }
        })?;

        Ok(Self {
            fltk_widget,
            state,
            constraints,
            parent,
            lifecycle,
        })
    }

    pub fn set_page<'py>(slf: Bound<'py, Self>, page: i64) -> PyResult<Bound<'py, Self>> {
        if page < 1 {
            return Err(
                MfltkError::General(format!("Pagination page must be >= 1, got {page}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let iw = {
                let mut st = this.state.borrow_mut();
                let pc = st.page_count();
                st.page = (page as usize).clamp(1, pc);
                st.intrinsic_width()
            };
            this.constraints.borrow_mut().intrinsic_width = iw;
            this.parent.request_relayout();
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn set_total<'py>(slf: Bound<'py, Self>, total: i64) -> PyResult<Bound<'py, Self>> {
        if total < 0 {
            return Err(
                MfltkError::General(format!("Pagination total must be >= 0, got {total}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let iw = {
                let mut st = this.state.borrow_mut();
                st.total = total as usize;
                let pc = st.page_count();
                st.page = st.page.clamp(1, pc);
                st.intrinsic_width()
            };
            this.constraints.borrow_mut().intrinsic_width = iw;
            this.parent.request_relayout();
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn set_page_size<'py>(slf: Bound<'py, Self>, page_size: i64) -> PyResult<Bound<'py, Self>> {
        if page_size < 1 {
            return Err(MfltkError::General(format!(
                "Pagination page_size must be >= 1, got {page_size}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let iw = {
                let mut st = this.state.borrow_mut();
                st.page_size = page_size as usize;
                let pc = st.page_count();
                st.page = st.page.clamp(1, pc);
                st.intrinsic_width()
            };
            this.constraints.borrow_mut().intrinsic_width = iw;
            this.parent.request_relayout();
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn on_change<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "Pagination.on_change expects a callable accepting an Event parameter.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().on_change = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("Pagination width must be > 0, got {width}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.constraints.borrow_mut().explicit_width = Some(width);
            this.parent.request_relayout();
        }
        Ok(slf)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if height <= 0 {
            return Err(
                MfltkError::Layout(format!("Pagination height must be > 0, got {height}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.constraints.borrow_mut().explicit_height = Some(height);
            this.parent.request_relayout();
        }
        Ok(slf)
    }

    #[pyo3(signature = (weight=1.0))]
    pub fn flex<'py>(slf: Bound<'py, Self>, weight: f32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_flex(&this.constraints, &this.parent, weight)?;
        }
        Ok(slf)
    }

    pub fn col_span<'py>(slf: Bound<'py, Self>, span: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_col_span(&this.constraints, &this.parent, span)?;
        }
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_visible(&this.constraints, &this.fltk_widget, &this.parent, visible);
        }
        Ok(slf)
    }

    #[pyo3(signature = (disabled=true))]
    pub fn disabled<'py>(slf: Bound<'py, Self>, disabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().disabled = disabled;
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn tooltip<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_widget_tooltip(&this.fltk_widget, text);
        }
        Ok(slf)
    }

    pub fn context_menu<'py>(
        slf: Bound<'py, Self>,
        menu: &crate::widgets::menu::ContextMenu,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            runtime::register_widget_context_menu(
                this.lifecycle.window_id,
                this.fltk_widget.clone(),
                menu.clone(),
            )?;
        }
        Ok(slf)
    }

    #[getter]
    pub fn page(&self) -> PyResult<usize> {
        self.ensure_alive()?;
        Ok(self.state.borrow().page)
    }

    #[getter]
    pub fn page_count(&self) -> PyResult<usize> {
        self.ensure_alive()?;
        Ok(self.state.borrow().page_count())
    }

    #[getter]
    pub fn total(&self) -> PyResult<usize> {
        self.ensure_alive()?;
        Ok(self.state.borrow().total)
    }

    #[getter]
    pub fn page_size(&self) -> PyResult<usize> {
        self.ensure_alive()?;
        Ok(self.state.borrow().page_size)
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
        Ok(self.state.borrow().widget_id.clone())
    }
}
