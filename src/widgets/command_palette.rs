use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime;
use crate::theme::RgbColor;
use crate::widgets::image::{builtin_icon_paths, draw_tinted_icon};
use crate::widgets::window::Window;
use fltk::app::MouseButton;
use fltk::draw;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key, Shortcut};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

const SEARCH_BAR_H: i32 = 44;
const GROUP_HDR_H: i32 = 24;
const CMD_ROW_H: i32 = 36;
const LIST_PAD: i32 = 6;

struct CommandEntry {
    id: String,
    label: String,
    group: String,
    icon: Option<String>,
    shortcut: Option<String>,
    keywords: String,
    i18n_key: Option<String>,
    callback: Rc<Py<PyAny>>,
}

impl Clone for CommandEntry {
    fn clone(&self) -> Self {
        Self {
            id: self.id.clone(),
            label: self.label.clone(),
            group: self.group.clone(),
            icon: self.icon.clone(),
            shortcut: self.shortcut.clone(),
            keywords: self.keywords.clone(),
            i18n_key: self.i18n_key.clone(),
            callback: Rc::clone(&self.callback),
        }
    }
}

impl CommandEntry {
    fn resolved_label(&self) -> String {
        match self.i18n_key {
            Some(ref k) => crate::i18n::translate_key(k),
            None => self.label.clone(),
        }
    }
}

#[derive(Clone)]
struct FilteredCmd {
    entry_idx: usize,
    resolved_label: String,
    group: String,
    score: i32,
}

fn score_fuzzy_match(text: &str, query_lower: &[char]) -> Option<i32> {
    if query_lower.is_empty() {
        return Some(100);
    }
    let text_lower: Vec<char> = text.chars().flat_map(char::to_lowercase).collect();
    if text_lower.len() < query_lower.len() {
        return None;
    }

    // 1. Exact prefix match
    if text_lower.starts_with(query_lower) {
        return Some(1000 - (text_lower.len() as i32));
    }
    // 2. Contiguous substring match
    if let Some(pos) = text_lower
        .windows(query_lower.len())
        .position(|w| w == query_lower)
    {
        return Some(700 - (pos as i32) * 3);
    }
    // 3. Ordered character subsequence fuzzy match
    let mut qi = 0usize;
    let mut gaps = 0i32;
    let mut last_match: Option<usize> = None;
    for (ti, &ch) in text_lower.iter().enumerate() {
        if ch == query_lower[qi] {
            if let Some(prev) = last_match {
                gaps += (ti - prev - 1) as i32;
            }
            last_match = Some(ti);
            qi += 1;
            if qi == query_lower.len() {
                return Some(350 - gaps * 4);
            }
        }
    }
    None
}

/// Shared clean flat keycap pill renderer used by both `CommandPalette` shortcut hints and `Kbd`.
pub fn draw_keycap_sequence_right(
    spec: &str,
    right_x: i32,
    cy: i32,
    bg: RgbColor,
    border: RgbColor,
    _shadow: RgbColor,
    fg: RgbColor,
) -> i32 {
    let parts: Vec<&str> = spec
        .split('+')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        return 0;
    }
    let kbd_font = crate::widgets::text::FontWeight::Medium.to_fltk_font();
    draw::set_font(kbd_font, 11);
    let mut widths = Vec::with_capacity(parts.len());
    let mut total_w = 0i32;
    for (i, part) in parts.iter().enumerate() {
        let (mw, _) = draw::measure(part, false);
        let kw = (mw + 11).max(20);
        widths.push(kw);
        total_w += kw;
        if i + 1 < parts.len() {
            total_w += 3;
        }
    }

    let cap_h = 19;
    let cap_y = cy - cap_h / 2;
    let mut cur_x = right_x - total_w;
    for (part, kw) in parts.iter().zip(widths.iter()) {
        primitives::draw_rounded_box(cur_x, cap_y, *kw, cap_h, 4, bg, Some(border));
        primitives::draw_label_text(
            part,
            cur_x + 2,
            cap_y,
            (*kw - 4).max(4),
            cap_h,
            kbd_font,
            11,
            fg,
            Align::Center | Align::Inside,
        );
        cur_x += *kw + 3;
    }
    total_w
}

