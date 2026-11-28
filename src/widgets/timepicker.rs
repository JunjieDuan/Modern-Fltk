use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::image::draw_tinted_icon;
use crate::widgets::menu::ContextMenu;
use crate::widgets::overlay::compute_overlay_rect;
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
use std::time::{SystemTime, UNIX_EPOCH};

const TP_COL_W: i32 = 64;
const TP_ROW_H: i32 = 28;
const TP_VIS_ROWS: usize = 6;
const TP_FOOTER_H: i32 = 40;
const TP_PAD: i32 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ClockTime {
    hour: u8,
    minute: u8,
    second: u8,
}

impl ClockTime {
    fn parse(raw: &str) -> MfltkResult<Self> {
        let trimmed = raw.trim();
        let parts: Vec<&str> = trimmed.split(':').collect();
        if !(2..=3).contains(&parts.len()) {
            return Err(MfltkError::General(format!(
                "Invalid time string '{raw}': expected 'HH:MM' or 'HH:MM:SS'."
            )));
        }
        let hour = parts[0].parse::<u8>().map_err(|_| {
            MfltkError::General(format!("Invalid hour in time '{raw}' (expected 00..23)."))
        })?;
        let minute = parts[1].parse::<u8>().map_err(|_| {
            MfltkError::General(format!("Invalid minute in time '{raw}' (expected 00..59)."))
        })?;
        let second = if parts.len() == 3 {
            parts[2].parse::<u8>().map_err(|_| {
                MfltkError::General(format!("Invalid second in time '{raw}' (expected 00..59)."))
            })?
        } else {
            0
        };
        if hour > 23 || minute > 59 || second > 59 {
            return Err(MfltkError::General(format!(
                "Out-of-range time '{raw}': expected HH in 00..23 and MM/SS in 00..59."
            )));
        }
        Ok(Self {
            hour,
            minute,
            second,
        })
    }

