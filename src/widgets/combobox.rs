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
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key, Shortcut};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const POPUP_SEARCH_H: i32 = 38;
const POPUP_ITEM_H: i32 = 32;
const POPUP_PAD: i32 = 5;

#[derive(Clone, Debug)]
struct FilteredOption {
    label: String,
    match_range: Option<(usize, usize)>,
}

fn find_case_insensitive_char_span(haystack: &str, needle: &str) -> Option<(usize, usize, bool)> {
    if needle.is_empty() {
        return Some((0, 0, true));
    }
    let needle_chars: Vec<char> = needle.chars().flat_map(char::to_lowercase).collect();
    if needle_chars.is_empty() {
        return Some((0, 0, true));
    }

    let hay_char_indices: Vec<(usize, char)> = haystack.char_indices().collect();
    for start_ci in 0..hay_char_indices.len() {
        let mut ni = 0usize;
        let mut cur_ci = start_ci;
        while cur_ci < hay_char_indices.len() && ni < needle_chars.len() {
            let mut matched = true;
            for lc in hay_char_indices[cur_ci].1.to_lowercase() {
                if ni >= needle_chars.len() || lc != needle_chars[ni] {
                    matched = false;
                    break;
                }
                ni += 1;
            }
            if !matched {
                break;
            }
            cur_ci += 1;
        }
        if ni == needle_chars.len() {
            let start_byte = hay_char_indices[start_ci].0;
            let end_byte = if cur_ci < hay_char_indices.len() {
                hay_char_indices[cur_ci].0
            } else {
                haystack.len()
            };
            return Some((start_byte, end_byte, start_ci == 0));
        }
    }
    None
}

