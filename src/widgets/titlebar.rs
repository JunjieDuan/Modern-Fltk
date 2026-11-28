use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::theme::RgbColor;
use crate::widgets::flex::PaddingEdges;
use crate::widgets::image::draw_tinted_icon;
use crate::widgets::window::WindowNode;
use crate::widgets::{
    request_widget_redraw, ChildElement, ContainerFrame, ContainerNode, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::draw;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

pub const DEFAULT_TITLEBAR_H: i32 = 38;
pub const CTRL_BTN_W: i32 = 44;
pub const CTRL_CLUSTER_W: i32 = CTRL_BTN_W * 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WinCtrlHover {
    None,
    Minimize,
    Maximize,
    Close,
}

fn hit_test_ctrl_cluster(
    cluster_x: i32,
    cluster_y: i32,
    cluster_h: i32,
    mx: i32,
    my: i32,
) -> WinCtrlHover {
    if my < cluster_y || my >= cluster_y + cluster_h || mx < cluster_x || mx >= cluster_x + CTRL_CLUSTER_W {
        return WinCtrlHover::None;
    }
    let idx = (mx - cluster_x) / CTRL_BTN_W;
    match idx {
        0 => WinCtrlHover::Minimize,
        1 => WinCtrlHover::Maximize,
        _ => WinCtrlHover::Close,
    }
}

/// Draws modern flat Minimize (`—`), Maximize/Restore (`□` / overlapping squares), and Close (`×`) glyphs.
pub fn draw_window_controls(
    cluster_x: i32,
    cluster_y: i32,
    cluster_h: i32,
    hover: WinCtrlHover,
    is_maximized: bool,
    can_maximize: bool,
) {
    let pal = runtime::current_theme_unchecked();

    // 1. Minimize button
    let min_x = cluster_x;
    if hover == WinCtrlHover::Minimize {
        draw::draw_rect_fill(min_x, cluster_y, CTRL_BTN_W, cluster_h - 1, pal.secondary.to_fltk());
    }
    let mcx = min_x + CTRL_BTN_W / 2;
    let mcy = cluster_y + cluster_h / 2;
    draw::set_draw_color(pal.foreground.to_fltk());
    draw::set_line_style(draw::LineStyle::Solid, 1);
    draw::draw_line(mcx - 5, mcy, mcx + 5, mcy);

    // 2. Maximize / Restore button
    let max_x = cluster_x + CTRL_BTN_W;
    if hover == WinCtrlHover::Maximize && can_maximize {
        draw::draw_rect_fill(max_x, cluster_y, CTRL_BTN_W, cluster_h - 1, pal.secondary.to_fltk());
    }
    let max_col = if can_maximize {
        pal.foreground
    } else {
        pal.disabled_foreground
    };
    let xcx = max_x + CTRL_BTN_W / 2;
    let xcy = cluster_y + cluster_h / 2;
    draw::set_draw_color(max_col.to_fltk());
    draw::set_line_style(draw::LineStyle::Solid, 1);
    if is_maximized {
        // Overlapping restore squares
        draw::draw_rect(xcx - 5, xcy - 3, 8, 8);
        draw::draw_line(xcx - 3, xcy - 5, xcx + 5, xcy - 5);
        draw::draw_line(xcx + 5, xcy - 5, xcx + 5, xcy + 3);
        draw::draw_line(xcx + 3, xcy + 3, xcx + 5, xcy + 3);
        draw::draw_line(xcx - 3, xcy - 5, xcx - 3, xcy - 3);
    } else {
        draw::draw_rect(xcx - 5, xcy - 5, 10, 10);
    }

    // 3. Close button (danger red fill on hover)
    let cls_x = cluster_x + CTRL_BTN_W * 2;
    let cls_fg = if hover == WinCtrlHover::Close {
        draw::draw_rect_fill(cls_x, cluster_y, CTRL_BTN_W, cluster_h - 1, pal.danger.to_fltk());
        RgbColor::new(250, 250, 250)
    } else {
        pal.foreground
    };
    let ccx = cls_x + CTRL_BTN_W / 2;
    let ccy = cluster_y + cluster_h / 2;
    draw::set_draw_color(cls_fg.to_fltk());
    draw::set_line_style(draw::LineStyle::Solid | draw::LineStyle::CapRound, 1);
    draw::draw_line(ccx - 5, ccy - 5, ccx + 5, ccy + 5);
    draw::draw_line(ccx + 5, ccy - 5, ccx - 5, ccy + 5);
    draw::set_line_style(draw::LineStyle::Solid, 0);
}

/// Creates the right-aligned `132px` Minimize/Maximize/Close control widget bound to `WindowNode`.
pub fn build_window_controls_widget(win_weak: Weak<RefCell<WindowNode>>, height: i32) -> fltk::widget::Widget {
    let mut ctrl = fltk::widget::Widget::new(0, 0, CTRL_CLUSTER_W, height, None);
    ctrl.set_frame(FrameType::NoBox);
    fltk::group::Group::set_current(None::<&fltk::group::Group>);

    let hover_state = Rc::new(Cell::new(WinCtrlHover::None));

    let hov_draw = Rc::clone(&hover_state);
    let weak_draw = win_weak.clone();
    ctrl.draw(move |w| {
        let Some(strong) = weak_draw.upgrade() else {
            return;
        };
        let (is_max, can_max) = {
            let b = strong.borrow();
            (b.is_maximized, b.resizable)
        };
        let pal = runtime::current_theme_unchecked();
        primitives::clear_surface(w.x(), w.y(), w.w(), w.h() - 1, pal.card);
        draw::draw_rect_fill(w.x(), w.y() + w.h() - 1, w.w(), 1, pal.border.to_fltk());
        draw_window_controls(w.x(), w.y(), w.h(), hov_draw.get(), is_max, can_max);
    });

    let hov_handle = Rc::clone(&hover_state);
    ctrl.handle(move |w, ev| {
        let Some(strong) = win_weak.upgrade() else {
            return false;
        };
        if strong.borrow().lifecycle.is_closed() {
            return false;
        }
        let mx = runtime::ev_x();
        let my = runtime::ev_y();

        match ev {
            FltkEvent::Enter | FltkEvent::Move => {
                let next = hit_test_ctrl_cluster(w.x(), w.y(), w.h(), mx, my);
                if hov_handle.get() != next {
                    hov_handle.set(next);
                    request_widget_redraw(w);
                }
                if let Some(mut win) = w.window() {
                    let can_hand = match next {
                        WinCtrlHover::Maximize => strong.borrow().resizable,
                        WinCtrlHover::Minimize | WinCtrlHover::Close => true,
                        WinCtrlHover::None => false,
                    };
                    win.set_cursor(if can_hand { Cursor::Hand } else { Cursor::Default });
                }
                true
            }
            FltkEvent::Leave => {
                if hov_handle.get() != WinCtrlHover::None {
                    hov_handle.set(WinCtrlHover::None);
                    request_widget_redraw(w);
                }
                if let Some(mut win) = w.window() {
                    win.set_cursor(Cursor::Default);
                }
                true
            }
            FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => true,
            FltkEvent::Released if runtime::ev_mouse_button() == MouseButton::Left => {
                let hit = hit_test_ctrl_cluster(w.x(), w.y(), w.h(), mx, my);
                hov_handle.set(WinCtrlHover::None);
                request_widget_redraw(w);
                match hit {
                    WinCtrlHover::Minimize => {
                        let mut fl_win = strong.borrow().fltk_window.clone();
                        if !fl_win.was_deleted() {
                            fl_win.iconize();
                        }
                    }
                    WinCtrlHover::Maximize => {
                        if strong.borrow().resizable {
                            WindowNode::toggle_maximize(&strong);
                        }
                    }
                    WinCtrlHover::Close => {
                        let _ = WindowNode::try_close(&strong, false);
                    }
                    WinCtrlHover::None => {}
                }
                true
            }
            _ => false,
        }
    });

    ctrl
}

fn physical_screen_bounds(sn: i32) -> (f64, f64, f64, f64, f64) {
    let s = f64::from(fltk::app::screen_scale(sn)).max(0.25);
    let (sx, sy, sw, sh) = fltk::app::screen_xywh(sn);
    let lx = f64::from(sx) * s;
    let ty = f64::from(sy) * s;
    (lx, ty, lx + f64::from(sw) * s, ty + f64::from(sh) * s, s)
}

fn detect_target_screen_for_center(cx: f64, cy: f64, old_sn: i32) -> i32 {
    let count = fltk::app::screen_count();
    if old_sn >= 0 && old_sn < count {
        let (lx, ty, rx, by, _) = physical_screen_bounds(old_sn);
        if cx >= lx + 2.0 && cx <= rx - 2.0 && cy >= ty + 2.0 && cy <= by - 2.0 {
            return old_sn;
        }
    }
    for sn in 0..count {
        if sn == old_sn {
            continue;
        }
        let (lx, ty, rx, by, _) = physical_screen_bounds(sn);
        if cx >= lx + 2.0 && cx <= rx - 2.0 && cy >= ty + 2.0 && cy <= by - 2.0 {
            return sn;
        }
    }
    old_sn
}

#[allow(clippy::too_many_arguments)]
fn apply_atomic_cross_screen_move(
    fl_win: &mut fltk::window::Window,
    strong: &Rc<RefCell<WindowNode>>,
    target_sn: i32,
    phys_mx: f64,
    phys_my: f64,
    pref_grx: f64,
    pref_gry: f64,
    log_w: i32,
    log_h: i32,
    grab_ratio: &Cell<(f64, f64)>,
) {
    let (mon_lx, mon_ty, mon_rx, mon_by, s_new) = physical_screen_bounds(target_sn);
    let phys_w_new = f64::from(log_w) * s_new;
    let phys_h_new = f64::from(log_h) * s_new;
    let mut pwx = phys_mx - pref_grx * phys_w_new;
    let mut pwy = phys_my - pref_gry * phys_h_new;

    // Keep physical center 10px inside target_sn AND keep cursor inside horizontal window span!
    let half_w = 0.5 * phys_w_new;
    let half_h = 0.5 * phys_h_new;
    if mon_rx - mon_lx > 32.0 {
        let lo = (mon_lx + 10.0).min(mon_rx - 10.0);
        let hi = (mon_rx - 10.0).max(lo);
        let cx_clamped = (pwx + half_w).clamp(lo, hi);
        pwx = cx_clamped - half_w;
    }
    if mon_by - mon_ty > 32.0 {
        let lo = (mon_ty + 10.0).min(mon_by - 10.0);
        let hi = (mon_by - 10.0).max(lo);
        let cy_clamped = (pwy + half_h).clamp(lo, hi);
        pwy = cy_clamped - half_h;
    }

    // Re-anchor active grab_ratio smoothly to the clamped position so the next frame has 0px jump
    let new_grx = ((phys_mx - pwx) / phys_w_new.max(1.0)).clamp(0.02, 0.98);
    let new_gry = ((phys_my - pwy) / phys_h_new.max(1.0)).clamp(0.005, 0.98);
    grab_ratio.set((new_grx, new_gry));

    // Step 1: Move physical center into target_sn so Win32 WM_MOVE / WM_DPICHANGED updates wd->screen_num.
    for _ in 0..2 {
        let cur_sn = fl_win.screen_num().max(0);
        if cur_sn == target_sn {
            break;
        }
        let s_cur = f64::from(fltk::app::screen_scale(cur_sn)).max(0.25);
        let target_cx = pwx + half_w;
        let target_cy = pwy + half_h;
        let trig_x = ((target_cx - 0.5 * f64::from(log_w) * s_cur) / s_cur).round() as i32;
        let trig_y = ((target_cy - 0.5 * f64::from(log_h) * s_cur) / s_cur).round() as i32;
        fl_win.set_pos(trig_x, trig_y);
    }

    // Step 2: Re-read live screen_scale BEFORE EACH resize call (since resize #1 itself may finalize screen_num!),
    // bypassing FLTK's SWP_NOSIZE check so the physical HWND always lands at exact (pwx, pwy, phys_w_new, phys_h_new)!
    let s1 = f64::from(fltk::app::screen_scale(fl_win.screen_num().max(0))).max(0.25);
    fl_win.resize(
        (pwx / s1).round() as i32,
        (pwy / s1).round() as i32,
        log_w + 1,
        log_h,
    );

    let s2 = f64::from(fltk::app::screen_scale(fl_win.screen_num().max(0))).max(0.25);
    fl_win.resize(
        (pwx / s2).round() as i32,
        (pwy / s2).round() as i32,
        log_w,
        log_h,
    );
    WindowNode::relayout_with_size(strong, log_w, log_h);
}

/// Attaches multi-monitor mixed-DPI-safe window dragging & double-click maximize/restore
/// to a title-bar surface widget, preventing FLTK `WM_MOVE`/`SWP_NOSIZE` scale ping-pong and size drift.
pub fn wire_titlebar_drag_behavior(
    surface: &mut fltk::widget::Widget,
    win_weak: Weak<RefCell<WindowNode>>,
) {
    let dragging = Rc::new(Cell::new(false));
    let pending_max_tearoff = Rc::new(Cell::new(false));
    let max_push_origin = Rc::new(Cell::new((0i32, 0i32, 0.5f64)));
    let sim_offset = Rc::new(Cell::new((0i32, 0i32)));
    let grab_ratio = Rc::new(Cell::new((0.5f64, 0.03f64)));
    let preferred_grab_ratio = Rc::new(Cell::new((0.5f64, 0.03f64)));

    surface.handle(move |_s, ev| {
        let Some(strong) = win_weak.upgrade() else {
            return false;
        };
        if strong.borrow().lifecycle.is_closed() {
            return false;
        }
        match ev {
            FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                if runtime::ev_clicks() {
                    strong.borrow_mut().in_titlebar_drag = false;
                    dragging.set(false);
                    pending_max_tearoff.set(false);
                    if strong.borrow().resizable {
                        WindowNode::toggle_maximize(&strong);
                    }
                    return true;
                }

                let overlay = { strong.borrow().overlay_host.clone() };
                if overlay.is_popup_open() {
                    overlay.dismiss_popup();
                }

                let (wx, wy, log_w, log_h, cur_w, is_max, can_resize) = {
                    let mut b = strong.borrow_mut();
                    if !b.is_maximized {
                        b.in_titlebar_drag = true;
                    }
                    (
                        b.fltk_window.x(),
                        b.fltk_window.y(),
                        b.logical_w.max(1),
                        b.logical_h.max(1),
                        b.fltk_window.w().max(1),
                        b.is_maximized,
                        b.resizable,
                    )
                };
                if !is_max {
                    pending_max_tearoff.set(false);
                    sim_offset.set((runtime::ev_x_root() - wx, runtime::ev_y_root() - wy));
                    let rx = (f64::from(runtime::ev_x()) / f64::from(log_w)).clamp(0.02, 0.98);
                    let ry = (f64::from(runtime::ev_y()) / f64::from(log_h)).clamp(0.005, 0.98);
                    grab_ratio.set((rx, ry));
                    preferred_grab_ratio.set((rx, ry));
                    dragging.set(true);
                } else if can_resize {
                    let rx = (f64::from(runtime::ev_x()) / f64::from(cur_w)).clamp(0.08, 0.85);
                    max_push_origin.set((runtime::ev_x_root(), runtime::ev_y_root(), rx));
                    pending_max_tearoff.set(true);
                }
                true
            }
            FltkEvent::Drag if dragging.get() || pending_max_tearoff.get() => {
                if pending_max_tearoff.get() {
                    let (px0, py0, tear_rx) = max_push_origin.get();
                    let dist = (runtime::ev_x_root() - px0).abs() + (runtime::ev_y_root() - py0).abs();
                    if dist < 6 {
                        return true;
                    }
                    pending_max_tearoff.set(false);
                    let (mut fl_win, rw, rh) = {
                        let mut b = strong.borrow_mut();
                        let (_, _, rw, rh, _) =
                            b.restore_rect.unwrap_or((100, 100, b.logical_w, b.logical_h, 0));
                        let rw = rw.max(160);
                        let rh = rh.max(120);
                        b.is_maximized = false;
                        b.logical_w = rw;
                        b.logical_h = rh;
                        b.in_titlebar_drag = true;
                        (b.fltk_window.clone(), rw, rh)
                    };
                    let local_y = runtime::ev_y().clamp(4, 36);
                    let ry = (f64::from(local_y) / f64::from(rh)).clamp(0.005, 0.30);
                    grab_ratio.set((tear_rx, ry));
                    preferred_grab_ratio.set((tear_rx, ry));
                    sim_offset.set(((tear_rx * f64::from(rw)).round() as i32, local_y));
                    dragging.set(true);
                    if !fl_win.was_deleted() {
                        let nx = runtime::ev_x_root() - (tear_rx * f64::from(rw)).round() as i32;
                        let ny = runtime::ev_y_root() - local_y;
                        fl_win.resize(nx, ny, rw + 1, rh);
                        fl_win.resize(nx, ny, rw, rh);
                        WindowNode::relayout_with_size(&strong, rw, rh);
                    }
                    return true;
                }

                let (mut fl_win, log_w, log_h, is_max) = {
                    let b = strong.borrow();
                    (
                        b.fltk_window.clone(),
                        b.logical_w.max(120),
                        b.logical_h.max(80),
                        b.is_maximized,
                    )
                };
                if is_max || fl_win.was_deleted() {
                    return true;
                }

                if runtime::is_simulating_event() {
                    let (ox, oy) = sim_offset.get();
                    fl_win.set_pos(runtime::ev_x_root() - ox, runtime::ev_y_root() - oy);
                    return true;
                }

                let old_sn = fl_win.screen_num().max(0);
                let s_old = f64::from(fltk::app::screen_scale(old_sn)).max(0.25);
                let phys_mx = f64::from(fltk::app::event_x_root()) * s_old;
                let phys_my = f64::from(fltk::app::event_y_root()) * s_old;

                let (grx, gry) = grab_ratio.get();
                let (pref_grx, pref_gry) = preferred_grab_ratio.get();
                let phys_w_old = f64::from(log_w) * s_old;
                let phys_h_old = f64::from(log_h) * s_old;
                let phys_wx = phys_mx - grx * phys_w_old;
                let phys_wy = phys_my - gry * phys_h_old;
                let cand_cx = phys_wx + 0.5 * phys_w_old;
                let cand_cy = phys_wy + 0.5 * phys_h_old;

                let predicted_sn = detect_target_screen_for_center(cand_cx, cand_cy, old_sn);
                if predicted_sn != old_sn {
                    apply_atomic_cross_screen_move(
                        &mut fl_win,
                        &strong,
                        predicted_sn,
                        phys_mx,
                        phys_my,
                        pref_grx,
                        pref_gry,
                        log_w,
                        log_h,
                        &grab_ratio,
                    );
                    return true;
                }

                let nx = (phys_wx / s_old).round() as i32;
                let ny = (phys_wy / s_old).round() as i32;
                fl_win.set_pos(nx, ny);

                let post_sn = fl_win.screen_num().max(0);
                if post_sn != old_sn {
                    apply_atomic_cross_screen_move(
                        &mut fl_win,
                        &strong,
                        post_sn,
                        phys_mx,
                        phys_my,
                        pref_grx,
                        pref_gry,
                        log_w,
                        log_h,
                        &grab_ratio,
                    );
                } else if fl_win.w() != log_w || fl_win.h() != log_h {
                    let cx = fl_win.x();
                    let cy = fl_win.y();
                    fl_win.resize(cx, cy, log_w + 1, log_h);
                    fl_win.resize(cx, cy, log_w, log_h);
                    WindowNode::relayout_with_size(&strong, log_w, log_h);
                }
                true
            }
            FltkEvent::Released | FltkEvent::Unfocus => {
                dragging.set(false);
                pending_max_tearoff.set(false);
                let (mut fl_win, log_w, log_h, was_drag) = {
                    let mut b = strong.borrow_mut();
                    let wd = b.in_titlebar_drag;
                    b.in_titlebar_drag = false;
                    (b.fltk_window.clone(), b.logical_w, b.logical_h, wd)
                };
                if was_drag && !fl_win.was_deleted() && (fl_win.w() != log_w || fl_win.h() != log_h) {
                    let cx = fl_win.x();
                    let cy = fl_win.y();
                    fl_win.resize(cx, cy, log_w + 1, log_h);
                    fl_win.resize(cx, cy, log_w, log_h);
                    WindowNode::relayout_with_size(&strong, log_w, log_h);
                }
                ev == FltkEvent::Released
            }
            _ => false,
        }
    });
}

