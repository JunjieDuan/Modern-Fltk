use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::image::{builtin_icon_paths, draw_tinted_icon};
use crate::widgets::{
    is_keyboard_focus_event, request_widget_redraw, set_constraints_col_span, set_constraints_flex,
    set_constraints_visible, set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::draw;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const HEADER_H: i32 = 42;
const ITEM_H: i32 = 36;
const ITEM_GAP: i32 = 3;
const SECTION_EXPANDED_H: i32 = 26;
const SECTION_COLLAPSED_H: i32 = 13;
const PAD_X: i32 = 8;

#[derive(Clone)]
struct NavItem {
    key: String,
    label: String,
    i18n_key: Option<String>,
    icon: Option<String>,
    badge: Option<String>,
    disabled: bool,
}

#[derive(Clone)]
enum BodyEntry {
    Section {
        title: String,
        i18n_key: Option<String>,
    },
    Item(NavItem),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum HitTarget {
    ToggleBtn,
    BodyItem(usize),
    FooterItem(usize),
}

struct SidebarState {
    widget_id: String,
    expanded_w: i32,
    collapsed_w: i32,
    current_w: f64,
    collapsed: bool,
    collapsible: bool,
    animate: bool,
    anim_gen: u64,
    selected_key: Option<String>,
    entries: Vec<BodyEntry>,
    footer: Vec<NavItem>,
    hovered: Option<HitTarget>,
    last_tooltip_key: Option<String>,
    keyboard_focused: bool,
    disabled: bool,
    on_change: Option<Py<PyAny>>,
    on_toggle: Option<Py<PyAny>>,
}

impl SidebarState {
    fn all_selectable_keys(&self) -> Vec<String> {
        let mut out = Vec::new();
        for entry in &self.entries {
            if let BodyEntry::Item(it) = entry {
                if !it.disabled {
                    out.push(it.key.clone());
                }
            }
        }
        for it in &self.footer {
            if !it.disabled {
                out.push(it.key.clone());
            }
        }
        out
    }

    fn item_by_target(&self, target: HitTarget) -> Option<&NavItem> {
        match target {
            HitTarget::ToggleBtn => None,
            HitTarget::BodyItem(idx) => match self.entries.get(idx) {
                Some(BodyEntry::Item(it)) => Some(it),
                _ => None,
            },
            HitTarget::FooterItem(idx) => self.footer.get(idx),
        }
    }
}

fn validate_icon_opt(icon: Option<&str>) -> MfltkResult<Option<String>> {
    match icon {
        None => Ok(None),
        Some(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else if trimmed.starts_with("<svg") || builtin_icon_paths(trimmed).is_some() {
                Ok(Some(trimmed.to_string()))
            } else {
                Err(MfltkError::General(format!(
                    "Unknown Sidebar icon '{trimmed}': pass a built-in icon name or inline '<svg>'."
                )))
            }
        }
    }
}

fn toggle_btn_rect(wx: i32, wy: i32, ww: i32, collapsed: bool) -> (i32, i32, i32, i32) {
    let bw = 32.min((ww - 8).max(24));
    let bh = 30;
    let bx = if collapsed {
        wx + (ww - bw) / 2
    } else {
        wx + ww - PAD_X - bw
    };
    let by = wy + (HEADER_H - bh) / 2;
    (bx, by, bw, bh)
}

fn compute_footer_top(wy: i32, wh: i32, footer_len: usize) -> i32 {
    if footer_len == 0 {
        return wy + wh;
    }
    let footer_h = 10 + (footer_len as i32) * ITEM_H + ((footer_len.saturating_sub(1)) as i32) * ITEM_GAP + 8;
    (wy + wh - footer_h).max(wy + HEADER_H)
}

fn hit_test_sidebar(
    st: &SidebarState,
    wx: i32,
    wy: i32,
    ww: i32,
    wh: i32,
    mx: i32,
    my: i32,
) -> Option<HitTarget> {
    if mx < wx || mx >= wx + ww || my < wy || my >= wy + wh {
        return None;
    }

    if st.collapsible {
        let (bx, by, bw, bh) = toggle_btn_rect(wx, wy, ww, st.collapsed);
        if mx >= bx && mx < bx + bw && my >= by && my < by + bh {
            return Some(HitTarget::ToggleBtn);
        }
    }

    let footer_top = compute_footer_top(wy, wh, st.footer.len());
    if !st.footer.is_empty() && my >= footer_top {
        let mut fy = footer_top + 9;
        for (idx, it) in st.footer.iter().enumerate() {
            if my >= fy && my < fy + ITEM_H && mx >= wx + PAD_X - 2 && mx <= wx + ww - PAD_X + 2 {
                return if it.disabled {
                    None
                } else {
                    Some(HitTarget::FooterItem(idx))
                };
            }
            fy += ITEM_H + ITEM_GAP;
        }
        return None;
    }

    let mut cy = wy + if st.collapsible { HEADER_H } else { 8 };
    for (idx, entry) in st.entries.iter().enumerate() {
        match entry {
            BodyEntry::Section { .. } => {
                cy += if st.collapsed {
                    SECTION_COLLAPSED_H
                } else {
                    SECTION_EXPANDED_H
                };
            }
            BodyEntry::Item(it) => {
                if cy + ITEM_H > footer_top {
                    break;
                }
                if my >= cy && my < cy + ITEM_H && mx >= wx + PAD_X - 2 && mx <= wx + ww - PAD_X + 2 {
                    return if it.disabled {
                        None
                    } else {
                        Some(HitTarget::BodyItem(idx))
                    };
                }
                cy += ITEM_H + ITEM_GAP;
            }
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn draw_nav_item(
    it: &NavItem,
    rx: i32,
    ry: i32,
    rw: i32,
    collapsed: bool,
    is_selected: bool,
    is_hovered: bool,
    parent_disabled: bool,
    palette: &crate::theme::ThemeTokens,
) {
    let eff_disabled = parent_disabled || it.disabled;
    if is_selected {
        let bg = palette.secondary.blend(palette.primary, 32);
        primitives::draw_rounded_box(rx, ry, rw, ITEM_H, palette.radius_small, bg, None);
        primitives::draw_rounded_box(
            rx + 2,
            ry + 8,
            3,
            (ITEM_H - 16).max(8),
            1,
            palette.primary,
            None,
        );
    } else if is_hovered && !eff_disabled {
        primitives::draw_rounded_box(
            rx,
            ry,
            rw,
            ITEM_H,
            palette.radius_small,
            palette.secondary,
            None,
        );
    }

    let fg = if eff_disabled {
        palette.disabled_foreground
    } else if is_selected {
        palette.foreground
    } else {
        palette.muted_foreground.blend(palette.foreground, if is_hovered { 210 } else { 145 })
    };
    let icon_tint = if eff_disabled {
        palette.disabled_foreground
    } else if is_selected {
        palette.primary
    } else {
        fg
    };

    if collapsed {
        let icon_sz = 18;
        let ix = rx + (rw - icon_sz) / 2;
        let iy = ry + (ITEM_H - icon_sz) / 2;
        if let Some(ref ic) = it.icon {
            draw_tinted_icon(ic, ix, iy, icon_sz, icon_tint);
        } else {
            let ch: String = it.label.chars().take(1).collect();
            primitives::draw_label_text(
                &ch,
                rx,
                ry,
                rw,
                ITEM_H,
                Font::HelveticaBold,
                13,
                icon_tint,
                Align::Center | Align::Inside,
            );
        }

        if let Some(ref b) = it.badge {
            if !b.trim().is_empty() {
                let dot_x = ix + icon_sz - 3;
                let dot_y = iy - 2;
                let ring_bg = if is_selected {
                    palette.secondary.blend(palette.primary, 32)
                } else {
                    palette.card
                };
                primitives::set_ambient_surface(ring_bg);
                primitives::draw_circle_disc(
                    dot_x - 1,
                    dot_y - 1,
                    9,
                    palette.success,
                    Some((ring_bg, 1)),
                );
            }
        }
    } else {
        let mut text_x = rx + 12;
        if let Some(ref ic) = it.icon {
            let icon_sz = 16;
            draw_tinted_icon(ic, rx + 10, ry + (ITEM_H - icon_sz) / 2, icon_sz, icon_tint);
            text_x = rx + 34;
        }

        let mut badge_reserve = 0;
        if let Some(ref b) = it.badge {
            let trimmed = b.trim();
            if !trimmed.is_empty() {
                draw::set_font(Font::HelveticaBold, 11);
                let (bw_raw, _) = draw::measure(trimmed, false);
                let pill_w = (bw_raw.max(10) + 12).min(64);
                let pill_h = 18;
                let pill_x = rx + rw - pill_w - 8;
                let pill_y = ry + (ITEM_H - pill_h) / 2;
                let pill_bg = if is_selected {
                    palette.primary
                } else {
                    palette.muted
                };
                let pill_fg = if is_selected {
                    palette.primary_foreground
                } else {
                    palette.muted_foreground
                };
                primitives::draw_rounded_box(pill_x, pill_y, pill_w, pill_h, 9, pill_bg, None);
                primitives::draw_label_text(
                    trimmed,
                    pill_x + 4,
                    pill_y,
                    (pill_w - 8).max(4),
                    pill_h,
                    Font::HelveticaBold,
                    11,
                    pill_fg,
                    Align::Center | Align::Inside | Align::Clip,
                );
                badge_reserve = pill_w + 12;
            }
        }

        let avail_text_w = (rx + rw - 8 - badge_reserve - text_x).max(12);
        primitives::draw_label_text(
            &it.label,
            text_x,
            ry,
            avail_text_w,
            ITEM_H,
            if is_selected {
                Font::HelveticaBold
            } else {
                Font::Helvetica
            },
            13,
            fg,
            Align::Left | Align::Inside | Align::Clip,
        );
    }
}

/// Collapsible desktop workbench navigation sidebar supporting Expanded (`220px`) and Icon Rail
/// (`56px`) modes, sections, badges, pinned footer items, keyboard navigation, and smooth resize.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Sidebar {
    fltk_widget: fltk::widget::Widget,
    state: Rc<RefCell<SidebarState>>,
    constraints: Rc<RefCell<LayoutConstraints>>,
    parent: ContainerFrame,
    lifecycle: Rc<WindowLifecycle>,
}

impl Sidebar {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        self.lifecycle.ensure_open(&self.state.borrow().widget_id)?;
        if self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(
                "Underlying Sidebar widget was already deleted.".to_string(),
            ));
        }
        Ok(())
    }

    fn trigger_collapse_transition(
        state: &Rc<RefCell<SidebarState>>,
        constraints: &Rc<RefCell<LayoutConstraints>>,
        parent: &ContainerFrame,
        widget: &fltk::widget::Widget,
        lifecycle: &Rc<WindowLifecycle>,
        target_collapsed: bool,
        emit_event: bool,
    ) {
        let (target_w, start_w, do_anim, gen_id, cb_info) = {
            let mut st = state.borrow_mut();
            if st.collapsed == target_collapsed {
                return;
            }
            st.collapsed = target_collapsed;
            st.anim_gen = st.anim_gen.wrapping_add(1);
            let tw = if target_collapsed {
                st.collapsed_w
            } else {
                st.expanded_w
            };
            if !target_collapsed && st.last_tooltip_key.take().is_some() {
                set_widget_tooltip(widget, "");
            }
            let can_anim = st.animate
                && !runtime::is_simulating_event()
                && !widget.was_deleted()
                && widget.visible_r()
                && widget.top_window().is_some_and(|w| w.shown());
            let extracted = if emit_event {
                Python::with_gil(|py| {
                    st.on_toggle
                        .as_ref()
                        .map(|cb| (cb.clone_ref(py), st.widget_id.clone()))
                })
            } else {
                None
            };
            (tw, st.current_w, can_anim, st.anim_gen, extracted)
        };

        if !do_anim {
            state.borrow_mut().current_w = f64::from(target_w);
            constraints.borrow_mut().explicit_width = Some(target_w);
            parent.request_relayout();
            request_widget_redraw(widget);
        } else {
            let total_steps = 8u32;
            let step_cell = Rc::new(Cell::new(0u32));
            let st_rc = Rc::clone(state);
            let con_rc = Rc::clone(constraints);
            let par = parent.clone();
            let wid = widget.clone();
            let lc = Rc::clone(lifecycle);

            fltk::app::add_timeout3(0.016, move |handle| {
                if lc.is_closed() || wid.was_deleted() || !wid.top_window().is_some_and(|w| w.shown()) {
                    st_rc.borrow_mut().current_w = f64::from(target_w);
                    con_rc.borrow_mut().explicit_width = Some(target_w);
                    return;
                }
                if st_rc.borrow().anim_gen != gen_id {
                    return;
                }
                let s = step_cell.get() + 1;
                step_cell.set(s);
                let t = (f64::from(s) / f64::from(total_steps)).clamp(0.0, 1.0);
                let ease = 1.0 - (1.0 - t).powi(3);
                let next_f = start_w + (f64::from(target_w) - start_w) * ease;
                let px_w = if s >= total_steps {
                    target_w
                } else {
                    next_f.round() as i32
                };
                st_rc.borrow_mut().current_w = f64::from(px_w);
                con_rc.borrow_mut().explicit_width = Some(px_w);
                par.request_relayout();
                if s < total_steps {
                    fltk::app::repeat_timeout3(0.016, handle);
                }
            });
        }

        if let Some((cb, wid)) = cb_info {
            let ev = Event::new(wid, "toggle", None, None).with_bool(target_collapsed);
            runtime::dispatch_event(&cb, ev);
        }
    }
}

#[pymethods]
impl Sidebar {
    #[new]
    #[pyo3(signature = (width=220, collapsed_width=56, collapsed=false, collapsible=true, animate=false))]
    pub fn new(
        width: i32,
        collapsed_width: i32,
        collapsed: bool,
        collapsible: bool,
        animate: bool,
    ) -> PyResult<Self> {
        let parent = runtime::require_active_container("Sidebar")?;
        if width < 100 {
            return Err(MfltkError::Layout(format!(
                "Sidebar width must be >= 100 logical pixels, got {width}."
            ))
            .into());
        }
        if collapsed_width < 40 || collapsed_width > width {
            return Err(MfltkError::Layout(format!(
                "Sidebar collapsed_width must be in 40..={width}, got {collapsed_width}."
            ))
            .into());
        }

        let (_id, widget_id) = runtime::next_entity_id("sidebar")?;
        let lifecycle = parent.lifecycle();
        let init_w = if collapsed { collapsed_width } else { width };

        let mut fltk_widget = fltk::widget::Widget::new(0, 0, init_w, 320, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk_widget.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut lc = LayoutConstraints::new(init_w, 240, false, true);
        lc.explicit_width = Some(init_w);
        let constraints = Rc::new(RefCell::new(lc));

        let state = Rc::new(RefCell::new(SidebarState {
            widget_id,
            expanded_w: width,
            collapsed_w: collapsed_width,
            current_w: f64::from(init_w),
            collapsed,
            collapsible,
            animate,
            anim_gen: 0,
            selected_key: None,
            entries: Vec::new(),
            footer: Vec::new(),
            hovered: None,
            last_tooltip_key: None,
            keyboard_focused: false,
            disabled: false,
            on_change: None,
            on_toggle: None,
        }));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let palette = runtime::current_theme_unchecked();
            let st = st_draw.borrow();
            let (wx, wy, ww, wh) = (w.x(), w.y(), w.w(), w.h());
            if ww <= 4 || wh <= 4 {
                return;
            }

            draw::push_clip(wx, wy, ww, wh);
            draw::draw_rect_fill(wx, wy, ww, wh, palette.card.to_fltk());
            // Right border separating Sidebar from main content canvas
            draw::draw_rect_fill(wx + ww - 1, wy, 1, wh, palette.border.to_fltk());

            let inner_rx = wx + PAD_X;
            let inner_rw = (ww - PAD_X * 2 - 1).max(20);

            // 1. Optional collapsible top bar
            if st.collapsible {
                let (bx, by, bw, bh) = toggle_btn_rect(wx, wy, ww, st.collapsed);
                if st.hovered == Some(HitTarget::ToggleBtn) && !st.disabled {
                    primitives::draw_rounded_box(
                        bx,
                        by,
                        bw,
                        bh,
                        palette.radius_small,
                        palette.secondary,
                        None,
                    );
                }
                let icon_name = if st.collapsed {
                    "chevron-right"
                } else {
                    "panel-left"
                };
                draw_tinted_icon(
                    icon_name,
                    bx + (bw - 16) / 2,
                    by + (bh - 16) / 2,
                    16,
                    if st.disabled {
                        palette.disabled_foreground
                    } else {
                        palette.muted_foreground
                    },
                );
                draw::draw_rect_fill(
                    wx + 8,
                    wy + HEADER_H - 1,
                    (ww - 17).max(1),
                    1,
                    palette.border.to_fltk(),
                );
            }

            // 2. Main navigation body items & sections
            let footer_top = compute_footer_top(wy, wh, st.footer.len());
            let body_top = wy + if st.collapsible { HEADER_H + 6 } else { 8 };
            let body_clip_h = (footer_top - body_top).max(0);
            if body_clip_h > 4 {
                draw::push_clip(wx, body_top, ww - 1, body_clip_h);
                let mut cy = body_top;
                for (idx, entry) in st.entries.iter().enumerate() {
                    match entry {
                        BodyEntry::Section { title, .. } => {
                            if st.collapsed {
                                let ly = cy + SECTION_COLLAPSED_H / 2;
                                draw::draw_rect_fill(
                                    wx + 12,
                                    ly,
                                    (ww - 25).max(8),
                                    1,
                                    palette.border.to_fltk(),
                                );
                                cy += SECTION_COLLAPSED_H;
                            } else {
                                primitives::draw_label_text(
                                    title,
                                    inner_rx + 8,
                                    cy + 4,
                                    (inner_rw - 12).max(12),
                                    SECTION_EXPANDED_H - 4,
                                    Font::HelveticaBold,
                                    11,
                                    palette.muted_foreground,
                                    Align::Left | Align::Inside | Align::Clip,
                                );
                                cy += SECTION_EXPANDED_H;
                            }
                        }
                        BodyEntry::Item(it) => {
                            if cy + ITEM_H > footer_top {
                                break;
                            }
                            let is_sel = st.selected_key.as_deref() == Some(it.key.as_str());
                            let is_hov = st.hovered == Some(HitTarget::BodyItem(idx));
                            draw_nav_item(
                                it,
                                inner_rx,
                                cy,
                                inner_rw,
                                st.collapsed,
                                is_sel,
                                is_hov,
                                st.disabled,
                                &palette,
                            );
                            cy += ITEM_H + ITEM_GAP;
                        }
                    }
                }
                draw::pop_clip();
            }

            // 3. Pinned footer items
            if !st.footer.is_empty() && footer_top < wy + wh {
                draw::draw_rect_fill(
                    wx + 8,
                    footer_top,
                    (ww - 17).max(1),
                    1,
                    palette.border.to_fltk(),
                );
                let mut fy = footer_top + 9;
                for (idx, it) in st.footer.iter().enumerate() {
                    let is_sel = st.selected_key.as_deref() == Some(it.key.as_str());
                    let is_hov = st.hovered == Some(HitTarget::FooterItem(idx));
                    draw_nav_item(
                        it,
                        inner_rx,
                        fy,
                        inner_rw,
                        st.collapsed,
                        is_sel,
                        is_hov,
                        st.disabled,
                        &palette,
                    );
                    fy += ITEM_H + ITEM_GAP;
                }
            }

            if st.keyboard_focused && !st.disabled {
                primitives::draw_focus_ring(
                    wx + 2,
                    wy + 2,
                    ww - 5,
                    wh - 4,
                    palette.radius_small,
                    palette.focus_ring,
                );
            }
            draw::pop_clip();
        });

        let st_handle = Rc::clone(&state);
        let con_handle = Rc::clone(&constraints);
        let par_handle = parent.clone();
        let lc_handle = Rc::clone(&lifecycle);
        fltk_widget.handle(move |w, ev| {
            if st_handle.borrow().disabled {
                return false;
            }
            let (wx, wy, ww, wh) = (w.x(), w.y(), w.w(), w.h());
            match ev {
                FltkEvent::Enter => true,
                FltkEvent::Leave => {
                    let changed = {
                        let mut st = st_handle.borrow_mut();
                        if st.last_tooltip_key.take().is_some() {
                            w.set_tooltip("");
                        }
                        st.hovered.take().is_some()
                    };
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
                    let (changed, hand, tip_change) = {
                        let mut st = st_handle.borrow_mut();
                        let hit = hit_test_sidebar(&st, wx, wy, ww, wh, mx, my);
                        let is_hand = hit.is_some();
                        let desired_tip = if st.collapsed {
                            hit.and_then(|ht| st.item_by_target(ht).map(|it| it.label.clone()))
                        } else {
                            None
                        };
                        let tip_diff = if st.last_tooltip_key != desired_tip {
                            st.last_tooltip_key = desired_tip.clone();
                            Some(desired_tip.unwrap_or_default())
                        } else {
                            None
                        };
                        let diff = st.hovered != hit;
                        st.hovered = hit;
                        (diff, is_hand, tip_diff)
                    };
                    if let Some(new_tip) = tip_change {
                        w.set_tooltip(&new_tip);
                    }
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
                    let hit = {
                        let st = st_handle.borrow();
                        hit_test_sidebar(&st, wx, wy, ww, wh, mx, my)
                    };
                    match hit {
                        Some(HitTarget::ToggleBtn) => {
                            let next_c = !st_handle.borrow().collapsed;
                            Sidebar::trigger_collapse_transition(
                                &st_handle,
                                &con_handle,
                                &par_handle,
                                w,
                                &lc_handle,
                                next_c,
                                true,
                            );
                            true
                        }
                        Some(target) => {
                            let picked = {
                                let mut st = st_handle.borrow_mut();
                                let key_opt = st.item_by_target(target).map(|it| it.key.clone());
                                if let Some(k) = key_opt {
                                    if st.selected_key.as_deref() != Some(k.as_str()) {
                                        st.selected_key = Some(k.clone());
                                        Python::with_gil(|py| {
                                            Some((
                                                k,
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
                            if let Some((new_key, maybe_cb, wid)) = picked {
                                request_widget_redraw(w);
                                if let Some(cb) = maybe_cb {
                                    let ev_obj = Event::new(wid, "change", Some(mx), Some(my))
                                        .with_text(new_key);
                                    runtime::dispatch_event(&cb, ev_obj);
                                }
                            }
                            true
                        }
                        None => false,
                    }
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
                    if key == Key::Up || key == Key::Down {
                        let moved = {
                            let mut st = st_handle.borrow_mut();
                            let keys = st.all_selectable_keys();
                            if keys.is_empty() {
                                None
                            } else {
                                let cur_pos = st
                                    .selected_key
                                    .as_ref()
                                    .and_then(|sk| keys.iter().position(|k| k == sk));
                                let next_idx = match (cur_pos, key == Key::Down) {
                                    (Some(p), true) => (p + 1) % keys.len(),
                                    (Some(p), false) => (p + keys.len() - 1) % keys.len(),
                                    (None, true) => 0,
                                    (None, false) => keys.len() - 1,
                                };
                                let nk = keys[next_idx].clone();
                                st.selected_key = Some(nk.clone());
                                Python::with_gil(|py| {
                                    Some((
                                        nk,
                                        st.on_change.as_ref().map(|c| c.clone_ref(py)),
                                        st.widget_id.clone(),
                                    ))
                                })
                            }
                        };
                        if let Some((nk, maybe_cb, wid)) = moved {
                            request_widget_redraw(w);
                            if let Some(cb) = maybe_cb {
                                runtime::dispatch_event(
                                    &cb,
                                    Event::new(wid, "change", None, None).with_text(nk),
                                );
                            }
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
        let w_refresh = fltk_widget.clone();
        runtime::register_window_refresh_hook(win_id, move |_tokens| {
            if !w_refresh.was_deleted() {
                request_widget_redraw(&w_refresh);
            }
        })?;

        let state_locale = Rc::clone(&state);
        let w_locale = fltk_widget.clone();
        runtime::register_window_locale_hook(win_id, move |_loc| {
            let mut changed = false;
            {
                let mut st = state_locale.borrow_mut();
                for entry in &mut st.entries {
                    match entry {
                        BodyEntry::Section {
                            title,
                            i18n_key: Some(ref k),
                        } => {
                            *title = crate::i18n::translate_key(k);
                            changed = true;
                        }
                        BodyEntry::Item(it) => {
                            if let Some(ref k) = it.i18n_key {
                                it.label = crate::i18n::translate_key(k);
                                changed = true;
                            }
                        }
                        _ => {}
                    }
                }
                for it in &mut st.footer {
                    if let Some(ref k) = it.i18n_key {
                        it.label = crate::i18n::translate_key(k);
                        changed = true;
                    }
                }
            }
            if changed {
                request_widget_redraw(&w_locale);
            }
        })?;

        let state_cleanup = Rc::clone(&state);
        runtime::register_window_cleanup_hook(win_id, move || {
            if let Ok(mut st) = state_cleanup.try_borrow_mut() {
                st.on_change = None;
                st.on_toggle = None;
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

    #[pyo3(signature = (title, i18n_key=None))]
    pub fn section<'py>(
        slf: Bound<'py, Self>,
        title: &str,
        i18n_key: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let init_title = match i18n_key {
                Some(k) => crate::i18n::translate_key(k),
                None => title.to_string(),
            };
            this.state.borrow_mut().entries.push(BodyEntry::Section {
                title: init_title,
                i18n_key: i18n_key.map(str::to_string),
            });
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[pyo3(signature = (key, label, icon=None, badge=None, disabled=false, i18n_key=None))]
    pub fn item<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        label: &str,
        icon: Option<&str>,
        badge: Option<&str>,
        disabled: bool,
        i18n_key: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        let trimmed_key = key.trim();
        if trimmed_key.is_empty() {
            return Err(MfltkError::General("Sidebar item key cannot be empty.".to_string()).into());
        }
        let valid_icon = validate_icon_opt(icon)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let init_label = match i18n_key {
                Some(k) => crate::i18n::translate_key(k),
                None => label.to_string(),
            };
            let mut st = this.state.borrow_mut();
            if st.selected_key.is_none() && !disabled {
                st.selected_key = Some(trimmed_key.to_string());
            }
            st.entries.push(BodyEntry::Item(NavItem {
                key: trimmed_key.to_string(),
                label: init_label,
                i18n_key: i18n_key.map(str::to_string),
                icon: valid_icon,
                badge: badge.map(str::to_string),
                disabled,
            }));
            drop(st);
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[pyo3(signature = (key, label, icon=None, badge=None, disabled=false, i18n_key=None))]
    pub fn footer_item<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        label: &str,
        icon: Option<&str>,
        badge: Option<&str>,
        disabled: bool,
        i18n_key: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        let trimmed_key = key.trim();
        if trimmed_key.is_empty() {
            return Err(
                MfltkError::General("Sidebar footer_item key cannot be empty.".to_string()).into(),
            );
        }
        let valid_icon = validate_icon_opt(icon)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let init_label = match i18n_key {
                Some(k) => crate::i18n::translate_key(k),
                None => label.to_string(),
            };
            this.state.borrow_mut().footer.push(NavItem {
                key: trimmed_key.to_string(),
                label: init_label,
                i18n_key: i18n_key.map(str::to_string),
                icon: valid_icon,
                badge: badge.map(str::to_string),
                disabled,
            });
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn set_item_label<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        label: &str,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut found = false;
            {
                let mut st = this.state.borrow_mut();
                for entry in &mut st.entries {
                    if let BodyEntry::Item(ref mut it) = entry {
                        if it.key == key {
                            it.label = label.to_string();
                            it.i18n_key = None;
                            found = true;
                        }
                    }
                }
                for it in &mut st.footer {
                    if it.key == key {
                        it.label = label.to_string();
                        it.i18n_key = None;
                        found = true;
                    }
                }
            }
            if !found {
                return Err(MfltkError::General(format!(
                    "Unknown Sidebar item key '{key}' in set_item_label."
                ))
                .into());
            }
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn set_section_title<'py>(
        slf: Bound<'py, Self>,
        index: usize,
        title: &str,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut sec_idx = 0usize;
            let mut updated = false;
            {
                let mut st = this.state.borrow_mut();
                for entry in &mut st.entries {
                    if let BodyEntry::Section {
                        title: ref mut t,
                        ref mut i18n_key,
                    } = entry
                    {
                        if sec_idx == index {
                            *t = title.to_string();
                            *i18n_key = None;
                            updated = true;
                            break;
                        }
                        sec_idx += 1;
                    }
                }
            }
            if !updated {
                return Err(MfltkError::General(format!(
                    "Sidebar section index {index} out of bounds (section_count = {sec_idx})."
                ))
                .into());
            }
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[pyo3(signature = (key, badge=None))]
    pub fn set_badge<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        badge: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut found = false;
            {
                let mut st = this.state.borrow_mut();
                for entry in &mut st.entries {
                    if let BodyEntry::Item(ref mut it) = entry {
                        if it.key == key {
                            it.badge = badge.map(str::to_string);
                            found = true;
                        }
                    }
                }
                for it in &mut st.footer {
                    if it.key == key {
                        it.badge = badge.map(str::to_string);
                        found = true;
                    }
                }
            }
            if !found {
                return Err(MfltkError::General(format!(
                    "Unknown Sidebar item key '{key}' in set_badge."
                ))
                .into());
            }
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn select<'py>(slf: Bound<'py, Self>, key: &str) -> PyResult<Bound<'py, Self>> {
        Self::set_value(slf, key)
    }

    pub fn set_value<'py>(slf: Bound<'py, Self>, key: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let exists = {
                let st = this.state.borrow();
                st.entries
                    .iter()
                    .any(|e| matches!(e, BodyEntry::Item(it) if it.key == key))
                    || st.footer.iter().any(|it| it.key == key)
            };
            if !exists {
                return Err(MfltkError::General(format!(
                    "Unknown Sidebar item key '{key}'."
                ))
                .into());
            }
            this.state.borrow_mut().selected_key = Some(key.to_string());
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn toggle<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let next_c = !this.state.borrow().collapsed;
            Self::trigger_collapse_transition(
                &this.state,
                &this.constraints,
                &this.parent,
                &this.fltk_widget,
                &this.lifecycle,
                next_c,
                false,
            );
        }
        Ok(slf)
    }

    pub fn set_collapsed<'py>(
        slf: Bound<'py, Self>,
        collapsed: bool,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            Self::trigger_collapse_transition(
                &this.state,
                &this.constraints,
                &this.parent,
                &this.fltk_widget,
                &this.lifecycle,
                collapsed,
                false,
            );
        }
        Ok(slf)
    }

    #[pyo3(signature = (enabled=true))]
    pub fn animate<'py>(slf: Bound<'py, Self>, enabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().animate = enabled;
        }
        Ok(slf)
    }

    pub fn clear<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            st.entries.clear();
            st.footer.clear();
            st.selected_key = None;
            st.hovered = None;
            drop(st);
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
                "Sidebar.on_change expects a callable accepting an Event parameter.".to_string(),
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

    pub fn on_toggle<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "Sidebar.on_toggle expects a callable accepting an Event parameter.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().on_toggle = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width < 100 {
            return Err(MfltkError::Layout(format!(
                "Sidebar width must be >= 100, got {width}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let is_col = {
                let mut st = this.state.borrow_mut();
                st.expanded_w = width;
                if st.collapsed_w > width {
                    st.collapsed_w = 56.min(width);
                }
                if !st.collapsed {
                    st.current_w = f64::from(width);
                }
                st.collapsed
            };
            if !is_col {
                this.constraints.borrow_mut().explicit_width = Some(width);
                this.parent.request_relayout();
            }
        }
        Ok(slf)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if height <= 0 {
            return Err(MfltkError::Layout(format!(
                "Sidebar height must be > 0, got {height}."
            ))
            .into());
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
            let mut w = this.fltk_widget.clone();
            if disabled {
                w.deactivate();
            } else {
                w.activate();
            }
            request_widget_redraw(&w);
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
    pub fn value(&self) -> PyResult<Option<String>> {
        self.ensure_alive()?;
        Ok(self.state.borrow().selected_key.clone())
    }

    #[getter]
    pub fn is_collapsed(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.state.borrow().collapsed)
    }

    #[getter]
    pub fn item_count(&self) -> PyResult<usize> {
        self.ensure_alive()?;
        let st = self.state.borrow();
        let body_items = st
            .entries
            .iter()
            .filter(|e| matches!(e, BodyEntry::Item(_)))
            .count();
        Ok(body_items + st.footer.len())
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
