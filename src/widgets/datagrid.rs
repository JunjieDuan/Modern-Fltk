use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::theme::ThemeTokens;
use crate::widgets::image::draw_tinted_icon;
use crate::widgets::menu::ContextMenu;
use crate::widgets::overlay::OverlayMenuItem;
use crate::widgets::{
    request_widget_redraw, set_constraints_col_span, set_constraints_flex, set_constraints_visible,
    set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::draw;
use fltk::enums::{
    Align, CallbackTrigger, Cursor, Event as FltkEvent, Font, FrameType, Key, Shortcut,
};
use fltk::prelude::*;
use fltk::table::{TableContext, TableRow, TableRowSelectFlag, TableRowSelectMode};
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

const HEADER_H: i32 = 36;
const ROW_H: i32 = 34;

fn style_datagrid_chrome(table: &mut TableRow, palette: &ThemeTokens) {
    table.set_frame(FrameType::NoBox);
    table.set_table_frame(FrameType::NoBox);
    table.set_color(palette.card.to_fltk());

    let mut vbar = table.scrollbar();
    vbar.set_frame(FrameType::FlatBox);
    vbar.set_color(palette.card.to_fltk());
    vbar.set_slider_frame(FrameType::RFlatBox);
    vbar.set_selection_color(palette.muted_foreground.to_fltk());

    let mut hbar = table.hscrollbar();
    hbar.set_frame(FrameType::FlatBox);
    hbar.set_color(palette.card.to_fltk());
    hbar.set_slider_frame(FrameType::RFlatBox);
    hbar.set_selection_color(palette.muted_foreground.to_fltk());
}

fn compare_cells(a: &str, b: &str) -> Ordering {
    if let (Ok(na), Ok(nb)) = (a.trim().parse::<f64>(), b.trim().parse::<f64>()) {
        na.partial_cmp(&nb).unwrap_or(Ordering::Equal)
    } else {
        a.cmp(b)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GridSelectionMode {
    None,
    Checkbox,
    Radio,
}

impl GridSelectionMode {
    fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "" | "none" | "single" | "row" => Ok(Self::None),
            "checkbox" | "multi" | "check" => Ok(Self::Checkbox),
            "radio" => Ok(Self::Radio),
            other => Err(MfltkError::Layout(format!(
                "Invalid DataGrid selection_mode '{other}': expected 'none', 'checkbox', or 'radio'."
            ))),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GridColKind {
    Selection,
    RowNumber,
    Data(usize),
}

#[derive(Clone)]
struct GridActionSpec {
    label: String,
    variant: String,
}

#[derive(Clone)]
struct ActiveTextEdit {
    vis_row: usize,
    col: usize,
    old_value: String,
}

#[derive(Clone)]
struct InlineCellEditor {
    group: fltk::group::Group,
    input: fltk::input::Input,
}

fn style_inline_editor_input(inp: &mut fltk::input::Input, pal: &ThemeTokens) {
    inp.set_frame(FrameType::FlatBox);
    inp.set_color(pal.input_bg.to_fltk());
    inp.set_text_color(pal.foreground.to_fltk());
    inp.set_cursor_color(pal.primary.to_fltk());
    inp.set_selection_color(pal.text_selection_bg().to_fltk());
    inp.set_text_font(Font::Helvetica);
    inp.set_text_size(13);
}

fn prev_utf8_boundary(s: &str, byte_pos: usize) -> usize {
    let mut p = byte_pos.min(s.len());
    if p == 0 {
        return 0;
    }
    p -= 1;
    while p > 0 && !s.is_char_boundary(p) {
        p -= 1;
    }
    p
}

fn next_utf8_boundary(s: &str, byte_pos: usize) -> usize {
    let mut p = byte_pos.min(s.len());
    if p >= s.len() {
        return s.len();
    }
    p += 1;
    while p < s.len() && !s.is_char_boundary(p) {
        p += 1;
    }
    p
}

enum GridBackingStore {
    Materialized(Vec<Vec<String>>),
    Virtual {
        total_rows: usize,
        provider: Py<PyAny>,
        overrides: HashMap<(usize, usize), String>,
    },
}

struct DataGridState {
    widget_id: String,
    headers: Vec<String>,
    store: GridBackingStore,
    row_order: Vec<usize>, // visual_row -> backing_row index (zero-copy 100k-row sorting!)
    editable_cols: HashSet<usize>,
    column_editors: HashMap<usize, Vec<String>>,
    column_badges: HashMap<usize, HashMap<String, String>>,
    column_actions: HashMap<usize, Vec<GridActionSpec>>,
    column_weights: Option<Vec<f32>>,
    user_col_widths: Option<Vec<i32>>,
    last_applied_col_widths: Vec<i32>,
    last_applied_table_w: i32,
    column_aligns: Vec<Align>,
    selection_mode: GridSelectionMode,
    checked_backing_rows: HashSet<usize>,
    show_row_numbers: bool,
    row_number_start: usize,
    row_number_header: String,
    striped: bool,
    hover_highlight: bool,
    row_h: i32,
    header_h: i32,
    hovered_row: Option<usize>,
    hovered_action: Option<(usize, usize, usize)>,
    sortable: bool,
    sort_col: Option<usize>,
    sort_asc: bool,
    selected_row: Option<usize>,
    active_edit: Option<ActiveTextEdit>,
    last_scroll_y: i32,
    context_menu: Option<ContextMenu>,
    on_select: Option<Py<PyAny>>,
    on_click: Option<Py<PyAny>>,
    on_double_click: Option<Py<PyAny>>,
    on_right_click: Option<Py<PyAny>>,
    on_check: Option<Py<PyAny>>,
    on_action: Option<Py<PyAny>>,
    on_cell_edit: Option<Py<PyAny>>,
}

impl DataGridState {
    fn prefix_col_count(&self) -> usize {
        usize::from(self.selection_mode != GridSelectionMode::None)
            + usize::from(self.show_row_numbers)
    }

    fn total_table_cols(&self) -> usize {
        self.prefix_col_count() + self.headers.len()
    }

    fn classify_table_col(&self, table_col: usize) -> GridColKind {
        let mut cursor = 0usize;
        if self.selection_mode != GridSelectionMode::None {
            if table_col == cursor {
                return GridColKind::Selection;
            }
            cursor += 1;
        }
        if self.show_row_numbers {
            if table_col == cursor {
                return GridColKind::RowNumber;
            }
            cursor += 1;
        }
        GridColKind::Data(table_col.saturating_sub(cursor))
    }

    fn data_col_to_table_col(&self, data_col: usize) -> usize {
        self.prefix_col_count() + data_col
    }

    fn is_vis_row_checked(&self, vis_row: usize) -> bool {
        let br = self.resolve_backing_row(vis_row);
        self.checked_backing_rows.contains(&br)
    }

    fn set_vis_row_checked(&mut self, vis_row: usize, checked: bool) {
        if vis_row >= self.row_count() {
            return;
        }
        let br = self.resolve_backing_row(vis_row);
        if checked {
            self.checked_backing_rows.insert(br);
        } else {
            self.checked_backing_rows.remove(&br);
        }
    }

    fn checked_visual_rows(&self) -> Vec<usize> {
        let n = self.row_count();
        let mut out = Vec::new();
        for vr in 0..n {
            if self.is_vis_row_checked(vr) {
                out.push(vr);
            }
        }
        out
    }

    fn row_count(&self) -> usize {
        match &self.store {
            GridBackingStore::Materialized(rows) => rows.len(),
            GridBackingStore::Virtual { total_rows, .. } => *total_rows,
        }
    }

    fn resolve_backing_row(&self, vis_row: usize) -> usize {
        self.row_order.get(vis_row).copied().unwrap_or(vis_row)
    }

    fn get_cell(&self, vis_row: usize, col: usize) -> String {
        let backing_r = self.resolve_backing_row(vis_row);
        match &self.store {
            GridBackingStore::Materialized(rows) => rows
                .get(backing_r)
                .and_then(|r| r.get(col))
                .cloned()
                .unwrap_or_default(),
            GridBackingStore::Virtual {
                total_rows,
                provider,
                overrides,
            } => {
                if backing_r >= *total_rows {
                    return String::new();
                }
                if let Some(ov) = overrides.get(&(backing_r, col)) {
                    return ov.clone();
                }
                Python::with_gil(|py| match provider.bind(py).call1((backing_r, col)) {
                    Ok(val) => val
                        .extract::<String>()
                        .unwrap_or_else(|_| val.to_string()),
                    Err(err) => {
                        err.print(py);
                        String::new()
                    }
                })
            }
        }
    }

    fn get_visual_row_vec(&self, vis_row: usize) -> Vec<String> {
        let ncols = self.headers.len();
        (0..ncols).map(|c| self.get_cell(vis_row, c)).collect()
    }

    fn set_cell_value(&mut self, vis_row: usize, col: usize, new_val: String) -> Option<String> {
        if vis_row >= self.row_count() || col >= self.headers.len() {
            return None;
        }
        let old = self.get_cell(vis_row, col);
        let backing_r = self.resolve_backing_row(vis_row);
        match &mut self.store {
            GridBackingStore::Materialized(rows) => {
                if let Some(r_vec) = rows.get_mut(backing_r) {
                    while r_vec.len() <= col {
                        r_vec.push(String::new());
                    }
                    r_vec[col] = new_val;
                }
            }
            GridBackingStore::Virtual { overrides, .. } => {
                overrides.insert((backing_r, col), new_val);
            }
        }
        Some(old)
    }

    fn sort_by_column(&mut self, col: usize, ascending: bool) {
        if let GridBackingStore::Materialized(ref rows) = self.store {
            if self.row_order.len() != rows.len() {
                self.row_order = (0..rows.len()).collect();
            }
            self.row_order.sort_by(|&ia, &ib| {
                let sa = rows
                    .get(ia)
                    .and_then(|r| r.get(col))
                    .map_or("", String::as_str);
                let sb = rows
                    .get(ib)
                    .and_then(|r| r.get(col))
                    .map_or("", String::as_str);
                let ord = compare_cells(sa, sb);
                if ascending {
                    ord
                } else {
                    ord.reverse()
                }
            });
        }
        self.sort_col = Some(col);
        self.sort_asc = ascending;
        self.selected_row = None;
    }
}

struct GridColumnPlan {
    total_cols: usize,
    has_sel: bool,
    has_row_num: bool,
    num_data: usize,
    weights: Option<Vec<f32>>,
    user_widths: Option<Vec<i32>>,
    last_table_w: i32,
}

fn capture_user_resized_columns(tbl: &TableRow, state: &Rc<RefCell<DataGridState>>) {
    let Ok(mut st) = state.try_borrow_mut() else {
        return;
    };
    let expected_total = st.total_table_cols();
    let num_data = st.headers.len();
    if tbl.was_deleted()
        || tbl.cols() != expected_total as i32
        || st.last_applied_col_widths.len() != num_data
        || num_data == 0
    {
        return;
    }
    let prefix = st.prefix_col_count() as i32;
    let mut live = Vec::with_capacity(num_data);
    for c in 0..num_data {
        live.push(tbl.col_width(prefix + (c as i32)).max(36));
    }
    if live != st.last_applied_col_widths {
        st.last_applied_col_widths = live.clone();
        st.user_col_widths = Some(live);
    }
}

fn distribute_grid_columns_from_state(tbl: &mut TableRow, total_w: i32, state: &Rc<RefCell<DataGridState>>) {
    let plan = {
        let st = state.borrow();
        GridColumnPlan {
            total_cols: st.total_table_cols(),
            has_sel: st.selection_mode != GridSelectionMode::None,
            has_row_num: st.show_row_numbers,
            num_data: st.headers.len(),
            weights: st.column_weights.clone(),
            user_widths: st.user_col_widths.clone(),
            last_table_w: st.last_applied_table_w,
        }
    };
    if plan.total_cols == 0 {
        return;
    }
    if tbl.cols() != plan.total_cols as i32 {
        tbl.set_cols(plan.total_cols as i32);
    }

    let mut prefix_w = 0i32;
    let mut col_cursor = 0i32;
    if plan.has_sel {
        tbl.set_col_width(col_cursor, 40);
        prefix_w += 40;
        col_cursor += 1;
    }
    if plan.show_row_num_flag() {
        tbl.set_col_width(col_cursor, 52);
        prefix_w += 52;
        col_cursor += 1;
    }

    let num_data = plan.num_data;
    if num_data == 0 {
        return;
    }
    let avail = (total_w - 14 - prefix_w).max((num_data as i32) * 52);
    let mut applied = Vec::with_capacity(num_data);

    if let Some(uws) = plan.user_widths.filter(|v| v.len() == num_data) {
        let user_sum: i32 = uws.iter().map(|&v| v.max(36)).sum();
        let old_avail = (plan.last_table_w - 14 - prefix_w).max((num_data as i32) * 52);
        let same_width = (total_w - plan.last_table_w).abs() <= 2;
        let intentional_overflow = user_sum > old_avail + 8;
        if same_width || intentional_overflow || user_sum <= 0 {
            for (c, &w_px) in uws.iter().enumerate() {
                let cw = w_px.max(36);
                tbl.set_col_width(col_cursor + (c as i32), cw);
                applied.push(cw);
            }
        } else {
            let mut used = 0i32;
            for (c, &w_px) in uws.iter().enumerate() {
                let cw = if c + 1 == num_data {
                    (avail - used).max(40)
                } else {
                    let scaled = ((avail as f64) * (f64::from(w_px.max(36)) / f64::from(user_sum)))
                        .round() as i32;
                    let clamped = scaled.max(40);
                    used += clamped;
                    clamped
                };
                tbl.set_col_width(col_cursor + (c as i32), cw);
                applied.push(cw);
            }
        }
        if let Ok(mut st) = state.try_borrow_mut() {
            st.user_col_widths = Some(applied.clone());
            st.last_applied_col_widths = applied;
            st.last_applied_table_w = total_w;
        }
        return;
    }

    if let Some(ws) = plan.weights.as_deref().filter(|w| w.len() == num_data) {
        let sum_w: f32 = ws.iter().map(|v| v.max(0.01)).sum();
        let mut used = 0i32;
        for (c, w_val) in ws.iter().enumerate() {
            let cw = if c + 1 == num_data {
                (avail - used).max(52)
            } else {
                let piece = ((avail as f32) * (w_val.max(0.01) / sum_w)).round() as i32;
                let clamped = piece.max(52);
                used += clamped;
                clamped
            };
            tbl.set_col_width(col_cursor + (c as i32), cw);
            applied.push(cw);
        }
    } else {
        let each = avail / (num_data as i32);
        for c in 0..num_data {
            let cw = if c + 1 == num_data {
                (avail - each * (c as i32)).max(52)
            } else {
                each.max(52)
            };
            tbl.set_col_width(col_cursor + (c as i32), cw);
            applied.push(cw);
        }
    }
    if let Ok(mut st) = state.try_borrow_mut() {
        st.last_applied_col_widths = applied;
        st.last_applied_table_w = total_w;
    }
}

impl GridColumnPlan {
    fn show_row_num_flag(&self) -> bool {
        self.has_row_num
    }
}

fn layout_cell_action_rects(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    align: Align,
    actions: &[GridActionSpec],
) -> Vec<(i32, i32, i32, i32)> {
    if actions.is_empty() {
        return Vec::new();
    }
    let font = crate::widgets::text::FontWeight::Medium.to_fltk_font();
    draw::set_font(font, 12);
    let bh = 24.min((h - 6).max(18));
    let by = y + (h - bh) / 2;
    let gap = 6i32;
    let mut widths = Vec::with_capacity(actions.len());
    let mut total_w = 0i32;
    for (idx, act) in actions.iter().enumerate() {
        let (tw, _) = draw::measure(&act.label, false);
        let bw = (tw + 18).max(40);
        widths.push(bw);
        total_w += bw;
        if idx + 1 < actions.len() {
            total_w += gap;
        }
    }
    let mut cur_x = if align == Align::Center {
        x + (w - total_w) / 2
    } else if align == Align::Right {
        x + w - total_w - 10
    } else {
        x + 10
    };
    cur_x = cur_x.max(x + 4);
    let mut out = Vec::with_capacity(actions.len());
    for bw in widths {
        out.push((cur_x, by, bw, bh));
        cur_x += bw + gap;
    }
    out
}

fn resolve_badge_colors(
    variant: &str,
    pal: &ThemeTokens,
) -> (crate::theme::RgbColor, crate::theme::RgbColor, Option<crate::theme::RgbColor>) {
    match variant.trim().to_ascii_lowercase().as_str() {
        "success" => (
            pal.success.blend(pal.card, 48),
            pal.success,
            Some(pal.success.blend(pal.border, 110)),
        ),
        "warning" => (
            pal.warning.blend(pal.card, 48),
            pal.warning,
            Some(pal.warning.blend(pal.border, 110)),
        ),
        "danger" | "error" => (
            pal.danger.blend(pal.card, 48),
            pal.danger,
            Some(pal.danger.blend(pal.border, 110)),
        ),
        "primary" | "info" => (
            pal.primary.blend(pal.card, 48),
            pal.primary,
            Some(pal.primary.blend(pal.border, 110)),
        ),
        "outline" => (pal.card, pal.muted_foreground, Some(pal.border)),
        _ => (pal.secondary, pal.secondary_foreground, Some(pal.border)),
    }
}

fn resolve_action_button_colors(
    variant: &str,
    hovered: bool,
    pal: &ThemeTokens,
) -> (crate::theme::RgbColor, crate::theme::RgbColor, Option<crate::theme::RgbColor>) {
    match variant.trim().to_ascii_lowercase().as_str() {
        "primary" => (
            if hovered { pal.primary_hover } else { pal.primary },
            pal.primary_foreground,
            None,
        ),
        "danger" | "error" => {
            let base = pal.danger.blend(pal.card, if hovered { 88 } else { 44 });
            (base, pal.danger, Some(pal.danger.blend(pal.border, 128)))
        }
        "ghost" => (
            if hovered { pal.secondary } else { pal.card },
            if hovered { pal.foreground } else { pal.muted_foreground },
            if hovered { Some(pal.border) } else { None },
        ),
        "outline" => (
            if hovered { pal.secondary } else { pal.card },
            pal.foreground,
            Some(pal.border),
        ),
        _ => (
            if hovered {
                pal.secondary_hover
            } else {
                pal.secondary
            },
            pal.secondary_foreground,
            Some(pal.border),
        ),
    }
}

fn commit_and_hide_editor(
    state: &Rc<RefCell<DataGridState>>,
    editor: &mut InlineCellEditor,
    table: &mut TableRow,
    apply_change: bool,
) {
    let live_draft = if !editor.input.was_deleted() {
        editor.input.value()
    } else {
        String::new()
    };
    let commit_payload = {
        let Ok(mut st) = state.try_borrow_mut() else {
            return;
        };
        let Some(edit) = st.active_edit.take() else {
            return;
        };
        if apply_change && live_draft != edit.old_value {
            let _ = st.set_cell_value(edit.vis_row, edit.col, live_draft.clone());
            Python::with_gil(|py| {
                Some((
                    edit.vis_row,
                    edit.col,
                    edit.old_value,
                    live_draft,
                    st.on_cell_edit.as_ref().map(|c| c.clone_ref(py)),
                    st.widget_id.clone(),
                ))
            })
        } else {
            None
        }
    };

    if !editor.group.was_deleted() {
        editor.group.hide();
    }
    if !table.was_deleted() {
        request_widget_redraw(&table.as_base_widget());
    }

    if let Some((vr, col, old_v, new_v, Some(cb), wid)) = commit_payload {
        let mut ev = Event::new(wid, "cell_edit", None, None).with_index(Some(vr));
        ev.payload = crate::event::EventPayload::Row(vec![
            vr.to_string(),
            col.to_string(),
            old_v,
            new_v,
        ]);
        runtime::dispatch_event(&cb, ev);
    }
}

fn compute_cell_rect_fallback(
    tbl: &TableRow,
    vis_row: usize,
    table_col: usize,
    row_h: i32,
) -> Option<(i32, i32, i32, i32)> {
    if let Some(r) = tbl.find_cell(TableContext::Cell, vis_row as i32, table_col as i32) {
        if r.2 > 4 && r.3 > 4 {
            return Some(r);
        }
    }
    let ncols = tbl.cols() as usize;
    if table_col >= ncols || vis_row >= (tbl.rows() as usize) {
        return None;
    }
    let mut cx = tbl.x() - (tbl.hscrollbar().value() as i32);
    for c in 0..table_col {
        cx += tbl.col_width(c as i32);
    }
    let cw = tbl.col_width(table_col as i32);
    let hdr_h = if tbl.col_header() {
        tbl.col_header_height()
    } else {
        0
    };
    let rh = row_h.max(18);
    let cy = tbl.y() + hdr_h + (vis_row as i32) * rh - (tbl.scrollbar().value() as i32);
    if cy + rh <= tbl.y() + hdr_h || cy >= tbl.y() + tbl.h() {
        return None;
    }
    Some((cx, cy, cw, rh))
}

fn begin_cell_edit(
    state: &Rc<RefCell<DataGridState>>,
    editor: &mut InlineCellEditor,
    table: &mut TableRow,
    win_id: u64,
    vis_row: usize,
    col: usize,
) -> bool {
    commit_and_hide_editor(state, editor, table, true);

    let (is_editable, cur_val, enum_opts, table_col, row_h) = {
        let st = state.borrow();
        if vis_row >= st.row_count() || col >= st.headers.len() || !st.editable_cols.contains(&col) {
            return false;
        }
        (
            true,
            st.get_cell(vis_row, col),
            st.column_editors.get(&col).cloned(),
            st.data_col_to_table_col(col),
            st.row_h,
        )
    };
    if !is_editable {
        return false;
    }
    let Some((cx, cy, cw, ch)) = compute_cell_rect_fallback(table, vis_row, table_col, row_h) else {
        return false;
    };

    // Case 1: Enum dropdown editor via WindowOverlayHost popup layer!
    if let Some(options) = enum_opts {
        if options.is_empty() {
            return false;
        }
        let Some((ov, win_w, win_h)) = runtime::window_overlay_and_size(win_id) else {
            return false;
        };
        let init_sel = options.iter().position(|o| o == &cur_val);
        let items: Vec<OverlayMenuItem> = options
            .iter()
            .enumerate()
            .map(|(i, lbl)| OverlayMenuItem {
                label: lbl.clone(),
                icon: None,
                shortcut_hint: None,
                checked: Some(i) == init_sel,
                disabled: false,
                divider_after: false,
            })
            .collect();

        let st_pick = Rc::clone(state);
        let tbl_pick = table.clone();
        let opts_clone = options;
        ov.open_menu(
            cx,
            cy,
            cw,
            ch,
            win_w,
            win_h,
            items,
            init_sel,
            Rc::new(move |picked_idx| {
                let Some(chosen) = opts_clone.get(picked_idx).cloned() else {
                    return;
                };
                let cb_info = {
                    let mut st = st_pick.borrow_mut();
                    let old_v = st.get_cell(vis_row, col);
                    if old_v == chosen {
                        None
                    } else {
                        let _ = st.set_cell_value(vis_row, col, chosen.clone());
                        Python::with_gil(|py| {
                            Some((
                                old_v,
                                chosen,
                                st.on_cell_edit.as_ref().map(|c| c.clone_ref(py)),
                                st.widget_id.clone(),
                            ))
                        })
                    }
                };
                if !tbl_pick.was_deleted() {
                    request_widget_redraw(&tbl_pick.as_base_widget());
                }
                if let Some((old_v, new_v, Some(cb), wid)) = cb_info {
                    let mut ev = Event::new(wid, "cell_edit", None, None).with_index(Some(vis_row));
                    ev.payload = crate::event::EventPayload::Row(vec![
                        vis_row.to_string(),
                        col.to_string(),
                        old_v,
                        new_v,
                    ]);
                    runtime::dispatch_event(&cb, ev);
                }
            }),
            None,
        );
        return true;
    }

    // Case 2: Single reusable native `Fl_Input` inline text editor (full IME + cursor + clipboard)!
    {
        let mut st = state.borrow_mut();
        st.active_edit = Some(ActiveTextEdit {
            vis_row,
            col,
            old_value: cur_val.clone(),
        });
    }
    let gx = cx + 2;
    let gy = cy + 2;
    let gw = (cw - 4).max(24);
    let gh = (ch - 4).max(20);
    editor.group.resize(gx, gy, gw, gh);
    editor
        .input
        .resize(gx + 6, gy + 2, (gw - 12).max(12), (gh - 4).max(14));
    editor.input.set_value(&cur_val);
    let _ = editor.input.set_position(cur_val.len() as i32);
    let _ = editor.input.set_mark(0);
    editor.group.show();
    editor.input.show();
    let _ = editor.input.take_focus();
    request_widget_redraw(&editor.group.as_base_widget());
    true
}

fn format_datagrid_selection_tsv(st: &DataGridState, include_headers: bool) -> String {
    let n = st.row_count();
    let mut target_rows: Vec<usize> = Vec::new();
    if st.selection_mode == GridSelectionMode::Checkbox {
        for vr in 0..n {
            if st.is_vis_row_checked(vr) {
                target_rows.push(vr);
            }
        }
    }
    if target_rows.is_empty() {
        if let Some(vr) = st.selected_row {
            if vr < n {
                target_rows.push(vr);
            }
        }
    }
    if target_rows.is_empty() {
        return String::new();
    }
    let mut lines: Vec<String> = Vec::with_capacity(target_rows.len() + usize::from(include_headers));
    if include_headers && !st.headers.is_empty() {
        lines.push(st.headers.join("\t"));
    }
    for vr in target_rows {
        let row_vec = st.get_visual_row_vec(vr);
        lines.push(row_vec.join("\t"));
    }
    lines.join("\n")
}

/// High-capacity virtualized & inline-editable data grid (`100,000+` rows at 60fps via indirect
/// index sorting + viewport-only cell rendering + single reusable native IME-capable cell editor).
#[pyclass(module = "modernfltk", unsendable)]
pub struct DataGrid {
    outer_group: fltk::group::Group,
    table: TableRow,
    editor: InlineCellEditor,
    state: Rc<RefCell<DataGridState>>,
    constraints: Rc<RefCell<LayoutConstraints>>,
    parent: ContainerFrame,
    lifecycle: Rc<WindowLifecycle>,
    i18n_header_keys: Rc<RefCell<Option<Vec<String>>>>,
    i18n_hook: Cell<bool>,
}

impl DataGrid {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        self.lifecycle.ensure_open(&self.state.borrow().widget_id)?;
        if self.outer_group.was_deleted() || self.table.was_deleted() {
            return Err(MfltkError::Lifecycle(
                "Underlying DataGrid widget was already deleted.".to_string(),
            ));
        }
        Ok(())
    }
}

#[pymethods]
impl DataGrid {
    #[new]
    #[pyo3(signature = (headers, rows=None, editable_columns=None, sortable=true, selection_mode="none", row_numbers=false))]
    pub fn new(
        headers: Vec<String>,
        rows: Option<Vec<Vec<String>>>,
        editable_columns: Option<Vec<usize>>,
        sortable: bool,
        selection_mode: &str,
        row_numbers: bool,
    ) -> PyResult<Self> {
        let parent = runtime::require_active_container("DataGrid")?;
        if headers.is_empty() {
            return Err(MfltkError::Layout(
                "DataGrid requires at least one column header.".to_string(),
            )
            .into());
        }
        let sel_mode = GridSelectionMode::parse(selection_mode)?;

        let num_cols = headers.len();
        let mut edit_set = HashSet::new();
        if let Some(cols) = editable_columns {
            for c in cols {
                if c >= num_cols {
                    return Err(MfltkError::Layout(format!(
                        "editable_columns index {c} is out of bounds for {num_cols} columns."
                    ))
                    .into());
                }
                edit_set.insert(c);
            }
        }

        let (_id, widget_id) = runtime::next_entity_id("datagrid")?;
        let lifecycle = parent.lifecycle();
        let palette = runtime::current_theme()?;
        let data_rows = rows.unwrap_or_default();
        let row_len = data_rows.len();

        let iw = 420;
        let ih = 240;
        let mut outer_group = fltk::group::Group::new(0, 0, iw, ih, None);
        outer_group.set_frame(FrameType::NoBox);
        outer_group.make_resizable(false);

        let state = Rc::new(RefCell::new(DataGridState {
            widget_id,
            column_aligns: vec![Align::Left; num_cols],
            headers,
            store: GridBackingStore::Materialized(data_rows),
            row_order: (0..row_len).collect(),
            editable_cols: edit_set,
            column_editors: HashMap::new(),
            column_badges: HashMap::new(),
            column_actions: HashMap::new(),
            column_weights: None,
            user_col_widths: None,
            last_applied_col_widths: Vec::new(),
            last_applied_table_w: iw,
            selection_mode: sel_mode,
            checked_backing_rows: HashSet::new(),
            show_row_numbers: row_numbers,
            row_number_start: 1,
            row_number_header: "#".to_string(),
            striped: true,
            hover_highlight: true,
            row_h: ROW_H,
            header_h: HEADER_H,
            hovered_row: None,
            hovered_action: None,
            sortable,
            sort_col: None,
            sort_asc: true,
            selected_row: None,
            active_edit: None,
            last_scroll_y: 0,
            context_menu: None,
            on_select: None,
            on_click: None,
            on_double_click: None,
            on_right_click: None,
            on_check: None,
            on_action: None,
            on_cell_edit: None,
        }));

        let mut table = TableRow::new(0, 0, iw, ih, None);
        table.super_handle_first(false);
        style_datagrid_chrome(&mut table, &palette);
        table.set_trigger(CallbackTrigger::Release | CallbackTrigger::Changed);
        table.set_type(TableRowSelectMode::Single);
        table.set_cols(state.borrow().total_table_cols() as i32);
        table.set_col_header(true);
        table.set_col_header_height(HEADER_H);
        table.set_col_resize(true);
        table.set_row_header(false);
        table.set_row_height_all(ROW_H);
        table.set_rows(row_len as i32);
        distribute_grid_columns_from_state(&mut table, iw, &state);
        table.end();

        let mut ed_group = fltk::group::Group::new(0, 0, 80, 28, None);
        ed_group.set_frame(FrameType::NoBox);
        ed_group.super_draw(false);
        ed_group.make_resizable(false);
        let mut ed_input = fltk::input::Input::new(6, 2, 68, 24, None);
        ed_input.super_handle_first(false);
        style_inline_editor_input(&mut ed_input, &palette);
        ed_group.end();
        ed_group.hide();
        let mut editor = InlineCellEditor {
            group: ed_group,
            input: ed_input,
        };

        outer_group.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        // Post-draw hook on TableRow: paint arrowless capsule scrollbars & auto-commit if scrolled!
        let st_tbl_post = Rc::clone(&state);
        let mut ed_for_scroll = editor.clone();
        table.draw(move |t| {
            let pal = runtime::current_theme_unchecked();
            capture_user_resized_columns(t, &st_tbl_post);
            let vbar = t.scrollbar();
            let hbar = t.hscrollbar();
            let cur_sy = vbar.value() as i32;
            let scrolled_while_editing = {
                let mut st = st_tbl_post.borrow_mut();
                let diff = st.last_scroll_y != cur_sy && st.active_edit.is_some();
                st.last_scroll_y = cur_sy;
                diff
            };
            if scrolled_while_editing {
                commit_and_hide_editor(&st_tbl_post, &mut ed_for_scroll, t, true);
            }
            primitives::paint_capsule_scrollbar_pair(
                &vbar,
                &hbar,
                pal.card,
                pal.border,
                pal.muted_foreground,
            );
            if t.w() > 2 && t.h() > 2 {
                draw::draw_rect_with_color(t.x(), t.y(), t.w(), t.h(), pal.border.to_fltk());
            }
        });

        let st_draw_cell = Rc::clone(&state);
        table.draw_cell(move |t, ctx, row, col, x, y, w, h| match ctx {
            TableContext::StartPage => {
                draw::set_font(Font::Helvetica, 13);
            }
            TableContext::ColHeader => {
                let pal = runtime::current_theme_unchecked();
                draw::push_clip(x, y, w, h);
                primitives::set_ambient_surface(pal.muted);
                draw::draw_rect_fill(x, y, w, h, pal.muted.to_fltk());
                draw::draw_rect_fill(x, y + h - 1, w, 1, pal.border.to_fltk());
                draw::draw_rect_fill(x + w - 1, y, 1, h, pal.border.to_fltk());

                let kind = st_draw_cell.borrow().classify_table_col(col as usize);
                match kind {
                    GridColKind::Selection => {
                        let (sel_mode, total_n, checked_n) = {
                            let st = st_draw_cell.borrow();
                            let rc = st.row_count();
                            let cn = (0..rc).filter(|&vr| st.is_vis_row_checked(vr)).count();
                            (st.selection_mode, rc, cn)
                        };
                        if sel_mode == GridSelectionMode::Checkbox {
                            let bsz = 16;
                            let bx = x + (w - bsz) / 2;
                            let by = y + (h - bsz) / 2;
                            if total_n > 0 && checked_n == total_n {
                                primitives::draw_rounded_box(bx, by, bsz, bsz, 4, pal.primary, None);
                                primitives::draw_checkmark(bx, by, bsz, pal.primary_foreground);
                            } else if checked_n > 0 {
                                primitives::draw_rounded_box(bx, by, bsz, bsz, 4, pal.primary, None);
                                draw::draw_rect_fill(
                                    bx + 4,
                                    by + bsz / 2 - 1,
                                    bsz - 8,
                                    2,
                                    pal.primary_foreground.to_fltk(),
                                );
                            } else {
                                primitives::draw_rounded_box(
                                    bx,
                                    by,
                                    bsz,
                                    bsz,
                                    4,
                                    pal.card,
                                    Some(pal.border),
                                );
                            }
                        }
                    }
                    GridColKind::RowNumber => {
                        let hdr = st_draw_cell.borrow().row_number_header.clone();
                        draw::set_font(Font::HelveticaBold, 12);
                        draw::set_draw_color(pal.muted_foreground.to_fltk());
                        draw::draw_text2(&hdr, x + 4, y, (w - 8).max(0), h, Align::Center | Align::Inside);
                    }
                    GridColKind::Data(c) => {
                        let (hdr, align, sort_dir, is_edit_col) = {
                            let st = st_draw_cell.borrow();
                            let base = st.headers.get(c).cloned().unwrap_or_default();
                            let al = st.column_aligns.get(c).copied().unwrap_or(Align::Left);
                            let sd = if st.sort_col == Some(c) {
                                Some(st.sort_asc)
                            } else {
                                None
                            };
                            (base, al, sd, st.editable_cols.contains(&c))
                        };

                        let right_icons = (if sort_dir.is_some() { 18 } else { 0 })
                            + (if is_edit_col { 16 } else { 0 });
                        draw::set_font(Font::HelveticaBold, 13);
                        draw::set_draw_color(pal.muted_foreground.to_fltk());
                        draw::draw_text2(
                            &hdr,
                            x + 12,
                            y,
                            (w - 24 - right_icons).max(0),
                            h,
                            align | Align::Inside,
                        );
                        if is_edit_col && w > 48 {
                            let ix = x + w - 16 - if sort_dir.is_some() { 16 } else { 4 };
                            draw_tinted_icon("edit", ix, y + (h - 12) / 2, 12, pal.muted_foreground);
                        }
                        if let Some(asc) = sort_dir {
                            primitives::draw_sort_arrow(x + w - 12, y + h / 2, asc, pal.foreground);
                        }
                    }
                }
                draw::pop_clip();
            }
            TableContext::Cell => {
                let pal = runtime::current_theme_unchecked();
                let vr = row as usize;
                let (kind, is_checked, is_hov_row, striped, sel_mode, row_num_start, hov_act) = {
                    let st = st_draw_cell.borrow();
                    (
                        st.classify_table_col(col as usize),
                        st.is_vis_row_checked(vr),
                        st.hover_highlight && st.hovered_row == Some(vr),
                        st.striped,
                        st.selection_mode,
                        st.row_number_start,
                        st.hovered_action,
                    )
                };
                let is_sel = t.row_selected(row)
                    || (sel_mode == GridSelectionMode::Checkbox && is_checked);
                let sel_accent = pal.text_selection_bg();
                let alt_stripe = striped && (row % 2) == 1;
                let bg = if is_sel {
                    sel_accent.blend(pal.secondary, 26)
                } else if is_hov_row {
                    pal.secondary.blend(pal.card, 128)
                } else if alt_stripe {
                    pal.card.blend(pal.muted, 52)
                } else {
                    pal.card
                };
                draw::push_clip(x, y, w, h);
                primitives::set_ambient_surface(bg);
                draw::draw_rect_fill(x, y, w, h, bg.to_fltk());
                draw::draw_rect_fill(x, y + h - 1, w, 1, pal.border.to_fltk());
                if is_sel && col == 0 {
                    draw::draw_rect_fill(x, y + 2, 3, (h - 4).max(4), sel_accent.to_fltk());
                }

                match kind {
                    GridColKind::Selection => {
                        let bsz = 16;
                        let bx = x + (w - bsz) / 2;
                        let by = y + (h - bsz) / 2;
                        if sel_mode == GridSelectionMode::Checkbox {
                            if is_checked {
                                primitives::draw_rounded_box(bx, by, bsz, bsz, 4, pal.primary, None);
                                primitives::draw_checkmark(bx, by, bsz, pal.primary_foreground);
                            } else {
                                primitives::draw_rounded_box(
                                    bx,
                                    by,
                                    bsz,
                                    bsz,
                                    4,
                                    pal.input_bg,
                                    Some(pal.muted_foreground.blend(pal.border, 70)),
                                );
                            }
                        } else if sel_mode == GridSelectionMode::Radio {
                            let radio_sel = t.row_selected(row);
                            if radio_sel {
                                primitives::draw_circle_disc(
                                    bx,
                                    by,
                                    bsz,
                                    pal.card,
                                    Some((pal.primary, 2)),
                                );
                                primitives::set_ambient_surface(pal.card);
                                primitives::draw_circle_disc(bx + 4, by + 4, bsz - 8, pal.primary, None);
                            } else {
                                primitives::draw_circle_disc(
                                    bx,
                                    by,
                                    bsz,
                                    pal.input_bg,
                                    Some((pal.muted_foreground.blend(pal.border, 62), 1)),
                                );
                            }
                        }
                    }
                    GridColKind::RowNumber => {
                        let num_txt = format!("{}", row_num_start + vr);
                        draw::set_font(Font::Helvetica, 12);
                        draw::set_draw_color(pal.muted_foreground.to_fltk());
                        draw::draw_text2(
                            &num_txt,
                            x + 4,
                            y,
                            (w - 8).max(0),
                            h,
                            Align::Center | Align::Inside,
                        );
                    }
                    GridColKind::Data(c) => {
                        let (txt, align, has_enum, badge_var, actions_opt) = {
                            let st = st_draw_cell.borrow();
                            let cell_txt = st.get_cell(vr, c);
                            let bv = st.column_badges.get(&c).and_then(|m| {
                                m.get(&cell_txt)
                                    .or_else(|| m.get("*"))
                                    .cloned()
                            });
                            let acts = st.column_actions.get(&c).cloned();
                            (
                                cell_txt,
                                st.column_aligns.get(c).copied().unwrap_or(Align::Left),
                                st.column_editors.contains_key(&c),
                                bv,
                                acts,
                            )
                        };

                        if let Some(actions) = actions_opt {
                            let rects = layout_cell_action_rects(x, y, w, h, align, &actions);
                            let btn_font = crate::widgets::text::FontWeight::Medium.to_fltk_font();
                            for (ai, (act, (bx, by, bw, bh))) in
                                actions.iter().zip(rects).enumerate()
                            {
                                let is_btn_hov = hov_act == Some((vr, c, ai));
                                let (bfill, bfg, bborder) =
                                    resolve_action_button_colors(&act.variant, is_btn_hov, &pal);
                                primitives::draw_rounded_box(bx, by, bw, bh, 5, bfill, bborder);
                                primitives::draw_label_text(
                                    &act.label,
                                    bx + 2,
                                    by,
                                    (bw - 4).max(4),
                                    bh,
                                    btn_font,
                                    12,
                                    bfg,
                                    Align::Center | Align::Inside,
                                );
                            }
                        } else if let Some(b_variant) = badge_var {
                            let med_font = crate::widgets::text::FontWeight::Medium.to_fltk_font();
                            draw::set_font(med_font, 12);
                            let (tw, _) = draw::measure(&txt, false);
                            let pw = (tw + 18).clamp(36, (w - 12).max(36));
                            let ph = 22.min((h - 6).max(16));
                            let px = if align == Align::Center {
                                x + (w - pw) / 2
                            } else if align == Align::Right {
                                x + w - pw - 12
                            } else {
                                x + 12
                            };
                            let py = y + (h - ph) / 2;
                            let (bfill, bfg, bborder) = resolve_badge_colors(&b_variant, &pal);
                            primitives::draw_rounded_box(px, py, pw, ph, ph / 2, bfill, bborder);
                            primitives::draw_label_text(
                                &txt,
                                px + 4,
                                py,
                                (pw - 8).max(4),
                                ph,
                                med_font,
                                12,
                                bfg,
                                Align::Center | Align::Inside,
                            );
                        } else {
                            let chevron_pad = if has_enum { 18 } else { 0 };
                            draw::set_font(
                                if is_sel {
                                    Font::HelveticaBold
                                } else {
                                    Font::Helvetica
                                },
                                13,
                            );
                            draw::set_draw_color(pal.foreground.to_fltk());
                            draw::draw_text2(
                                &txt,
                                x + 12,
                                y,
                                (w - 24 - chevron_pad).max(0),
                                h,
                                align | Align::Inside,
                            );
                            if has_enum && w > 40 {
                                draw_tinted_icon(
                                    "chevron-down",
                                    x + w - 20,
                                    y + (h - 12) / 2,
                                    12,
                                    pal.muted_foreground,
                                );
                            }
                        }
                    }
                }
                draw::pop_clip();
            }
            _ => {}
        });

        let win_id = lifecycle.window_id;

        // Floating single-instance native `Fl_Input` inline text editor draw & handle (IME + selection + Tab!)
        let st_ed_draw = Rc::clone(&state);
        let ed_inp_for_draw = editor.input.clone();
        editor.group.draw(move |ed_grp| {
            let is_active = st_ed_draw
                .try_borrow()
                .map(|st| st.active_edit.is_some())
                .unwrap_or(false);
            if !is_active {
                return;
            }
            let pal = runtime::current_theme_unchecked();
            let (ex, ey, ew, eh) = (ed_grp.x(), ed_grp.y(), ed_grp.w(), ed_grp.h());
            let r = pal.radius_small.min(5);
            primitives::set_ambient_surface(pal.card);
            primitives::draw_rounded_box(ex, ey, ew, eh, r, pal.input_bg, Some(pal.focus_ring));
            primitives::draw_focus_ring_with_fill(
                ex,
                ey,
                ew,
                eh,
                r,
                pal.focus_ring,
                pal.input_bg,
            );
            let mut child_w = ed_inp_for_draw.as_base_widget();
            if !child_w.was_deleted() {
                ed_grp.draw_child(&mut child_w);
            }
        });

        let st_ed_handle = Rc::clone(&state);
        let mut tbl_for_ed = table.clone();
        let mut ed_clone_for_inp = editor.clone();
        editor.input.handle(move |inp, ev| match ev {
            FltkEvent::Focus => {
                request_widget_redraw(&ed_clone_for_inp.group.as_base_widget());
                false
            }
            FltkEvent::Unfocus => {
                commit_and_hide_editor(&st_ed_handle, &mut ed_clone_for_inp, &mut tbl_for_ed, true);
                false
            }
            FltkEvent::KeyDown => {
                let key = runtime::ev_key();
                let mods = runtime::ev_state();
                let ctrl = (mods.bits() & Shortcut::Ctrl.bits()) != 0;
                let shift = (mods.bits() & Shortcut::Shift.bits()) != 0;

                if key == Key::Enter || key == Key::KPEnter {
                    commit_and_hide_editor(
                        &st_ed_handle,
                        &mut ed_clone_for_inp,
                        &mut tbl_for_ed,
                        true,
                    );
                    return true;
                }
                if key == Key::Escape {
                    commit_and_hide_editor(
                        &st_ed_handle,
                        &mut ed_clone_for_inp,
                        &mut tbl_for_ed,
                        false,
                    );
                    return true;
                }
                if key == Key::Tab {
                    let next_target = {
                        let st = st_ed_handle.borrow();
                        st.active_edit.as_ref().and_then(|act| {
                            let mut text_cols: Vec<usize> = st
                                .editable_cols
                                .iter()
                                .copied()
                                .filter(|c| !st.column_editors.contains_key(c))
                                .collect();
                            text_cols.sort_unstable();
                            let pos = text_cols.iter().position(|&c| c == act.col)?;
                            let next_col = if shift {
                                pos.checked_sub(1).and_then(|i| text_cols.get(i).copied())
                            } else {
                                text_cols.get(pos + 1).copied()
                            };
                            next_col.map(|nc| (act.vis_row, nc))
                        })
                    };
                    commit_and_hide_editor(
                        &st_ed_handle,
                        &mut ed_clone_for_inp,
                        &mut tbl_for_ed,
                        true,
                    );
                    if let Some((vr, nc)) = next_target {
                        let _ = begin_cell_edit(
                            &st_ed_handle,
                            &mut ed_clone_for_inp,
                            &mut tbl_for_ed,
                            win_id,
                            vr,
                            nc,
                        );
                    }
                    return true;
                }

                // In live OS event loop, delegate all character input, IME composition/candidates,
                // cursor navigation, mouse selection, and Ctrl+C/V/X/Z to native C++ Fl_Input!
                if !runtime::is_simulating_event() {
                    return false;
                }

                // Deterministic synthetic key path for headless `Window.simulate_key(...)` tests:
                let cur_text = inp.value();
                let p = (inp.position().max(0) as usize).min(cur_text.len());
                let m = (inp.mark().max(0) as usize).min(cur_text.len());
                let beg = p.min(m);
                let end = p.max(m);

                if ctrl && (key.bits() == b'a' as i32 || key.bits() == b'A' as i32) {
                    let _ = inp.set_position(cur_text.len() as i32);
                    let _ = inp.set_mark(0);
                    request_widget_redraw(&ed_clone_for_inp.group.as_base_widget());
                    return true;
                }
                if key == Key::Left {
                    let next_p = if beg != end && !shift {
                        beg
                    } else {
                        prev_utf8_boundary(&cur_text, p)
                    };
                    let _ = inp.set_position(next_p as i32);
                    if !shift {
                        let _ = inp.set_mark(next_p as i32);
                    }
                    request_widget_redraw(&ed_clone_for_inp.group.as_base_widget());
                    return true;
                }
                if key == Key::Right {
                    let next_p = if beg != end && !shift {
                        end
                    } else {
                        next_utf8_boundary(&cur_text, p)
                    };
                    let _ = inp.set_position(next_p as i32);
                    if !shift {
                        let _ = inp.set_mark(next_p as i32);
                    }
                    request_widget_redraw(&ed_clone_for_inp.group.as_base_widget());
                    return true;
                }
                if key == Key::Home {
                    let _ = inp.set_position(0);
                    if !shift {
                        let _ = inp.set_mark(0);
                    }
                    request_widget_redraw(&ed_clone_for_inp.group.as_base_widget());
                    return true;
                }
                if key == Key::End {
                    let len_i = cur_text.len() as i32;
                    let _ = inp.set_position(len_i);
                    if !shift {
                        let _ = inp.set_mark(len_i);
                    }
                    request_widget_redraw(&ed_clone_for_inp.group.as_base_widget());
                    return true;
                }
                if key == Key::BackSpace {
                    if beg != end {
                        let _ = inp.replace(beg as i32, end as i32, "");
                    } else if p > 0 {
                        let prev_b = prev_utf8_boundary(&cur_text, p);
                        let _ = inp.replace(prev_b as i32, p as i32, "");
                    }
                    request_widget_redraw(&ed_clone_for_inp.group.as_base_widget());
                    return true;
                }
                if key == Key::Delete {
                    if beg != end {
                        let _ = inp.replace(beg as i32, end as i32, "");
                    } else if p < cur_text.len() {
                        let next_b = next_utf8_boundary(&cur_text, p);
                        let _ = inp.replace(p as i32, next_b as i32, "");
                    }
                    request_widget_redraw(&ed_clone_for_inp.group.as_base_widget());
                    return true;
                }

                let bits = key.bits();
                if (32..=126).contains(&bits) && !ctrl {
                    let raw_ch = bits as u8 as char;
                    let ch = if shift {
                        raw_ch.to_ascii_uppercase()
                    } else {
                        raw_ch
                    };
                    let ch_s = ch.to_string();
                    let _ = inp.replace(beg as i32, end as i32, &ch_s);
                    request_widget_redraw(&ed_clone_for_inp.group.as_base_widget());
                    return true;
                }
                true
            }
            _ => false,
        });
        let st_cb = Rc::clone(&state);
        let mut ed_for_cb = editor.clone();
        table.set_callback(move |t| match t.callback_context() {
            TableContext::ColHeader => {
                commit_and_hide_editor(&st_cb, &mut ed_for_cb, t, true);
                let col = t.callback_col();
                if col >= 0 {
                    let kind = st_cb.borrow().classify_table_col(col as usize);
                    match kind {
                        GridColKind::Selection => {
                            let check_evt = Python::with_gil(|py| {
                                let mut st = st_cb.borrow_mut();
                                if st.selection_mode != GridSelectionMode::Checkbox {
                                    return None;
                                }
                                let n = st.row_count();
                                let all_checked = n > 0 && (0..n).all(|vr| st.is_vis_row_checked(vr));
                                let next_flag = !all_checked;
                                for vr in 0..n {
                                    st.set_vis_row_checked(vr, next_flag);
                                }
                                Some((
                                    st.widget_id.clone(),
                                    next_flag,
                                    st.on_check.as_ref().map(|cb| cb.clone_ref(py)),
                                ))
                            });
                            t.redraw();
                            if let Some((wid, next_flag, Some(cb))) = check_evt {
                                let ev = Event::new(wid, "check", None, None).with_bool(next_flag);
                                runtime::dispatch_event(&cb, ev);
                            }
                        }
                        GridColKind::RowNumber => {}
                        GridColKind::Data(c_idx) => {
                            let did_sort = {
                                let mut st = st_cb.borrow_mut();
                                if !st.sortable || c_idx >= st.headers.len() {
                                    false
                                } else {
                                    let asc = if st.sort_col == Some(c_idx) {
                                        !st.sort_asc
                                    } else {
                                        true
                                    };
                                    st.sort_by_column(c_idx, asc);
                                    true
                                }
                            };
                            if did_sort {
                                t.select_all_rows(TableRowSelectFlag::Deselect);
                                t.redraw();
                            }
                        }
                    }
                }
            }
            TableContext::Cell => {
                // Ignore non-left mouse buttons or programmatic synthetic clicks (`simulate_click`
                // dispatches its own accurate cell callbacks using `SimEventData` coordinates, whereas
                // C++ `Fl_Table::handle` reads `Fl::event_button()` / `Fl::event_y()` left over from
                // the last native OS event!).
                if runtime::is_simulating_event() || runtime::ev_mouse_button() != MouseButton::Left
                {
                    return;
                }
                let r = t.callback_row();
                let c = t.callback_col();
                if r >= 0 && c >= 0 {
                    let vr = r as usize;
                    let kind = st_cb.borrow().classify_table_col(c as usize);
                    let data_col_opt = match kind {
                        GridColKind::Data(dc) => Some(dc),
                        _ => None,
                    };
                    let is_dbl = runtime::ev_clicks();
                    commit_and_hide_editor(&st_cb, &mut ed_for_cb, t, true);

                    let cbs_info = Python::with_gil(|py| {
                        let mut st = st_cb.borrow_mut();
                        if vr >= st.row_count() {
                            return None;
                        }
                        st.selected_row = Some(vr);
                        let rvec = st.get_visual_row_vec(vr);
                        Some((
                            st.widget_id.clone(),
                            rvec,
                            st.on_select.as_ref().map(|cb| cb.clone_ref(py)),
                            st.on_click.as_ref().map(|cb| cb.clone_ref(py)),
                            if is_dbl {
                                st.on_double_click.as_ref().map(|cb| cb.clone_ref(py))
                            } else {
                                None
                            },
                        ))
                    });
                    if let Some((wid, rvec, sel_cb, clk_cb, dbl_cb)) = cbs_info {
                        if let Some(cb) = sel_cb {
                            let ev = Event::new(wid.clone(), "select", None, None)
                                .with_row(rvec.clone())
                                .with_index(Some(vr))
                                .with_column(data_col_opt);
                            runtime::dispatch_event(&cb, ev);
                        }
                        if let Some(cb) = clk_cb {
                            let ev = Event::new(wid.clone(), "click", None, None)
                                .with_row(rvec.clone())
                                .with_index(Some(vr))
                                .with_column(data_col_opt);
                            runtime::dispatch_event(&cb, ev);
                        }
                        if let Some(cb) = dbl_cb {
                            let ev = Event::new(wid, "double_click", None, None)
                                .with_row(rvec)
                                .with_index(Some(vr))
                                .with_column(data_col_opt);
                            runtime::dispatch_event(&cb, ev);
                        }
                    }

                    if is_dbl {
                        if let Some(dc) = data_col_opt {
                            let _ = begin_cell_edit(&st_cb, &mut ed_for_cb, t, win_id, vr, dc);
                        }
                    }
                }
            }
            _ => {
                commit_and_hide_editor(&st_cb, &mut ed_for_cb, t, true);
            }
        });

        let st_sim = Rc::clone(&state);
        let mut ed_for_sim = editor.clone();
        table.handle(move |t, ev| {
            if ev == FltkEvent::MouseWheel && st_sim.borrow().active_edit.is_some() {
                commit_and_hide_editor(&st_sim, &mut ed_for_sim, t, true);
            }

            let hit_body_cell = |tbl: &TableRow, st: &DataGridState, mx: i32, my: i32| -> Option<(usize, usize, i32, i32, i32, i32)> {
                let rel_x = mx - tbl.x();
                let rel_y = my - tbl.y();
                let vbar_w = if tbl.scrollbar().visible() { 16 } else { 0 };
                let hbar_h = if tbl.hscrollbar().visible() { 16 } else { 0 };
                if rel_x < 0 || rel_y < 0 || rel_x >= tbl.w() - vbar_w || rel_y >= tbl.h() - hbar_h {
                    return None;
                }
                let hdr_h = if tbl.col_header() { tbl.col_header_height() } else { 0 };
                if rel_y < hdr_h {
                    return None;
                }
                let row_count = st.row_count();
                let total_cols = tbl.cols().max(0) as usize;
                if row_count == 0 || total_cols == 0 {
                    return None;
                }

                // 1. Prefer FLTK's ground-truth `find_cell` for visible rows whenever initialized!
                let (top_r, bot_r, _, _) = tbl.visible_cells();
                if top_r >= 0 && bot_r >= top_r {
                    let lo = (top_r as usize).min(row_count.saturating_sub(1));
                    let hi = (bot_r as usize).min(row_count.saturating_sub(1));
                    for vr in lo..=hi {
                        if let Some((_, ry, _, rh_cell)) =
                            tbl.find_cell(TableContext::Cell, vr as i32, 0)
                        {
                            if rh_cell > 0 && my >= ry && my < ry + rh_cell {
                                for c in 0..total_cols {
                                    if let Some((cx, cy, cw, ch)) =
                                        tbl.find_cell(TableContext::Cell, vr as i32, c as i32)
                                    {
                                        if cw > 0 && mx >= cx && mx < cx + cw {
                                            return Some((vr, c, cx, cy, cw, ch));
                                        }
                                    }
                                }
                                return None;
                            }
                        }
                    }
                }

                // 2. Fallback arithmetic using live `row_height(0)` + scrollbar offset
                let rh = tbl.row_height(0).max(st.row_h).max(18);
                let scroll_y = tbl.scrollbar().value() as i32;
                let r_i32 = (rel_y - hdr_h + scroll_y) / rh;
                if r_i32 < 0 || r_i32 >= tbl.rows() || (r_i32 as usize) >= row_count {
                    return None;
                }
                let vr = r_i32 as usize;
                let mut acc_x = -(tbl.hscrollbar().value() as i32);
                for c in 0..tbl.cols() {
                    let cw = tbl.col_width(c);
                    if rel_x >= acc_x && rel_x < acc_x + cw {
                        let cx = tbl.x() + acc_x;
                        let cy = tbl.y() + hdr_h + r_i32 * rh - scroll_y;
                        return Some((vr, c as usize, cx, cy, cw, rh));
                    }
                    acc_x += cw;
                }
                None
            };

            if ev == FltkEvent::Leave {
                let changed = {
                    let mut st = st_sim.borrow_mut();
                    let d1 = st.hovered_row.take().is_some();
                    let d2 = st.hovered_action.take().is_some();
                    d1 || d2
                };
                if let Some(mut win) = t.window() {
                    win.set_cursor(Cursor::Default);
                }
                if changed {
                    request_widget_redraw(&t.as_base_widget());
                }
                return false;
            }

            if ev == FltkEvent::Move {
                let mx = runtime::ev_x();
                let my = runtime::ev_y();
                let (changed, hand_cursor) = {
                    let mut st = st_sim.borrow_mut();
                    if let Some((vr, tc, cx, cy, cw, ch)) = hit_body_cell(t, &st, mx, my) {
                        let kind = st.classify_table_col(tc);
                        let mut next_act: Option<(usize, usize, usize)> = None;
                        let mut hand = matches!(kind, GridColKind::Selection);
                        if let GridColKind::Data(dc) = kind {
                            if let Some(acts) = st.column_actions.get(&dc) {
                                let al = st.column_aligns.get(dc).copied().unwrap_or(Align::Left);
                                let rects = layout_cell_action_rects(cx, cy, cw, ch, al, acts);
                                for (ai, (bx, by, bw, bh)) in rects.into_iter().enumerate() {
                                    if mx >= bx && mx < bx + bw && my >= by && my < by + bh {
                                        next_act = Some((vr, dc, ai));
                                        hand = true;
                                        break;
                                    }
                                }
                            }
                        }
                        let diff = st.hovered_row != Some(vr) || st.hovered_action != next_act;
                        st.hovered_row = Some(vr);
                        st.hovered_action = next_act;
                        (diff, hand)
                    } else {
                        let diff = st.hovered_row.take().is_some() || st.hovered_action.take().is_some();
                        (diff, false)
                    }
                };
                if hand_cursor {
                    if let Some(mut win) = t.window() {
                        win.set_cursor(Cursor::Hand);
                    }
                }
                if changed {
                    request_widget_redraw(&t.as_base_widget());
                }
                return false;
            }

            // Right-click on any body row (real OR simulated): auto-select row, fire on_right_click, open ContextMenu!
            if ev == FltkEvent::Push && runtime::ev_mouse_button() == MouseButton::Right {
                let mx = runtime::ev_x();
                let my = runtime::ev_y();
                commit_and_hide_editor(&st_sim, &mut ed_for_sim, t, true);
                let hit_opt = {
                    let st = st_sim.borrow();
                    hit_body_cell(t, &st, mx, my)
                };
                if let Some((vr, tc, _, _, _, _)) = hit_opt {
                    t.select_all_rows(TableRowSelectFlag::Deselect);
                    let _ = t.select_row(vr as i32, TableRowSelectFlag::Select);
                    let right_info = Python::with_gil(|py| {
                        let mut st = st_sim.borrow_mut();
                        let dc_opt = match st.classify_table_col(tc) {
                            GridColKind::Data(dc) => Some(dc),
                            _ => None,
                        };
                        let sel_changed = st.selected_row != Some(vr);
                        st.selected_row = Some(vr);
                        let rvec = st.get_visual_row_vec(vr);
                        Some((
                            st.widget_id.clone(),
                            rvec,
                            dc_opt,
                            if sel_changed {
                                st.on_select.as_ref().map(|cb| cb.clone_ref(py))
                            } else {
                                None
                            },
                            st.on_right_click.as_ref().map(|cb| cb.clone_ref(py)),
                            st.context_menu.clone(),
                        ))
                    });
                    request_widget_redraw(&t.as_base_widget());
                    if let Some((wid, rvec, dc_opt, sel_cb, rc_cb, menu_opt)) = right_info {
                        if let Some(cb) = sel_cb {
                            let ev_obj = Event::new(wid.clone(), "select", Some(mx - t.x()), Some(my - t.y()))
                                .with_row(rvec.clone())
                                .with_index(Some(vr))
                                .with_column(dc_opt);
                            runtime::dispatch_event(&cb, ev_obj);
                        }
                        if let Some(cb) = rc_cb {
                            let ev_obj = Event::new(wid, "right_click", Some(mx - t.x()), Some(my - t.y()))
                                .with_row(rvec)
                                .with_index(Some(vr))
                                .with_column(dc_opt);
                            runtime::dispatch_event(&cb, ev_obj);
                        }
                        if let Some(menu) = menu_opt {
                            menu.popup_in_window_id(win_id, mx, my);
                            return true;
                        }
                        return true;
                    }
                } else {
                    let menu_opt = st_sim.borrow().context_menu.clone();
                    if let Some(menu) = menu_opt {
                        menu.popup_in_window_id(win_id, mx, my);
                        return true;
                    }
                }
                return runtime::is_simulating_event();
            }

            // Intercept Left Push on Selection column (checkbox/radio) OR inline Action Button (real OR simulated)!
            if ev == FltkEvent::Push && runtime::ev_mouse_button() == MouseButton::Left {
                let mx = runtime::ev_x();
                let my = runtime::ev_y();
                let hit_opt = {
                    let st = st_sim.borrow();
                    hit_body_cell(t, &st, mx, my)
                };
                if let Some((vr, tc, cx, cy, cw, ch)) = hit_opt {
                    let kind = st_sim.borrow().classify_table_col(tc);
                    match kind {
                        GridColKind::Selection => {
                            commit_and_hide_editor(&st_sim, &mut ed_for_sim, t, true);
                            let sel_mode = st_sim.borrow().selection_mode;
                            if sel_mode == GridSelectionMode::Checkbox {
                                let chk_info = Python::with_gil(|py| {
                                    let mut st = st_sim.borrow_mut();
                                    let next_chk = !st.is_vis_row_checked(vr);
                                    st.set_vis_row_checked(vr, next_chk);
                                    let rvec = st.get_visual_row_vec(vr);
                                    (
                                        st.widget_id.clone(),
                                        next_chk,
                                        rvec,
                                        st.on_check.as_ref().map(|cb| cb.clone_ref(py)),
                                    )
                                });
                                request_widget_redraw(&t.as_base_widget());
                                if let Some(cb) = chk_info.3 {
                                    let ev_obj = Event::new(chk_info.0, "check", Some(mx - t.x()), Some(my - t.y()))
                                        .with_bool(chk_info.1)
                                        .with_index(Some(vr))
                                        .with_row_context(chk_info.2);
                                    runtime::dispatch_event(&cb, ev_obj);
                                }
                                return true;
                            } else if sel_mode == GridSelectionMode::Radio {
                                t.select_all_rows(TableRowSelectFlag::Deselect);
                                let _ = t.select_row(vr as i32, TableRowSelectFlag::Select);
                                let rad_info = Python::with_gil(|py| {
                                    let mut st = st_sim.borrow_mut();
                                    st.selected_row = Some(vr);
                                    let rvec = st.get_visual_row_vec(vr);
                                    (
                                        st.widget_id.clone(),
                                        rvec,
                                        st.on_check.as_ref().map(|cb| cb.clone_ref(py)),
                                        st.on_select.as_ref().map(|cb| cb.clone_ref(py)),
                                    )
                                });
                                request_widget_redraw(&t.as_base_widget());
                                if let Some(cb) = rad_info.2 {
                                    let ev_obj = Event::new(rad_info.0.clone(), "check", Some(mx - t.x()), Some(my - t.y()))
                                        .with_bool(true)
                                        .with_index(Some(vr))
                                        .with_row_context(rad_info.1.clone());
                                    runtime::dispatch_event(&cb, ev_obj);
                                }
                                if let Some(cb) = rad_info.3 {
                                    let ev_obj = Event::new(rad_info.0, "select", Some(mx - t.x()), Some(my - t.y()))
                                        .with_row(rad_info.1)
                                        .with_index(Some(vr));
                                    runtime::dispatch_event(&cb, ev_obj);
                                }
                                return true;
                            }
                        }
                        GridColKind::Data(dc) => {
                            let act_hit = Python::with_gil(|py| {
                                let mut st = st_sim.borrow_mut();
                                let al = st.column_aligns.get(dc).copied().unwrap_or(Align::Left);
                                let clicked_label = st.column_actions.get(&dc).and_then(|acts| {
                                    let rects = layout_cell_action_rects(cx, cy, cw, ch, al, acts);
                                    rects
                                        .into_iter()
                                        .enumerate()
                                        .find(|(_, (bx, by, bw, bh))| {
                                            mx >= *bx && mx < *bx + *bw && my >= *by && my < *by + *bh
                                        })
                                        .map(|(ai, _)| acts[ai].label.clone())
                                })?;
                                st.selected_row = Some(vr);
                                let rvec = st.get_visual_row_vec(vr);
                                Some((
                                    st.widget_id.clone(),
                                    clicked_label,
                                    rvec,
                                    st.on_action.as_ref().map(|cb| cb.clone_ref(py)),
                                ))
                            });
                            if let Some((wid, act_lbl, rvec, maybe_cb)) = act_hit {
                                commit_and_hide_editor(&st_sim, &mut ed_for_sim, t, true);
                                t.select_all_rows(TableRowSelectFlag::Deselect);
                                let _ = t.select_row(vr as i32, TableRowSelectFlag::Select);
                                request_widget_redraw(&t.as_base_widget());
                                if let Some(cb) = maybe_cb {
                                    let ev_obj = Event::new(wid, "action", Some(mx - t.x()), Some(my - t.y()))
                                        .with_text(act_lbl)
                                        .with_index(Some(vr))
                                        .with_column(Some(dc))
                                        .with_row_context(rvec);
                                    runtime::dispatch_event(&cb, ev_obj);
                                }
                                return true;
                            }
                        }
                        GridColKind::RowNumber => {}
                    }
                }
            }

            // Swallow Left Released on Selection column or inline Action Buttons so C++ Fl_Table::handle
            // never fires its own Released callback with a stale push-start row!
            if ev == FltkEvent::Released && runtime::ev_mouse_button() == MouseButton::Left {
                let mx = runtime::ev_x();
                let my = runtime::ev_y();
                let hit_opt = {
                    let st = st_sim.borrow();
                    hit_body_cell(t, &st, mx, my)
                };
                if let Some((_vr, tc, cx, cy, cw, ch)) = hit_opt {
                    let st = st_sim.borrow();
                    match st.classify_table_col(tc) {
                        GridColKind::Selection => return true,
                        GridColKind::Data(dc) => {
                            if let Some(acts) = st.column_actions.get(&dc) {
                                let al = st.column_aligns.get(dc).copied().unwrap_or(Align::Left);
                                if layout_cell_action_rects(cx, cy, cw, ch, al, acts)
                                    .into_iter()
                                    .any(|(bx, by, bw, bh)| {
                                        mx >= bx && mx < bx + bw && my >= by && my < by + bh
                                    })
                                {
                                    return true;
                                }
                            }
                        }
                        GridColKind::RowNumber => {}
                    }
                }
            }

            // Ctrl+C / Cmd+C copies checked or selected row(s) as Excel-ready TSV!
            if (ev == FltkEvent::KeyDown || ev == FltkEvent::Shortcut)
                && st_sim.borrow().active_edit.is_none()
            {
                let mods = runtime::ev_state();
                let ctrl_or_cmd =
                    (mods.bits() & (Shortcut::Ctrl.bits() | Shortcut::Command.bits())) != 0;
                let key = runtime::ev_key();
                if ctrl_or_cmd && (key == Key::from_char('c') || key == Key::from_char('C')) {
                    let tsv = format_datagrid_selection_tsv(&st_sim.borrow(), false);
                    if !tsv.is_empty() {
                        let _ = runtime::clipboard_set_text(&tsv);
                        return true;
                    }
                }
            }

            if !runtime::is_simulating_event() {
                return false;
            }
            if ev == FltkEvent::Push && runtime::ev_mouse_button() == MouseButton::Left {
                if !runtime::ev_clicks() && st_sim.borrow().active_edit.is_some() {
                    commit_and_hide_editor(&st_sim, &mut ed_for_sim, t, true);
                }
                let _ = t.take_focus();
                return true;
            }
            if ev == FltkEvent::Released && runtime::ev_mouse_button() == MouseButton::Left {
                let mx = runtime::ev_x();
                let my = runtime::ev_y();
                let rel_x = mx - t.x();
                let rel_y = my - t.y();
                if rel_x < 0 || rel_y < 0 || rel_x >= t.w() || rel_y >= t.h() {
                    return false;
                }
                let hdr_h = if t.col_header() {
                    t.col_header_height()
                } else {
                    0
                };
                if rel_y < hdr_h {
                    let mut acc_x = -(t.hscrollbar().value() as i32);
                    for c in 0..t.cols() {
                        let cw = t.col_width(c);
                        if rel_x >= acc_x && rel_x < acc_x + cw {
                            commit_and_hide_editor(&st_sim, &mut ed_for_sim, t, true);
                            let kind = st_sim.borrow().classify_table_col(c as usize);
                            match kind {
                                GridColKind::Selection => {
                                    let check_evt = Python::with_gil(|py| {
                                        let mut st = st_sim.borrow_mut();
                                        if st.selection_mode != GridSelectionMode::Checkbox {
                                            return None;
                                        }
                                        let n = st.row_count();
                                        let all_checked =
                                            n > 0 && (0..n).all(|vr| st.is_vis_row_checked(vr));
                                        let next_flag = !all_checked;
                                        for vr in 0..n {
                                            st.set_vis_row_checked(vr, next_flag);
                                        }
                                        Some((
                                            st.widget_id.clone(),
                                            next_flag,
                                            st.on_check.as_ref().map(|cb| cb.clone_ref(py)),
                                        ))
                                    });
                                    request_widget_redraw(&t.as_base_widget());
                                    if let Some((wid, next_flag, Some(cb))) = check_evt {
                                        let ev_obj = Event::new(wid, "check", Some(mx), Some(my))
                                            .with_bool(next_flag);
                                        runtime::dispatch_event(&cb, ev_obj);
                                    }
                                }
                                GridColKind::RowNumber => {}
                                GridColKind::Data(c_idx) => {
                                    let did_sort = {
                                        let mut st = st_sim.borrow_mut();
                                        if !st.sortable || c_idx >= st.headers.len() {
                                            false
                                        } else {
                                            let asc = if st.sort_col == Some(c_idx) {
                                                !st.sort_asc
                                            } else {
                                                true
                                            };
                                            st.sort_by_column(c_idx, asc);
                                            true
                                        }
                                    };
                                    if did_sort {
                                        t.select_all_rows(TableRowSelectFlag::Deselect);
                                        request_widget_redraw(&t.as_base_widget());
                                    }
                                }
                            }
                            return true;
                        }
                        acc_x += cw;
                    }
                } else if let Some((vr, tc, cx, cy, cw, ch)) = {
                    let st = st_sim.borrow();
                    hit_body_cell(t, &st, mx, my)
                } {
                    let kind = st_sim.borrow().classify_table_col(tc);
                    // Selection & Action buttons were already handled on simulated Push above; guard against double-toggle on Release!
                    if matches!(kind, GridColKind::Selection) {
                        return true;
                    }
                    if let GridColKind::Data(dc) = kind {
                        let hit_act = {
                            let st = st_sim.borrow();
                            st.column_actions.get(&dc).is_some_and(|acts| {
                                let al = st.column_aligns.get(dc).copied().unwrap_or(Align::Left);
                                layout_cell_action_rects(cx, cy, cw, ch, al, acts)
                                    .into_iter()
                                    .any(|(bx, by, bw, bh)| {
                                        mx >= bx && mx < bx + bw && my >= by && my < by + bh
                                    })
                            })
                        };
                        if hit_act {
                            return true;
                        }
                    }

                    let dc_opt = match kind {
                        GridColKind::Data(dc) => Some(dc),
                        _ => None,
                    };
                    t.select_all_rows(TableRowSelectFlag::Deselect);
                    let _ = t.select_row(vr as i32, TableRowSelectFlag::Select);
                    let is_dbl = runtime::ev_clicks();
                    let sel_info = Python::with_gil(|py| {
                        let mut st = st_sim.borrow_mut();
                        if vr >= st.row_count() {
                            return None;
                        }
                        st.selected_row = Some(vr);
                        Some((
                            st.widget_id.clone(),
                            st.get_visual_row_vec(vr),
                            st.on_select.as_ref().map(|cb| cb.clone_ref(py)),
                            st.on_click.as_ref().map(|cb| cb.clone_ref(py)),
                            if is_dbl {
                                st.on_double_click.as_ref().map(|cb| cb.clone_ref(py))
                            } else {
                                None
                            },
                        ))
                    });
                    request_widget_redraw(&t.as_base_widget());
                    if let Some((wid, rvec, sel_cb, clk_cb, dbl_cb)) = sel_info {
                        if let Some(cb) = sel_cb {
                            let ev_obj = Event::new(wid.clone(), "select", Some(mx), Some(my))
                                .with_row(rvec.clone())
                                .with_index(Some(vr))
                                .with_column(dc_opt);
                            runtime::dispatch_event(&cb, ev_obj);
                        }
                        if let Some(cb) = clk_cb {
                            let ev_obj = Event::new(wid.clone(), "click", Some(mx), Some(my))
                                .with_row(rvec.clone())
                                .with_index(Some(vr))
                                .with_column(dc_opt);
                            runtime::dispatch_event(&cb, ev_obj);
                        }
                        if let Some(cb) = dbl_cb {
                            let ev_obj = Event::new(wid, "double_click", Some(mx), Some(my))
                                .with_row(rvec)
                                .with_index(Some(vr))
                                .with_column(dc_opt);
                            runtime::dispatch_event(&cb, ev_obj);
                        }
                    }

                    if is_dbl {
                        if let Some(dc) = dc_opt {
                            let _ = begin_cell_edit(&st_sim, &mut ed_for_sim, t, win_id, vr, dc);
                        }
                    }
                    return true;
                }
            }
            false
        });

        let constraints = Rc::new(RefCell::new(LayoutConstraints::new(iw, ih, true, true)));
        let Some(outer_w) = fltk::widget::Widget::from_dyn_widget(&outer_group) else {
            return Err(MfltkError::General(
                "Failed to upcast DataGrid Group to Widget.".to_string(),
            )
            .into());
        };

        let tbl_relayout = table.clone();
        let ed_relayout = editor.clone();
        let st_relayout = Rc::clone(&state);
        parent.add_child(ChildElement::leaf_with_hook(
            outer_w,
            Rc::clone(&constraints),
            move |x, y, w, h| {
                let mut ed = ed_relayout.clone();
                let mut tbl = tbl_relayout.clone();
                commit_and_hide_editor(&st_relayout, &mut ed, &mut tbl, true);
                if !tbl.was_deleted() {
                    capture_user_resized_columns(&tbl, &st_relayout);
                    tbl.resize(x, y, w, h);
                    distribute_grid_columns_from_state(&mut tbl, w, &st_relayout);
                }
            },
        ))?;

        let mut tbl_theme = table.clone();
        let mut ed_inp_theme = editor.input.clone();
        runtime::register_window_refresh_hook(win_id, move |tokens| {
            if !tbl_theme.was_deleted() {
                style_datagrid_chrome(&mut tbl_theme, tokens);
                tbl_theme.redraw();
            }
            if !ed_inp_theme.was_deleted() {
                style_inline_editor_input(&mut ed_inp_theme, tokens);
            }
        })?;

        let st_clean = Rc::clone(&state);
        runtime::register_window_cleanup_hook(win_id, move || {
            if let Ok(mut st) = st_clean.try_borrow_mut() {
                st.on_select = None;
                st.on_click = None;
                st.on_double_click = None;
                st.on_right_click = None;
                st.on_check = None;
                st.on_action = None;
                st.on_cell_edit = None;
                st.context_menu = None;
                if let GridBackingStore::Virtual { .. } = st.store {
                    st.store = GridBackingStore::Materialized(Vec::new());
                }
            }
        })?;

        Ok(Self {
            outer_group,
            table,
            editor,
            state,
            constraints,
            parent,
            lifecycle,
            i18n_header_keys: Rc::new(RefCell::new(None)),
            i18n_hook: Cell::new(false),
        })
    }

    #[getter]
    pub fn headers(&self) -> PyResult<Vec<String>> {
        self.ensure_alive()?;
        Ok(self.state.borrow().headers.clone())
    }

    pub fn set_headers<'py>(
        slf: Bound<'py, Self>,
        headers: Vec<String>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let ncols = this.state.borrow().headers.len();
            if headers.len() != ncols {
                return Err(MfltkError::Layout(format!(
                    "DataGrid.set_headers length ({}) must match existing column count ({ncols}).",
                    headers.len()
                ))
                .into());
            }
            *this.i18n_header_keys.borrow_mut() = None;
            this.state.borrow_mut().headers = headers;
            this.table.clone().redraw();
        }
        Ok(slf)
    }

    pub fn set_columns<'py>(
        slf: Bound<'py, Self>,
        headers: Vec<String>,
    ) -> PyResult<Bound<'py, Self>> {
        Self::set_headers(slf, headers)
    }

    pub fn i18n_headers<'py>(
        slf: Bound<'py, Self>,
        keys: Vec<String>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let ncols = this.state.borrow().headers.len();
            if keys.len() != ncols {
                return Err(MfltkError::Layout(format!(
                    "DataGrid.i18n_headers length ({}) must match column count ({ncols}).",
                    keys.len()
                ))
                .into());
            }
            let resolved: Vec<String> = keys
                .iter()
                .map(|k| crate::i18n::translate_key(k))
                .collect();
            *this.i18n_header_keys.borrow_mut() = Some(keys);
            this.state.borrow_mut().headers = resolved;
            this.table.clone().redraw();

            if !this.i18n_hook.replace(true) {
                let keys_rc = Rc::clone(&this.i18n_header_keys);
                let st_rc = Rc::clone(&this.state);
                let tbl_clone = this.table.clone();
                runtime::register_window_locale_hook(this.lifecycle.window_id, move |_loc| {
                    let maybe_cols = keys_rc.borrow().as_ref().map(|ks| {
                        ks.iter()
                            .map(|k| crate::i18n::translate_key(k))
                            .collect::<Vec<_>>()
                    });
                    if let Some(cols) = maybe_cols {
                        st_rc.borrow_mut().headers = cols;
                        request_widget_redraw(&tbl_clone.as_base_widget());
                    }
                })?;
            }
        }
        Ok(slf)
    }

    #[pyo3(signature = (rows, preserve_selection=true))]
    pub fn set_rows<'py>(
        slf: Bound<'py, Self>,
        rows: Vec<Vec<String>>,
        preserve_selection: bool,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut tbl = this.table.clone();
            let prev_scroll_y = tbl.scrollbar().value();
            let prev_scroll_x = tbl.hscrollbar().value();
            // If the user is actively editing an inline cell, do not wipe out their edit on background refresh!
            if preserve_selection && this.state.borrow().active_edit.is_some() {
                let n = rows.len();
                let mut st = this.state.borrow_mut();
                if n == st.row_count() {
                    st.store = GridBackingStore::Materialized(rows);
                    drop(st);
                    tbl.redraw();
                    return Ok(slf);
                }
            }
            let mut ed = this.editor.clone();
            commit_and_hide_editor(&this.state, &mut ed, &mut tbl, false);
            let n = rows.len();
            let (rh, restored_sel) = {
                let mut st = this.state.borrow_mut();
                let prev_sel = if preserve_selection {
                    st.selected_row.filter(|&r| r < n)
                } else {
                    None
                };
                if preserve_selection {
                    st.checked_backing_rows.retain(|&br| br < n);
                } else {
                    st.checked_backing_rows.clear();
                }
                st.store = GridBackingStore::Materialized(rows);
                st.row_order = (0..n).collect();
                if let Some(sc) = st.sort_col {
                    let asc = st.sort_asc;
                    st.sort_by_column(sc, asc);
                }
                st.selected_row = prev_sel;
                if st.hovered_row.is_some_and(|hr| hr >= n) {
                    st.hovered_row = None;
                }
                if st.hovered_action.is_some_and(|(hr, _, _)| hr >= n) {
                    st.hovered_action = None;
                }
                (st.row_h.max(18), prev_sel)
            };
            if tbl.rows() != n as i32 {
                tbl.set_rows(n as i32);
                if n > 0 {
                    tbl.set_row_height_all(rh);
                }
            }
            tbl.select_all_rows(TableRowSelectFlag::Deselect);
            if let Some(sr) = restored_sel {
                let _ = tbl.select_row(sr as i32, TableRowSelectFlag::Select);
            }
            if preserve_selection {
                let hdr_h = if tbl.col_header() { tbl.col_header_height() } else { 0 };
                let max_sy = f64::from(((n as i32) * rh - (tbl.h() - hdr_h).max(rh)).max(0));
                let mut vbar = tbl.scrollbar();
                vbar.set_value(prev_scroll_y.clamp(0.0, max_sy));
                let mut hbar = tbl.hscrollbar();
                hbar.set_value(prev_scroll_x.max(0.0));
            } else {
                let mut vbar = tbl.scrollbar();
                vbar.set_value(0.0);
                let mut hbar = tbl.hscrollbar();
                hbar.set_value(0.0);
            }
            tbl.redraw();
        }
        Ok(slf)
    }

    /// Configures a virtualized backing data source of `row_count` rows (e.g. `100_000+` rows)
    /// calling `provider(row: int, col: int) -> str` ONLY for currently visible viewport cells!
    #[pyo3(signature = (row_count, provider, preserve_selection=true))]
    pub fn set_virtual_source<'py>(
        slf: Bound<'py, Self>,
        row_count: usize,
        provider: &Bound<'py, PyAny>,
        preserve_selection: bool,
    ) -> PyResult<Bound<'py, Self>> {
        if !provider.is_callable() {
            return Err(MfltkError::Callback(
                "DataGrid.set_virtual_source expects a callable `(row, col) -> str`.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut tbl = this.table.clone();
            let prev_scroll_y = tbl.scrollbar().value();
            let prev_scroll_x = tbl.hscrollbar().value();
            if preserve_selection && this.state.borrow().active_edit.is_some() {
                let mut st = this.state.borrow_mut();
                if row_count == st.row_count() {
                    if let GridBackingStore::Virtual {
                        provider: ref mut p_slot,
                        ..
                    } = st.store
                    {
                        *p_slot = provider.clone().unbind();
                        drop(st);
                        tbl.redraw();
                        return Ok(slf);
                    }
                }
            }
            let mut ed = this.editor.clone();
            commit_and_hide_editor(&this.state, &mut ed, &mut tbl, false);
            let (rh, restored_sel) = {
                let mut st = this.state.borrow_mut();
                let prev_sel = if preserve_selection {
                    st.selected_row.filter(|&r| r < row_count)
                } else {
                    None
                };
                if preserve_selection {
                    st.checked_backing_rows.retain(|&br| br < row_count);
                } else {
                    st.checked_backing_rows.clear();
                }
                st.store = GridBackingStore::Virtual {
                    total_rows: row_count,
                    provider: provider.clone().unbind(),
                    overrides: HashMap::new(),
                };
                st.row_order.clear();
                st.sort_col = None;
                st.selected_row = prev_sel;
                if st.hovered_row.is_some_and(|hr| hr >= row_count) {
                    st.hovered_row = None;
                }
                if st.hovered_action.is_some_and(|(hr, _, _)| hr >= row_count) {
                    st.hovered_action = None;
                }
                (st.row_h.max(18), prev_sel)
            };
            if tbl.rows() != row_count as i32 {
                tbl.set_rows(row_count as i32);
                if row_count > 0 {
                    tbl.set_row_height_all(rh);
                }
            }
            tbl.select_all_rows(TableRowSelectFlag::Deselect);
            if let Some(sr) = restored_sel {
                let _ = tbl.select_row(sr as i32, TableRowSelectFlag::Select);
            }
            if preserve_selection {
                let hdr_h = if tbl.col_header() { tbl.col_header_height() } else { 0 };
                let max_sy = f64::from(((row_count as i32) * rh - (tbl.h() - hdr_h).max(rh)).max(0));
                let mut vbar = tbl.scrollbar();
                vbar.set_value(prev_scroll_y.clamp(0.0, max_sy));
                let mut hbar = tbl.hscrollbar();
                hbar.set_value(prev_scroll_x.max(0.0));
            } else {
                let mut vbar = tbl.scrollbar();
                vbar.set_value(0.0);
                let mut hbar = tbl.hscrollbar();
                hbar.set_value(0.0);
            }
            tbl.redraw();
        }
        Ok(slf)
    }

    pub fn refresh<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.table.clone().redraw();
        }
        Ok(slf)
    }

    pub fn set_cell<'py>(
        slf: Bound<'py, Self>,
        row: usize,
        col: usize,
        value: &str,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let ok = this
                .state
                .borrow_mut()
                .set_cell_value(row, col, value.to_string())
                .is_some();
            if !ok {
                return Err(MfltkError::General(format!(
                    "DataGrid.set_cell({row}, {col}) is out of bounds."
                ))
                .into());
            }
            this.table.clone().redraw();
        }
        Ok(slf)
    }

    pub fn get_cell(&self, row: usize, col: usize) -> PyResult<String> {
        self.ensure_alive()?;
        let st = self.state.borrow();
        if row >= st.row_count() || col >= st.headers.len() {
            return Err(MfltkError::General(format!(
                "DataGrid.get_cell({row}, {col}) is out of bounds."
            ))
            .into());
        }
        Ok(st.get_cell(row, col))
    }

    /// Programmatically begins inline or enum editing on `(row, col)`.
    pub fn edit_cell(&self, row: usize, col: usize) -> PyResult<bool> {
        self.ensure_alive()?;
        let mut ed = self.editor.clone();
        let mut tbl = self.table.clone();
        Ok(begin_cell_edit(
            &self.state,
            &mut ed,
            &mut tbl,
            self.lifecycle.window_id,
            row,
            col,
        ))
    }

    pub fn column_editors<'py>(
        slf: Bound<'py, Self>,
        editors: HashMap<usize, Vec<String>>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let ncols = this.state.borrow().headers.len();
            for (&col, opts) in &editors {
                if col >= ncols {
                    return Err(MfltkError::Layout(format!(
                        "column_editors column index {col} is out of bounds for {ncols} columns."
                    ))
                    .into());
                }
                if opts.is_empty() {
                    return Err(MfltkError::General(format!(
                        "column_editors options for column {col} cannot be empty."
                    ))
                    .into());
                }
            }
            let mut st = this.state.borrow_mut();
            for &col in editors.keys() {
                st.editable_cols.insert(col);
            }
            st.column_editors = editors;
            drop(st);
            this.table.clone().redraw();
        }
        Ok(slf)
    }

    pub fn column_weights<'py>(
        slf: Bound<'py, Self>,
        weights: Vec<f32>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let ncols = this.state.borrow().headers.len();
            if weights.len() != ncols {
                return Err(MfltkError::Layout(format!(
                    "column_weights length ({}) must match headers length ({ncols}).",
                    weights.len()
                ))
                .into());
            }
            {
                let mut st = this.state.borrow_mut();
                st.column_weights = Some(weights);
                st.user_col_widths = None;
            }
            let mut tbl = this.table.clone();
            let cur_w = tbl.w();
            distribute_grid_columns_from_state(&mut tbl, cur_w, &this.state);
            tbl.redraw();
        }
        Ok(slf)
    }

    #[getter]
    pub fn column_widths(&self) -> PyResult<Vec<i32>> {
        self.ensure_alive()?;
        capture_user_resized_columns(&self.table, &self.state);
        let st = self.state.borrow();
        let prefix = st.prefix_col_count() as i32;
        let n = st.headers.len();
        Ok((0..n)
            .map(|c| self.table.col_width(prefix + (c as i32)))
            .collect())
    }

    /// Copies checked rows (in checkbox mode when non-empty) or the active selected row as
    /// Tab-Separated Values (`\t` / `\n`) to the system clipboard and returns the TSV string.
    #[pyo3(signature = (include_headers=false))]
    pub fn copy_selection(&self, include_headers: bool) -> PyResult<String> {
        self.ensure_alive()?;
        let tsv = format_datagrid_selection_tsv(&self.state.borrow(), include_headers);
        if !tsv.is_empty() {
            runtime::clipboard_set_text(&tsv)?;
        }
        Ok(tsv)
    }

    pub fn set_column_width<'py>(
        slf: Bound<'py, Self>,
        col: usize,
        width: i32,
    ) -> PyResult<Bound<'py, Self>> {
        if width < 36 {
            return Err(MfltkError::Layout(format!(
                "DataGrid.set_column_width must be >= 36, got {width}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            capture_user_resized_columns(&this.table, &this.state);
            let prefix = {
                let mut st = this.state.borrow_mut();
                let ncols = st.headers.len();
                if col >= ncols {
                    return Err(MfltkError::Layout(format!(
                        "DataGrid.set_column_width column {col} is out of bounds for {ncols} columns."
                    ))
                    .into());
                }
                let p = st.prefix_col_count();
                let mut cur = st.user_col_widths.clone().unwrap_or_else(|| {
                    (0..ncols)
                        .map(|c| this.table.col_width((p + c) as i32).max(36))
                        .collect()
                });
                cur[col] = width;
                st.last_applied_col_widths = cur.clone();
                st.user_col_widths = Some(cur);
                p as i32
            };
            let mut tbl = this.table.clone();
            tbl.set_col_width(prefix + (col as i32), width);
            tbl.redraw();
        }
        Ok(slf)
    }

    pub fn set_column_widths<'py>(
        slf: Bound<'py, Self>,
        widths: Vec<i32>,
    ) -> PyResult<Bound<'py, Self>> {
        if widths.iter().any(|&w| w < 36) {
            return Err(MfltkError::Layout(
                "DataGrid.set_column_widths values must all be >= 36.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut tbl = this.table.clone();
            {
                let mut st = this.state.borrow_mut();
                let ncols = st.headers.len();
                if widths.len() != ncols {
                    return Err(MfltkError::Layout(format!(
                        "DataGrid.set_column_widths length ({}) must match headers length ({ncols}).",
                        widths.len()
                    ))
                    .into());
                }
                st.user_col_widths = Some(widths);
                st.last_applied_table_w = tbl.w();
            }
            let cur_w = tbl.w();
            distribute_grid_columns_from_state(&mut tbl, cur_w, &this.state);
            tbl.redraw();
        }
        Ok(slf)
    }

    pub fn reset_column_widths<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().user_col_widths = None;
            let mut tbl = this.table.clone();
            let cur_w = tbl.w();
            distribute_grid_columns_from_state(&mut tbl, cur_w, &this.state);
            tbl.redraw();
        }
        Ok(slf)
    }

    pub fn column_aligns<'py>(
        slf: Bound<'py, Self>,
        aligns: Vec<String>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let ncols = this.state.borrow().headers.len();
            if aligns.len() != ncols {
                return Err(MfltkError::Layout(format!(
                    "column_aligns length ({}) must match headers length ({ncols}).",
                    aligns.len()
                ))
                .into());
            }
            let mut parsed = Vec::with_capacity(ncols);
            for raw in aligns {
                let al = match raw.trim().to_ascii_lowercase().as_str() {
                    "left" | "start" => Align::Left,
                    "center" | "middle" => Align::Center,
                    "right" | "end" => Align::Right,
                    other => {
                        return Err(MfltkError::Layout(format!(
                            "Invalid column alignment '{other}': expected 'left', 'center', or 'right'."
                        ))
                        .into());
                    }
                };
                parsed.push(al);
            }
            this.state.borrow_mut().column_aligns = parsed;
            this.table.clone().redraw();
        }
        Ok(slf)
    }

    pub fn selection_mode<'py>(slf: Bound<'py, Self>, mode: &str) -> PyResult<Bound<'py, Self>> {
        let parsed = GridSelectionMode::parse(mode)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut ed = this.editor.clone();
            let mut tbl = this.table.clone();
            commit_and_hide_editor(&this.state, &mut ed, &mut tbl, false);
            {
                let mut st = this.state.borrow_mut();
                st.selection_mode = parsed;
                st.checked_backing_rows.clear();
            }
            let cur_w = tbl.w();
            distribute_grid_columns_from_state(&mut tbl, cur_w, &this.state);
            tbl.redraw();
        }
        Ok(slf)
    }

    #[pyo3(signature = (enabled=true, start=1, header="#"))]
    pub fn row_numbers<'py>(
        slf: Bound<'py, Self>,
        enabled: bool,
        start: usize,
        header: &str,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut ed = this.editor.clone();
            let mut tbl = this.table.clone();
            commit_and_hide_editor(&this.state, &mut ed, &mut tbl, false);
            {
                let mut st = this.state.borrow_mut();
                st.show_row_numbers = enabled;
                st.row_number_start = start.max(1);
                st.row_number_header = header.to_string();
            }
            let cur_w = tbl.w();
            distribute_grid_columns_from_state(&mut tbl, cur_w, &this.state);
            tbl.redraw();
        }
        Ok(slf)
    }

    #[pyo3(signature = (enabled=true))]
    pub fn striped<'py>(slf: Bound<'py, Self>, enabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().striped = enabled;
            this.table.clone().redraw();
        }
        Ok(slf)
    }

    #[pyo3(signature = (enabled=true))]
    pub fn hover_highlight<'py>(
        slf: Bound<'py, Self>,
        enabled: bool,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            st.hover_highlight = enabled;
            if !enabled {
                st.hovered_row = None;
            }
            drop(st);
            this.table.clone().redraw();
        }
        Ok(slf)
    }

    pub fn row_height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if !(20..=160).contains(&height) {
            return Err(MfltkError::Layout(format!(
                "DataGrid.row_height must be between 20 and 160, got {height}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().row_h = height;
            let mut tbl = this.table.clone();
            tbl.set_row_height_all(height);
            tbl.redraw();
        }
        Ok(slf)
    }

    pub fn header_height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if !(22..=120).contains(&height) {
            return Err(MfltkError::Layout(format!(
                "DataGrid.header_height must be between 22 and 120, got {height}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().header_h = height;
            let mut tbl = this.table.clone();
            tbl.set_col_header_height(height);
            tbl.redraw();
        }
        Ok(slf)
    }

    pub fn column_badges<'py>(
        slf: Bound<'py, Self>,
        col: usize,
        mapping: HashMap<String, String>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let ncols = this.state.borrow().headers.len();
            if col >= ncols {
                return Err(MfltkError::Layout(format!(
                    "column_badges column {col} is out of bounds for {ncols} columns."
                ))
                .into());
            }
            this.state.borrow_mut().column_badges.insert(col, mapping);
            this.table.clone().redraw();
        }
        Ok(slf)
    }

    pub fn column_actions<'py>(
        slf: Bound<'py, Self>,
        col: usize,
        actions: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        let mut parsed = Vec::new();
        for item in actions.try_iter()? {
            let elem = item?;
            if let Ok(lbl) = elem.extract::<String>() {
                parsed.push(GridActionSpec {
                    label: lbl,
                    variant: "secondary".to_string(),
                });
            } else if let Ok((lbl, var)) = elem.extract::<(String, String)>() {
                parsed.push(GridActionSpec {
                    label: lbl,
                    variant: var,
                });
            } else {
                return Err(MfltkError::Layout(
                    "column_actions items must be `str` or `(label: str, variant: str)` tuples."
                        .to_string(),
                )
                .into());
            }
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let ncols = this.state.borrow().headers.len();
            if col >= ncols {
                return Err(MfltkError::Layout(format!(
                    "column_actions column {col} is out of bounds for {ncols} columns."
                ))
                .into());
            }
            let mut st = this.state.borrow_mut();
            st.editable_cols.remove(&col);
            st.column_actions.insert(col, parsed);
            drop(st);
            this.table.clone().redraw();
        }
        Ok(slf)
    }

    pub fn scroll_to_row<'py>(slf: Bound<'py, Self>, row: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut ed = this.editor.clone();
            let mut tbl = this.table.clone();
            commit_and_hide_editor(&this.state, &mut ed, &mut tbl, true);
            let (rh, n) = {
                let st = this.state.borrow();
                (st.row_h.max(18), st.row_count())
            };
            let clamped = row.min(n.saturating_sub(1)) as i32;
            let hdr_h = if tbl.col_header() {
                tbl.col_header_height()
            } else {
                0
            };
            let viewport_h = (tbl.h() - hdr_h).max(rh);
            let max_scroll = ((n as i32) * rh - viewport_h).max(0);
            let target_y = (clamped * rh).clamp(0, max_scroll);
            let mut vbar = tbl.scrollbar();
            vbar.set_value(f64::from(target_y));
            tbl.redraw();
        }
        Ok(slf)
    }

    #[pyo3(signature = (row=None))]
    pub fn select_row<'py>(slf: Bound<'py, Self>, row: Option<usize>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut tbl = this.table.clone();
            tbl.select_all_rows(TableRowSelectFlag::Deselect);
            let mut st = this.state.borrow_mut();
            if let Some(r) = row {
                if r >= st.row_count() {
                    return Err(MfltkError::General(format!(
                        "DataGrid.select_row({r}) is out of bounds."
                    ))
                    .into());
                }
                let _ = tbl.select_row(r as i32, TableRowSelectFlag::Select);
                st.selected_row = Some(r);
            } else {
                st.selected_row = None;
            }
            drop(st);
            tbl.redraw();
        }
        Ok(slf)
    }

    #[getter]
    pub fn selected_data(&self) -> PyResult<Option<Vec<String>>> {
        self.ensure_alive()?;
        let st = self.state.borrow();
        Ok(st.selected_row.and_then(|r| {
            if r < st.row_count() {
                Some(st.get_visual_row_vec(r))
            } else {
                None
            }
        }))
    }

    #[getter]
    pub fn checked_rows(&self) -> PyResult<Vec<usize>> {
        self.ensure_alive()?;
        Ok(self.state.borrow().checked_visual_rows())
    }

    pub fn set_checked_rows<'py>(
        slf: Bound<'py, Self>,
        rows: Vec<usize>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            st.checked_backing_rows.clear();
            let n = st.row_count();
            for r in rows {
                if r < n {
                    st.set_vis_row_checked(r, true);
                }
            }
            drop(st);
            this.table.clone().redraw();
        }
        Ok(slf)
    }

    pub fn clear_checked<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().checked_backing_rows.clear();
            this.table.clone().redraw();
        }
        Ok(slf)
    }

    #[pyo3(signature = (col, ascending=true))]
    pub fn sort_by<'py>(
        slf: Bound<'py, Self>,
        col: usize,
        ascending: bool,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut ed = this.editor.clone();
            let mut tbl = this.table.clone();
            commit_and_hide_editor(&this.state, &mut ed, &mut tbl, true);
            {
                let mut st = this.state.borrow_mut();
                if col >= st.headers.len() {
                    return Err(MfltkError::Layout(format!(
                        "DataGrid.sort_by column {col} is out of bounds."
                    ))
                    .into());
                }
                st.sort_by_column(col, ascending);
            }
            tbl.select_all_rows(TableRowSelectFlag::Deselect);
            tbl.redraw();
        }
        Ok(slf)
    }

    pub fn on_select<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "DataGrid.on_select expects a callable accepting an Event parameter.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().on_select = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn on_click<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "DataGrid.on_click expects a callable accepting an Event parameter.".to_string(),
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

    pub fn on_double_click<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "DataGrid.on_double_click expects a callable accepting an Event parameter."
                    .to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().on_double_click = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn on_right_click<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "DataGrid.on_right_click expects a callable accepting an Event parameter."
                    .to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().on_right_click = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn on_check<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "DataGrid.on_check expects a callable accepting an Event parameter.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().on_check = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn on_action<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "DataGrid.on_action expects a callable accepting an Event parameter.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().on_action = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn on_cell_edit<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "DataGrid.on_cell_edit expects a callable accepting an Event parameter."
                    .to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().on_cell_edit = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("DataGrid width must be > 0, got {width}.")).into(),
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
                MfltkError::Layout(format!("DataGrid height must be > 0, got {height}.")).into(),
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
            let Some(ow) = fltk::widget::Widget::from_dyn_widget(&this.outer_group) else {
                return Ok(slf);
            };
            set_constraints_visible(&this.constraints, &ow, &this.parent, visible);
        }
        Ok(slf)
    }

    pub fn tooltip<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_widget_tooltip(&this.table.as_base_widget(), text);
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
            this.state.borrow_mut().context_menu = Some(menu.clone());
        }
        Ok(slf)
    }

    pub fn toggle_row_check(&self, row: usize) -> PyResult<bool> {
        self.ensure_alive()?;
        let (wid, next_chk, rvec, cb_opt) = Python::with_gil(|py| {
            let mut st = self.state.borrow_mut();
            if row >= st.row_count() {
                return Err(MfltkError::General(format!(
                    "DataGrid.toggle_row_check({row}) is out of bounds."
                )));
            }
            let next = !st.is_vis_row_checked(row);
            st.set_vis_row_checked(row, next);
            let rv = st.get_visual_row_vec(row);
            Ok((
                st.widget_id.clone(),
                next,
                rv,
                st.on_check.as_ref().map(|c| c.clone_ref(py)),
            ))
        })?;
        request_widget_redraw(&self.table.as_base_widget());
        if let Some(cb) = cb_opt {
            let ev = Event::new(wid, "check", None, None)
                .with_bool(next_chk)
                .with_index(Some(row))
                .with_row_context(rvec);
            runtime::dispatch_event(&cb, ev);
        }
        Ok(next_chk)
    }

    #[pyo3(signature = (row, col, action_index=0))]
    pub fn trigger_action(&self, row: usize, col: usize, action_index: usize) -> PyResult<bool> {
        self.ensure_alive()?;
        let payload_opt = Python::with_gil(|py| {
            let mut st = self.state.borrow_mut();
            if row >= st.row_count() || col >= st.headers.len() {
                return None;
            }
            let act_lbl = st
                .column_actions
                .get(&col)
                .and_then(|acts| acts.get(action_index))
                .map(|a| a.label.clone())?;
            st.selected_row = Some(row);
            let rvec = st.get_visual_row_vec(row);
            Some((
                st.widget_id.clone(),
                act_lbl,
                rvec,
                st.on_action.as_ref().map(|c| c.clone_ref(py)),
            ))
        });
        let Some((wid, act_lbl, rvec, maybe_cb)) = payload_opt else {
            return Ok(false);
        };
        let mut tbl = self.table.clone();
        tbl.select_all_rows(TableRowSelectFlag::Deselect);
        let _ = tbl.select_row(row as i32, TableRowSelectFlag::Select);
        request_widget_redraw(&tbl.as_base_widget());
        if let Some(cb) = maybe_cb {
            let ev = Event::new(wid, "action", None, None)
                .with_text(act_lbl)
                .with_index(Some(row))
                .with_column(Some(col))
                .with_row_context(rvec);
            runtime::dispatch_event(&cb, ev);
        }
        Ok(true)
    }

    #[getter]
    pub fn row_count(&self) -> PyResult<usize> {
        self.ensure_alive()?;
        Ok(self.state.borrow().row_count())
    }

    #[getter]
    pub fn selected_row(&self) -> PyResult<Option<usize>> {
        self.ensure_alive()?;
        Ok(self.state.borrow().selected_row)
    }

    #[getter]
    pub fn is_editing(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.state.borrow().active_edit.is_some())
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let g = &self.outer_group;
        Ok((g.x(), g.y(), g.w(), g.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.state.borrow().widget_id.clone())
    }
}