/// Builds the automatic built-in frameless title bar used when `Window(frameless=True)` has no custom `TitleBar`.
pub fn build_default_frameless_titlebar(win_node: &Rc<RefCell<WindowNode>>) -> fltk::group::Group {
    let mut bar_grp = fltk::group::Group::new(0, 0, 320, DEFAULT_TITLEBAR_H, None);
    bar_grp.set_frame(FrameType::NoBox);
    bar_grp.super_draw(false);
    bar_grp.make_resizable(false);
    bar_grp.end();
    fltk::group::Group::set_current(None::<&fltk::group::Group>);

    let mut drag_bg = fltk::widget::Widget::new(0, 0, 320, DEFAULT_TITLEBAR_H, None);
    drag_bg.set_frame(FrameType::NoBox);
    fltk::group::Group::set_current(None::<&fltk::group::Group>);

    let weak_draw = Rc::downgrade(win_node);
    drag_bg.draw(move |bg| {
        let pal = runtime::current_theme_unchecked();
        primitives::clear_surface(bg.x(), bg.y(), bg.w(), bg.h(), pal.card);
        draw::draw_rect_fill(bg.x(), bg.y() + bg.h() - 1, bg.w(), 1, pal.border.to_fltk());

        if let Some(strong) = weak_draw.upgrade() {
            let (title_txt, icon_opt) = {
                let b = strong.borrow();
                (b.title_text.clone(), b.icon_source.clone())
            };
            let mut tx = bg.x() + 14;
            if let Some(ref ic) = icon_opt {
                draw_tinted_icon(ic, tx, bg.y() + (bg.h() - 16) / 2, 16, pal.primary);
                tx += 24;
            }
            primitives::draw_label_text(
                &title_txt,
                tx,
                bg.y(),
                (bg.w() - 24).max(16),
                bg.h() - 1,
                Font::HelveticaBold,
                13,
                pal.foreground,
                Align::Left | Align::Inside | Align::Clip,
            );
        }
    });
    wire_titlebar_drag_behavior(&mut drag_bg, Rc::downgrade(win_node));

    let ctrl_w = build_window_controls_widget(Rc::downgrade(win_node), DEFAULT_TITLEBAR_H);

    bar_grp.add(&drag_bg);
    bar_grp.add(&ctrl_w);
    fltk::group::Group::set_current(None::<&fltk::group::Group>);

    bar_grp.draw(|g| {
        g.draw_children();
    });

    bar_grp
}