struct PaletteState {
    widget_id: String,
    placeholder_override: Option<String>,
    pref_width: i32,
    max_visible: usize,
    commands: Vec<CommandEntry>,
    // Transient open session state
    open_window_id: Option<u64>,
    query: String,
    filtered: Vec<FilteredCmd>,
    highlight_idx: usize,
    scroll_row: usize,
}

impl PaletteState {
    fn resolved_placeholder(&self) -> String {
        match self.placeholder_override {
            Some(ref s) => s.clone(),
            None => crate::i18n::translate_key("@mfltk.cmd.placeholder"),
        }
    }

    fn rebuild_filtered(&mut self) {
        let q = self.query.trim();
        let q_chars: Vec<char> = q.chars().flat_map(char::to_lowercase).collect();
        let mut matches: Vec<FilteredCmd> = Vec::new();

        for (idx, cmd) in self.commands.iter().enumerate() {
            let lbl = cmd.resolved_label();
            if q_chars.is_empty() {
                matches.push(FilteredCmd {
                    entry_idx: idx,
                    resolved_label: lbl,
                    group: cmd.group.clone(),
                    score: 100,
                });
                continue;
            }
            let best_score = [
                score_fuzzy_match(&lbl, &q_chars),
                score_fuzzy_match(&cmd.group, &q_chars).map(|s| s - 40),
                score_fuzzy_match(&cmd.keywords, &q_chars).map(|s| s - 20),
                score_fuzzy_match(&cmd.id, &q_chars).map(|s| s - 30),
            ]
            .into_iter()
            .flatten()
            .max();

            if let Some(sc) = best_score {
                matches.push(FilteredCmd {
                    entry_idx: idx,
                    resolved_label: lbl,
                    group: cmd.group.clone(),
                    score: sc,
                });
            }
        }

        if !q_chars.is_empty() {
            matches.sort_by(|a, b| {
                b.score
                    .cmp(&a.score)
                    .then_with(|| a.entry_idx.cmp(&b.entry_idx))
            });
        }

        self.filtered = matches;
        self.highlight_idx = 0;
        self.scroll_row = 0;
    }

    fn ensure_highlight_visible(&mut self) {
        let vis = self.max_visible.max(1);
        if self.highlight_idx < self.scroll_row {
            self.scroll_row = self.highlight_idx;
        } else if self.highlight_idx >= self.scroll_row + vis {
            self.scroll_row = self.highlight_idx + 1 - vis;
        }
        let max_sc = self.filtered.len().saturating_sub(vis);
        if self.scroll_row > max_sc {
            self.scroll_row = max_sc;
        }
    }

    fn preferred_height(&self) -> i32 {
        if self.filtered.is_empty() {
            return SEARCH_BAR_H + 1 + LIST_PAD * 2 + 56;
        }
        let vis_rows = self.filtered.len().min(self.max_visible.max(1));
        let show_groups = self.query.trim().is_empty();
        let mut extra_group_h = 0i32;
        if show_groups {
            let mut prev_grp: Option<&str> = None;
            for item in self
                .filtered
                .iter()
                .skip(self.scroll_row)
                .take(vis_rows)
            {
                let g = item.group.trim();
                if !g.is_empty() && prev_grp != Some(g) {
                    extra_group_h += GROUP_HDR_H;
                    prev_grp = Some(g);
                }
            }
        }
        SEARCH_BAR_H + 1 + LIST_PAD * 2 + (vis_rows as i32) * CMD_ROW_H + extra_group_h
    }
}

/// Global `Ctrl+K` style searchable CommandPalette overlay supporting fuzzy search,
/// grouped actions, vector icons, physical keycap shortcut badges, and live i18n.
#[pyclass(module = "modernfltk", unsendable)]
#[derive(Clone)]
pub struct CommandPalette {
    panel: fltk::widget::Widget,
    state: Rc<RefCell<PaletteState>>,
}

