use crate::drawing::primitives;
use crate::runtime;
use crate::widgets::image::draw_tinted_icon;
use fltk::app::{self, MouseButton};
use fltk::draw;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key};
use fltk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

const MENU_PAD_X: i32 = 5;
const MENU_PAD_Y: i32 = 5;
const MENU_ITEM_H: i32 = 32;
const MENU_DIVIDER_H: i32 = 9;
const MAX_MENU_VISIBLE_H: i32 = MENU_PAD_Y * 2 + MENU_ITEM_H * 8;

pub type MenuPickFn = Rc<dyn Fn(usize)>;
pub type OverlayDismissFn = Rc<dyn Fn()>;
pub type SheetResizeFn = Rc<dyn Fn(i32, i32) -> (i32, i32, i32, i32)>;

#[derive(Clone)]
pub struct OverlayMenuItem {
    pub label: String,
    pub icon: Option<String>,
    pub shortcut_hint: Option<String>,
    pub checked: bool,
    pub disabled: bool,
    pub divider_after: bool,
}

struct MenuOverlayData {
    rect: (i32, i32, i32, i32),
    items: Vec<OverlayMenuItem>,
    has_left_gutter: bool,
    hovered: Option<usize>,
    scroll_y: i32,
    content_h: i32,
    on_pick: MenuPickFn,
    on_dismiss: Option<OverlayDismissFn>,
}

struct HostedPanelData {
    rect: (i32, i32, i32, i32),
    panel: fltk::widget::Widget,
    draw_chrome: bool,
    on_dismiss: Option<OverlayDismissFn>,
}

struct SheetOverlayData {
    rect: (i32, i32, i32, i32),
    panel: fltk::widget::Widget,
    side: u8, // 0 = right, 1 = left, 2 = top, 3 = bottom
    on_resize: SheetResizeFn,
    on_dismiss: Option<OverlayDismissFn>,
}

enum ActiveOverlay {
    Menu(MenuOverlayData),
    HostedPanel(HostedPanelData),
}

struct OverlayInnerState {
    chrome_insets: (i32, i32),
    sheet: Option<SheetOverlayData>,
    active: Option<ActiveOverlay>,
    swallow_until_release: bool,
    just_opened_popup_in_push: bool,
}

/// Computes an edge-aware floating rectangle inside `(win_w, win_h)` that flips above `anchor`
/// when space below is insufficient and clamps horizontally within an `8px` window margin.
#[allow(clippy::too_many_arguments)]
pub fn compute_overlay_rect(
    anchor_x: i32,
    anchor_y: i32,
    anchor_w: i32,
    anchor_h: i32,
    pref_w: i32,
    pref_h: i32,
    win_w: i32,
    win_h: i32,
) -> (i32, i32, i32, i32) {
    let margin = 6;
    let max_w = (win_w - margin * 2).max(64);
    let max_h = (win_h - margin * 2).max(48);
    let pw = pref_w.clamp(80.min(max_w), max_w);

    let gap = if anchor_h > 0 { 4 } else { 0 };
    let below_top = anchor_y + anchor_h + gap;
    let space_below = (win_h - margin - below_top).max(0);
    let space_above = (anchor_y - gap - margin).max(0);

    let (py, ph) = if pref_h <= space_below || space_below >= space_above {
        let h = pref_h.min(space_below.max(48)).min(max_h);
        let y = below_top.clamp(margin, (win_h - margin - h).max(margin));
        (y, h)
    } else {
        let h = pref_h.min(space_above.max(48)).min(max_h);
        let y = (anchor_y - gap - h).clamp(margin, (win_h - margin - h).max(margin));
        (y, h)
    };

    let _ = anchor_w;
    let px = anchor_x.clamp(margin, (win_w - margin - pw).max(margin));
    (px, py, pw, ph)
}

fn measure_menu_dimensions(items: &[OverlayMenuItem], min_width: i32) -> (i32, i32, bool) {
    let has_left_gutter = items.iter().any(|it| it.checked || it.icon.is_some());
    let left_extra = if has_left_gutter { 24 } else { 0 };

    let mut max_row_w = min_width.max(120);
    let mut content_h = MENU_PAD_Y * 2;

    for (idx, it) in items.iter().enumerate() {
        draw::set_font(Font::Helvetica, 13);
        let (lw, _) = draw::measure(&it.label, false);
        let label_w = if lw > 0 {
            lw
        } else {
            (it.label.chars().count() as i32) * 8
        };

        let sc_w = if let Some(ref sc) = it.shortcut_hint {
            draw::set_font(Font::Helvetica, 12);
            let (sw, _) = draw::measure(sc, false);
            let est = if sw > 0 {
                sw
            } else {
                (sc.chars().count() as i32) * 7
            };
            est + 20
        } else {
            0
        };

        let row_w = MENU_PAD_X * 2 + 20 + left_extra + label_w + sc_w;
        max_row_w = max_row_w.max(row_w);

        content_h += MENU_ITEM_H;
        if it.divider_after && idx + 1 < items.len() {
            content_h += MENU_DIVIDER_H;
        }
    }

    (max_row_w, content_h, has_left_gutter)
}