pub fn layout_default_frameless_titlebar(bar_grp: &mut fltk::group::Group, x: i32, y: i32, w: i32, h: i32) {
    if bar_grp.was_deleted() || w <= 0 || h <= 0 {
        return;
    }
    bar_grp.resize(x, y, w, h);
    let ctrl_w = CTRL_CLUSTER_W.min(w);
    let drag_w = (w - ctrl_w).max(1);
    if let Some(mut bg) = bar_grp.child(0) {
        bg.resize(x, y, drag_w, h);
    }
    if let Some(mut ctrl) = bar_grp.child(1) {
        ctrl.resize(x + w - ctrl_w, y, ctrl_w, h);
    }
    bar_grp.init_sizes();
    bar_grp.redraw();
}

pub struct TitleBarNode {
    pub container_id: u64,
    pub widget_id: String,
    pub height: i32,
    pub show_controls: bool,
    pub padding: PaddingEdges,
    pub gap: i32,
    pub outer_group: fltk::group::Group,
    pub drag_bg: fltk::widget::Widget,
    pub ctrl_widget: Option<fltk::widget::Widget>,
    pub lifecycle: Rc<WindowLifecycle>,
    pub win_node: Weak<RefCell<WindowNode>>,
    pub self_constraints: Rc<RefCell<LayoutConstraints>>,
    pub children: Vec<ChildElement>,
    pub entered: bool,
}