impl CommandPalette {
    fn validate_icon(icon: Option<&str>) -> MfltkResult<Option<String>> {
        let Some(ic) = icon.map(str::trim).filter(|s| !s.is_empty()) else {
            return Ok(None);
        };
        if !ic.starts_with("<svg") && builtin_icon_paths(ic).is_none() {
            return Err(MfltkError::General(format!(
                "Unknown CommandPalette icon '{ic}'."
            )));
        }
        Ok(Some(ic.to_string()))
    }

    fn open_in_window_id(&self, win_id: u64) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        let Some((ov, win_w, win_h)) = runtime::window_overlay_and_size(win_id) else {
            return Err(MfltkError::Lifecycle(
                "Target Window for CommandPalette is closed or unavailable.".to_string(),
            ));
        };

        let (pref_w, pref_h) = {
            let mut st = self.state.borrow_mut();
            st.query.clear();
            st.rebuild_filtered();
            st.open_window_id = Some(win_id);
            (st.pref_width, st.preferred_height())
        };

        let (_, top_inset) = ov.chrome_insets();
        let pw = pref_w.min((win_w - 24).max(200));
        let ph = pref_h.min((win_h - top_inset - 24).max(120));
        let px = ((win_w - pw) / 2).max(12);
        let py = ((win_h * 14) / 100)
            .max(top_inset + 10)
            .min((win_h - ph - 12).max(top_inset));

        let st_dis = Rc::clone(&self.state);
        let mut panel_clone = self.panel.clone();
        ov.open_hosted_panel(
            (px, py, pw, ph),
            win_w,
            win_h,
            panel_clone.clone(),
            true,
            Some(Rc::new(move || {
                if let Ok(mut st) = st_dis.try_borrow_mut() {
                    st.open_window_id = None;
                }
            })),
        );
        let _ = panel_clone.take_focus();
        Ok(())
    }

    fn close_internal(&self) {
        let maybe_wid = {
            let mut st = self.state.borrow_mut();
            st.open_window_id.take()
        };
        if let Some(wid) = maybe_wid {
            if let Some((ov, _, _)) = runtime::window_overlay_and_size(wid) {
                ov.dismiss_popup();
            }
        }
    }
}

#[pymethods]
impl CommandPalette {
    #[new]
    #[pyo3(signature = (placeholder=None, width=520, max_visible=8))]
    pub fn new(placeholder: Option<&str>, width: i32, max_visible: usize) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if width < 220 {
            return Err(MfltkError::Layout(format!(
                "CommandPalette width must be >= 220, got {width}."
            ))
            .into());
        }
        if max_visible == 0 {
            return Err(
                MfltkError::Layout("CommandPalette max_visible must be >= 1.".to_string()).into(),
            );
        }