fn item_y_offset(items: &[OverlayMenuItem], target_idx: usize) -> i32 {
    let mut y = MENU_PAD_Y;
    for (idx, it) in items.iter().enumerate() {
        if idx == target_idx {
            return y;
        }
        y += MENU_ITEM_H;
        if it.divider_after && idx + 1 < items.len() {
            y += MENU_DIVIDER_H;
        }
    }
    y
}

fn hit_test_menu_item(menu: &MenuOverlayData, mx: i32, my: i32) -> Option<usize> {
    let (px, py, pw, ph) = menu.rect;
    let scrollbar_reserve = if menu.content_h > ph { 10 } else { 0 };
    if mx < px + MENU_PAD_X
        || mx > px + pw - MENU_PAD_X - scrollbar_reserve
        || my < py + MENU_PAD_Y
        || my >= py + ph - MENU_PAD_Y
    {
        return None;
    }

    let local_y = my - py + menu.scroll_y;
    let mut cursor_y = MENU_PAD_Y;
    for (idx, it) in menu.items.iter().enumerate() {
        if local_y >= cursor_y && local_y < cursor_y + MENU_ITEM_H {
            return Some(idx);
        }
        cursor_y += MENU_ITEM_H;
        if it.divider_after && idx + 1 < menu.items.len() {
            cursor_y += MENU_DIVIDER_H;
        }
    }
    None
}

fn ensure_item_scrolled_into_view(menu: &mut MenuOverlayData, idx: usize) {
    let (_px, _py, _pw, ph) = menu.rect;
    let max_scroll = (menu.content_h - ph).max(0);
    if max_scroll <= 0 {
        menu.scroll_y = 0;
        return;
    }
    let item_top = item_y_offset(&menu.items, idx);
    let item_bottom = item_top + MENU_ITEM_H;
    let view_top = menu.scroll_y + MENU_PAD_Y;
    let view_bottom = menu.scroll_y + ph - MENU_PAD_Y;
    if item_top < view_top {
        menu.scroll_y = (item_top - MENU_PAD_Y).clamp(0, max_scroll);
    } else if item_bottom > view_bottom {
        menu.scroll_y = (item_bottom - ph + MENU_PAD_Y).clamp(0, max_scroll);
    }
}

fn detach_hosted_panel_if_any(backdrop: &mut fltk::group::Group, removed: Option<ActiveOverlay>) -> Option<Rc<dyn Fn()>> {
    match removed {
        Some(ActiveOverlay::Menu(m)) => m.on_dismiss,
        Some(ActiveOverlay::HostedPanel(mut hp)) => {
            if !hp.panel.was_deleted() {
                hp.panel.hide();
                if !backdrop.was_deleted() {
                    backdrop.remove(&hp.panel);
                }
            }
            hp.on_dismiss
        }
        None => None,
    }
}

fn detach_sheet_if_any(
    backdrop: &mut fltk::group::Group,
    removed: Option<SheetOverlayData>,
) -> Option<OverlayDismissFn> {
    if let Some(mut sh) = removed {
        if !sh.panel.was_deleted() {
            sh.panel.activate();
            sh.panel.hide();
            if !backdrop.was_deleted() {
                backdrop.remove(&sh.panel);
            }
        }
        sh.on_dismiss
    } else {
        None
    }
}

fn reactivate_sheet_panel(st: &mut OverlayInnerState) {
    if let Some(ref mut sh) = st.sheet {
        if !sh.panel.was_deleted() {
            sh.panel.activate();
        }
    }
}

/// Top Z-order non-blocking overlay host owned by each `Window`.
#[derive(Clone)]
pub struct WindowOverlayHost {
    backdrop: fltk::group::Group,
    state: Rc<RefCell<OverlayInnerState>>,
}

impl WindowOverlayHost {
    pub fn new(win_w: i32, win_h: i32) -> Self {
        let mut backdrop = fltk::group::Group::new(0, 0, win_w.max(1), win_h.max(1), None);
        backdrop.set_frame(FrameType::NoBox);
        backdrop.super_draw(false);
        backdrop.make_resizable(false);
        backdrop.visible_focus(true);
        backdrop.hide();
        backdrop.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(OverlayInnerState {
            chrome_insets: (0, 0),
            sheet: None,
            active: None,
            swallow_until_release: false,
            just_opened_popup_in_push: false,
        }));

