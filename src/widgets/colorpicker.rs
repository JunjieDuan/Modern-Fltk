use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::theme::RgbColor;
use crate::widgets::image::draw_tinted_icon;
use crate::widgets::menu::ContextMenu;
use crate::widgets::overlay::compute_overlay_rect;
use crate::widgets::{
    is_keyboard_focus_event, request_widget_redraw, set_constraints_col_span, set_constraints_flex,
    set_constraints_visible, set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::dialog::{color_chooser_with_default, ColorMode};
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

const CP_POPUP_W: i32 = 256;
const CP_POPUP_H: i32 = 244;
const CP_PAD: i32 = 12;

const DEFAULT_PRESET_HEX: &[&str] = &[
    "#EF4444", "#F97316", "#F59E0B", "#84CC16", "#10B981", "#06B6D4", "#3B82F6", "#6366F1",
    "#8B5CF6", "#EC4899", "#F43F5E", "#14B8A6", "#64748B", "#71717A", "#18181B", "#FAFAFA",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum PickerDragChannel {
    None,
    Red,
    Green,
    Blue,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PickerHover {
    None,
    Swatch(usize),
    Slider(u8),
    SystemBtn,
    DoneBtn,
}

struct ColorPickerState {
    widget_id: String,
    color: RgbColor,
    presets: Vec<RgbColor>,
    hovered_trigger: bool,
    focused_trigger: bool,
    popup_open: bool,
    popup_hover: PickerHover,
    drag_channel: PickerDragChannel,
    disabled: bool,
    parent_is_card: bool,
    on_change: Option<Py<PyAny>>,
}

fn emit_color_change(state: &Rc<RefCell<ColorPickerState>>) {
    let extracted = Python::with_gil(|py| {
        let st = state.borrow();
        let hex = st.color.to_hex();
        st.on_change
            .as_ref()
            .map(|cb| (cb.clone_ref(py), st.widget_id.clone(), hex))
    });
    if let Some((cb, wid, hex)) = extracted {
        let ev = Event::new(wid, "change", None, None).with_text(hex);
        runtime::dispatch_event(&cb, ev);
    }
}

fn slider_track_rect(px: i32, py: i32, pw: i32, channel_idx: i32) -> (i32, i32, i32, i32) {
    let base_y = py + CP_PAD + 34 + 62 + channel_idx * 26;
    let tx = px + CP_PAD + 20;
    let tw = (pw - CP_PAD * 2 - 54).max(24);
    (tx, base_y, tw, 20)
}

fn swatch_rect(px: i32, py: i32, pw: i32, idx: usize) -> (i32, i32, i32, i32) {
    let cols = 8i32;
    let gap = 5i32;
    let avail_w = (pw - CP_PAD * 2).max(64);
    let cell_s = ((avail_w - gap * (cols - 1)) / cols).max(16);
    let col = (idx % 8) as i32;
    let row = (idx / 8) as i32;
    let sx = px + CP_PAD + col * (cell_s + gap);
    let sy = py + CP_PAD + 34 + row * (cell_s + gap);
    (sx, sy, cell_s, cell_s)
}

type RectTuple = (i32, i32, i32, i32);

fn bottom_buttons_rects(px: i32, py: i32, pw: i32, ph: i32) -> (RectTuple, RectTuple) {
    let by = py + ph - CP_PAD - 28;
    let total_w = (pw - CP_PAD * 2).max(80);
    let sys_w = (total_w * 54) / 100;
    let done_w = (total_w - sys_w - 8).max(36);
    let sys_rect = (px + CP_PAD, by, sys_w, 28);
    let done_rect = (px + CP_PAD + sys_w + 8, by, done_w, 28);
    (sys_rect, done_rect)
}

fn hit_test_popup(st: &ColorPickerState, px: i32, py: i32, pw: i32, ph: i32, mx: i32, my: i32) -> PickerHover {
    for i in 0..st.presets.len().min(16) {
        let (sx, sy, sw, sh) = swatch_rect(px, py, pw, i);
        if mx >= sx && mx <= sx + sw && my >= sy && my <= sy + sh {
            return PickerHover::Swatch(i);
        }
    }
    for ch in 0..3i32 {
        let (tx, ty, tw, th) = slider_track_rect(px, py, pw, ch);
        if mx >= tx - 4 && mx <= tx + tw + 4 && my >= ty && my <= ty + th {
            return PickerHover::Slider(ch as u8);
        }
    }
    let (sys_r, done_r) = bottom_buttons_rects(px, py, pw, ph);
    if mx >= sys_r.0 && mx <= sys_r.0 + sys_r.2 && my >= sys_r.1 && my <= sys_r.1 + sys_r.3 {
        return PickerHover::SystemBtn;
    }
    if mx >= done_r.0 && mx <= done_r.0 + done_r.2 && my >= done_r.1 && my <= done_r.1 + done_r.3 {
        return PickerHover::DoneBtn;
    }
    PickerHover::None
}

fn update_channel_from_mouse(st: &mut ColorPickerState, px: i32, py: i32, pw: i32, mx: i32) -> bool {
    let ch_idx = match st.drag_channel {
        PickerDragChannel::Red => 0,
        PickerDragChannel::Green => 1,
        PickerDragChannel::Blue => 2,
        PickerDragChannel::None => return false,
    };
    let (tx, _ty, tw, _th) = slider_track_rect(px, py, pw, ch_idx);
    let ratio = ((mx - tx) as f32 / (tw.max(1) as f32)).clamp(0.0, 1.0);
    let val = (ratio * 255.0).round() as u8;
    let prev = st.color;
    match st.drag_channel {
        PickerDragChannel::Red => st.color.r = val,
        PickerDragChannel::Green => st.color.g = val,
        PickerDragChannel::Blue => st.color.b = val,
        PickerDragChannel::None => {}
    }
    st.color != prev
}

/// Interactive ColorPicker widget with live swatch trigger, preset palette grid, RGB sliders,
/// and optional native system color dialog fallback.
#[pyclass(module = "modernfltk", unsendable)]
pub struct ColorPicker {
    widget_id: String,
    trigger: fltk::widget::Widget,
    popup_panel: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<ColorPickerState>>,
}

impl ColorPicker {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.trigger.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "ColorPicker '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl ColorPicker {
    #[new]
    #[pyo3(signature = (value="#3B82F6", presets=None))]
    pub fn new(value: &str, presets: Option<Vec<String>>) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let initial_color = RgbColor::from_hex(value)?;
        let parsed_presets: Vec<RgbColor> = match presets {
            Some(list) if !list.is_empty() => {
                let mut out = Vec::with_capacity(list.len().min(16));
                for hex in list.into_iter().take(16) {
                    out.push(RgbColor::from_hex(&hex)?);
                }
                out
            }
            _ => DEFAULT_PRESET_HEX
                .iter()
                .filter_map(|h| RgbColor::from_hex(h).ok())
                .collect(),
        };

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("color-picker")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();
        let win_id = lifecycle.window_id;

        let state = Rc::new(RefCell::new(ColorPickerState {
            widget_id: widget_id.clone(),
            color: initial_color,
            presets: parsed_presets,
            hovered_trigger: false,
            focused_trigger: false,
            popup_open: false,
            popup_hover: PickerHover::None,
            drag_channel: PickerDragChannel::None,
            disabled: false,
            parent_is_card,
            on_change: None,
        }));

        let mut trigger = fltk::widget::Widget::new(0, 0, 176, 36, None);
        trigger.set_frame(FrameType::NoBox);
        trigger.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut popup_panel = fltk::widget::Widget::new(0, 0, CP_POPUP_W, CP_POPUP_H, None);
        popup_panel.set_frame(FrameType::NoBox);
        popup_panel.hide();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let st_pop_draw = Rc::clone(&state);
        popup_panel.draw(move |p| {
            let pal = runtime::current_theme_unchecked();
            let (col, presets_snap, hov) = {
                let st = st_pop_draw.borrow();
                (st.color, st.presets.clone(), st.popup_hover)
            };
            let px = p.x();
            let py = p.y();
            let pw = p.w();
            let ph = p.h();

            primitives::draw_elevated_rounded_box(
                px,
                py,
                pw,
                ph,
                pal.radius_medium,
                pal.card,
                Some(pal.border),
                pal.subtle_shadow,
            );

            // Top preview bar + hex string
            let prev_w = (pw - CP_PAD * 2 - 92).max(40);
            primitives::draw_rounded_box(
                px + CP_PAD,
                py + CP_PAD,
                prev_w,
                24,
                pal.radius_small,
                col,
                Some(pal.border),
            );
            let hex_txt = col.to_hex();
            primitives::draw_label_text(
                &hex_txt,
                px + CP_PAD + prev_w + 8,
                py + CP_PAD,
                84,
                24,
                Font::CourierBold,
                13,
                pal.foreground,
                Align::Right | Align::Inside,
            );

            // Preset swatches (up to 2 rows x 8 columns)
            for (idx, &sw_col) in presets_snap.iter().take(16).enumerate() {
                let (sx, sy, sw, sh) = swatch_rect(px, py, pw, idx);
                let is_hov = hov == PickerHover::Swatch(idx);
                let is_sel = sw_col == col;
                let border = if is_sel {
                    pal.focus_ring
                } else if is_hov {
                    pal.foreground
                } else {
                    pal.border
                };
                primitives::draw_rounded_box(sx, sy, sw, sh, 4, sw_col, Some(border));
                if is_sel {
                    let luma =
                        u16::from(sw_col.r) * 2 + u16::from(sw_col.g) * 5 + u16::from(sw_col.b);
                    let check_fg = if luma > 1000 {
                        RgbColor::new(24, 24, 27)
                    } else {
                        RgbColor::new(250, 250, 250)
                    };
                    primitives::draw_checkmark(sx + 3, sy + 3, (sw - 6).max(8), check_fg);
                }
            }

            // R / G / B channels
            let channels = [
                ("R", col.r, RgbColor::new(239, 68, 68)),
                ("G", col.g, RgbColor::new(16, 185, 129)),
                ("B", col.b, RgbColor::new(59, 130, 246)),
            ];
            for (ch_i, (lbl, val, accent)) in channels.iter().enumerate() {
                let (tx, ty, tw, th) = slider_track_rect(px, py, pw, ch_i as i32);
                primitives::draw_label_text(
                    lbl,
                    px + CP_PAD,
                    ty,
                    16,
                    th,
                    Font::HelveticaBold,
                    12,
                    pal.muted_foreground,
                    Align::Left | Align::Inside,
                );
                let track_y = ty + (th - 6) / 2;
                primitives::draw_rounded_box(tx, track_y, tw, 6, 3, pal.muted, None);
                let fill_w = ((f32::from(*val) / 255.0) * (tw as f32)).round() as i32;
                if fill_w > 0 {
                    primitives::draw_rounded_box(tx, track_y, fill_w.min(tw), 6, 3, *accent, None);
                }
                let knob_d = 12;
                let knob_x = tx + fill_w.clamp(0, tw) - knob_d / 2;
                let knob_y = ty + (th - knob_d) / 2;
                primitives::draw_circle_disc(
                    knob_x,
                    knob_y,
                    knob_d,
                    pal.foreground,
                    Some((pal.card, 2)),
                );

                let num_txt = val.to_string();
                primitives::draw_label_text(
                    &num_txt,
                    tx + tw + 6,
                    ty,
                    28,
                    th,
                    Font::Courier,
                    12,
                    pal.muted_foreground,
                    Align::Right | Align::Inside,
                );
            }

            // Bottom buttons: "System..." and "Done"
            let (sys_r, done_r) = bottom_buttons_rects(px, py, pw, ph);
            let sys_fill = if hov == PickerHover::SystemBtn {
                pal.secondary_hover
            } else {
                pal.secondary
            };
            primitives::draw_rounded_box(
                sys_r.0,
                sys_r.1,
                sys_r.2,
                sys_r.3,
                pal.radius_small,
                sys_fill,
                Some(pal.border),
            );
            let sys_txt = crate::i18n::translate_key("@mfltk.colorpicker.system");
            primitives::draw_label_text(
                &sys_txt,
                sys_r.0,
                sys_r.1,
                sys_r.2,
                sys_r.3,
                Font::HelveticaBold,
                12,
                pal.secondary_foreground,
                Align::Center | Align::Inside,
            );

            let done_fill = if hov == PickerHover::DoneBtn {
                pal.primary_hover
            } else {
                pal.primary
            };
            primitives::draw_rounded_box(
                done_r.0,
                done_r.1,
                done_r.2,
                done_r.3,
                pal.radius_small,
                done_fill,
                None,
            );
            let done_txt = crate::i18n::translate_key("@mfltk.colorpicker.done");
            primitives::draw_label_text(
                &done_txt,
                done_r.0,
                done_r.1,
                done_r.2,
                done_r.3,
                Font::HelveticaBold,
                12,
                pal.primary_foreground,
                Align::Center | Align::Inside,
            );
        });

        let st_pop_handle = Rc::clone(&state);
        let trig_for_pop = trigger.clone();
        let lc_pop = Rc::clone(&lifecycle);
        popup_panel.handle(move |p, ev| {
            if lc_pop.is_closed() {
                return false;
            }
            let mx = runtime::ev_x();
            let my = runtime::ev_y();
            let px = p.x();
            let py = p.y();
            let pw = p.w();
            let ph = p.h();

            match ev {
                FltkEvent::Enter | FltkEvent::Move => {
                    let (changed, hand) = {
                        let mut st = st_pop_handle.borrow_mut();
                        let next = hit_test_popup(&st, px, py, pw, ph, mx, my);
                        let diff = st.popup_hover != next;
                        st.popup_hover = next;
                        (diff, next != PickerHover::None)
                    };
                    if let Some(mut win) = p.window() {
                        win.set_cursor(if hand { Cursor::Hand } else { Cursor::Default });
                    }
                    if changed {
                        request_widget_redraw(p);
                    }
                    true
                }
                FltkEvent::Leave => {
                    st_pop_handle.borrow_mut().popup_hover = PickerHover::None;
                    if let Some(mut win) = p.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    request_widget_redraw(p);
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    enum PopAction {
                        None,
                        Changed,
                        OpenSystem((u8, u8, u8)),
                        CloseDone,
                    }
                    let act = {
                        let mut st = st_pop_handle.borrow_mut();
                        match hit_test_popup(&st, px, py, pw, ph, mx, my) {
                            PickerHover::Swatch(idx) => {
                                if let Some(&sw) = st.presets.get(idx) {
                                    let diff = st.color != sw;
                                    st.color = sw;
                                    if diff {
                                        PopAction::Changed
                                    } else {
                                        PopAction::None
                                    }
                                } else {
                                    PopAction::None
                                }
                            }
                            PickerHover::Slider(ch) => {
                                st.drag_channel = match ch {
                                    0 => PickerDragChannel::Red,
                                    1 => PickerDragChannel::Green,
                                    _ => PickerDragChannel::Blue,
                                };
                                if update_channel_from_mouse(&mut st, px, py, pw, mx) {
                                    PopAction::Changed
                                } else {
                                    PopAction::None
                                }
                            }
                            PickerHover::SystemBtn => {
                                PopAction::OpenSystem((st.color.r, st.color.g, st.color.b))
                            }
                            PickerHover::DoneBtn => PopAction::CloseDone,
                            PickerHover::None => PopAction::None,
                        }
                    };

                    match act {
                        PopAction::None => {
                            request_widget_redraw(p);
                        }
                        PopAction::Changed => {
                            request_widget_redraw(p);
                            request_widget_redraw(&trig_for_pop);
                            emit_color_change(&st_pop_handle);
                        }
                        PopAction::OpenSystem(cur_rgb) => {
                            let (nr, ng, nb) =
                                color_chooser_with_default("Select Color", ColorMode::Rgb, cur_rgb);
                            let chosen = RgbColor::new(nr, ng, nb);
                            let changed = {
                                let mut st = st_pop_handle.borrow_mut();
                                let diff = st.color != chosen;
                                st.color = chosen;
                                diff
                            };
                            request_widget_redraw(p);
                            request_widget_redraw(&trig_for_pop);
                            if changed {
                                emit_color_change(&st_pop_handle);
                            }
                        }
                        PopAction::CloseDone => {
                            if let Some((ov, _, _)) = runtime::window_overlay_and_size(win_id) {
                                ov.dismiss_popup();
                            }
                        }
                    }
                    true
                }
                FltkEvent::Drag => {
                    let changed = {
                        let mut st = st_pop_handle.borrow_mut();
                        update_channel_from_mouse(&mut st, px, py, pw, mx)
                    };
                    if changed {
                        request_widget_redraw(p);
                        request_widget_redraw(&trig_for_pop);
                        emit_color_change(&st_pop_handle);
                    }
                    true
                }
                FltkEvent::Released => {
                    st_pop_handle.borrow_mut().drag_channel = PickerDragChannel::None;
                    true
                }
                _ => false,
            }
        });

        let panel_cleanup = popup_panel.clone();
        let st_cleanup = Rc::clone(&state);
        runtime::register_window_cleanup_hook(win_id, move || {
            if let Ok(mut st) = st_cleanup.try_borrow_mut() {
                st.on_change = None;
            }
            if !panel_cleanup.was_deleted() && panel_cleanup.parent().is_none() {
                fltk::widget::Widget::delete(panel_cleanup);
            }
        })?;

        let st_trig_draw = Rc::clone(&state);
        trigger.draw(move |t| {
            let pal = runtime::current_theme_unchecked();
            let (col, is_hov, is_foc, is_open, is_dis, is_card) = {
                let st = st_trig_draw.borrow();
                (
                    st.color,
                    st.hovered_trigger,
                    st.focused_trigger,
                    st.popup_open,
                    st.disabled,
                    st.parent_is_card,
                )
            };
            let outer = if is_card { pal.card } else { pal.background };
            primitives::clear_surface(t.x(), t.y(), t.w(), t.h(), outer);

            let fill = if is_dis { pal.disabled_bg } else { pal.input_bg };
            let border = if is_dis {
                pal.disabled_border
            } else if is_open {
                pal.focus_ring
            } else if is_hov {
                pal.muted_foreground
            } else {
                pal.border
            };
            primitives::draw_rounded_box(
                t.x(),
                t.y(),
                t.w(),
                t.h(),
                pal.radius_small,
                fill,
                Some(border),
            );
            if (is_foc || is_open) && !is_dis {
                primitives::draw_focus_ring(
                    t.x(),
                    t.y(),
                    t.w(),
                    t.h(),
                    pal.radius_small,
                    pal.focus_ring,
                );
            }

            let sw_y = t.y() + (t.h() - 20) / 2;
            primitives::draw_rounded_box(t.x() + 8, sw_y, 20, 20, 4, col, Some(pal.border));

            let hex_txt = col.to_hex();
            primitives::draw_label_text(
                &hex_txt,
                t.x() + 36,
                t.y(),
                (t.w() - 66).max(0),
                t.h(),
                Font::Courier,
                13,
                if is_dis {
                    pal.disabled_foreground
                } else {
                    pal.foreground
                },
                Align::Left | Align::Inside | Align::Clip,
            );

            draw_tinted_icon(
                "palette",
                t.x() + t.w() - 26,
                t.y() + (t.h() - 16) / 2,
                16,
                if is_dis {
                    pal.disabled_foreground
                } else {
                    pal.muted_foreground
                },
            );
        });

        let open_popup = {
            let st_open = Rc::clone(&state);
            let panel_w = popup_panel.clone();
            move |trig: &fltk::widget::Widget| {
                if st_open.borrow().disabled {
                    return;
                }
                let Some((ov, win_w, win_h)) = runtime::window_overlay_and_size(win_id) else {
                    return;
                };
                {
                    let mut st = st_open.borrow_mut();
                    st.popup_open = true;
                    st.popup_hover = PickerHover::None;
                    st.drag_channel = PickerDragChannel::None;
                }
                request_widget_redraw(trig);

                let rect = compute_overlay_rect(
                    trig.x(),
                    trig.y(),
                    trig.w(),
                    trig.h(),
                    CP_POPUP_W,
                    CP_POPUP_H,
                    win_w,
                    win_h,
                );
                let st_dis = Rc::clone(&st_open);
                let trig_dis = trig.clone();
                ov.open_hosted_panel(
                    rect,
                    win_w,
                    win_h,
                    panel_w.clone(),
                    false,
                    Some(Rc::new(move || {
                        let mut st = st_dis.borrow_mut();
                        st.popup_open = false;
                        st.drag_channel = PickerDragChannel::None;
                        drop(st);
                        request_widget_redraw(&trig_dis);
                    })),
                );
            }
        };

        let st_trig_handle = Rc::clone(&state);
        let lc_trig = Rc::clone(&lifecycle);
        trigger.handle(move |t, ev| {
            if lc_trig.is_closed() {
                return false;
            }
            match ev {
                FltkEvent::Enter => {
                    let ok = {
                        let mut st = st_trig_handle.borrow_mut();
                        if st.disabled {
                            false
                        } else {
                            st.hovered_trigger = true;
                            true
                        }
                    };
                    if ok {
                        if let Some(mut win) = t.window() {
                            win.set_cursor(Cursor::Hand);
                        }
                        request_widget_redraw(t);
                    }
                    true
                }
                FltkEvent::Leave => {
                    st_trig_handle.borrow_mut().hovered_trigger = false;
                    if let Some(mut win) = t.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    request_widget_redraw(t);
                    true
                }
                FltkEvent::Focus => {
                    let ok = {
                        let mut st = st_trig_handle.borrow_mut();
                        if st.disabled {
                            false
                        } else {
                            st.focused_trigger = is_keyboard_focus_event();
                            true
                        }
                    };
                    if ok {
                        request_widget_redraw(t);
                    }
                    ok
                }
                FltkEvent::Unfocus => {
                    st_trig_handle.borrow_mut().focused_trigger = false;
                    request_widget_redraw(t);
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    if st_trig_handle.borrow().disabled {
                        return false;
                    }
                    open_popup(t);
                    true
                }
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    if key == Key::Enter || key == Key::from_char(' ') {
                        if !st_trig_handle.borrow().disabled {
                            open_popup(t);
                        }
                        return true;
                    }
                    false
                }
                _ => false,
            }
        });

        let constraints = Rc::new(RefCell::new(LayoutConstraints::new(176, 36, false, false)));
        parent.add_child(ChildElement::leaf(trigger.clone(), Rc::clone(&constraints)))?;

        Ok(Self {
            widget_id,
            trigger,
            popup_panel,
            lifecycle,
            parent,
            constraints,
            state,
        })
    }

    #[getter]
    pub fn value(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.state.borrow().color.to_hex())
    }

    pub fn set_value<'py>(slf: Bound<'py, Self>, value: &str) -> PyResult<Bound<'py, Self>> {
        let parsed = RgbColor::from_hex(value)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().color = parsed;
            request_widget_redraw(&this.trigger);
            request_widget_redraw(&this.popup_panel);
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
                    "ColorPicker.on_change expects a callable accepting an Event parameter."
                        .to_string(),
                )
                .into());
            }
            this.state.borrow_mut().on_change = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(MfltkError::Layout(format!(
                "ColorPicker width must be > 0, got {width}."
            ))
            .into());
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
            return Err(MfltkError::Layout(format!(
                "ColorPicker height must be > 0, got {height}."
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

    #[pyo3(signature = (disabled=true))]
    pub fn disabled<'py>(slf: Bound<'py, Self>, disabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().disabled = disabled;
            request_widget_redraw(&this.trigger);
        }
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_visible(&this.constraints, &this.trigger, &this.parent, visible);
        }
        Ok(slf)
    }

    pub fn tooltip<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_widget_tooltip(&this.trigger, text);
        }
        Ok(slf)
    }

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

    pub fn context_menu<'py>(
        slf: Bound<'py, Self>,
        menu: &ContextMenu,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            runtime::register_widget_context_menu(
                this.lifecycle.window_id,
                this.trigger.clone(),
                menu.clone(),
            )?;
        }
        Ok(slf)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        Ok((
            self.trigger.x(),
            self.trigger.y(),
            self.trigger.w(),
            self.trigger.h(),
        ))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.widget_id.clone())
    }
}