        let (_id, widget_id) = runtime::next_entity_id("command-palette")?;
        let mut panel = fltk::widget::Widget::new(0, 0, width, 300, None);
        panel.set_frame(FrameType::NoBox);
        panel.visible_focus(true);
        panel.hide();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(PaletteState {
            widget_id,
            placeholder_override: placeholder.map(str::to_string),
            pref_width: width,
            max_visible: max_visible.clamp(1, 16),
            commands: Vec::new(),
            open_window_id: None,
            query: String::new(),
            filtered: Vec::new(),
            highlight_idx: 0,
            scroll_row: 0,
        }));

        let st_draw = Rc::clone(&state);
        panel.draw(move |p| {
            let pal = runtime::current_theme_unchecked();
            let (px, py, pw, ph) = (p.x(), p.y(), p.w(), p.h());
            if pw <= 16 || ph <= 16 {
                return;
            }

            let (query_txt, ph_txt, filtered, cmds, hl_idx, scroll_row, vis_cap) = {
                let st = st_draw.borrow();
                (
                    st.query.clone(),
                    st.resolved_placeholder(),
                    st.filtered.clone(),
                    st.commands.clone(),
                    st.highlight_idx,
                    st.scroll_row,
                    st.max_visible.max(1),
                )
            };

            draw::push_clip(px + 1, py + 1, (pw - 2).max(1), (ph - 2).max(1));

            // 1. Top search bar
            draw_tinted_icon(
                "search",
                px + 14,
                py + (SEARCH_BAR_H - 16) / 2,
                16,
                pal.muted_foreground,
            );
            let esc_w = draw_keycap_sequence_right(
                "ESC",
                px + pw - 14,
                py + SEARCH_BAR_H / 2,
                pal.secondary,
                pal.border,
                pal.muted_foreground.blend(pal.border, 120),
                pal.muted_foreground,
            );
            let sx = px + 38;
            let sw = (pw - 52 - esc_w).max(16);

            if query_txt.is_empty() {
                primitives::draw_label_text(
                    &ph_txt,
                    sx + 2,
                    py,
                    sw,
                    SEARCH_BAR_H,
                    Font::Helvetica,
                    14,
                    pal.muted_foreground,
                    Align::Left | Align::Inside | Align::Clip,
                );
                draw::draw_rect_fill(
                    sx,
                    py + 13,
                    2,
                    SEARCH_BAR_H - 26,
                    pal.primary.to_fltk(),
                );
            } else {
                primitives::draw_label_text(
                    &query_txt,
                    sx,
                    py,
                    sw,
                    SEARCH_BAR_H,
                    Font::Helvetica,
                    14,
                    pal.foreground,
                    Align::Left | Align::Inside | Align::Clip,
                );
                draw::set_font(Font::Helvetica, 14);
                let (qw, _) = draw::measure(&query_txt, false);
                let caret_x = (sx + qw.max(0) + 1).min(sx + sw - 2);
                draw::draw_rect_fill(
                    caret_x,
                    py + 13,
                    2,
                    SEARCH_BAR_H - 26,
                    pal.primary.to_fltk(),
                );
            }

            draw::draw_rect_fill(
                px + 1,
                py + SEARCH_BAR_H,
                (pw - 2).max(1),
                1,
                pal.border.to_fltk(),
            );

            // 2. Filtered command rows
            let list_top = py + SEARCH_BAR_H + 1 + LIST_PAD;
            let list_bottom = py + ph - LIST_PAD;
            if filtered.is_empty() {
                let empty_txt = crate::i18n::translate_key("@mfltk.cmd.empty");
                primitives::draw_label_text(
                    &empty_txt,
                    px + 16,
                    list_top,
                    (pw - 32).max(16),
                    (list_bottom - list_top).max(24),
                    Font::Helvetica,
                    13,
                    pal.muted_foreground,
                    Align::Center | Align::Inside | Align::Clip,
                );
            } else {
                let show_groups = query_txt.trim().is_empty();
                let mut cur_y = list_top;
                let mut prev_grp: Option<String> = None;
                let end_row = (scroll_row + vis_cap).min(filtered.len());
                let row_x = px + LIST_PAD;
                let row_w = (pw - LIST_PAD * 2).max(24);

                for (row_idx, f) in filtered
                    .iter()
                    .enumerate()
                    .take(end_row)
                    .skip(scroll_row)
                {
                    if cur_y + CMD_ROW_H > list_bottom + 2 {
                        break;
                    }
                    let Some(cmd) = cmds.get(f.entry_idx) else {
                        continue;
                    };
                    if show_groups
                        && !f.group.trim().is_empty()
                        && prev_grp.as_deref() != Some(f.group.trim())
                    {
                        if cur_y + GROUP_HDR_H + CMD_ROW_H <= list_bottom + 4 {
                            primitives::draw_label_text(
                                f.group.trim(),
                                row_x + 10,
                                cur_y + 2,
                                (row_w - 20).max(12),
                                GROUP_HDR_H - 2,
                                Font::HelveticaBold,
                                11,
                                pal.muted_foreground,
                                Align::Left | Align::Inside | Align::Clip,
                            );
                            cur_y += GROUP_HDR_H;
                        }
                        prev_grp = Some(f.group.trim().to_string());
                    }

                    let is_hl = row_idx == hl_idx;
                    if is_hl {
                        primitives::draw_rounded_box(
                            row_x,
                            cur_y,
                            row_w,
                            CMD_ROW_H,
                            pal.radius_small,
                            pal.secondary,
                            None,
                        );
                        draw::draw_rect_fill(
                            row_x + 2,
                            cur_y + 8,
                            3,
                            CMD_ROW_H - 16,
                            pal.primary.to_fltk(),
                        );
                    }

                    let mut tx = row_x + 12;
                    if let Some(ref ic) = cmd.icon {
                        draw_tinted_icon(
                            ic,
                            tx,
                            cur_y + (CMD_ROW_H - 16) / 2,
                            16,
                            if is_hl {
                                pal.primary
                            } else {
                                pal.muted_foreground
                            },
                        );
                        tx += 24;
                    }

                    let sc_w = if let Some(ref sc) = cmd.shortcut {
                        draw_keycap_sequence_right(
                            sc,
                            row_x + row_w - 10,
                            cur_y + CMD_ROW_H / 2,
                            pal.background,
                            pal.border,
                            pal.muted_foreground.blend(pal.border, 120),
                            pal.muted_foreground,
                        ) + 12
                    } else {
                        0
                    };

                    let disp = if !show_groups && !f.group.trim().is_empty() {
                        format!("{} · {}", f.group.trim(), f.resolved_label)
                    } else {
                        f.resolved_label.clone()
                    };
                    primitives::draw_label_text(
                        &disp,
                        tx,
                        cur_y,
                        (row_x + row_w - 10 - sc_w - tx).max(12),
                        CMD_ROW_H,
                        if is_hl {
                            Font::HelveticaBold
                        } else {
                            Font::Helvetica
                        },
                        13,
                        pal.foreground,
                        Align::Left | Align::Inside | Align::Clip,
                    );

                    cur_y += CMD_ROW_H;
                }
            }

            draw::pop_clip();
        });

        let st_handle = Rc::clone(&state);
        panel.handle(move |p, ev| {
            let execute_row = |row_idx: usize, mx: Option<i32>, my: Option<i32>| {
                let extracted = Python::with_gil(|py| {
                    let mut st = st_handle.borrow_mut();
                    let wid_opt = st.open_window_id.take();
                    let f = st.filtered.get(row_idx)?;
                    let cmd = st.commands.get(f.entry_idx)?;
                    Some((
                        wid_opt,
                        cmd.callback.clone_ref(py),
                        st.widget_id.clone(),
                        cmd.id.clone(),
                    ))
                });
                if let Some((wid_opt, cb, pal_wid, cmd_id)) = extracted {
                    if let Some(wid) = wid_opt {
                        if let Some((ov, _, _)) = runtime::window_overlay_and_size(wid) {
                            ov.dismiss_popup();
                        }
                    }
                    let ev_obj = Event::new(pal_wid, "command", mx, my).with_text(cmd_id);
                    runtime::dispatch_event(&cb, ev_obj);
                }
            };

            let (px_cur, py_cur, pw_cur, ph_cur) = (p.x(), p.y(), p.w(), p.h());
            let row_at_xy = |mx: i32, my: i32, st: &PaletteState| -> Option<usize> {
                let list_top = py_cur + SEARCH_BAR_H + 1 + LIST_PAD;
                let list_bottom = py_cur + ph_cur - LIST_PAD;
                if mx < px_cur + LIST_PAD
                    || mx >= px_cur + pw_cur - LIST_PAD
                    || my < list_top
                    || my >= list_bottom
                {
                    return None;
                }
                let show_groups = st.query.trim().is_empty();
                let mut cur_y = list_top;
                let mut prev_grp: Option<&str> = None;
                let end_row = (st.scroll_row + st.max_visible.max(1)).min(st.filtered.len());
                for (row_idx, f) in st
                    .filtered
                    .iter()
                    .enumerate()
                    .take(end_row)
                    .skip(st.scroll_row)
                {
                    if show_groups
                        && !f.group.trim().is_empty()
                        && prev_grp != Some(f.group.trim())
                    {
                        cur_y += GROUP_HDR_H;
                        prev_grp = Some(f.group.trim());
                    }
                    if my >= cur_y && my < cur_y + CMD_ROW_H {
                        return Some(row_idx);
                    }
                    cur_y += CMD_ROW_H;
                }
                None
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
                    let (changed, over_row) = {
                        let mut st = st_handle.borrow_mut();
                        if let Some(r) = row_at_xy(mx, my, &st) {
                            let diff = st.highlight_idx != r;
                            st.highlight_idx = r;
                            (diff, true)
                        } else {
                            (false, false)
                        }
                    };
                    if let Some(mut win) = p.window() {
                        win.set_cursor(if over_row { Cursor::Hand } else { Cursor::Default });
                    }
                    if changed {
                        p.redraw();
                        if let Some(mut win) = p.window() {
                            win.redraw();
                        }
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
                        let mut st = st_handle.borrow_mut();
                        let vis = st.max_visible.max(1);
                        let max_sc = st.filtered.len().saturating_sub(vis) as isize;
                        st.scroll_row = ((st.scroll_row as isize) + dy).clamp(0, max_sc) as usize;
                        drop(st);
                        p.redraw();
                        if let Some(mut win) = p.window() {
                            win.redraw();
                        }
                    }
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let _ = p.take_focus();
                    let hit = {
                        let st = st_handle.borrow();
                        row_at_xy(mx, my, &st)
                    };
                    if let Some(r) = hit {
                        execute_row(r, Some(mx), Some(my));
                    }
                    true
                }
                FltkEvent::Released => true,
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    let mods = runtime::ev_state();
                    let ctrl = (mods.bits() & Shortcut::Ctrl.bits()) != 0;

                    if key == Key::Escape {
                        let wid_opt = st_handle.borrow_mut().open_window_id.take();
                        if let Some(wid) = wid_opt {
                            if let Some((ov, _, _)) = runtime::window_overlay_and_size(wid) {
                                ov.dismiss_popup();
                            }
                        }
                        return true;
                    }
                    if key == Key::Down {
                        {
                            let mut st = st_handle.borrow_mut();
                            if !st.filtered.is_empty() {
                                st.highlight_idx = (st.highlight_idx + 1) % st.filtered.len();
                                st.ensure_highlight_visible();
                            }
                        }
                        p.redraw();
                        if let Some(mut win) = p.window() {
                            win.redraw();
                        }
                        return true;
                    }
                    if key == Key::Up {
                        {
                            let mut st = st_handle.borrow_mut();
                            if !st.filtered.is_empty() {
                                st.highlight_idx =
                                    (st.highlight_idx + st.filtered.len() - 1) % st.filtered.len();
                                st.ensure_highlight_visible();
                            }
                        }
                        p.redraw();
                        if let Some(mut win) = p.window() {
                            win.redraw();
                        }
                        return true;
                    }
                    if key == Key::Enter || key == Key::KPEnter {
                        let maybe_r = {
                            let st = st_handle.borrow();
                            if st.highlight_idx < st.filtered.len() {
                                Some(st.highlight_idx)
                            } else {
                                None
                            }
                        };
                        if let Some(r) = maybe_r {
                            execute_row(r, None, None);
                        }
                        return true;
                    }
                    if key == Key::BackSpace {
                        {
                            let mut st = st_handle.borrow_mut();
                            st.query.pop();
                            st.rebuild_filtered();
                        }
                        p.redraw();
                        if let Some(mut win) = p.window() {
                            win.redraw();
                        }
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
                            let mut st = st_handle.borrow_mut();
                            for ch in typed.chars().filter(|c| !c.is_control()) {
                                st.query.push(ch);
                            }
                            st.rebuild_filtered();
                        }
                        p.redraw();
                        if let Some(mut win) = p.window() {
                            win.redraw();
                        }
                        return true;
                    }
                    true
                }
                _ => false,
            }
        });

        Ok(Self { panel, state })
    }

    #[pyo3(signature = (id, label, callback, group="", icon=None, shortcut=None, keywords="", i18n_key=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn add<'py>(
        slf: Bound<'py, Self>,
        id: &str,
        label: &str,
        callback: &Bound<'py, PyAny>,
        group: &str,
        icon: Option<&str>,
        shortcut: Option<&str>,
        keywords: &str,
        i18n_key: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        runtime::ensure_gui_thread()?;
        let trimmed_id = id.trim();
        if trimmed_id.is_empty() {
            return Err(
                MfltkError::General("CommandPalette command id cannot be empty.".to_string())
                    .into(),
            );
        }
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "CommandPalette.add expects a callable accepting an Event parameter.".to_string(),
            )
            .into());
        }
        let valid_icon = Self::validate_icon(icon)?;
        {
            let this = slf.borrow();
            let mut st = this.state.borrow_mut();
            st.commands.retain(|c| c.id != trimmed_id);
            st.commands.push(CommandEntry {
                id: trimmed_id.to_string(),
                label: label.to_string(),
                group: group.to_string(),
                icon: valid_icon,
                shortcut: shortcut.map(str::to_string),
                keywords: keywords.to_string(),
                i18n_key: i18n_key.map(str::to_string),
                callback: Rc::new(callback.clone().unbind()),
            });
            st.rebuild_filtered();
        }
        Ok(slf)
    }

    pub fn remove<'py>(slf: Bound<'py, Self>, id: &str) -> PyResult<Bound<'py, Self>> {
        runtime::ensure_gui_thread()?;
        {
            let this = slf.borrow();
            let mut st = this.state.borrow_mut();
            st.commands.retain(|c| c.id != id);
            st.rebuild_filtered();
        }
        Ok(slf)
    }

    pub fn clear<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        runtime::ensure_gui_thread()?;
        {
            let this = slf.borrow();
            let mut st = this.state.borrow_mut();
            st.commands.clear();
            st.rebuild_filtered();
        }
        Ok(slf)
    }

    #[pyo3(signature = (window, shortcut="Ctrl+K"))]
    pub fn bind_shortcut<'py>(
        slf: Bound<'py, Self>,
        py: Python<'py>,
        window: &Bound<'py, Window>,
        shortcut: &str,
    ) -> PyResult<Bound<'py, Self>> {
        runtime::ensure_gui_thread()?;
        let win_id = {
            let wb = window.borrow();
            wb.ensure_alive()?;
            let id_val = wb.node.borrow().container_id;
            id_val
        };
        let pal_clone = slf.borrow().clone();

        #[pyclass(module = "modernfltk", unsendable)]
        struct PaletteToggleHook {
            pal: CommandPalette,
            win_id: u64,
        }
        #[pymethods]
        impl PaletteToggleHook {
            fn __call__(&self, _ev: &Bound<'_, PyAny>) -> PyResult<()> {
                let is_open = self.pal.state.borrow().open_window_id == Some(self.win_id);
                if is_open {
                    self.pal.close_internal();
                } else {
                    self.pal.open_in_window_id(self.win_id)?;
                }
                Ok(())
            }
        }

        let hook_py = Py::new(
            py,
            PaletteToggleHook {
                pal: pal_clone,
                win_id,
            },
        )?;
        let _ = Window::shortcut(window.clone(), shortcut, hook_py.bind(py).as_any())?;
        Ok(slf)
    }

    pub fn open<'py>(slf: Bound<'py, Self>, window: &Window) -> PyResult<Bound<'py, Self>> {
        window.ensure_alive()?;
        let win_id = window.node.borrow().container_id;
        slf.borrow().open_in_window_id(win_id)?;
        Ok(slf)
    }

    pub fn toggle<'py>(slf: Bound<'py, Self>, window: &Window) -> PyResult<Bound<'py, Self>> {
        window.ensure_alive()?;
        let win_id = window.node.borrow().container_id;
        {
            let this = slf.borrow();
            if this.state.borrow().open_window_id == Some(win_id) {
                this.close_internal();
            } else {
                this.open_in_window_id(win_id)?;
            }
        }
        Ok(slf)
    }

    pub fn close<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        runtime::ensure_gui_thread()?;
        slf.borrow().close_internal();
        Ok(slf)
    }

    #[getter]
    pub fn is_open(&self) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        Ok(self.state.borrow().open_window_id.is_some())
    }

    #[getter]
    pub fn command_count(&self) -> PyResult<usize> {
        runtime::ensure_gui_thread()?;
        Ok(self.state.borrow().commands.len())
    }
}