    fn format_str(self, with_seconds: bool) -> String {
        if with_seconds {
            format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second)
        } else {
            format!("{:02}:{:02}", self.hour, self.minute)
        }
    }

    fn add_minutes(self, delta: i32) -> Self {
        let total = i32::from(self.hour) * 60 + i32::from(self.minute);
        let wrapped = (total + delta).rem_euclid(24 * 60);
        Self {
            hour: (wrapped / 60) as u8,
            minute: (wrapped % 60) as u8,
            second: self.second,
        }
    }

    fn utc_now_approx() -> Self {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(9 * 3600 + 30 * 60);
        let day_secs = (secs % 86_400) as u32;
        Self {
            hour: ((day_secs / 3600) % 24) as u8,
            minute: ((day_secs % 3600) / 60) as u8,
            second: (day_secs % 60) as u8,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TpHover {
    None,
    Cell(usize, usize), // (col_index, item_index)
    NowBtn,
    DoneBtn,
}

struct TimePickerState {
    widget_id: String,
    selected: Option<ClockTime>,
    with_seconds: bool,
    step_minutes: u8,
    placeholder_override: Option<String>,
    radius: Option<i32>,
    invalid: bool,
    disabled: bool,
    focused: bool,
    hovered_trig: bool,
    popup_open: bool,
    parent_is_card: bool,
    // Popup column scroll state
    scroll_h: usize,
    scroll_m: usize,
    scroll_s: usize,
    pop_hover: TpHover,
    on_change: Option<Py<PyAny>>,
}

impl TimePickerState {
    fn resolved_placeholder(&self) -> String {
        match self.placeholder_override {
            Some(ref s) => s.clone(),
            None => crate::i18n::translate_key("@mfltk.timepicker.placeholder"),
        }
    }

    fn minute_options(&self) -> Vec<u8> {
        let step = self.step_minutes.max(1) as usize;
        (0..60).step_by(step).map(|m| m as u8).collect()
    }

    fn sync_popup_scroll_to_selected(&mut self) {
        let cur = self.selected.unwrap_or(ClockTime {
            hour: 9,
            minute: 0,
            second: 0,
        });
        let mins = self.minute_options();
        let m_idx = mins.iter().position(|&m| m >= cur.minute).unwrap_or(0);
        self.scroll_h = (cur.hour as usize)
            .saturating_sub(TP_VIS_ROWS / 2)
            .min(24usize.saturating_sub(TP_VIS_ROWS));
        self.scroll_m = m_idx
            .saturating_sub(TP_VIS_ROWS / 2)
            .min(mins.len().saturating_sub(TP_VIS_ROWS));
        self.scroll_s = (cur.second as usize)
            .saturating_sub(TP_VIS_ROWS / 2)
            .min(60usize.saturating_sub(TP_VIS_ROWS));
    }

    fn popup_size(&self) -> (i32, i32) {
        let cols = if self.with_seconds { 3 } else { 2 };
        let w = TP_PAD * 2 + cols * TP_COL_W + (cols - 1) * 6;
        let h = TP_PAD * 2 + (TP_VIS_ROWS as i32) * TP_ROW_H + TP_FOOTER_H;
        (w, h)
    }
}

fn emit_time_change(state: &Rc<RefCell<TimePickerState>>) {
    let extracted = Python::with_gil(|py| {
        let st = state.borrow();
        let val = st.selected?.format_str(st.with_seconds);
        st.on_change
            .as_ref()
            .map(|cb| (cb.clone_ref(py), st.widget_id.clone(), val))
    });
    if let Some((cb, wid, val)) = extracted {
        let ev = Event::new(wid, "change", None, None).with_text(val);
        runtime::dispatch_event(&cb, ev);
    }
}

/// Modern `'HH:MM'` / `'HH:MM:SS'` `TimePicker` form control with clock icon, scrollable
/// multi-column popup selector, localized `Now` / `Done` actions, and `.invalid(bool)` validation state.
#[pyclass(module = "modernfltk", unsendable)]
pub struct TimePicker {
    widget_id: String,
    trigger: fltk::widget::Widget,
    popup_panel: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<TimePickerState>>,
    i18n_ph_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_ph_hook: Cell<bool>,
}

impl TimePicker {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.trigger.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "TimePicker '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl TimePicker {
    #[new]
    #[pyo3(signature = (value=None, seconds=false, step_minutes=1, placeholder=None))]
    pub fn new(
        value: Option<&str>,
        seconds: bool,
        step_minutes: u8,
        placeholder: Option<&str>,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if step_minutes == 0 || step_minutes > 30 {
            return Err(MfltkError::General(format!(
                "TimePicker step_minutes must be in 1..=30, got {step_minutes}."
            ))
            .into());
        }
        let parsed_val = match value.filter(|s| !s.trim().is_empty()) {
            Some(s) => Some(ClockTime::parse(s)?),
            None => None,
        };

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("time-picker")?;
        let lifecycle = parent.lifecycle();
        let win_id = lifecycle.window_id;
        let parent_is_card = parent.surface_is_card();

        let iw = if seconds { 164 } else { 148 };
        let ih = 36;
        let mut trigger = fltk::widget::Widget::new(0, 0, iw, ih, None);
        trigger.set_frame(FrameType::NoBox);
        trigger.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut st_init = TimePickerState {
            widget_id: widget_id.clone(),
            selected: parsed_val,
            with_seconds: seconds,
            step_minutes,
            placeholder_override: placeholder.map(str::to_string),
            radius: None,
            invalid: false,
            disabled: false,
            focused: false,
            hovered_trig: false,
            popup_open: false,
            parent_is_card,
            scroll_h: 0,
            scroll_m: 0,
            scroll_s: 0,
            pop_hover: TpHover::None,
            on_change: None,
        };
        st_init.sync_popup_scroll_to_selected();
        let (pop_w, pop_h) = st_init.popup_size();
        let state = Rc::new(RefCell::new(st_init));

        let mut popup_panel = fltk::widget::Widget::new(0, 0, pop_w, pop_h, None);
        popup_panel.set_frame(FrameType::NoBox);
        popup_panel.visible_focus(true);
        popup_panel.hide();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        // 1. Trigger draw
        let st_trig_draw = Rc::clone(&state);
        trigger.draw(move |t| {
            let pal = runtime::current_theme_unchecked();
            let (sel_opt, with_sec, ph_txt, custom_r, inv, dis, foc, hov, is_open, is_card) = {
                let st = st_trig_draw.borrow();
                (
                    st.selected,
                    st.with_seconds,
                    st.resolved_placeholder(),
                    st.radius,
                    st.invalid,
                    st.disabled,
                    st.focused,
                    st.hovered_trig,
                    st.popup_open,
                    st.parent_is_card,
                )
            };

            let outer = if is_card { pal.card } else { pal.background };
            primitives::clear_surface(t.x(), t.y(), t.w(), t.h(), outer);

            let r = custom_r.unwrap_or(pal.radius_small);
            let fill = if dis { pal.disabled_bg } else { pal.input_bg };
            let border = if dis {
                pal.disabled_border
            } else if inv {
                pal.danger
            } else if is_open {
                pal.focus_ring
            } else if hov {
                pal.muted_foreground
            } else {
                pal.border
            };
            primitives::draw_rounded_box(t.x(), t.y(), t.w(), t.h(), r, fill, Some(border));

            if (foc || is_open) && !dis {
                primitives::draw_focus_ring(
                    t.x(),
                    t.y(),
                    t.w(),
                    t.h(),
                    r,
                    if inv { pal.danger } else { pal.focus_ring },
                );
            }

            let (txt, font, fg) = match sel_opt {
                Some(ct) => (
                    ct.format_str(with_sec),
                    Font::Courier,
                    if dis {
                        pal.disabled_foreground
                    } else {
                        pal.foreground
                    },
                ),
                None => (
                    ph_txt,
                    Font::Helvetica,
                    if dis {
                        pal.disabled_foreground
                    } else {
                        pal.muted_foreground
                    },
                ),
            };
            primitives::draw_label_text(
                &txt,
                t.x() + 12,
                t.y(),
                (t.w() - 38).max(4),
                t.h(),
                font,
                13,
                fg,
                Align::Left | Align::Inside | Align::Clip,
            );

            draw_tinted_icon(
                "clock",
                t.x() + t.w() - 26,
                t.y() + (t.h() - 16) / 2,
                16,
                if dis {
                    pal.disabled_foreground
                } else {
                    pal.muted_foreground
                },
            );
        });

        // 2. Popup panel draw
        let st_pop_draw = Rc::clone(&state);
        popup_panel.draw(move |p| {
            let pal = runtime::current_theme_unchecked();
            let (px, py, pw, ph) = (p.x(), p.y(), p.w(), p.h());
            if pw <= 16 || ph <= 16 {
                return;
            }
            let (sel_opt, with_sec, min_opts, sc_h, sc_m, sc_s, hov) = {
                let st = st_pop_draw.borrow();
                (
                    st.selected,
                    st.with_seconds,
                    st.minute_options(),
                    st.scroll_h,
                    st.scroll_m,
                    st.scroll_s,
                    st.pop_hover,
                )
            };

            let cur = sel_opt.unwrap_or(ClockTime {
                hour: 9,
                minute: 0,
                second: 0,
            });
            let cols: Vec<(usize, Vec<u8>, usize, u8)> = if with_sec {
                vec![
                    (0, (0..24).collect(), sc_h, cur.hour),
                    (1, min_opts, sc_m, cur.minute),
                    (2, (0..60).collect(), sc_s, cur.second),
                ]
            } else {
                vec![
                    (0, (0..24).collect(), sc_h, cur.hour),
                    (1, min_opts, sc_m, cur.minute),
                ]
            };

            draw::push_clip(px + 1, py + 1, (pw - 2).max(1), (ph - 2).max(1));
            let grid_h = (TP_VIS_ROWS as i32) * TP_ROW_H;
            for (c_idx, items, scroll_off, active_v) in &cols {
                let cx = px + TP_PAD + (*c_idx as i32) * (TP_COL_W + 6);
                let cy = py + TP_PAD;
                for vis_i in 0..TP_VIS_ROWS {
                    let item_i = scroll_off + vis_i;
                    let Some(&val) = items.get(item_i) else {
                        break;
                    };
                    let ry = cy + (vis_i as i32) * TP_ROW_H;
                    let is_sel = sel_opt.is_some() && val == *active_v;
                    let is_hov = hov == TpHover::Cell(*c_idx, item_i);
                    if is_sel {
                        primitives::draw_rounded_box(
                            cx + 2,
                            ry + 2,
                            TP_COL_W - 4,
                            TP_ROW_H - 4,
                            pal.radius_small.min(5),
                            pal.primary,
                            None,
                        );
                    } else if is_hov {
                        primitives::draw_rounded_box(
                            cx + 2,
                            ry + 2,
                            TP_COL_W - 4,
                            TP_ROW_H - 4,
                            pal.radius_small.min(5),
                            pal.secondary,
                            None,
                        );
                    }
                    primitives::draw_label_text(
                        &format!("{val:02}"),
                        cx,
                        ry,
                        TP_COL_W,
                        TP_ROW_H,
                        if is_sel {
                            Font::CourierBold
                        } else {
                            Font::Courier
                        },
                        13,
                        if is_sel {
                            pal.primary_foreground
                        } else {
                            pal.foreground
                        },
                        Align::Center | Align::Inside,
                    );
                }
                if *c_idx + 1 < cols.len() {
                    draw::draw_rect_fill(
                        cx + TP_COL_W + 3,
                        cy + 4,
                        1,
                        grid_h - 8,
                        pal.border.to_fltk(),
                    );
                }
            }

            // Footer: Now & Done buttons
            let sep_y = py + TP_PAD + grid_h + 4;
            draw::draw_rect_fill(px + 6, sep_y, (pw - 12).max(1), 1, pal.border.to_fltk());
            let btn_y = sep_y + 6;
            let btn_h = 26;
            let half_w = ((pw - TP_PAD * 2 - 8) / 2).max(40);
            let now_x = px + TP_PAD;
            let done_x = now_x + half_w + 8;

            primitives::draw_rounded_box(
                now_x,
                btn_y,
                half_w,
                btn_h,
                pal.radius_small,
                if hov == TpHover::NowBtn {
                    pal.secondary_hover
                } else {
                    pal.secondary
                },
                Some(pal.border),
            );
            let now_txt = crate::i18n::translate_key("@mfltk.timepicker.now");
            primitives::draw_label_text(
                &now_txt,
                now_x + 4,
                btn_y,
                half_w - 8,
                btn_h,
                Font::HelveticaBold,
                12,
                pal.secondary_foreground,
                Align::Center | Align::Inside | Align::Clip,
            );

            primitives::draw_rounded_box(
                done_x,
                btn_y,
                half_w,
                btn_h,
                pal.radius_small,
                if hov == TpHover::DoneBtn {
                    pal.primary_hover
                } else {
                    pal.primary
                },
                None,
            );
            let done_txt = crate::i18n::translate_key("@mfltk.timepicker.done");
            primitives::draw_label_text(
                &done_txt,
                done_x + 4,
                btn_y,
                half_w - 8,
                btn_h,
                Font::HelveticaBold,
                12,
                pal.primary_foreground,
                Align::Center | Align::Inside | Align::Clip,
            );

            draw::pop_clip();
        });

        // 3. Popup handle
        let st_pop_handle = Rc::clone(&state);
        let trig_for_pop = trigger.clone();
        let lc_pop = Rc::clone(&lifecycle);
        popup_panel.handle(move |p, ev| {
            if lc_pop.is_closed() {
                return false;
            }
            let grid_h = (TP_VIS_ROWS as i32) * TP_ROW_H;
            let hit_popup = |mx: i32, my: i32, st: &TimePickerState| -> TpHover {
                let (px, py, pw) = (p.x(), p.y(), p.w());
                let cols_n = if st.with_seconds { 3 } else { 2 };
                let sep_y = py + TP_PAD + grid_h + 4;
                let btn_y = sep_y + 6;
                let btn_h = 26;
                let half_w = ((pw - TP_PAD * 2 - 8) / 2).max(40);
                let now_x = px + TP_PAD;
                let done_x = now_x + half_w + 8;

                if my >= btn_y && my < btn_y + btn_h {
                    if mx >= now_x && mx < now_x + half_w {
                        return TpHover::NowBtn;
                    }
                    if mx >= done_x && mx < done_x + half_w {
                        return TpHover::DoneBtn;
                    }
                }
                if my >= py + TP_PAD && my < py + TP_PAD + grid_h {
                    for c in 0..cols_n {
                        let cx = px + TP_PAD + (c as i32) * (TP_COL_W + 6);
                        if mx >= cx && mx < cx + TP_COL_W {
                            let vis_i = ((my - (py + TP_PAD)) / TP_ROW_H) as usize;
                            let (off, len) = match c {
                                0 => (st.scroll_h, 24),
                                1 => (st.scroll_m, st.minute_options().len()),
                                _ => (st.scroll_s, 60),
                            };
                            let item_i = off + vis_i;
                            if vis_i < TP_VIS_ROWS && item_i < len {
                                return TpHover::Cell(c, item_i);
                            }
                        }
                    }
                }
                TpHover::None
            };

            match ev {
                FltkEvent::Enter | FltkEvent::Focus | FltkEvent::Unfocus => true,
                FltkEvent::Leave => {
                    st_pop_handle.borrow_mut().pop_hover = TpHover::None;
                    if let Some(mut win) = p.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    p.redraw();
                    true
                }
                FltkEvent::Move => {
                    let h = {
                        let mut st = st_pop_handle.borrow_mut();
                        let next = hit_popup(runtime::ev_x(), runtime::ev_y(), &st);
                        let diff = st.pop_hover != next;
                        st.pop_hover = next;
                        (diff, next != TpHover::None)
                    };
                    if let Some(mut win) = p.window() {
                        win.set_cursor(if h.1 { Cursor::Hand } else { Cursor::Default });
                    }
                    if h.0 {
                        p.redraw();
                        if let Some(mut win) = p.window() {
                            win.redraw();
                        }
                    }
                    true
                }
                FltkEvent::MouseWheel => {
                    let mx = runtime::ev_x();
                    let dy = match runtime::ev_dy() {
                        fltk::app::MouseWheel::Down => 2isize,
                        fltk::app::MouseWheel::Up => -2isize,
                        _ => 0,
                    };
                    if dy != 0 {
                        let mut st = st_pop_handle.borrow_mut();
                        let cols_n = if st.with_seconds { 3 } else { 2 };
                        for c in 0..cols_n {
                            let cx = p.x() + TP_PAD + c * (TP_COL_W + 6);
                            if mx >= cx && mx < cx + TP_COL_W {
                                match c {
                                    0 => {
                                        let max_s = 24usize.saturating_sub(TP_VIS_ROWS) as isize;
                                        st.scroll_h =
                                            ((st.scroll_h as isize) + dy).clamp(0, max_s) as usize;
                                    }
                                    1 => {
                                        let len = st.minute_options().len();
                                        let max_s = len.saturating_sub(TP_VIS_ROWS) as isize;
                                        st.scroll_m =
                                            ((st.scroll_m as isize) + dy).clamp(0, max_s) as usize;
                                    }
                                    _ => {
                                        let max_s = 60usize.saturating_sub(TP_VIS_ROWS) as isize;
                                        st.scroll_s =
                                            ((st.scroll_s as isize) + dy).clamp(0, max_s) as usize;
                                    }
                                }
                                break;
                            }
                        }
                        drop(st);
                        p.redraw();
                        if let Some(mut win) = p.window() {
                            win.redraw();
                        }
                    }
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    let target = {
                        let st = st_pop_handle.borrow();
                        hit_popup(runtime::ev_x(), runtime::ev_y(), &st)
                    };
                    match target {
                        TpHover::Cell(col, item_i) => {
                            let changed = {
                                let mut st = st_pop_handle.borrow_mut();
                                let prev = st.selected;
                                let mut next = prev.unwrap_or(ClockTime {
                                    hour: 9,
                                    minute: 0,
                                    second: 0,
                                });
                                match col {
                                    0 => next.hour = (item_i as u8).min(23),
                                    1 => {
                                        let mins = st.minute_options();
                                        if let Some(&mv) = mins.get(item_i) {
                                            next.minute = mv;
                                        }
                                    }
                                    _ => next.second = (item_i as u8).min(59),
                                }
                                st.selected = Some(next);
                                prev != Some(next)
                            };
                            request_widget_redraw(&trig_for_pop);
                            p.redraw();
                            if changed {
                                emit_time_change(&st_pop_handle);
                            }
                        }
                        TpHover::NowBtn => {
                            {
                                let mut st = st_pop_handle.borrow_mut();
                                st.selected = Some(ClockTime::utc_now_approx());
                                st.popup_open = false;
                            }
                            if let Some((ov, _, _)) = runtime::window_overlay_and_size(win_id) {
                                ov.dismiss_popup();
                            }
                            request_widget_redraw(&trig_for_pop);
                            emit_time_change(&st_pop_handle);
                        }
                        TpHover::DoneBtn => {
                            let auto_filled = {
                                let mut st = st_pop_handle.borrow_mut();
                                st.popup_open = false;
                                if st.selected.is_none() {
                                    st.selected = Some(ClockTime {
                                        hour: 9,
                                        minute: 0,
                                        second: 0,
                                    });
                                    true
                                } else {
                                    false
                                }
                            };
                            if let Some((ov, _, _)) = runtime::window_overlay_and_size(win_id) {
                                ov.dismiss_popup();
                            }
                            request_widget_redraw(&trig_for_pop);
                            if auto_filled {
                                emit_time_change(&st_pop_handle);
                            }
                        }
                        TpHover::None => {}
                    }
                    true
                }
                FltkEvent::Released => true,
                _ => false,
            }
        });

        // 4. Trigger handle
        let st_trig_handle = Rc::clone(&state);
        let pop_for_trig = popup_panel.clone();
        let lc_trig = Rc::clone(&lifecycle);
        trigger.handle(move |t, ev| {
            if lc_trig.is_closed() {
                return false;
            }
            let open_popup = |trig: &fltk::widget::Widget| {
                let (pop_w, pop_h) = {
                    let mut st = st_trig_handle.borrow_mut();
                    if st.disabled {
                        return;
                    }
                    st.sync_popup_scroll_to_selected();
                    st.pop_hover = TpHover::None;
                    st.popup_open = true;
                    st.popup_size()
                };
                let Some((ov, win_w, win_h)) = runtime::window_overlay_and_size(win_id) else {
                    st_trig_handle.borrow_mut().popup_open = false;
                    return;
                };
                request_widget_redraw(trig);
                let rect = compute_overlay_rect(
                    trig.x(),
                    trig.y(),
                    trig.w(),
                    trig.h(),
                    pop_w,
                    pop_h,
                    win_w,
                    win_h,
                );
                let st_dis = Rc::clone(&st_trig_handle);
                let trig_dis = trig.clone();
                ov.open_hosted_panel(
                    rect,
                    win_w,
                    win_h,
                    pop_for_trig.clone(),
                    true,
                    Some(Rc::new(move || {
                        if let Ok(mut st) = st_dis.try_borrow_mut() {
                            st.popup_open = false;
                        }
                        request_widget_redraw(&trig_dis);
                    })),
                );
            };

            match ev {
                FltkEvent::Enter => {
                    let ok = {
                        let mut st = st_trig_handle.borrow_mut();
                        if st.disabled {
                            false
                        } else {
                            st.hovered_trig = true;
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
                    st_trig_handle.borrow_mut().hovered_trig = false;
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
                            st.focused = is_keyboard_focus_event();
                            true
                        }
                    };
                    if ok {
                        request_widget_redraw(t);
                    }
                    ok
                }
                FltkEvent::Unfocus => {
                    st_trig_handle.borrow_mut().focused = false;
                    request_widget_redraw(t);
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    let _ = t.take_focus();
                    open_popup(t);
                    true
                }
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    if key == Key::Enter || key == Key::from_char(' ') {
                        open_popup(t);
                        return true;
                    }
                    if key == Key::Up || key == Key::Down {
                        let step = {
                            let mut st = st_trig_handle.borrow_mut();
                            if st.disabled {
                                return false;
                            }
                            let delta = i32::from(st.step_minutes.max(1))
                                * if key == Key::Up { 1 } else { -1 };
                            let base = st.selected.unwrap_or(ClockTime {
                                hour: 9,
                                minute: 0,
                                second: 0,
                            });
                            st.selected = Some(base.add_minutes(delta));
                            true
                        };
                        if step {
                            request_widget_redraw(t);
                            emit_time_change(&st_trig_handle);
                            return true;
                        }
                    }
                    false
                }
                _ => false,
            }
        });

        let pop_cleanup = popup_panel.clone();
        let st_cleanup = Rc::clone(&state);
        runtime::register_window_cleanup_hook(win_id, move || {
            if let Ok(mut st) = st_cleanup.try_borrow_mut() {
                st.on_change = None;
            }
            if !pop_cleanup.was_deleted() && pop_cleanup.parent().is_none() {
                fltk::widget::Widget::delete(pop_cleanup);
            }
        })?;

        let mut lc = LayoutConstraints::new(iw, ih, false, true);
        let st_inv = Rc::clone(&state);
        let t_inv = trigger.clone();
        lc.set_invalid_hook = Some(Rc::new(move |inv| {
            st_inv.borrow_mut().invalid = inv;
            request_widget_redraw(&t_inv);
        }));
        let constraints = Rc::new(RefCell::new(lc));
        parent.add_child(ChildElement::leaf(
            trigger.clone(),
            Rc::clone(&constraints),
        ))?;

        Ok(Self {
            widget_id,
            trigger,
            popup_panel,
            lifecycle,
            parent,
            constraints,
            state,
            i18n_ph_slot: Rc::new(RefCell::new(None)),
            i18n_ph_hook: Cell::new(false),
        })
    }

    #[getter]
    pub fn value(&self) -> PyResult<Option<String>> {
        self.ensure_alive()?;
        let st = self.state.borrow();
        Ok(st.selected.map(|ct| ct.format_str(st.with_seconds)))
    }

    #[pyo3(signature = (value=None))]
    pub fn set_value<'py>(slf: Bound<'py, Self>, value: Option<&str>) -> PyResult<Bound<'py, Self>> {
        let parsed = match value.filter(|s| !s.trim().is_empty()) {
            Some(s) => Some(ClockTime::parse(s)?),
            None => None,
        };
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                st.selected = parsed;
                st.sync_popup_scroll_to_selected();
            }
            request_widget_redraw(&this.trigger);
            request_widget_redraw(&this.popup_panel);
        }
        Ok(slf)
    }

    #[pyo3(signature = (placeholder=None))]
    pub fn placeholder<'py>(
        slf: Bound<'py, Self>,
        placeholder: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_ph_slot.borrow_mut() = None;
            this.state.borrow_mut().placeholder_override = placeholder.map(str::to_string);
            request_widget_redraw(&this.trigger);
        }
        Ok(slf)
    }

    #[pyo3(signature = (key, **kwargs))]
    pub fn i18n_placeholder<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let binding = crate::i18n::I18nBinding::new(key, crate::i18n::extract_i18n_kwargs(kwargs));
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let st_rc = Rc::clone(&this.state);
            let t_clone = this.trigger.clone();
            crate::i18n::bind_widget_i18n(
                this.lifecycle.window_id,
                &this.i18n_ph_slot,
                &this.i18n_ph_hook,
                binding,
                move |txt| {
                    st_rc.borrow_mut().placeholder_override = Some(txt);
                    request_widget_redraw(&t_clone);
                },
            )?;
        }
        Ok(slf)
    }

    pub fn radius<'py>(slf: Bound<'py, Self>, radius: i32) -> PyResult<Bound<'py, Self>> {
        if radius < 0 {
            return Err(MfltkError::Layout(format!(
                "TimePicker radius must be >= 0, got {radius}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().radius = Some(radius);
            request_widget_redraw(&this.trigger);
        }
        Ok(slf)
    }

    #[pyo3(signature = (invalid=true))]
    pub fn invalid<'py>(slf: Bound<'py, Self>, invalid: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().invalid = invalid;
            request_widget_redraw(&this.trigger);
        }
        Ok(slf)
    }

    #[getter]
    pub fn is_invalid(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.state.borrow().invalid)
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

    pub fn on_change<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "TimePicker.on_change expects a callable accepting an Event parameter.".to_string(),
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
            return Err(MfltkError::Layout(format!(
                "TimePicker width must be > 0, got {width}."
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
                "TimePicker height must be > 0, got {height}."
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
    pub fn is_disabled(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.state.borrow().disabled)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let w = &self.trigger;
        Ok((w.x(), w.y(), w.w(), w.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.widget_id.clone())
    }
}
