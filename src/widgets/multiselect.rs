use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::i18n::{bind_widget_i18n, extract_i18n_kwargs, I18nBinding};
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::image::draw_tinted_icon;
use crate::widgets::menu::ContextMenu;
use crate::widgets::overlay::compute_overlay_rect;
use crate::widgets::text::FontWeight;
use crate::widgets::{
    is_keyboard_focus_event, request_widget_redraw, set_constraints_col_span, set_constraints_flex,
    set_constraints_visible, set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::draw;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key, Shortcut};
use fltk::prelude::*;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const POPUP_SEARCH_H: i32 = 38;
const POPUP_ITEM_H: i32 = 32;
const POPUP_PAD: i32 = 5;
const CHIP_H: i32 = 22;

#[derive(Clone, Debug)]
struct FilteredMultiOption {
    label: String,
    match_range: Option<(usize, usize)>,
}

fn find_case_insensitive_span(haystack: &str, needle: &str) -> Option<(usize, usize, bool)> {
    if needle.is_empty() {
        return Some((0, 0, true));
    }
    let needle_chars: Vec<char> = needle.chars().flat_map(char::to_lowercase).collect();
    if needle_chars.is_empty() {
        return Some((0, 0, true));
    }
    let hay_indices: Vec<(usize, char)> = haystack.char_indices().collect();
    for start_ci in 0..hay_indices.len() {
        let mut ni = 0usize;
        let mut cur_ci = start_ci;
        while cur_ci < hay_indices.len() && ni < needle_chars.len() {
            let mut matched = true;
            for lc in hay_indices[cur_ci].1.to_lowercase() {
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
            let sb = hay_indices[start_ci].0;
            let eb = if cur_ci < hay_indices.len() {
                hay_indices[cur_ci].0
            } else {
                haystack.len()
            };
            return Some((sb, eb, start_ci == 0));
        }
    }
    None
}

fn filter_multi_options(options: &[String], query: &str) -> Vec<FilteredMultiOption> {
    let q = query.trim();
    if q.is_empty() {
        return options
            .iter()
            .map(|lbl| FilteredMultiOption {
                label: lbl.clone(),
                match_range: None,
            })
            .collect();
    }
    let mut prefix = Vec::new();
    let mut substr = Vec::new();
    for lbl in options {
        if let Some((sb, eb, is_pref)) = find_case_insensitive_span(lbl, q) {
            let item = FilteredMultiOption {
                label: lbl.clone(),
                match_range: Some((sb, eb)),
            };
            if is_pref {
                prefix.push(item);
            } else {
                substr.push(item);
            }
        }
    }
    prefix.extend(substr);
    prefix
}

#[derive(Clone)]
struct TriggerChipHit {
    val_index: usize,
    x: i32,
    y: i32,
    w: i32,
    close_x: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MultiTriggerHover {
    None,
    Body,
    ClearAll,
    ChipClose(usize),
}

struct MultiSelectState {
    widget_id: String,
    options: Vec<String>,
    values: Vec<String>,
    placeholder_override: Option<String>,
    max_tags_shown: usize,
    max_selections: Option<usize>,
    clearable: bool,
    max_visible: usize,
    radius: Option<i32>,
    invalid: bool,
    disabled: bool,
    focused: bool,
    popup_open: bool,
    trig_hover: MultiTriggerHover,
    parent_is_card: bool,
    query: String,
    query_select_all: bool,
    filtered: Vec<FilteredMultiOption>,
    highlight_idx: usize,
    scroll_row: usize,
    hover_bulk_btn: bool,
    on_change: Option<Py<PyAny>>,
}

impl MultiSelectState {
    fn resolved_placeholder(&self) -> String {
        match self.placeholder_override {
            Some(ref p) => p.clone(),
            None => crate::i18n::translate_key("@mfltk.multiselect.placeholder"),
        }
    }

    fn rebuild_filtered(&mut self) {
        self.filtered = filter_multi_options(&self.options, &self.query);
        self.highlight_idx = 0;
        self.scroll_row = 0;
    }

    fn ensure_highlight_visible(&mut self) {
        if self.filtered.is_empty() {
            self.scroll_row = 0;
            return;
        }
        let vis = self.max_visible.max(1);
        if self.highlight_idx < self.scroll_row {
            self.scroll_row = self.highlight_idx;
        } else if self.highlight_idx >= self.scroll_row + vis {
            self.scroll_row = self.highlight_idx + 1 - vis;
        }
    }

    fn is_selected(&self, opt: &str) -> bool {
        self.values.iter().any(|v| v == opt)
    }

    fn toggle_option(&mut self, opt: &str) -> bool {
        if let Some(pos) = self.values.iter().position(|v| v == opt) {
            self.values.remove(pos);
            true
        } else {
            if let Some(limit) = self.max_selections {
                if self.values.len() >= limit {
                    return false;
                }
            }
            self.values.push(opt.to_string());
            true
        }
    }
}

fn clear_all_rect(tx: i32, ty: i32, tw: i32, th: i32) -> (i32, i32, i32, i32) {
    let sz = 20;
    (tx + tw - 30 - sz, ty + (th - sz) / 2, sz, sz)
}

fn compute_trigger_chips(
    values: &[String],
    max_tags_shown: usize,
    tx: i32,
    ty: i32,
    avail_w: i32,
    th: i32,
) -> (Vec<TriggerChipHit>, usize) {
    if values.is_empty() || avail_w <= 36 {
        return (Vec::new(), values.len());
    }
    let font = FontWeight::Medium.to_fltk_font();
    draw::set_font(font, 12);
    let cy = ty + (th - CHIP_H) / 2;
    let mut cx = tx + 8;
    let right_limit = tx + 8 + avail_w;
    let mut chips = Vec::new();
    let max_n = max_tags_shown.max(1);

    for (idx, val) in values.iter().enumerate() {
        if chips.len() >= max_n {
            break;
        }
        let remaining_after = values.len().saturating_sub(idx + 1);
        let reserve_plus = if remaining_after > 0 { 38 } else { 0 };
        let (tw, _) = draw::measure(val, false);
        let max_chip_w = (right_limit - cx - reserve_plus).max(0);
        let needed_w = (tw + 26).clamp(44, 150);
        if max_chip_w < 44 && !chips.is_empty() {
            break;
        }
        let cw = needed_w.min(max_chip_w.max(44));
        chips.push(TriggerChipHit {
            val_index: idx,
            x: cx,
            y: cy,
            w: cw,
            close_x: cx + cw - 17,
        });
        cx += cw + 5;
    }

    let hidden_count = values.len().saturating_sub(chips.len());
    (chips, hidden_count)
}

fn popup_bulk_btn_rect(px: i32, py: i32, pw: i32) -> (i32, i32, i32, i32) {
    let bw = 54;
    let bh = 22;
    (px + pw - bw - 10, py + (POPUP_SEARCH_H - bh) / 2, bw, bh)
}

fn emit_multiselect_change(
    state: &Rc<RefCell<MultiSelectState>>,
    mx: Option<i32>,
    my: Option<i32>,
) {
    let extracted = Python::with_gil(|py| {
        let st = state.borrow();
        st.on_change
            .as_ref()
            .map(|cb| (cb.clone_ref(py), st.widget_id.clone(), st.values.clone()))
    });
    if let Some((cb, wid, vals)) = extracted {
        let ev = Event::new(wid, "change", mx, my).with_row(vals);
        runtime::dispatch_event(&cb, ev);
    }
}

fn open_multiselect_popup(
    state: &Rc<RefCell<MultiSelectState>>,
    trigger: &fltk::widget::Widget,
    popup_panel: &fltk::widget::Widget,
    window_id: u64,
) {
    let Some((ov, win_w, win_h)) = runtime::window_overlay_and_size(window_id) else {
        return;
    };
    let (item_rows, max_vis) = {
        let mut st = state.borrow_mut();
        st.query.clear();
        st.query_select_all = false;
        st.hover_bulk_btn = false;
        st.rebuild_filtered();
        st.popup_open = true;
        (st.filtered.len(), st.max_visible.max(1))
    };

    let visible_rows = item_rows.clamp(1, max_vis) as i32;
    let desired_w = trigger.w().max(240);
    let desired_h = POPUP_SEARCH_H + 1 + POPUP_PAD * 2 + visible_rows * POPUP_ITEM_H;
    let rect = compute_overlay_rect(
        trigger.x(),
        trigger.y(),
        trigger.w(),
        trigger.h(),
        desired_w,
        desired_h,
        win_w,
        win_h,
    );

    let st_dismiss = Rc::clone(state);
    let trig_dismiss = trigger.clone();
    ov.open_hosted_panel(
        rect,
        win_w,
        win_h,
        popup_panel.clone(),
        true,
        Some(Rc::new(move || {
            if let Ok(mut st) = st_dismiss.try_borrow_mut() {
                st.popup_open = false;
            }
            if !trig_dismiss.was_deleted() {
                request_widget_redraw(&trig_dismiss);
            }
        })),
    );
    let _ = popup_panel.clone().take_focus();
    request_widget_redraw(trigger);
}

/// Searchable multi-choice tag dropdown selector (`MultiSelect`) with removable trigger pills,
/// `+N` overflow counter, `Select all / Clear` header action, virtualized checkbox options, and `FormField` validation.
#[pyclass(module = "modernfltk", unsendable)]
pub struct MultiSelect {
    trigger: fltk::widget::Widget,
    popup_panel: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<MultiSelectState>>,
    ph_i18n_slot: Rc<RefCell<Option<I18nBinding>>>,
    ph_i18n_hook: Cell<bool>,
}

impl MultiSelect {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        self.lifecycle.ensure_open(&self.state.borrow().widget_id)?;
        if self.trigger.was_deleted() {
            return Err(MfltkError::Lifecycle(
                "Underlying MultiSelect widget was already deleted.".to_string(),
            ));
        }
        Ok(())
    }
}

#[pymethods]
impl MultiSelect {
    #[new]
    #[pyo3(signature = (options, values=None, placeholder=None, max_tags_shown=3, max_selections=None, clearable=true, max_visible=8))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        options: Vec<String>,
        values: Option<Vec<String>>,
        placeholder: Option<String>,
        max_tags_shown: usize,
        max_selections: Option<usize>,
        clearable: bool,
        max_visible: usize,
    ) -> PyResult<Self> {
        let parent = runtime::require_active_container("MultiSelect")?;
        if max_visible == 0 {
            return Err(MfltkError::Layout(
                "MultiSelect max_visible must be >= 1.".to_string(),
            )
            .into());
        }
        if let Some(lim) = max_selections {
            if lim == 0 {
                return Err(MfltkError::Layout(
                    "MultiSelect max_selections must be >= 1 when specified.".to_string(),
                )
                .into());
            }
        }

        let mut init_vals: Vec<String> = Vec::new();
        if let Some(vs) = values {
            for v in vs {
                if !options.iter().any(|o| o == &v) {
                    return Err(MfltkError::General(format!(
                        "Initial MultiSelect value '{v}' is not in options."
                    ))
                    .into());
                }
                if !init_vals.contains(&v) {
                    if let Some(lim) = max_selections {
                        if init_vals.len() >= lim {
                            break;
                        }
                    }
                    init_vals.push(v);
                }
            }
        }

        let (_id, widget_id) = runtime::next_entity_id("multiselect")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();
        let iw = 240;
        let ih = 36;

        let mut trigger = fltk::widget::Widget::new(0, 0, iw, ih, None);
        trigger.set_frame(FrameType::NoBox);
        trigger.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut popup_panel = fltk::widget::Widget::new(0, 0, 260, 220, None);
        popup_panel.set_frame(FrameType::NoBox);
        popup_panel.visible_focus(true);
        popup_panel.hide();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let filtered = filter_multi_options(&options, "");
        let state = Rc::new(RefCell::new(MultiSelectState {
            widget_id,
            options,
            values: init_vals,
            placeholder_override: placeholder,
            max_tags_shown: max_tags_shown.max(1),
            max_selections,
            clearable,
            max_visible,
            radius: None,
            invalid: false,
            disabled: false,
            focused: false,
            popup_open: false,
            trig_hover: MultiTriggerHover::None,
            parent_is_card,
            query: String::new(),
            query_select_all: false,
            filtered,
            highlight_idx: 0,
            scroll_row: 0,
            hover_bulk_btn: false,
            on_change: None,
        }));

        // 1. Trigger draw (4x4 MSAA rounded box + removable pills + +N badge + clear + chevron)
        let st_trig_draw = Rc::clone(&state);
        trigger.draw(move |t| {
            let pal = runtime::current_theme_unchecked();
            let (vals, ph_txt, max_shown, clearable_f, custom_r, inv, dis, foc, is_open, hov, is_card) =
            {
                let st = st_trig_draw.borrow();
                (
                    st.values.clone(),
                    st.resolved_placeholder(),
                    st.max_tags_shown,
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
            } else if hov != MultiTriggerHover::None {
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

            let show_clear = clearable_f && !vals.is_empty() && !dis && t.w() > 120;
            let right_reserve = if show_clear { 54 } else { 32 };
            let content_w = (t.w() - right_reserve - 10).max(16);

            if vals.is_empty() {
                primitives::draw_label_text(
                    &ph_txt,
                    t.x() + 12,
                    t.y(),
                    content_w,
                    t.h(),
                    Font::Helvetica,
                    14,
                    if dis {
                        pal.disabled_foreground
                    } else {
                        pal.muted_foreground
                    },
                    Align::Left | Align::Inside | Align::Clip,
                );
            } else {
                let (chips, hidden_n) =
                    compute_trigger_chips(&vals, max_shown, t.x(), t.y(), content_w, t.h());
                let med_font = FontWeight::Medium.to_fltk_font();
                let mut last_x = t.x() + 8;

                for chip in &chips {
                    let chip_hov = hov == MultiTriggerHover::ChipClose(chip.val_index);
                    primitives::set_ambient_surface(fill);
                    primitives::draw_rounded_box(
                        chip.x,
                        chip.y,
                        chip.w,
                        CHIP_H,
                        5,
                        pal.secondary,
                        Some(pal.border),
                    );
                    primitives::set_ambient_surface(pal.secondary);
                    primitives::draw_label_text(
                        &vals[chip.val_index],
                        chip.x + 7,
                        chip.y,
                        (chip.w - 23).max(4),
                        CHIP_H,
                        med_font,
                        12,
                        if dis {
                            pal.disabled_foreground
                        } else {
                            pal.foreground
                        },
                        Align::Left | Align::Inside | Align::Clip,
                    );
                    if !dis {
                        if chip_hov {
                            primitives::draw_rounded_box(
                                chip.close_x - 1,
                                chip.y + 3,
                                15,
                                16,
                                4,
                                pal.secondary_hover,
                                None,
                            );
                        }
                        draw_tinted_icon(
                            "close",
                            chip.close_x + 1,
                            chip.y + (CHIP_H - 10) / 2,
                            10,
                            if chip_hov {
                                pal.danger
                            } else {
                                pal.muted_foreground
                            },
                        );
                    }
                    last_x = chip.x + chip.w + 5;
                }

                if hidden_n > 0 {
                    let plus_txt = format!("+{hidden_n}");
                    draw::set_font(med_font, 11);
                    let (pw_m, _) = draw::measure(&plus_txt, false);
                    let pw = (pw_m + 12).max(24);
                    let py = t.y() + (t.h() - CHIP_H) / 2;
                    if last_x + pw <= t.x() + t.w() - right_reserve + 4 {
                        primitives::set_ambient_surface(fill);
                        primitives::draw_rounded_box(
                            last_x,
                            py,
                            pw,
                            CHIP_H,
                            CHIP_H / 2,
                            pal.primary.blend(pal.card, 42),
                            Some(pal.primary.blend(pal.border, 120)),
                        );
                        primitives::draw_label_text(
                            &plus_txt,
                            last_x + 2,
                            py,
                            pw - 4,
                            CHIP_H,
                            med_font,
                            11,
                            pal.primary,
                            Align::Center | Align::Inside,
                        );
                    }
                }
            }

            primitives::set_ambient_surface(fill);
            if show_clear {
                let (cx, cy, cs, _) = clear_all_rect(t.x(), t.y(), t.w(), t.h());
                if hov == MultiTriggerHover::ClearAll {
                    primitives::draw_rounded_box(cx, cy, cs, cs, cs / 2, pal.secondary_hover, None);
                }
                draw_tinted_icon(
                    "close",
                    cx + (cs - 12) / 2,
                    cy + (cs - 12) / 2,
                    12,
                    if hov == MultiTriggerHover::ClearAll {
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

        // 2. Popup panel draw (search bar + Select-All/Clear button + virtualized checkbox list)
        let st_pop_draw = Rc::clone(&state);
        popup_panel.draw(move |p| {
            let pal = runtime::current_theme_unchecked();
            let (px, py, pw, ph) = (p.x(), p.y(), p.w(), p.h());
            if pw <= 12 || ph <= 12 {
                return;
            }
            let (query_txt, q_sel_all, filtered, vals, hi_idx, scroll_r, max_vis, hov_bulk) = {
                let st = st_pop_draw.borrow();
                (
                    st.query.clone(),
                    st.query_select_all,
                    st.filtered.clone(),
                    st.values.clone(),
                    st.highlight_idx,
                    st.scroll_row,
                    st.max_visible.max(1),
                    st.hover_bulk_btn,
                )
            };

            draw::push_clip(px + 1, py + 1, (pw - 2).max(1), (ph - 2).max(1));
            primitives::set_ambient_surface(pal.card);

            // Search icon + input text
            draw_tinted_icon(
                "search",
                px + 12,
                py + (POPUP_SEARCH_H - 15) / 2,
                15,
                pal.muted_foreground,
            );
            let (bbx, bby, bbw, bbh) = popup_bulk_btn_rect(px, py, pw);
            let sx = px + 34;
            let sw = (bbx - sx - 8).max(16);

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
                draw::draw_rect_fill(sx + 2, py + 11, 2, POPUP_SEARCH_H - 22, pal.primary.to_fltk());
            } else {
                draw::set_font(Font::Helvetica, 13);
                let (tw, _) = draw::measure(&query_txt, false);
                if q_sel_all {
                    draw::draw_rect_fill(
                        sx + 1,
                        py + 9,
                        tw.min(sw - 4) + 3,
                        POPUP_SEARCH_H - 18,
                        pal.primary.blend(pal.card, 90).to_fltk(),
                    );
                }
                primitives::draw_label_text(
                    &query_txt,
                    sx + 2,
                    py,
                    sw,
                    POPUP_SEARCH_H,
                    Font::Helvetica,
                    13,
                    pal.foreground,
                    Align::Left | Align::Inside | Align::Clip,
                );
                let caret_x = (sx + 3 + tw).min(sx + sw - 2);
                draw::draw_rect_fill(caret_x, py + 11, 2, POPUP_SEARCH_H - 22, pal.primary.to_fltk());
            }

            // Bulk "Select all" / "Clear" pill button
            let all_filtered_checked = !filtered.is_empty()
                && filtered
                    .iter()
                    .all(|f| vals.iter().any(|v| v == &f.label));
            let bulk_lbl = if all_filtered_checked {
                crate::i18n::translate_key("@mfltk.multiselect.clear_all")
            } else {
                crate::i18n::translate_key("@mfltk.multiselect.select_all")
            };
            primitives::set_ambient_surface(pal.card);
            primitives::draw_rounded_box(
                bbx,
                bby,
                bbw,
                bbh,
                5,
                if hov_bulk { pal.secondary_hover } else { pal.secondary },
                Some(pal.border),
            );
            primitives::draw_label_text(
                &bulk_lbl,
                bbx + 2,
                bby,
                bbw - 4,
                bbh,
                FontWeight::Medium.to_fltk_font(),
                11,
                pal.foreground,
                Align::Center | Align::Inside,
            );

            draw::draw_rect_fill(px + 1, py + POPUP_SEARCH_H, (pw - 2).max(1), 1, pal.border.to_fltk());

            let list_top = py + POPUP_SEARCH_H + 1 + POPUP_PAD;
            let has_scroll = filtered.len() > max_vis;
            let row_w = (pw - POPUP_PAD * 2 - if has_scroll { 8 } else { 0 }).max(24);

            if filtered.is_empty() {
                let empty_msg = crate::i18n::translate_key("@mfltk.combobox.empty");
                primitives::draw_label_text(
                    &empty_msg,
                    px + POPUP_PAD,
                    list_top,
                    row_w,
                    POPUP_ITEM_H,
                    Font::Helvetica,
                    13,
                    pal.muted_foreground,
                    Align::Center | Align::Inside,
                );
            } else {
                let end_idx = (scroll_r + max_vis).min(filtered.len());
                for (vis_i, idx) in (scroll_r..end_idx).enumerate() {
                    let ry = list_top + (vis_i as i32) * POPUP_ITEM_H;
                    let rx = px + POPUP_PAD;
                    let item = &filtered[idx];
                    let is_hi = idx == hi_idx;
                    let is_sel = vals.iter().any(|v| v == &item.label);

                    let row_bg = if is_hi {
                        primitives::set_ambient_surface(pal.card);
                        primitives::draw_rounded_box(
                            rx,
                            ry,
                            row_w,
                            POPUP_ITEM_H,
                            pal.radius_small.min(5),
                            pal.secondary,
                            None,
                        );
                        pal.secondary
                    } else {
                        pal.card
                    };

                    // 16x16 smooth 4x4 MSAA Checkbox
                    let bsz = 16;
                    let cbx = rx + 8;
                    let cby = ry + (POPUP_ITEM_H - bsz) / 2;
                    primitives::set_ambient_surface(row_bg);
                    if is_sel {
                        primitives::draw_rounded_box(cbx, cby, bsz, bsz, 4, pal.primary, None);
                        primitives::draw_checkmark(cbx, cby, bsz, pal.primary_foreground);
                    } else {
                        primitives::draw_rounded_box(
                            cbx,
                            cby,
                            bsz,
                            bsz,
                            4,
                            pal.input_bg,
                            Some(pal.border),
                        );
                    }

                    let tx = rx + 32;
                    let tw_avail = (row_w - 38).max(8);
                    if let Some((sb, eb)) = item.match_range.filter(|(s, e)| e > s && *e <= item.label.len()) {
                        let pre = &item.label[..sb];
                        let mid = &item.label[sb..eb];
                        let suf = &item.label[eb..];
                        draw::push_clip(tx, ry, tw_avail, POPUP_ITEM_H);
                        let mut cur_x = tx;
                        if !pre.is_empty() {
                            draw::set_font(Font::Helvetica, 13);
                            let (w1, _) = draw::measure(pre, false);
                            primitives::draw_label_text(
                                pre,
                                cur_x,
                                ry,
                                w1 + 2,
                                POPUP_ITEM_H,
                                Font::Helvetica,
                                13,
                                pal.foreground,
                                Align::Left | Align::Inside,
                            );
                            cur_x += w1;
                        }
                        draw::set_font(Font::HelveticaBold, 13);
                        let (w2, _) = draw::measure(mid, false);
                        primitives::draw_label_text(
                            mid,
                            cur_x,
                            ry,
                            w2 + 2,
                            POPUP_ITEM_H,
                            Font::HelveticaBold,
                            13,
                            pal.primary,
                            Align::Left | Align::Inside,
                        );
                        cur_x += w2;
                        if !suf.is_empty() {
                            draw::set_font(Font::Helvetica, 13);
                            let (w3, _) = draw::measure(suf, false);
                            primitives::draw_label_text(
                                suf,
                                cur_x,
                                ry,
                                w3 + 4,
                                POPUP_ITEM_H,
                                Font::Helvetica,
                                13,
                                pal.foreground,
                                Align::Left | Align::Inside,
                            );
                        }
                        draw::pop_clip();
                    } else {
                        primitives::draw_label_text(
                            &item.label,
                            tx,
                            ry,
                            tw_avail,
                            POPUP_ITEM_H,
                            if is_sel {
                                Font::HelveticaBold
                            } else {
                                Font::Helvetica
                            },
                            13,
                            pal.foreground,
                            Align::Left | Align::Inside | Align::Clip,
                        );
                    }
                }

                if has_scroll {
                    let track_top = list_top + 2;
                    let track_h = ((max_vis as i32) * POPUP_ITEM_H - 4).max(12);
                    let ratio_vis = (max_vis as f64 / (filtered.len() as f64)).clamp(0.1, 1.0);
                    let thumb_h = ((track_h as f64 * ratio_vis) as i32).clamp(16, track_h);
                    let max_sc = filtered.len().saturating_sub(max_vis).max(1);
                    let sc_ratio = (scroll_r as f64 / (max_sc as f64)).clamp(0.0, 1.0);
                    let thumb_y = track_top + ((track_h - thumb_h) as f64 * sc_ratio).round() as i32;
                    primitives::set_ambient_surface(pal.card);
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

        let win_id = lifecycle.window_id;

        // 3. Popup panel event handler
        let st_pop_handle = Rc::clone(&state);
        let trig_for_pop = trigger.clone();
        let lc_pop = Rc::clone(&lifecycle);
        popup_panel.handle(move |p, ev| {
            if lc_pop.is_closed() {
                return false;
            }
            let (px_cur, py_cur, pw_cur) = (p.x(), p.y(), p.w());
            let list_top = py_cur + POPUP_SEARCH_H + 1 + POPUP_PAD;
            let row_at_xy = |mx: i32, my: i32, st: &MultiSelectState| -> Option<usize> {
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
                    st_pop_handle.borrow_mut().hover_bulk_btn = false;
                    if let Some(mut win) = p.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    request_widget_redraw(p);
                    true
                }
                FltkEvent::Move => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let (bbx, bby, bbw, bbh) = popup_bulk_btn_rect(px_cur, py_cur, pw_cur);
                    let in_bulk = mx >= bbx && mx < bbx + bbw && my >= bby && my < bby + bbh;
                    let (changed, hand) = {
                        let mut st = st_pop_handle.borrow_mut();
                        let mut diff = st.hover_bulk_btn != in_bulk;
                        st.hover_bulk_btn = in_bulk;
                        if let Some(r) = row_at_xy(mx, my, &st) {
                            if st.highlight_idx != r {
                                st.highlight_idx = r;
                                diff = true;
                            }
                            (diff, true)
                        } else {
                            (diff, in_bulk)
                        }
                    };
                    if let Some(mut win) = p.window() {
                        win.set_cursor(if hand { Cursor::Hand } else { Cursor::Default });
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

                    // Check bulk Select-All / Clear button first
                    let (bbx, bby, bbw, bbh) = popup_bulk_btn_rect(px_cur, py_cur, pw_cur);
                    if mx >= bbx && mx < bbx + bbw && my >= bby && my < bby + bbh {
                        let changed = {
                            let mut st = st_pop_handle.borrow_mut();
                            let all_sel = !st.filtered.is_empty()
                                && st.filtered.iter().all(|f| st.is_selected(&f.label));
                            if all_sel {
                                let to_remove: Vec<String> =
                                    st.filtered.iter().map(|f| f.label.clone()).collect();
                                let before = st.values.len();
                                st.values.retain(|v| !to_remove.contains(v));
                                st.values.len() != before
                            } else {
                                let mut added = false;
                                let cands: Vec<String> =
                                    st.filtered.iter().map(|f| f.label.clone()).collect();
                                for lbl in cands {
                                    if !st.is_selected(&lbl) {
                                        if let Some(lim) = st.max_selections {
                                            if st.values.len() >= lim {
                                                break;
                                            }
                                        }
                                        st.values.push(lbl);
                                        added = true;
                                    }
                                }
                                added
                            }
                        };
                        request_widget_redraw(p);
                        request_widget_redraw(&trig_for_pop);
                        if changed {
                            emit_multiselect_change(&st_pop_handle, Some(mx), Some(my));
                        }
                        return true;
                    }

                    // Toggle clicked option while keeping popup open!
                    let changed = {
                        let mut st = st_pop_handle.borrow_mut();
                        if let Some(r) = row_at_xy(mx, my, &st) {
                            let lbl = st.filtered[r].label.clone();
                            st.toggle_option(&lbl)
                        } else {
                            false
                        }
                    };
                    request_widget_redraw(p);
                    request_widget_redraw(&trig_for_pop);
                    if changed {
                        emit_multiselect_change(&st_pop_handle, Some(mx), Some(my));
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
                            st.highlight_idx = if st.highlight_idx == 0 {
                                st.filtered.len() - 1
                            } else {
                                st.highlight_idx - 1
                            };
                            st.ensure_highlight_visible();
                        }
                        drop(st);
                        request_widget_redraw(p);
                        return true;
                    }
                    if key == Key::Enter || key == Key::KPEnter || (key == Key::from_char(' ') && st_pop_handle.borrow().query.is_empty()) {
                        let changed = {
                            let mut st = st_pop_handle.borrow_mut();
                            if let Some(item) = st.filtered.get(st.highlight_idx).cloned() {
                                st.toggle_option(&item.label)
                            } else {
                                false
                            }
                        };
                        request_widget_redraw(p);
                        request_widget_redraw(&trig_for_pop);
                        if changed {
                            emit_multiselect_change(&st_pop_handle, None, None);
                        }
                        return true;
                    }
                    if ctrl && (key.bits() == b'a' as i32 || key.bits() == b'A' as i32) {
                        let mut st = st_pop_handle.borrow_mut();
                        if !st.query.is_empty() {
                            st.query_select_all = true;
                        }
                        drop(st);
                        request_widget_redraw(p);
                        return true;
                    }
                    if key == Key::BackSpace || key == Key::Delete {
                        {
                            let mut st = st_pop_handle.borrow_mut();
                            if st.query_select_all {
                                st.query.clear();
                                st.query_select_all = false;
                            } else {
                                st.query.pop();
                            }
                            st.rebuild_filtered();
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
                            if st.query_select_all {
                                st.query.clear();
                                st.query_select_all = false;
                            }
                            for ch in typed.chars().filter(|c| !c.is_control()) {
                                st.query.push(ch);
                            }
                            st.rebuild_filtered();
                        }
                        request_widget_redraw(p);
                        return true;
                    }
                    true
                }
                _ => false,
            }
        });

        // 4. Trigger event handler (pill `x` removal, clear-all `x`, popup toggle, keyboard open)
        let st_trig_handle = Rc::clone(&state);
        let pop_for_trig = popup_panel.clone();
        let lc_trig = Rc::clone(&lifecycle);
        trigger.handle(move |t, ev| {
            if lc_trig.is_closed() || st_trig_handle.borrow().disabled {
                return false;
            }
            let hit_trigger_zone = |mx: i32, my: i32, st: &MultiSelectState| -> MultiTriggerHover {
                let show_clear = st.clearable && !st.values.is_empty() && t.w() > 120;
                if show_clear {
                    let (cx, cy, cs, _) = clear_all_rect(t.x(), t.y(), t.w(), t.h());
                    if mx >= cx && mx < cx + cs && my >= cy && my < cy + cs {
                        return MultiTriggerHover::ClearAll;
                    }
                }
                let right_reserve = if show_clear { 54 } else { 32 };
                let content_w = (t.w() - right_reserve - 10).max(16);
                let (chips, _) = compute_trigger_chips(
                    &st.values,
                    st.max_tags_shown,
                    t.x(),
                    t.y(),
                    content_w,
                    t.h(),
                );
                for ch in chips {
                    if mx >= ch.close_x - 2
                        && mx < ch.x + ch.w
                        && my >= ch.y
                        && my < ch.y + CHIP_H
                    {
                        return MultiTriggerHover::ChipClose(ch.val_index);
                    }
                }
                MultiTriggerHover::Body
            };

            match ev {
                FltkEvent::Enter => {
                    st_trig_handle.borrow_mut().trig_hover = MultiTriggerHover::Body;
                    if let Some(mut win) = t.window() {
                        win.set_cursor(Cursor::Hand);
                    }
                    request_widget_redraw(t);
                    true
                }
                FltkEvent::Move => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let next_h = {
                        let st = st_trig_handle.borrow();
                        hit_trigger_zone(mx, my, &st)
                    };
                    let diff = {
                        let mut st = st_trig_handle.borrow_mut();
                        let d = st.trig_hover != next_h;
                        st.trig_hover = next_h;
                        d
                    };
                    if let Some(mut win) = t.window() {
                        win.set_cursor(Cursor::Hand);
                    }
                    if diff {
                        request_widget_redraw(t);
                    }
                    true
                }
                FltkEvent::Leave => {
                    st_trig_handle.borrow_mut().trig_hover = MultiTriggerHover::None;
                    if let Some(mut win) = t.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    request_widget_redraw(t);
                    true
                }
                FltkEvent::Focus => {
                    if is_keyboard_focus_event() {
                        st_trig_handle.borrow_mut().focused = true;
                        request_widget_redraw(t);
                    }
                    true
                }
                FltkEvent::Unfocus => {
                    st_trig_handle.borrow_mut().focused = false;
                    request_widget_redraw(t);
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    st_trig_handle.borrow_mut().focused = false;
                    let zone = {
                        let st = st_trig_handle.borrow();
                        hit_trigger_zone(mx, my, &st)
                    };
                    match zone {
                        MultiTriggerHover::ClearAll => {
                            let had = {
                                let mut st = st_trig_handle.borrow_mut();
                                let non_empty = !st.values.is_empty();
                                st.values.clear();
                                st.trig_hover = MultiTriggerHover::Body;
                                non_empty
                            };
                            request_widget_redraw(t);
                            if had {
                                emit_multiselect_change(&st_trig_handle, Some(mx), Some(my));
                            }
                            return true;
                        }
                        MultiTriggerHover::ChipClose(v_idx) => {
                            let removed = {
                                let mut st = st_trig_handle.borrow_mut();
                                if v_idx < st.values.len() {
                                    st.values.remove(v_idx);
                                    st.trig_hover = MultiTriggerHover::Body;
                                    true
                                } else {
                                    false
                                }
                            };
                            request_widget_redraw(t);
                            if removed {
                                emit_multiselect_change(&st_trig_handle, Some(mx), Some(my));
                            }
                            return true;
                        }
                        _ => {}
                    }

                    let was_open = st_trig_handle.borrow().popup_open;
                    if was_open {
                        st_trig_handle.borrow_mut().popup_open = false;
                        if let Some((ov, _, _)) = runtime::window_overlay_and_size(win_id) {
                            ov.dismiss_popup();
                        }
                        request_widget_redraw(t);
                    } else {
                        open_multiselect_popup(&st_trig_handle, t, &pop_for_trig, win_id);
                    }
                    true
                }
                FltkEvent::Released => true,
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    if key == Key::Enter
                        || key == Key::KPEnter
                        || key == Key::Down
                        || key == Key::from_char(' ')
                    {
                        open_multiselect_popup(&st_trig_handle, t, &pop_for_trig, win_id);
                        return true;
                    }
                    false
                }
                _ => false,
            }
        });

        let st_clean = Rc::clone(&state);
        let pop_clean = popup_panel.clone();
        runtime::register_window_cleanup_hook(win_id, move || {
            if let Ok(mut st) = st_clean.try_borrow_mut() {
                st.on_change = None;
            }
            if !pop_clean.was_deleted() && pop_clean.parent().is_none() {
                fltk::widget::Widget::delete(pop_clean.clone());
            }
        })?;

        let trig_locale = trigger.clone();
        runtime::register_window_locale_hook(win_id, move |_loc| {
            if !trig_locale.was_deleted() {
                request_widget_redraw(&trig_locale);
            }
        })?;

        let mut lc = LayoutConstraints::new(iw, ih, false, true);
        let st_inv = Rc::clone(&state);
        let trig_inv = trigger.clone();
        lc.set_invalid_hook = Some(Rc::new(move |inv| {
            st_inv.borrow_mut().invalid = inv;
            request_widget_redraw(&trig_inv);
        }));
        let constraints = Rc::new(RefCell::new(lc));
        parent.add_child(ChildElement::leaf(
            trigger.clone(),
            Rc::clone(&constraints),
        ))?;

        Ok(Self {
            trigger,
            popup_panel,
            lifecycle,
            parent,
            constraints,
            state,
            ph_i18n_slot: Rc::new(RefCell::new(None)),
            ph_i18n_hook: Cell::new(false),
        })
    }

    #[getter]
    pub fn values(&self) -> PyResult<Vec<String>> {
        self.ensure_alive()?;
        Ok(self.state.borrow().values.clone())
    }

    #[getter]
    pub fn value(&self) -> PyResult<Vec<String>> {
        self.values()
    }

    pub fn set_values<'py>(
        slf: Bound<'py, Self>,
        values: Vec<String>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            let mut clean = Vec::new();
            for v in values {
                if !st.options.iter().any(|o| o == &v) {
                    return Err(MfltkError::General(format!(
                        "MultiSelect value '{v}' is not in options."
                    ))
                    .into());
                }
                if !clean.contains(&v) {
                    if let Some(lim) = st.max_selections {
                        if clean.len() >= lim {
                            break;
                        }
                    }
                    clean.push(v);
                }
            }
            st.values = clean;
            drop(st);
            request_widget_redraw(&this.trigger);
        }
        Ok(slf)
    }

    pub fn set_value<'py>(
        slf: Bound<'py, Self>,
        values: Vec<String>,
    ) -> PyResult<Bound<'py, Self>> {
        Self::set_values(slf, values)
    }

    pub fn set_options<'py>(
        slf: Bound<'py, Self>,
        options: Vec<String>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            st.values.retain(|v| options.contains(v));
            st.options = options;
            st.rebuild_filtered();
            drop(st);
            request_widget_redraw(&this.trigger);
        }
        Ok(slf)
    }

    pub fn select_all<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            let max_n = st.max_selections.unwrap_or(st.options.len());
            st.values = st.options.iter().take(max_n).cloned().collect();
            drop(st);
            request_widget_redraw(&this.trigger);
        }
        Ok(slf)
    }

    pub fn clear<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().values.clear();
            request_widget_redraw(&this.trigger);
        }
        Ok(slf)
    }

    #[pyo3(signature = (placeholder=None))]
    pub fn placeholder<'py>(
        slf: Bound<'py, Self>,
        placeholder: Option<String>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.ph_i18n_slot.borrow_mut() = None;
            this.state.borrow_mut().placeholder_override = placeholder;
            request_widget_redraw(&this.trigger);
        }
        Ok(slf)
    }

    #[pyo3(signature = (key, **params))]
    pub fn i18n_placeholder<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        params: Option<&Bound<'py, PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let binding = I18nBinding::new(key, extract_i18n_kwargs(params));
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let st_rc = Rc::clone(&this.state);
            let trig_c = this.trigger.clone();
            bind_widget_i18n(
                this.lifecycle.window_id,
                &this.ph_i18n_slot,
                &this.ph_i18n_hook,
                binding,
                move |txt| {
                    st_rc.borrow_mut().placeholder_override = Some(txt);
                    request_widget_redraw(&trig_c);
                },
            )?;
        }
        Ok(slf)
    }

    pub fn open<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !this.state.borrow().disabled && !this.state.borrow().popup_open {
                open_multiselect_popup(
                    &this.state,
                    &this.trigger,
                    &this.popup_panel,
                    this.lifecycle.window_id,
                );
            }
        }
        Ok(slf)
    }

    pub fn close<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if this.state.borrow().popup_open {
                this.state.borrow_mut().popup_open = false;
                if let Some((ov, _, _)) = runtime::window_overlay_and_size(this.lifecycle.window_id)
                {
                    ov.dismiss_popup();
                }
                request_widget_redraw(&this.trigger);
            }
        }
        Ok(slf)
    }

    pub fn radius<'py>(slf: Bound<'py, Self>, radius: i32) -> PyResult<Bound<'py, Self>> {
        if radius < 0 {
            return Err(MfltkError::Layout(format!(
                "MultiSelect radius must be >= 0, got {radius}."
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
            if disabled && this.state.borrow().popup_open {
                this.state.borrow_mut().popup_open = false;
                if let Some((ov, _, _)) = runtime::window_overlay_and_size(this.lifecycle.window_id)
                {
                    ov.dismiss_popup();
                }
            }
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
                "MultiSelect.on_change expects a callable accepting an Event parameter."
                    .to_string(),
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
                MfltkError::Layout(format!("MultiSelect width must be > 0, got {width}.")).into(),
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
                MfltkError::Layout(format!("MultiSelect height must be > 0, got {height}.")).into(),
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
        let t = &self.trigger;
        Ok((t.x(), t.y(), t.w(), t.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.state.borrow().widget_id.clone())
    }
}