        let st_for_draw = Rc::clone(&state);
        backdrop.draw(move |grp| {
            let full_redraw = grp.damage_type() != fltk::enums::Damage::Child;
            let palette = runtime::current_theme_unchecked();
            let st = st_for_draw.borrow();
            if !full_redraw && st.active.is_none() && st.sheet.is_some() {
                drop(st);
                grp.draw_children();
                return;
            }

            // Layer 1: Docked Sheet / Drawer panel
            if let Some(ref sh) = st.sheet {
                let (sx, sy, sw, sh_h) = sh.rect;
                draw::draw_rect_fill(sx, sy, sw, sh_h, palette.card.to_fltk());
                // Draw subtle 3px stepped edge shadow + 1px semantic border on the inner docked edge
                let shadow_c1 = palette.card.blend(palette.border, 160);
                let shadow_c2 = palette.background.blend(palette.border, 95);
                match sh.side {
                    0 => {
                        // Right drawer -> inner seam on left edge (sx)
                        if sx >= 3 {
                            draw::draw_rect_fill(sx - 3, sy, 2, sh_h, shadow_c2.to_fltk());
                            draw::draw_rect_fill(sx - 1, sy, 1, sh_h, shadow_c1.to_fltk());
                        }
                        draw::draw_rect_fill(sx, sy, 1, sh_h, palette.border.to_fltk());
                    }
                    1 => {
                        // Left drawer -> inner seam on right edge (sx + sw - 1)
                        draw::draw_rect_fill(sx + sw - 1, sy, 1, sh_h, palette.border.to_fltk());
                        draw::draw_rect_fill(sx + sw, sy, 1, sh_h, shadow_c1.to_fltk());
                        draw::draw_rect_fill(sx + sw + 1, sy, 2, sh_h, shadow_c2.to_fltk());
                    }
                    2 => {
                        // Top drawer -> inner seam on bottom edge (sy + sh_h - 1)
                        draw::draw_rect_fill(sx, sy + sh_h - 1, sw, 1, palette.border.to_fltk());
                        draw::draw_rect_fill(sx, sy + sh_h, sw, 2, shadow_c2.to_fltk());
                    }
                    _ => {
                        // Bottom drawer -> inner seam on top edge (sy)
                        if sy >= 2 {
                            draw::draw_rect_fill(sx, sy - 2, sw, 2, shadow_c2.to_fltk());
                        }
                        draw::draw_rect_fill(sx, sy, sw, 1, palette.border.to_fltk());
                    }
                }
                let mut sp = sh.panel.clone();
                if !sp.was_deleted() {
                    grp.draw_child(&mut sp);
                }
            }

            // Layer 2: Transient Popup (Menu or HostedPanel) drawn strictly above Sheet
            match st.active.as_ref() {
                None => {}
                Some(ActiveOverlay::HostedPanel(hp)) => {
                    if hp.draw_chrome {
                        let (px, py, pw, ph) = hp.rect;
                        primitives::draw_elevated_rounded_box(
                            px,
                            py,
                            pw,
                            ph,
                            palette.radius_medium,
                            palette.card,
                            Some(palette.border),
                            palette.subtle_shadow,
                        );
                    }
                    let mut pp = hp.panel.clone();
                    if !pp.was_deleted() {
                        grp.draw_child(&mut pp);
                    }
                }
                Some(ActiveOverlay::Menu(menu)) => {
                    let (px, py, pw, ph) = menu.rect;
                    primitives::draw_elevated_rounded_box(
                        px,
                        py,
                        pw,
                        ph,
                        palette.radius_medium,
                        palette.card,
                        Some(palette.border),
                        palette.subtle_shadow,
                    );

                    let clip_y = py + MENU_PAD_Y;
                    let clip_h = (ph - MENU_PAD_Y * 2 - 1).max(1);
                    let has_scroll = menu.content_h > ph;
                    let row_avail_w = (pw - MENU_PAD_X * 2 - if has_scroll { 8 } else { 0 }).max(20);

                    draw::push_clip(px + 1, clip_y, (pw - 2).max(1), clip_h);
                    let mut cursor_y = py + MENU_PAD_Y - menu.scroll_y;
                    let left_gutter = if menu.has_left_gutter { 24 } else { 0 };

                    for (idx, it) in menu.items.iter().enumerate() {
                        let ry = cursor_y;
                        if ry + MENU_ITEM_H >= clip_y && ry <= clip_y + clip_h {
                            let is_hovered = menu.hovered == Some(idx) && !it.disabled;
                            if is_hovered {
                                primitives::draw_rounded_box(
                                    px + MENU_PAD_X,
                                    ry,
                                    row_avail_w,
                                    MENU_ITEM_H,
                                    palette.radius_small.min(6),
                                    palette.secondary,
                                    None,
                                );
                            }

                            let fg = if it.disabled {
                                palette.disabled_foreground
                            } else {
                                palette.foreground
                            };

                            let icon_x = px + MENU_PAD_X + 8;
                            if it.checked {
                                primitives::draw_checkmark(
                                    icon_x,
                                    ry + (MENU_ITEM_H - 14) / 2,
                                    14,
                                    palette.primary,
                                );
                            } else if let Some(ref icon_name) = it.icon {
                                draw_tinted_icon(
                                    icon_name,
                                    icon_x,
                                    ry + (MENU_ITEM_H - 15) / 2,
                                    15,
                                    if it.disabled {
                                        palette.disabled_foreground
                                    } else {
                                        palette.muted_foreground
                                    },
                                );
                            }

                            let text_x = px + MENU_PAD_X + 10 + left_gutter;
                            let sc_reserve = if it.shortcut_hint.is_some() { 64 } else { 0 };
                            let text_w =
                                (row_avail_w - 16 - left_gutter - sc_reserve).max(16);

                            primitives::draw_label_text(
                                &it.label,
                                text_x,
                                ry,
                                text_w,
                                MENU_ITEM_H,
                                if it.checked {
                                    Font::HelveticaBold
                                } else {
                                    Font::Helvetica
                                },
                                13,
                                fg,
                                Align::Left | Align::Inside | Align::Clip,
                            );

                            if let Some(ref sc) = it.shortcut_hint {
                                primitives::draw_label_text(
                                    sc,
                                    px + MENU_PAD_X,
                                    ry,
                                    (row_avail_w - 10).max(16),
                                    MENU_ITEM_H,
                                    Font::Helvetica,
                                    12,
                                    if it.disabled {
                                        palette.disabled_foreground
                                    } else {
                                        palette.muted_foreground
                                    },
                                    Align::Right | Align::Inside,
                                );
                            }
                        }

                        cursor_y += MENU_ITEM_H;
                        if it.divider_after && idx + 1 < menu.items.len() {
                            let line_y = cursor_y + MENU_DIVIDER_H / 2;
                            if line_y >= clip_y && line_y <= clip_y + clip_h {
                                draw::draw_rect_fill(
                                    px + MENU_PAD_X + 2,
                                    line_y,
                                    (row_avail_w - 4).max(1),
                                    1,
                                    palette.border.to_fltk(),
                                );
                            }
                            cursor_y += MENU_DIVIDER_H;
                        }
                    }
                    draw::pop_clip();

                    if has_scroll && ph > 20 {
                        let track_top = py + MENU_PAD_Y + 2;
                        let track_h = (ph - MENU_PAD_Y * 2 - 4).max(12);
                        let ratio_vis = (ph as f64 / (menu.content_h.max(1) as f64)).clamp(0.1, 1.0);
                        let thumb_h = ((track_h as f64 * ratio_vis) as i32).clamp(16, track_h);
                        let max_scroll = (menu.content_h - ph).max(1);
                        let scroll_ratio =
                            (menu.scroll_y as f64 / (max_scroll as f64)).clamp(0.0, 1.0);
                        let thumb_y =
                            track_top + ((track_h - thumb_h) as f64 * scroll_ratio).round() as i32;
                        let pill_w = 5;
                        let pill_x = px + pw - pill_w - 4;
                        primitives::draw_rounded_box(
                            pill_x,
                            thumb_y,
                            pill_w,
                            thumb_h,
                            2,
                            palette.muted_foreground,
                            None,
                        );
                    }
                }
            }
        });