fn filter_combobox_options(options: &[String], query: &str) -> Vec<FilteredOption> {
    let q = query.trim();
    if q.is_empty() {
        return options
            .iter()
            .map(|lbl| FilteredOption {
                label: lbl.clone(),
                match_range: None,
            })
            .collect();
    }

    let mut prefix_hits = Vec::new();
    let mut substr_hits = Vec::new();
    for lbl in options {
        if let Some((sb, eb, is_prefix)) = find_case_insensitive_char_span(lbl, q) {
            let item = FilteredOption {
                label: lbl.clone(),
                match_range: Some((sb, eb)),
            };
            if is_prefix {
                prefix_hits.push(item);
            } else {
                substr_hits.push(item);
            }
        }
    }
    prefix_hits.extend(substr_hits);
    prefix_hits
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TriggerHover {
    None,
    Body,
    ClearBtn,
}

struct ComboBoxState {
    widget_id: String,
    options: Vec<String>,
    value: Option<String>,
    placeholder_override: Option<String>,
    allow_custom: bool,
    clearable: bool,
    max_visible: usize,
    radius: Option<i32>,
    invalid: bool,
    disabled: bool,
    focused: bool,
    popup_open: bool,
    trig_hover: TriggerHover,
    parent_is_card: bool,
    // Popup transient state
    query: String,
    filtered: Vec<FilteredOption>,
    highlight_idx: usize,
    scroll_row: usize,
    on_change: Option<Py<PyAny>>,
}

impl ComboBoxState {
    fn resolved_placeholder(&self) -> String {
        match self.placeholder_override {
            Some(ref s) => s.clone(),
            None => crate::i18n::translate_key("@mfltk.combobox.placeholder"),
        }
    }

    fn rebuild_filter(&mut self) {
        self.filtered = filter_combobox_options(&self.options, &self.query);
        if self.filtered.is_empty() {
            self.highlight_idx = 0;
            self.scroll_row = 0;
        } else {
            if let Some(ref cur) = self.value {
                if self.query.trim().is_empty() {
                    if let Some(pos) = self.filtered.iter().position(|f| &f.label == cur) {
                        self.highlight_idx = pos;
                    }
                }
            }
            if self.highlight_idx >= self.filtered.len() {
                self.highlight_idx = 0;
            }
            self.ensure_highlight_visible();
        }
    }

    fn ensure_highlight_visible(&mut self) {
        let vis = self.max_visible.max(1);
        if self.highlight_idx < self.scroll_row {
            self.scroll_row = self.highlight_idx;
        } else if self.highlight_idx >= self.scroll_row + vis {
            self.scroll_row = self.highlight_idx + 1 - vis;
        }
        let max_scroll = self.filtered.len().saturating_sub(vis);
        if self.scroll_row > max_scroll {
            self.scroll_row = max_scroll;
        }
    }

    fn popup_preferred_height(&self) -> i32 {
        let rows = if self.filtered.is_empty() {
            1
        } else {
            self.filtered.len().min(self.max_visible.max(1))
        };
        POPUP_SEARCH_H + 1 + POPUP_PAD * 2 + (rows as i32) * POPUP_ITEM_H
    }
}

fn clear_btn_rect(wx: i32, wy: i32, ww: i32, wh: i32) -> (i32, i32, i32, i32) {
    let cs = 18;
    (wx + ww - 30 - cs, wy + (wh - cs) / 2, cs, cs)
}

fn emit_combobox_change(
    state: &Rc<RefCell<ComboBoxState>>,
    mx: Option<i32>,
    my: Option<i32>,
) {
    let extracted = Python::with_gil(|py| {
        let st = state.borrow();
        let val = st.value.clone().unwrap_or_default();
        let idx = st.options.iter().position(|o| o == &val);
        st.on_change
            .as_ref()
            .map(|cb| (cb.clone_ref(py), st.widget_id.clone(), val, idx))
    });
    if let Some((cb, wid, val, idx)) = extracted {
        let ev = Event::new(wid, "change", mx, my)
            .with_text(val)
            .with_index(idx);
        runtime::dispatch_event(&cb, ev);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_highlighted_option_text(
    label: &str,
    match_range: Option<(usize, usize)>,
    x: i32,
    y: i32,
    max_w: i32,
    h: i32,
    fg: crate::theme::RgbColor,
    hl_col: crate::theme::RgbColor,
) {
    if max_w <= 4 {
        return;
    }
    let Some((sb, eb)) = match_range.filter(|&(s, e)| s < e && e <= label.len()) else {
        primitives::draw_label_text(
            label,
            x,
            y,
            max_w,
            h,
            Font::Helvetica,
            13,
            fg,
            Align::Left | Align::Inside | Align::Clip,
        );
        return;
    };

    draw::push_clip(x, y, max_w, h);
    let prefix = &label[..sb];
    let mid = &label[sb..eb];
    let suffix = &label[eb..];

    let mut cx = x;
    if !prefix.is_empty() {
        draw::set_font(Font::Helvetica, 13);
        let (pw, _) = draw::measure(prefix, false);
        draw::set_draw_color(fg.to_fltk());
        draw::draw_text2(prefix, cx, y, max_w, h, Align::Left | Align::Inside);
        cx += pw;
    }
    if !mid.is_empty() && cx < x + max_w {
        draw::set_font(Font::HelveticaBold, 13);
        let (mw, _) = draw::measure(mid, false);
        draw::set_draw_color(hl_col.to_fltk());
        draw::draw_text2(mid, cx, y, (x + max_w - cx).max(1), h, Align::Left | Align::Inside);
        cx += mw;
    }
    if !suffix.is_empty() && cx < x + max_w {
        draw::set_font(Font::Helvetica, 13);
        draw::set_draw_color(fg.to_fltk());
        draw::draw_text2(
            suffix,
            cx,
            y,
            (x + max_w - cx).max(1),
            h,
            Align::Left | Align::Inside,
        );
    }
    draw::pop_clip();
}

/// Searchable dropdown & autocomplete `ComboBox` widget supporting real-time filtering,
/// matched substring highlighting, $O(1)$ virtualized viewport rendering, and `allow_custom`.
#[pyclass(module = "modernfltk", unsendable)]
pub struct ComboBox {
    widget_id: String,
    trigger: fltk::widget::Widget,
    popup_panel: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<ComboBoxState>>,
    i18n_ph_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_ph_hook: Cell<bool>,
}

impl ComboBox {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.trigger.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "ComboBox '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }

    fn open_popup_for(
        win_id: u64,
        trig: &fltk::widget::Widget,
        popup_panel: &fltk::widget::Widget,
        state: &Rc<RefCell<ComboBoxState>>,
    ) {
        let pref_h = {
            let mut st = state.borrow_mut();
            if st.disabled {
                return;
            }
            st.query.clear();
            st.highlight_idx = 0;
            st.scroll_row = 0;
            st.rebuild_filter();
            st.popup_open = true;
            st.popup_preferred_height()
        };

        let Some((ov, win_w, win_h)) = runtime::window_overlay_and_size(win_id) else {
            state.borrow_mut().popup_open = false;
            return;
        };

        request_widget_redraw(trig);
        let pref_w = trig.w().max(200);
        let rect = compute_overlay_rect(
            trig.x(),
            trig.y(),
            trig.w(),
            trig.h(),
            pref_w,
            pref_h,
            win_w,
            win_h,
        );

        let st_dis = Rc::clone(state);
        let trig_dis = trig.clone();
        let mut panel_clone = popup_panel.clone();
        ov.open_hosted_panel(
            rect,
            win_w,
            win_h,
            panel_clone.clone(),
            true,
            Some(Rc::new(move || {
                if let Ok(mut st) = st_dis.try_borrow_mut() {
                    st.popup_open = false;
                }
                request_widget_redraw(&trig_dis);
            })),
        );
        let _ = panel_clone.take_focus();
    }
}

#[pymethods]
impl ComboBox {
    #[new]
    #[pyo3(signature = (options, value=None, placeholder=None, allow_custom=false, clearable=true, max_visible=8))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        options: Vec<String>,
        value: Option<&str>,
        placeholder: Option<&str>,
        allow_custom: bool,
        clearable: bool,
        max_visible: usize,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if max_visible == 0 {
            return Err(MfltkError::Layout(
                "ComboBox max_visible must be >= 1.".to_string(),
            )
            .into());
        }
        if let Some(v) = value {
            if !v.is_empty() && !allow_custom && !options.iter().any(|o| o == v) {
                return Err(MfltkError::General(format!(
                    "Initial ComboBox value '{v}' is not in options (set allow_custom=True to allow arbitrary values)."
                ))
                .into());
            }
        }

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("combobox")?;
        let lifecycle = parent.lifecycle();
        let win_id = lifecycle.window_id;
        let parent_is_card = parent.surface_is_card();

        let init_val = value.filter(|s| !s.is_empty()).map(str::to_string);
        let mut st_init = ComboBoxState {
            widget_id: widget_id.clone(),
            options,
            value: init_val,
            placeholder_override: placeholder.map(str::to_string),
            allow_custom,
            clearable,
            max_visible: max_visible.clamp(1, 20),
            radius: None,
            invalid: false,
            disabled: false,
            focused: false,
            popup_open: false,
            trig_hover: TriggerHover::None,
            parent_is_card,
            query: String::new(),
            filtered: Vec::new(),
            highlight_idx: 0,
            scroll_row: 0,
            on_change: None,
        };
        st_init.rebuild_filter();
        let state = Rc::new(RefCell::new(st_init));

        let iw = 220;
        let ih = 36;
        let mut trigger = fltk::widget::Widget::new(0, 0, iw, ih, None);
        trigger.set_frame(FrameType::NoBox);
        trigger.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut popup_panel = fltk::widget::Widget::new(0, 0, iw, 220, None);
        popup_panel.set_frame(FrameType::NoBox);
        popup_panel.visible_focus(true);
        popup_panel.hide();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        // 1. Trigger draw
        let st_trig_draw = Rc::clone(&state);
        trigger.draw(move |t| {
            let pal = runtime::current_theme_unchecked();
            let (val_opt, ph_txt, clearable_f, custom_r, inv, dis, foc, is_open, hov, is_card) = {
                let st = st_trig_draw.borrow();
                (
                    st.value.clone(),
                    st.resolved_placeholder(),
                    st.clearable,
                    st.radius,
                    st.invalid,
                    st.disabled,
                    st.focused,
                    st.popup_open,
                    st.trig_hover,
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
            } else if hov != TriggerHover::None {
                pal.muted_foreground
            } else {
                pal.border
            };
            primitives::draw_rounded_box(t.x(), t.y(), t.w(), t.h(), r, fill, Some(border));

            if (foc || is_open) && !dis {
                primitives::draw_focus_ring_with_fill(
                    t.x(),
                    t.y(),
                    t.w(),
                    t.h(),
                    r,
                    if inv { pal.danger } else { pal.focus_ring },
                    fill,
                );
            }
            primitives::set_ambient_surface(fill);

            let has_val = val_opt.as_ref().is_some_and(|s| !s.is_empty());
            let show_clear = clearable_f && has_val && !dis && t.w() > 96;
            let right_reserve = if show_clear { 54 } else { 32 };

            let (disp_txt, fg) = match val_opt.filter(|s| !s.is_empty()) {
                Some(v) => (
                    v,
                    if dis {
                        pal.disabled_foreground
                    } else {
                        pal.foreground
                    },
                ),
                None => (
                    ph_txt,
                    if dis {
                        pal.disabled_foreground
                    } else {
                        pal.muted_foreground
                    },
                ),
            };
            primitives::draw_label_text(
                &disp_txt,
                t.x() + 12,
                t.y(),
                (t.w() - 12 - right_reserve).max(4),
                t.h(),
                Font::Helvetica,
                14,
                fg,
                Align::Left | Align::Inside | Align::Clip,
            );

            if show_clear {
                let (cx, cy, cs, _) = clear_btn_rect(t.x(), t.y(), t.w(), t.h());
                if hov == TriggerHover::ClearBtn {
                    primitives::draw_rounded_box(cx, cy, cs, cs, cs / 2, pal.secondary_hover, None);
                }
                draw_tinted_icon(
                    "close",
                    cx + (cs - 12) / 2,
                    cy + (cs - 12) / 2,
                    12,
                    if hov == TriggerHover::ClearBtn {
                        pal.foreground
                    } else {
                        pal.muted_foreground
                    },
                );
            }

            let arrow_col = if dis {
                pal.disabled_foreground
            } else {
                pal.muted_foreground
            };
            if is_open {
                primitives::draw_chevron_up(t.x() + t.w() - 16, t.y() + t.h() / 2, 4, arrow_col);
            } else {
                primitives::draw_chevron_down(t.x() + t.w() - 16, t.y() + t.h() / 2, 4, arrow_col);
            }
        });

        // 2. Popup panel draw (search bar + virtualized list + slim capsule scrollbar)
        let st_pop_draw = Rc::clone(&state);
        popup_panel.draw(move |p| {
            let pal = runtime::current_theme_unchecked();
            let (px, py, pw, ph) = (p.x(), p.y(), p.w(), p.h());
            if pw <= 12 || ph <= 12 {
                return;
            }
            let (query_txt, filtered, hl_idx, scroll_row, cur_val, vis_cap) = {
                let st = st_pop_draw.borrow();
                (
                    st.query.clone(),
                    st.filtered.clone(),
                    st.highlight_idx,
                    st.scroll_row,
                    st.value.clone(),
                    st.max_visible.max(1),
                )
            };

            draw::push_clip(px + 1, py + 1, (pw - 2).max(1), (ph - 2).max(1));

            // Search bar header
            let ic_y = py + (POPUP_SEARCH_H - 14) / 2;
            draw_tinted_icon("search", px + 11, ic_y, 14, pal.muted_foreground);
            let sx = px + 32;
            let sw = (pw - 42).max(8);
            if query_txt.is_empty() {
                let search_ph = crate::i18n::translate_key("@mfltk.combobox.search");
                primitives::draw_label_text(
                    &search_ph,
                    sx + 2,
                    py,
                    sw,
                    POPUP_SEARCH_H,
                    Font::Helvetica,
                    13,
                    pal.muted_foreground,
                    Align::Left | Align::Inside | Align::Clip,
                );
                draw::draw_rect_fill(sx, py + 11, 2, POPUP_SEARCH_H - 22, pal.primary.to_fltk());
            } else {
                primitives::draw_label_text(
                    &query_txt,
                    sx,
                    py,
                    sw,
                    POPUP_SEARCH_H,
                    Font::Helvetica,
                    13,
                    pal.foreground,
                    Align::Left | Align::Inside | Align::Clip,
                );
                draw::set_font(Font::Helvetica, 13);
                let (qw, _) = draw::measure(&query_txt, false);
                let caret_x = (sx + qw.max(0) + 1).min(px + pw - 8);
                draw::draw_rect_fill(
                    caret_x,
                    py + 11,
                    2,
                    POPUP_SEARCH_H - 22,
                    pal.primary.to_fltk(),
                );
            }
            draw::draw_rect_fill(
                px + 1,
                py + POPUP_SEARCH_H,
                (pw - 2).max(1),
                1,
                pal.border.to_fltk(),
            );

            // List viewport
            let list_top = py + POPUP_SEARCH_H + 1 + POPUP_PAD;
            let list_h = (ph - POPUP_SEARCH_H - 1 - POPUP_PAD * 2).max(POPUP_ITEM_H);

            if filtered.is_empty() {
                let empty_msg = crate::i18n::translate_key("@mfltk.combobox.empty");
                primitives::draw_label_text(
                    &empty_msg,
                    px + 10,
                    list_top,
                    (pw - 20).max(8),
                    list_h,
                    Font::Helvetica,
                    13,
                    pal.muted_foreground,
                    Align::Center | Align::Inside | Align::Clip,
                );
            } else {
                let needs_sb = filtered.len() > vis_cap;
                let sb_reserve = if needs_sb { 10 } else { 0 };
                let item_w = (pw - POPUP_PAD * 2 - sb_reserve).max(16);
                let end_row = (scroll_row + vis_cap).min(filtered.len());

                for (vis_i, row_idx) in (scroll_row..end_row).enumerate() {
                    let item = &filtered[row_idx];
                    let iy = list_top + (vis_i as i32) * POPUP_ITEM_H;
                    let ix = px + POPUP_PAD;
                    let is_hl = row_idx == hl_idx;
                    let is_checked = cur_val.as_deref() == Some(item.label.as_str());

                    if is_hl {
                        primitives::draw_rounded_box(
                            ix,
                            iy,
                            item_w,
                            POPUP_ITEM_H,
                            pal.radius_small.min(5),
                            pal.secondary,
                            None,
                        );
                    }

                    let check_reserve = if is_checked { 24 } else { 8 };
                    draw_highlighted_option_text(
                        &item.label,
                        item.match_range,
                        ix + 10,
                        iy,
                        (item_w - 10 - check_reserve).max(4),
                        POPUP_ITEM_H,
                        pal.foreground,
                        pal.primary,
                    );

                    if is_checked {
                        primitives::draw_checkmark(
                            ix + item_w - 22,
                            iy + (POPUP_ITEM_H - 14) / 2,
                            14,
                            pal.primary,
                        );
                    }
                }

                if needs_sb {
                    let track_h = (vis_cap as i32) * POPUP_ITEM_H;
                    let thumb_h = ((track_h * (vis_cap as i32)) / (filtered.len() as i32))
                        .clamp(18, track_h);
                    let max_sc = filtered.len().saturating_sub(vis_cap).max(1);
                    let thumb_y = list_top
                        + (((track_h - thumb_h) * (scroll_row as i32)) / (max_sc as i32));
                    primitives::draw_rounded_box(
                        px + pw - 8,
                        thumb_y,
                        4,
                        thumb_h,
                        2,
                        pal.muted_foreground,
                        None,
                    );
                }
            }

            draw::pop_clip();
        });

        // 3. Popup panel event handler (typing, arrows, wheel, click, Enter, Escape)
        let st_pop_handle = Rc::clone(&state);
        let trig_for_pop = trigger.clone();
        let lc_pop = Rc::clone(&lifecycle);
        popup_panel.handle(move |p, ev| {
            if lc_pop.is_closed() {
                return false;
            }
            let commit_choice = |chosen: String, mx: Option<i32>, my: Option<i32>| {
                let changed = {
                    let mut st = st_pop_handle.borrow_mut();
                    st.popup_open = false;
                    let diff = st.value.as_deref() != Some(chosen.as_str());
                    st.value = if chosen.is_empty() {
                        None
                    } else {
                        Some(chosen)
                    };
                    diff
                };
                if let Some((ov, _, _)) = runtime::window_overlay_and_size(win_id) {
                    ov.dismiss_popup();
                }
                request_widget_redraw(&trig_for_pop);
                if changed {
                    emit_combobox_change(&st_pop_handle, mx, my);
                }
            };

            let (px_cur, py_cur, pw_cur) = (p.x(), p.y(), p.w());
            let list_top = py_cur + POPUP_SEARCH_H + 1 + POPUP_PAD;
            let row_at_xy = |mx: i32, my: i32, st: &ComboBoxState| -> Option<usize> {
                if mx < px_cur + POPUP_PAD
                    || mx >= px_cur + pw_cur - POPUP_PAD
                    || my < list_top
                {
                    return None;
                }
                let vis_i = ((my - list_top) / POPUP_ITEM_H) as usize;
                let idx = st.scroll_row + vis_i;
                if vis_i < st.max_visible && idx < st.filtered.len() {
                    Some(idx)
                } else {
                    None
                }
            };

            match ev {
                FltkEvent::Focus | FltkEvent::Unfocus | FltkEvent::Enter => true,
                FltkEvent::Leave => {
                    if let Some(mut win) = p.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    true
                }
                FltkEvent::Move => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let (changed, over_item) = {
                        let mut st = st_pop_handle.borrow_mut();
                        if let Some(r) = row_at_xy(mx, my, &st) {
                            let diff = st.highlight_idx != r;
                            st.highlight_idx = r;
                            (diff, true)
                        } else {
                            (false, false)
                        }
                    };
                    if let Some(mut win) = p.window() {
                        win.set_cursor(if over_item { Cursor::Hand } else { Cursor::Default });
                    }
                    if changed {
                        request_widget_redraw(p);
                    }
                    true
                }
                FltkEvent::MouseWheel => {
                    let dy = match runtime::ev_dy() {
                        fltk::app::MouseWheel::Down => 2isize,
                        fltk::app::MouseWheel::Up => -2isize,
                        _ => 0,
                    };
                    if dy != 0 {
                        let mut st = st_pop_handle.borrow_mut();
                        let vis = st.max_visible.max(1);
                        let max_sc = st.filtered.len().saturating_sub(vis) as isize;
                        st.scroll_row = ((st.scroll_row as isize) + dy).clamp(0, max_sc) as usize;
                        drop(st);
                        request_widget_redraw(p);
                    }
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let _ = p.take_focus();
                    let picked = {
                        let st = st_pop_handle.borrow();
                        row_at_xy(mx, my, &st).map(|r| st.filtered[r].label.clone())
                    };
                    if let Some(lbl) = picked {
                        commit_choice(lbl, Some(mx), Some(my));
                    }
                    true
                }
                FltkEvent::Released => true,
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    let mods = runtime::ev_state();
                    let ctrl = (mods.bits() & Shortcut::Ctrl.bits()) != 0;

                    if key == Key::Escape {
                        st_pop_handle.borrow_mut().popup_open = false;
                        if let Some((ov, _, _)) = runtime::window_overlay_and_size(win_id) {
                            ov.dismiss_popup();
                        }
                        request_widget_redraw(&trig_for_pop);
                        return true;
                    }
                    if key == Key::Down {
                        let mut st = st_pop_handle.borrow_mut();
                        if !st.filtered.is_empty() {
                            st.highlight_idx = (st.highlight_idx + 1) % st.filtered.len();
                            st.ensure_highlight_visible();
                        }
                        drop(st);
                        request_widget_redraw(p);
                        return true;
                    }
                    if key == Key::Up {
                        let mut st = st_pop_handle.borrow_mut();
                        if !st.filtered.is_empty() {
                            st.highlight_idx =
                                (st.highlight_idx + st.filtered.len() - 1) % st.filtered.len();
                            st.ensure_highlight_visible();
                        }
                        drop(st);
                        request_widget_redraw(p);
                        return true;
                    }
                    if key == Key::Enter || key == Key::KPEnter {
                        let maybe_pick = {
                            let st = st_pop_handle.borrow();
                            if let Some(item) = st.filtered.get(st.highlight_idx) {
                                Some(item.label.clone())
                            } else if st.allow_custom && !st.query.trim().is_empty() {
                                Some(st.query.trim().to_string())
                            } else {
                                None
                            }
                        };
                        if let Some(chosen) = maybe_pick {
                            commit_choice(chosen, None, None);
                        }
                        return true;
                    }
                    if key == Key::BackSpace {
                        {
                            let mut st = st_pop_handle.borrow_mut();
                            st.query.pop();
                            st.highlight_idx = 0;
                            st.scroll_row = 0;
                            st.rebuild_filter();
                        }
                        request_widget_redraw(p);
                        return true;
                    }

                    let typed = if runtime::is_simulating_event() {
                        let bits = key.bits();
                        if (32..=126).contains(&bits) && !ctrl {
                            (bits as u8 as char).to_string()
                        } else {
                            String::new()
                        }
                    } else {
                        fltk::app::event_text()
                    };
                    if !typed.is_empty() && !ctrl {
                        {
                            let mut st = st_pop_handle.borrow_mut();
                            for ch in typed.chars().filter(|c| !c.is_control()) {
                                st.query.push(ch);
                            }
                            st.highlight_idx = 0;
                            st.scroll_row = 0;
                            st.rebuild_filter();
                        }
                        request_widget_redraw(p);
                        return true;
                    }
                    true
                }
                _ => false,
            }
        });

        // 4. Trigger event handler
        let st_trig_handle = Rc::clone(&state);
        let pop_for_trig = popup_panel.clone();
        let lc_trig = Rc::clone(&lifecycle);
        trigger.handle(move |t, ev| {
            if lc_trig.is_closed() {
                return false;
            }
            let hit_trig = |mx: i32, my: i32, st: &ComboBoxState| -> TriggerHover {
                if mx < t.x() || mx >= t.x() + t.w() || my < t.y() || my >= t.y() + t.h() {
                    return TriggerHover::None;
                }
                let has_val = st.value.as_ref().is_some_and(|s| !s.is_empty());
                if st.clearable && has_val && !st.disabled && t.w() > 96 {
                    let (cx, cy, cs, _) = clear_btn_rect(t.x(), t.y(), t.w(), t.h());
                    if mx >= cx && mx < cx + cs && my >= cy && my < cy + cs {
                        return TriggerHover::ClearBtn;
                    }
                }
                TriggerHover::Body
            };

            match ev {
                FltkEvent::Enter | FltkEvent::Move => {
                    let (changed, active) = {
                        let mut st = st_trig_handle.borrow_mut();
                        if st.disabled {
                            (false, false)
                        } else {
                            let z = hit_trig(runtime::ev_x(), runtime::ev_y(), &st);
                            let diff = st.trig_hover != z;
                            st.trig_hover = z;
                            (diff, z != TriggerHover::None)
                        }
                    };
                    if let Some(mut win) = t.window() {
                        win.set_cursor(if active { Cursor::Hand } else { Cursor::Default });
                    }
                    if changed {
                        request_widget_redraw(t);
                    }
                    true
                }
                FltkEvent::Leave => {
                    let changed = {
                        let mut st = st_trig_handle.borrow_mut();
                        let diff = st.trig_hover != TriggerHover::None;
                        st.trig_hover = TriggerHover::None;
                        diff
                    };
                    if let Some(mut win) = t.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    if changed {
                        request_widget_redraw(t);
                    }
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
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let zone = {
                        let st = st_trig_handle.borrow();
                        if st.disabled {
                            return false;
                        }
                        hit_trig(mx, my, &st)
                    };
                    if zone == TriggerHover::ClearBtn {
                        {
                            let mut st = st_trig_handle.borrow_mut();
                            st.value = None;
                            st.trig_hover = TriggerHover::Body;
                        }
                        request_widget_redraw(t);
                        emit_combobox_change(&st_trig_handle, Some(mx), Some(my));
                        return true;
                    }
                    ComboBox::open_popup_for(win_id, t, &pop_for_trig, &st_trig_handle);
                    true
                }
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    if (key == Key::Enter || key == Key::from_char(' ') || key == Key::Down)
                        && !st_trig_handle.borrow().disabled
                    {
                        ComboBox::open_popup_for(win_id, t, &pop_for_trig, &st_trig_handle);
                        return true;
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
        Ok(self.state.borrow().value.clone())
    }

    #[getter]
    pub fn selected_index(&self) -> PyResult<Option<usize>> {
        self.ensure_alive()?;
        let st = self.state.borrow();
        Ok(st
            .value
            .as_ref()
            .and_then(|v| st.options.iter().position(|o| o == v)))
    }

    #[pyo3(signature = (value=None))]
    pub fn set_value<'py>(slf: Bound<'py, Self>, value: Option<&str>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            match value.filter(|s| !s.is_empty()) {
                Some(v) => {
                    if !st.allow_custom && !st.options.iter().any(|o| o == v) {
                        return Err(MfltkError::General(format!(
                            "ComboBox value '{v}' is not in options."
                        ))
                        .into());
                    }
                    st.value = Some(v.to_string());
                }
                None => {
                    st.value = None;
                }
            }
            drop(st);
            request_widget_redraw(&this.trigger);
        }
        Ok(slf)
    }

    pub fn set_options<'py>(
        slf: Bound<'py, Self>,
        options: Vec<String>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                if !st.allow_custom {
                    if let Some(ref cur) = st.value {
                        if !options.iter().any(|o| o == cur) {
                            st.value = None;
                        }
                    }
                }
                st.options = options;
                st.rebuild_filter();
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

    pub fn open<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            Self::open_popup_for(
                this.lifecycle.window_id,
                &this.trigger,
                &this.popup_panel,
                &this.state,
            );
        }
        Ok(slf)
    }

    pub fn close<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().popup_open = false;
            if let Some((ov, _, _)) = runtime::window_overlay_and_size(this.lifecycle.window_id) {
                ov.dismiss_popup();
            }
            request_widget_redraw(&this.trigger);
        }
        Ok(slf)
    }

    pub fn radius<'py>(slf: Bound<'py, Self>, radius: i32) -> PyResult<Bound<'py, Self>> {
        if radius < 0 {
            return Err(MfltkError::Layout(format!(
                "ComboBox radius must be >= 0, got {radius}."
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
                "ComboBox.on_change expects a callable accepting an Event parameter.".to_string(),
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
                MfltkError::Layout(format!("ComboBox width must be > 0, got {width}.")).into(),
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
                MfltkError::Layout(format!("ComboBox height must be > 0, got {height}.")).into(),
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
    pub fn is_open(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.state.borrow().popup_open)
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