impl TitleBarNode {
    pub fn layout_in_rect(this: &Rc<RefCell<Self>>, x: i32, y: i32, w: i32, h: i32) {
        let (
            padding,
            gap,
            show_controls,
            mut outer,
            mut drag_bg,
            ctrl_opt,
            children,
            closed,
        ) = {
            let b = this.borrow();
            (
                b.padding,
                b.gap,
                b.show_controls,
                b.outer_group.clone(),
                b.drag_bg.clone(),
                b.ctrl_widget.clone(),
                b.children.clone(),
                b.lifecycle.is_closed() || b.outer_group.was_deleted(),
            )
        };
        if closed || w <= 0 || h <= 0 {
            return;
        }

        outer.resize(x, y, w, h);
        let ctrl_reserve = if show_controls {
            CTRL_CLUSTER_W.min(w)
        } else {
            0
        };
        drag_bg.resize(x, y, (w - ctrl_reserve).max(1), h);
        if let Some(mut cw) = ctrl_opt {
            cw.resize(x + w - ctrl_reserve, y, ctrl_reserve, h);
        }

        let content_x = x + padding.left;
        let content_y = y + padding.top;
        let content_w = (w - ctrl_reserve - padding.left - padding.right).max(1);
        let content_h = (h - 1 - padding.top - padding.bottom).max(1);

        let mut visible: Vec<ChildElement> = Vec::with_capacity(children.len());
        for ch in &children {
            let vis = ch.constraints().borrow().visible;
            ch.set_native_visible(vis);
            if vis {
                visible.push(ch.clone());
            }
        }

        let n = visible.len();
        let total_gaps = if n > 1 { gap * ((n as i32) - 1) } else { 0 };
        let mut fixed_sum = 0i32;
        let mut flex_weight_sum = 0.0f32;
        let mut weights: Vec<Option<f32>> = Vec::with_capacity(n);
        let mut widths: Vec<i32> = vec![0; n];

        for (idx, ch) in visible.iter().enumerate() {
            let c = ch.constraints().borrow();
            if let Some(ew) = c.explicit_width {
                let cw = c.clamp_width(ew);
                widths[idx] = cw;
                fixed_sum += cw;
                weights.push(None);
            } else if !c.fill_main && c.flex_grow <= 0.0 {
                let cw = c.effective_width();
                widths[idx] = cw;
                fixed_sum += cw;
                weights.push(None);
            } else {
                let wt = if c.flex_grow > 0.0 { c.flex_grow } else { 1.0 };
                flex_weight_sum += wt;
                weights.push(Some(wt));
            }
        }

        let rem_w = (content_w - fixed_sum - total_gaps).max(0);
        if flex_weight_sum > 0.0 {
            let mut used = 0i32;
            let mut last_flex = None;
            for (idx, mw) in weights.iter().enumerate() {
                if let Some(wt) = mw {
                    last_flex = Some(idx);
                    let share = ((rem_w as f32) * (*wt / flex_weight_sum)).round() as i32;
                    let clamped = visible[idx].constraints().borrow().clamp_width(share);
                    widths[idx] = clamped;
                    used += clamped;
                }
            }
            if let Some(li) = last_flex {
                let diff = rem_w - used;
                if diff != 0 {
                    widths[li] = (widths[li] + diff).max(1);
                }
            }
        }

        let mut cursor_x = content_x;
        for (idx, ch) in visible.iter().enumerate() {
            let cw = widths[idx].max(1);
            let ch_h = {
                let c = ch.constraints().borrow();
                c.effective_height().min(content_h)
            };
            let cy = content_y + (content_h - ch_h) / 2;
            ch.apply_rect(cursor_x, cy, cw, ch_h);
            cursor_x += cw + gap;
        }

        outer.init_sizes();
        outer.redraw();
    }
}