        let st_for_handle = Rc::clone(&state);
        backdrop.handle(move |grp, ev| {
            // Absorb trailing Drag / Release of a click-outside push so underlying widgets
            // never receive an orphan FL_RELEASE, while recovering cleanly if a nested modal ate Release!
            let is_swallowing = st_for_handle
                .try_borrow()
                .map(|st| st.swallow_until_release)
                .unwrap_or(false);
            if is_swallowing {
                match ev {
                    FltkEvent::Drag => return true,
                    FltkEvent::Released => {
                        let still_any = if let Ok(mut st) = st_for_handle.try_borrow_mut() {
                            st.swallow_until_release = false;
                            st.active.is_some() || st.sheet.is_some()
                        } else {
                            false
                        };
                        if !still_any {
                            grp.hide();
                        }
                        if let Some(mut win) = grp.window() {
                            win.set_cursor(Cursor::Default);
                            win.redraw();
                        }
                        return true;
                    }
                    _ => {
                        let still_any = if let Ok(mut st) = st_for_handle.try_borrow_mut() {
                            st.swallow_until_release = false;
                            st.active.is_some() || st.sheet.is_some()
                        } else {
                            false
                        };
                        if !still_any {
                            grp.hide();
                        }
                        return false;
                    }
                }
            }

            let has_active = st_for_handle
                .try_borrow()
                .map(|st| st.active.is_some() || st.sheet.is_some())
                .unwrap_or(false);
            if !has_active {
                return false;
            }

            let mx = runtime::ev_x();
            let my = runtime::ev_y();

            match ev {
                FltkEvent::Enter => true,
                FltkEvent::Leave => {
                    let changed = {
                        let mut st = st_for_handle.borrow_mut();
                        if let Some(ActiveOverlay::Menu(ref mut m)) = st.active {
                            let prev = m.hovered.take();
                            prev.is_some()
                        } else {
                            false
                        }
                    };
                    if changed {
                        if let Some(mut win) = grp.window() {
                            win.set_cursor(Cursor::Default);
                            win.redraw();
                        }
                    }
                    true
                }
                FltkEvent::Move | FltkEvent::Drag => {
                    st_for_handle.borrow_mut().just_opened_popup_in_push = false;
                    let mut cursor_hand = false;
                    let mut needs_redraw = false;
                    {
                        let mut st = st_for_handle.borrow_mut();
                        if let Some(ActiveOverlay::Menu(ref mut m)) = st.active {
                            let hit = hit_test_menu_item(m, mx, my);
                            let valid_hit = hit.filter(|&i| {
                                m.items.get(i).is_some_and(|item| !item.disabled)
                            });
                            cursor_hand = valid_hit.is_some();
                            if m.hovered != valid_hit {
                                m.hovered = valid_hit;
                                needs_redraw = true;
                            }
                        }
                    }
                    if let Some(mut win) = grp.window() {
                        if st_for_handle
                            .borrow()
                            .active
                            .as_ref()
                            .is_some_and(|a| matches!(a, ActiveOverlay::Menu(_)))
                        {
                            win.set_cursor(if cursor_hand {
                                Cursor::Hand
                            } else {
                                Cursor::Default
                            });
                        }
                        if needs_redraw {
                            win.redraw();
                        }
                    }
                    true
                }
                FltkEvent::MouseWheel => {
                    let mut scrolled = false;
                    {
                        let mut st = st_for_handle.borrow_mut();
                        if let Some(ActiveOverlay::Menu(ref mut m)) = st.active {
                            let max_scroll = (m.content_h - m.rect.3).max(0);
                            if max_scroll > 0 {
                                let dy = match runtime::ev_dy() {
                                    app::MouseWheel::Down => 32,
                                    app::MouseWheel::Up => -32,
                                    _ => 0,
                                };
                                let next = (m.scroll_y + dy).clamp(0, max_scroll);
                                if next != m.scroll_y {
                                    m.scroll_y = next;
                                    m.hovered = hit_test_menu_item(m, mx, my).filter(|&i| {
                                        m.items.get(i).is_some_and(|it| !it.disabled)
                                    });
                                    scrolled = true;
                                }
                            }
                        }
                    }
                    if scrolled {
                        if let Some(mut win) = grp.window() {
                            win.redraw();
                        }
                    }
                    true
                }
                FltkEvent::Push => {
                    if st_for_handle.borrow().just_opened_popup_in_push {
                        st_for_handle.borrow_mut().just_opened_popup_in_push = false;
                        return true;
                    }

                    enum PendingPush {
                        StayOpen,
                        DismissPopup(Option<ActiveOverlay>),
                        DismissSheet(Option<SheetOverlayData>),
                        MenuPick(Rc<dyn Fn(usize)>, usize),
                    }

                    let pending = {
                        let mut st = st_for_handle.borrow_mut();
                        if st.active.is_some() {
                            match st.active.as_ref() {
                                None => PendingPush::StayOpen,
                                Some(ActiveOverlay::HostedPanel(hp)) => {
                                    let (px, py, pw, ph) = hp.rect;
                                    let inside =
                                        mx >= px && mx <= px + pw && my >= py && my <= py + ph;
                                    if inside {
                                        PendingPush::StayOpen
                                    } else {
                                        let removed = st.active.take();
                                        reactivate_sheet_panel(&mut st);
                                        st.swallow_until_release = true;
                                        PendingPush::DismissPopup(removed)
                                    }
                                }
                                Some(ActiveOverlay::Menu(m)) => {
                                    let (px, py, pw, ph) = m.rect;
                                    let inside =
                                        mx >= px && mx <= px + pw && my >= py && my <= py + ph;
                                    if !inside {
                                        let removed = st.active.take();
                                        reactivate_sheet_panel(&mut st);
                                        st.swallow_until_release = true;
                                        PendingPush::DismissPopup(removed)
                                    } else if runtime::ev_mouse_button() == MouseButton::Left {
                                        if let Some(idx) = hit_test_menu_item(m, mx, my) {
                                            if m.items.get(idx).is_some_and(|it| !it.disabled) {
                                                let cb = Rc::clone(&m.on_pick);
                                                st.active = None;
                                                reactivate_sheet_panel(&mut st);
                                                st.swallow_until_release = true;
                                                PendingPush::MenuPick(cb, idx)
                                            } else {
                                                PendingPush::StayOpen
                                            }
                                        } else {
                                            PendingPush::StayOpen
                                        }
                                    } else {
                                        PendingPush::StayOpen
                                    }
                                }
                            }
                        } else if let Some(ref sh) = st.sheet {
                            let (sx, sy, sw, sh_h) = sh.rect;
                            let inside = mx >= sx && mx <= sx + sw && my >= sy && my <= sy + sh_h;
                            if inside {
                                PendingPush::StayOpen
                            } else {
                                let removed_sh = st.sheet.take();
                                st.swallow_until_release = true;
                                PendingPush::DismissSheet(removed_sh)
                            }
                        } else {
                            PendingPush::StayOpen
                        }
                    };

                    // Detach & hide child widgets AFTER dropping RefCell borrow_mut so synchronous
                    // FL_UNFOCUS events never re-entrantly collide with OverlayInnerState!
                    enum PushOutcome {
                        StayOpen,
                        DismissOutside(Option<Rc<dyn Fn()>>),
                        MenuPick(Rc<dyn Fn(usize)>, usize),
                    }
                    let outcome = match pending {
                        PendingPush::StayOpen => PushOutcome::StayOpen,
                        PendingPush::DismissPopup(removed) => {
                            PushOutcome::DismissOutside(detach_hosted_panel_if_any(grp, removed))
                        }
                        PendingPush::DismissSheet(removed_sh) => {
                            PushOutcome::DismissOutside(detach_sheet_if_any(grp, removed_sh))
                        }
                        PendingPush::MenuPick(cb, idx) => PushOutcome::MenuPick(cb, idx),
                    };

                    match outcome {
                        PushOutcome::StayOpen => {}
                        PushOutcome::DismissOutside(dismiss_cb) => {
                            if let Some(mut win) = grp.window() {
                                win.set_cursor(Cursor::Default);
                                win.redraw();
                            }
                            if let Some(cb) = dismiss_cb {
                                cb();
                            }
                        }
                        PushOutcome::MenuPick(pick_cb, idx) => {
                            if let Some(mut win) = grp.window() {
                                win.set_cursor(Cursor::Default);
                                win.redraw();
                            }
                            pick_cb(idx);
                        }
                    }
                    true
                }
                FltkEvent::Released => {
                    st_for_handle.borrow_mut().just_opened_popup_in_push = false;
                    true
                }
                FltkEvent::Focus | FltkEvent::Unfocus => true,
                FltkEvent::KeyDown | FltkEvent::Shortcut => {
                    let key = runtime::ev_key();
                    if key == Key::Escape {
                        let (removed_p, removed_s, hide_all) = {
                            let mut st = st_for_handle.borrow_mut();
                            st.swallow_until_release = false;
                            st.just_opened_popup_in_push = false;
                            if st.active.is_some() {
                                let rp = st.active.take();
                                reactivate_sheet_panel(&mut st);
                                (rp, None, st.sheet.is_none())
                            } else {
                                (None, st.sheet.take(), true)
                            }
                        };
                        let dismiss_cb = if removed_p.is_some() {
                            detach_hosted_panel_if_any(grp, removed_p)
                        } else {
                            detach_sheet_if_any(grp, removed_s)
                        };
                        if hide_all {
                            grp.hide();
                        }
                        if let Some(mut win) = grp.window() {
                            win.set_cursor(Cursor::Default);
                            win.redraw();
                        }
                        if let Some(cb) = dismiss_cb {
                            cb();
                        }
                        return true;
                    }

                    // Keyboard navigation inside Menu overlay (Up / Down / Enter / Space)
                    let mut picked_action: Option<(MenuPickFn, usize)> = None;
                    let mut moved_selection = false;
                    {
                        let mut st = st_for_handle.borrow_mut();
                        if let Some(ActiveOverlay::Menu(ref mut m)) = st.active {
                            let enabled_indices: Vec<usize> = m
                                .items
                                .iter()
                                .enumerate()
                                .filter(|(_, it)| !it.disabled)
                                .map(|(i, _)| i)
                                .collect();

                            let nav_base = m
                                .hovered
                                .or_else(|| m.items.iter().position(|it| it.checked));

                            if key == Key::Down && !enabled_indices.is_empty() {
                                let next_idx = match nav_base {
                                    Some(cur) => {
                                        let pos = enabled_indices
                                            .iter()
                                            .position(|&x| x == cur)
                                            .map(|p| (p + 1) % enabled_indices.len())
                                            .unwrap_or(0);
                                        enabled_indices[pos]
                                    }
                                    None => enabled_indices[0],
                                };
                                m.hovered = Some(next_idx);
                                ensure_item_scrolled_into_view(m, next_idx);
                                moved_selection = true;
                            } else if key == Key::Up && !enabled_indices.is_empty() {
                                let prev_idx = match nav_base {
                                    Some(cur) => {
                                        let pos = enabled_indices
                                            .iter()
                                            .position(|&x| x == cur)
                                            .map(|p| {
                                                (p + enabled_indices.len() - 1)
                                                    % enabled_indices.len()
                                            })
                                            .unwrap_or(enabled_indices.len() - 1);
                                        enabled_indices[pos]
                                    }
                                    None => *enabled_indices.last().unwrap_or(&0),
                                };
                                m.hovered = Some(prev_idx);
                                ensure_item_scrolled_into_view(m, prev_idx);
                                moved_selection = true;
                            } else if key == Key::Enter || key == Key::KPEnter {
                                if let Some(sel_idx) = m.hovered {
                                    if m.items.get(sel_idx).is_some_and(|it| !it.disabled) {
                                        let cb = Rc::clone(&m.on_pick);
                                        picked_action = Some((cb, sel_idx));
                                    }
                                }
                            }
                        }
                        if picked_action.is_some() {
                            st.active = None;
                            reactivate_sheet_panel(&mut st);
                            st.swallow_until_release = false;
                        }
                    }

                    if let Some((cb, idx)) = picked_action {
                        let still_sheet = st_for_handle.borrow().sheet.is_some();
                        if !still_sheet {
                            grp.hide();
                        }
                        if let Some(mut win) = grp.window() {
                            win.set_cursor(Cursor::Default);
                            win.redraw();
                        }
                        cb(idx);
                        return true;
                    }
                    if moved_selection {
                        if let Some(mut win) = grp.window() {
                            win.redraw();
                        }
                        return true;
                    }

                    false
                }
                _ => false,
            }
        });

        Self { backdrop, state }
    }

    pub fn backdrop(&self) -> fltk::group::Group {
        self.backdrop.clone()
    }

    pub fn set_chrome_insets(&self, border_inset: i32, top_inset: i32) {
        if let Ok(mut st) = self.state.try_borrow_mut() {
            st.chrome_insets = (border_inset.max(0), top_inset.max(0));
        }
    }

    pub fn chrome_insets(&self) -> (i32, i32) {
        self.state
            .try_borrow()
            .map(|st| st.chrome_insets)
            .unwrap_or((0, 0))
    }

    pub fn is_open(&self) -> bool {
        let st = self.state.borrow();
        st.active.is_some() || st.sheet.is_some()
    }

    pub fn is_popup_open(&self) -> bool {
        self.state.borrow().active.is_some()
    }

    pub fn is_sheet_open(&self) -> bool {
        self.state.borrow().sheet.is_some()
    }

    /// Dismisses only the transient popup layer (`Menu` / `Popover` / `DatePicker` / `ColorPicker`),
    /// preserving any open `Drawer` sheet underneath!
    pub fn dismiss_popup(&self) {
        let mut backdrop = self.backdrop.clone();
        let (removed_p, hide_backdrop) = {
            let mut st = self.state.borrow_mut();
            let removed = st.active.take();
            reactivate_sheet_panel(&mut st);
            st.swallow_until_release = false;
            st.just_opened_popup_in_push = false;
            (removed, st.sheet.is_none())
        };
        let dismiss_cb = detach_hosted_panel_if_any(&mut backdrop, removed_p);
        if !backdrop.was_deleted() {
            if hide_backdrop {
                backdrop.hide();
            }
            if let Some(mut win) = backdrop.window() {
                win.set_cursor(Cursor::Default);
                win.redraw();
            }
        }
        if let Some(cb) = dismiss_cb {
            cb();
        }
    }

    /// Dismisses both the transient popup layer and any open `Drawer` sheet.
    pub fn dismiss(&self) {
        let mut backdrop = self.backdrop.clone();
        let (removed_p, removed_s) = {
            let mut st = self.state.borrow_mut();
            let rp = st.active.take();
            let rs = st.sheet.take();
            st.swallow_until_release = false;
            st.just_opened_popup_in_push = false;
            (rp, rs)
        };
        let popup_cb = detach_hosted_panel_if_any(&mut backdrop, removed_p);
        let sheet_cb = detach_sheet_if_any(&mut backdrop, removed_s);
        if !backdrop.was_deleted() {
            backdrop.hide();
            if let Some(mut win) = backdrop.window() {
                win.set_cursor(Cursor::Default);
                win.redraw();
            }
        }
        if let Some(cb) = popup_cb {
            cb();
        }
        if let Some(cb) = sheet_cb {
            cb();
        }
    }

    pub fn sync_window_size(&self, win_w: i32, win_h: i32) {
        let mut backdrop = self.backdrop.clone();
        if backdrop.was_deleted() {
            return;
        }
        let target_w = win_w.max(1);
        let target_h = win_h.max(1);
        let geom_changed = backdrop.w() != target_w || backdrop.h() != target_h;
        if geom_changed {
            backdrop.resize(0, 0, target_w, target_h);
            if self.is_popup_open() {
                self.dismiss_popup();
            }
        }
        let resize_fn_opt = self
            .state
            .borrow()
            .sheet
            .as_ref()
            .map(|sh| Rc::clone(&sh.on_resize));
        if let Some(resize_fn) = resize_fn_opt {
            let new_rect = resize_fn(win_w, win_h);
            if let Ok(mut st) = self.state.try_borrow_mut() {
                if let Some(ref mut sh) = st.sheet {
                    if sh.rect != new_rect {
                        sh.rect = new_rect;
                        if !sh.panel.was_deleted() {
                            sh.panel.resize(new_rect.0, new_rect.1, new_rect.2, new_rect.3);
                        }
                    }
                }
            }
        }
    }

    pub fn clear_for_cleanup(&self) {
        let mut backdrop = self.backdrop.clone();
        let taken = if let Ok(mut st) = self.state.try_borrow_mut() {
            let removed_p = st.active.take();
            let removed_s = st.sheet.take();
            st.swallow_until_release = false;
            st.just_opened_popup_in_push = false;
            Some((removed_p, removed_s))
        } else {
            None
        };
        if let Some((rp, rs)) = taken {
            let _ = detach_hosted_panel_if_any(&mut backdrop, rp);
            let _ = detach_sheet_if_any(&mut backdrop, rs);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn open_menu(
        &self,
        anchor_x: i32,
        anchor_y: i32,
        anchor_w: i32,
        anchor_h: i32,
        win_w: i32,
        win_h: i32,
        items: Vec<OverlayMenuItem>,
        initial_selected: Option<usize>,
        on_pick: Rc<dyn Fn(usize)>,
        on_dismiss: Option<Rc<dyn Fn()>>,
    ) {
        if items.is_empty() {
            return;
        }
        // Close only any previously open transient popup, keeping any open Drawer sheet alive!
        if self.is_popup_open() {
            self.dismiss_popup();
        }

        let (pref_w, content_h, has_left_gutter) = measure_menu_dimensions(&items, anchor_w);
        let desired_h = content_h.min(MAX_MENU_VISIBLE_H);
        let rect = compute_overlay_rect(
            anchor_x, anchor_y, anchor_w, anchor_h, pref_w, desired_h, win_w, win_h,
        );

        let mut data = MenuOverlayData {
            rect,
            items,
            has_left_gutter,
            hovered: initial_selected,
            scroll_y: 0,
            content_h,
            on_pick,
            on_dismiss,
        };
        if let Some(sel) = initial_selected {
            ensure_item_scrolled_into_view(&mut data, sel);
        }

        let opened_during_sheet_push = {
            let mut st = self.state.borrow_mut();
            let sheet_was_open = st.sheet.is_some();
            if let Some(ref mut sh) = st.sheet {
                if !sh.panel.was_deleted() {
                    sh.panel.deactivate();
                }
            }
            st.swallow_until_release = false;
            let in_push = sheet_was_open
                && !runtime::is_simulating_event()
                && fltk::app::event() == FltkEvent::Push;
            st.just_opened_popup_in_push = in_push;
            st.active = Some(ActiveOverlay::Menu(data));
            in_push
        };
        let _ = opened_during_sheet_push;

        let mut backdrop = self.backdrop.clone();
        if !backdrop.was_deleted() {
            backdrop.resize(0, 0, win_w.max(1), win_h.max(1));
            backdrop.show();
            let _ = backdrop.take_focus();
            if let Some(mut win) = backdrop.window() {
                win.redraw();
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn open_hosted_panel(
        &self,
        rect: (i32, i32, i32, i32),
        win_w: i32,
        win_h: i32,
        mut panel: fltk::widget::Widget,
        draw_chrome: bool,
        on_dismiss: Option<Rc<dyn Fn()>>,
    ) {
        if self.is_popup_open() {
            self.dismiss_popup();
        }

        let mut backdrop = self.backdrop.clone();
        if backdrop.was_deleted() || panel.was_deleted() {
            return;
        }

        backdrop.resize(0, 0, win_w.max(1), win_h.max(1));
        backdrop.add(&panel);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        panel.resize(rect.0, rect.1, rect.2, rect.3);
        panel.show();

        {
            let mut st = self.state.borrow_mut();
            let sheet_was_open = st.sheet.is_some();
            if let Some(ref mut sh) = st.sheet {
                if !sh.panel.was_deleted() {
                    sh.panel.deactivate();
                }
            }
            st.swallow_until_release = false;
            st.just_opened_popup_in_push = sheet_was_open
                && !runtime::is_simulating_event()
                && fltk::app::event() == FltkEvent::Push;
            st.active = Some(ActiveOverlay::HostedPanel(HostedPanelData {
                rect,
                panel,
                draw_chrome,
                on_dismiss,
            }));
        }

        backdrop.show();
        let _ = backdrop.take_focus();
        if let Some(mut win) = backdrop.window() {
            win.redraw();
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn open_sheet(
        &self,
        rect: (i32, i32, i32, i32),
        win_w: i32,
        win_h: i32,
        mut panel: fltk::widget::Widget,
        side: u8,
        on_resize: SheetResizeFn,
        on_dismiss: Option<OverlayDismissFn>,
    ) {
        if self.is_open() {
            self.dismiss();
        }

        let mut backdrop = self.backdrop.clone();
        if backdrop.was_deleted() || panel.was_deleted() {
            return;
        }

        backdrop.resize(0, 0, win_w.max(1), win_h.max(1));
        backdrop.add(&panel);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        panel.resize(rect.0, rect.1, rect.2, rect.3);
        panel.activate();
        panel.show();

        {
            let mut st = self.state.borrow_mut();
            st.swallow_until_release = false;
            st.just_opened_popup_in_push = false;
            st.sheet = Some(SheetOverlayData {
                rect,
                panel,
                side,
                on_resize,
                on_dismiss,
            });
        }

        backdrop.show();
        let _ = backdrop.take_focus();
        if let Some(mut win) = backdrop.window() {
            win.redraw();
        }
    }
}