struct TitleBarContainerHandle(Rc<RefCell<TitleBarNode>>);

impl ContainerNode for TitleBarContainerHandle {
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
        TitleBarNode::layout_in_rect(&self.0, x, y, w, h);
    }

    fn add_child(&self, child: ChildElement) -> MfltkResult<()> {
        let (mut outer, ctrl_opt) = {
            let mut b = self.0.borrow_mut();
            if b.lifecycle.is_closed() || b.outer_group.was_deleted() {
                return Err(MfltkError::Lifecycle(
                    "Cannot add child widget to a destroyed TitleBar.".to_string(),
                ));
            }
            let grp = b.outer_group.clone();
            let cw = b.ctrl_widget.clone();
            b.children.push(child.clone());
            (grp, cw)
        };
        outer.add(&child.fltk_widget());
        // Keep window controls widget last so it always sits on top at the right edge
        if let Some(ref cw) = ctrl_opt {
            outer.add(cw);
        }
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        Ok(())
    }

    fn request_relayout(&self) {
        let maybe_win = self.0.borrow().win_node.upgrade();
        if let Some(win_rc) = maybe_win {
            WindowNode::relayout(&win_rc);
        }
    }
}

/// Composable custom frameless `TitleBar` container supporting embedded icons, labels,
/// `SegmentedControl`s, buttons, `Spacer`s, drag-to-move, double-click maximize, and window controls.
#[pyclass(module = "modernfltk", unsendable)]
pub struct TitleBar {
    node: Rc<RefCell<TitleBarNode>>,
}

impl TitleBar {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        let b = self.node.borrow();
        if b.lifecycle.is_closed() || b.outer_group.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "TitleBar '{}' belongs to a closed window or has been destroyed.",
                b.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl TitleBar {
    #[new]
    #[pyo3(signature = (height=DEFAULT_TITLEBAR_H, controls=true, padding=None, gap=8))]
    pub fn new(
        height: i32,
        controls: bool,
        padding: Option<&Bound<'_, PyAny>>,
        gap: i32,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if !(24..=120).contains(&height) {
            return Err(MfltkError::Layout(format!(
                "TitleBar height must be between 24 and 120 logical pixels, got {height}."
            ))
            .into());
        }
        if gap < 0 {
            return Err(
                MfltkError::Layout(format!("TitleBar gap cannot be negative, got {gap}.")).into(),
            );
        }
        let pad_edges = match padding {
            Some(p) => PaddingEdges::extract_py(Some(p))?,
            None => PaddingEdges {
                left: 14,
                top: 0,
                right: 10,
                bottom: 0,
            },
        };

        let parent_frame = runtime::current_container()?;
        let ContainerFrame::Window(win_rc) = parent_frame.clone() else {
            return Err(MfltkError::Layout(
                "TitleBar must be created directly inside an active 'with Window(...):' block."
                    .to_string(),
            )
            .into());
        };

        let (_cid, widget_id) = runtime::next_entity_id("titlebar")?;
        let container_id = runtime::next_entity_id("titlebar-ctx")?.0;
        let lifecycle = Rc::clone(&win_rc.borrow().lifecycle);

        // Automatically enable frameless mode on the owning Window if not already frameless!
        WindowNode::enable_frameless_with_custom_titlebar(&win_rc);

        let mut outer_group = fltk::group::Group::new(0, 0, 320, height, None);
        outer_group.set_frame(FrameType::NoBox);
        outer_group.super_draw(false);
        outer_group.make_resizable(false);
        outer_group.set_clip_children(true);
        outer_group.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut drag_bg = fltk::widget::Widget::new(0, 0, 320, height, None);
        drag_bg.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        drag_bg.draw(|bg| {
            let pal = runtime::current_theme_unchecked();
            primitives::clear_surface(bg.x(), bg.y(), bg.w(), bg.h(), pal.card);
            draw::draw_rect_fill(bg.x(), bg.y() + bg.h() - 1, bg.w(), 1, pal.border.to_fltk());
        });
        wire_titlebar_drag_behavior(&mut drag_bg, Rc::downgrade(&win_rc));
        outer_group.add(&drag_bg);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let ctrl_widget = if controls {
            let cw = build_window_controls_widget(Rc::downgrade(&win_rc), height);
            outer_group.add(&cw);
            fltk::group::Group::set_current(None::<&fltk::group::Group>);
            Some(cw)
        } else {
            None
        };

        outer_group.draw(|g| {
            g.draw_children();
        });

        let self_constraints = Rc::new(RefCell::new(
            LayoutConstraints::new(320, height, false, true).with_explicit_size(None, Some(height)),
        ));

        let node = Rc::new(RefCell::new(TitleBarNode {
            container_id,
            widget_id,
            height,
            show_controls: controls,
            padding: pad_edges,
            gap,
            outer_group,
            drag_bg,
            ctrl_widget,
            lifecycle,
            win_node: Rc::downgrade(&win_rc),
            self_constraints: Rc::clone(&self_constraints),
            children: Vec::new(),
            entered: false,
        }));

        let handle: Rc<dyn ContainerNode> = Rc::new(TitleBarContainerHandle(Rc::clone(&node)));
        WindowNode::add_child(
            &win_rc,
            ChildElement::Container {
                node: handle,
                constraints: self_constraints,
            },
        )?;

        Ok(Self { node })
    }

    fn __enter__<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut b = this.node.borrow_mut();
            if b.entered {
                return Err(MfltkError::Layout(
                    "TitleBar context is already active on the container stack.".to_string(),
                )
                .into());
            }
            b.entered = true;
        }
        let handle: Rc<dyn ContainerNode> =
            Rc::new(TitleBarContainerHandle(Rc::clone(&slf.borrow().node)));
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
            if let Some(win_rc) = self.node.borrow().win_node.upgrade() {
                WindowNode::relayout(&win_rc);
            }
        }
        Ok(false)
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
