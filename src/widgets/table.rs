use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::theme::ThemeTokens;
use crate::widgets::menu::ContextMenu;
use crate::widgets::{
    request_widget_redraw, set_constraints_col_span, set_constraints_flex, set_constraints_visible,
    set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app;
use fltk::draw;
use fltk::enums::{Align, CallbackTrigger, Font, FrameType};
use fltk::prelude::*;
use fltk::table::{TableContext, TableRow, TableRowSelectFlag, TableRowSelectMode};
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::rc::Rc;

fn style_table_chrome(table: &mut TableRow, palette: &ThemeTokens) {
    // CRITICAL: Must use FrameType::NoBox (never FlatBox!), because C++ Fl_Table::draw()
    // unconditionally calls `draw_box(box(), x(), y(), w(), h(), color())` even on partial
    // FL_DAMAGE_CHILD updates during mouse drag selection, which would wipe out headers & other rows!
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

struct TableState {
    widget_id: String,
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
    column_weights: Option<Vec<f32>>,
    user_col_widths: Option<Vec<i32>>,
    last_applied_col_widths: Vec<i32>,
    last_applied_table_w: i32,
    column_aligns: Vec<Align>,
    sortable: bool,
    sort_col: Option<usize>,
    sort_asc: bool,
    selected_row: Option<usize>,
    on_select: Option<Py<PyAny>>,
    on_double_click: Option<Py<PyAny>>,
}

fn compare_cells(a: &str, b: &str) -> Ordering {
    if let (Ok(na), Ok(nb)) = (a.trim().parse::<f64>(), b.trim().parse::<f64>()) {
        na.partial_cmp(&nb).unwrap_or(Ordering::Equal)
    } else {
        a.cmp(b)
    }
}

fn sort_rows_in_state(st: &mut TableState, col: usize, ascending: bool) {
    st.rows.sort_by(|ra, rb| {
        let sa = ra.get(col).map_or("", String::as_str);
        let sb = rb.get(col).map_or("", String::as_str);
        let ord = compare_cells(sa, sb);
        if ascending { ord } else { ord.reverse() }
    });
    st.sort_col = Some(col);
    st.sort_asc = ascending;
    st.selected_row = None;
}

fn capture_table_user_resized_columns(tbl: &TableRow, state: &Rc<RefCell<TableState>>) {
    let Ok(mut st) = state.try_borrow_mut() else {
        return;
    };
    let ncols = st.columns.len();
    if tbl.was_deleted()
        || tbl.cols() != ncols as i32
        || st.last_applied_col_widths.len() != ncols
        || ncols == 0
    {
        return;
    }
    let mut live = Vec::with_capacity(ncols);
    for c in 0..ncols {
        live.push(tbl.col_width(c as i32).max(36));
    }
    if live != st.last_applied_col_widths {
        st.last_applied_col_widths = live.clone();
        st.user_col_widths = Some(live);
    }
}

fn distribute_table_columns_from_state(
    tbl: &mut TableRow,
    total_w: i32,
    state: &Rc<RefCell<TableState>>,
) {
    let (num_cols, weights, user_widths, last_w) = {
        let st = state.borrow();
        (
            st.columns.len(),
            st.column_weights.clone(),
            st.user_col_widths.clone(),
            st.last_applied_table_w,
        )
    };
    if num_cols == 0 {
        return;
    }
    let avail = (total_w - 14).max((num_cols as i32) * 48);
    let mut applied = Vec::with_capacity(num_cols);

    if let Some(uws) = user_widths.filter(|v| v.len() == num_cols) {
        let user_sum: i32 = uws.iter().map(|&v| v.max(36)).sum();
        let old_avail = (last_w - 14).max((num_cols as i32) * 48);
        let same_w = (total_w - last_w).abs() <= 2;
        let intentional_overflow = user_sum > old_avail + 8;
        if same_w || intentional_overflow || user_sum <= 0 {
            for (c, &w_px) in uws.iter().enumerate() {
                let cw = w_px.max(36);
                tbl.set_col_width(c as i32, cw);
                applied.push(cw);
            }
        } else {
            let mut used = 0i32;
            for (c, &w_px) in uws.iter().enumerate() {
                let cw = if c + 1 == num_cols {
                    (avail - used).max(40)
                } else {
                    let scaled = ((avail as f64) * (f64::from(w_px.max(36)) / f64::from(user_sum)))
                        .round() as i32;
                    let clamped = scaled.max(40);
                    used += clamped;
                    clamped
                };
                tbl.set_col_width(c as i32, cw);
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

    if let Some(ws) = weights.as_deref().filter(|w| w.len() == num_cols) {
        let sum_w: f32 = ws.iter().map(|v| v.max(0.01)).sum();
        let mut used = 0i32;
        for (c, w_val) in ws.iter().enumerate() {
            let cw = if c + 1 == num_cols {
                (avail - used).max(48)
            } else {
                let piece = ((avail as f32) * (w_val.max(0.01) / sum_w)).round() as i32;
                let clamped = piece.max(48);
                used += clamped;
                clamped
            };
            tbl.set_col_width(c as i32, cw);
            applied.push(cw);
        }
    } else {
        let each = avail / (num_cols as i32);
        for c in 0..num_cols {
            let cw = if c + 1 == num_cols {
                (avail - each * (c as i32)).max(48)
            } else {
                each.max(48)
            };
            tbl.set_col_width(c as i32, cw);
            applied.push(cw);
        }
    }
    if let Ok(mut st) = state.try_borrow_mut() {
        st.last_applied_col_widths = applied;
        st.last_applied_table_w = total_w;
    }
}

fn format_table_selection_tsv(
    tbl: &mut TableRow,
    st: &TableState,
    include_headers: bool,
) -> String {
    let nrows = st.rows.len();
    let mut target_rows: Vec<usize> = Vec::new();
    for r in 0..nrows {
        if tbl.row_selected(r as i32) {
            target_rows.push(r);
        }
    }
    if target_rows.is_empty() {
        if let Some(sr) = st.selected_row {
            if sr < nrows {
                target_rows.push(sr);
            }
        }
    }
    if target_rows.is_empty() {
        return String::new();
    }
    let mut lines: Vec<String> = Vec::with_capacity(target_rows.len() + usize::from(include_headers));
    if include_headers && !st.columns.is_empty() {
        lines.push(st.columns.join("\t"));
    }
    for r in target_rows {
        lines.push(st.rows[r].join("\t"));
    }
    lines.join("\n")
}

/// Multi-column themed data Table built on `fltk::table::TableRow` with custom cell rendering.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Table {
    widget_id: String,
    table: TableRow,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<TableState>>,
    i18n_header_keys: Rc<RefCell<Option<Vec<String>>>>,
    i18n_hook: Cell<bool>,
}

impl Table {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.table.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Table '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Table {
    #[new]
    #[pyo3(signature = (columns, rows=None, sortable=false, multi_select=false))]
    pub fn new(
        columns: Vec<String>,
        rows: Option<Vec<Vec<String>>>,
        sortable: bool,
        multi_select: bool,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if columns.is_empty() {
            return Err(MfltkError::Layout(
                "Table requires at least one column header.".to_string(),
            )
            .into());
        }

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("table")?;
        let lifecycle = parent.lifecycle();
        let palette = runtime::current_theme()?;

        let data_rows = rows.unwrap_or_default();
        let num_cols = columns.len();

        let iw = 360;
        let ih = 200;
        let mut table = TableRow::default().with_size(iw, ih);
        style_table_chrome(&mut table, &palette);
        table.set_trigger(CallbackTrigger::Release | CallbackTrigger::Changed);
        table.set_type(if multi_select {
            TableRowSelectMode::Multi
        } else {
            TableRowSelectMode::Single
        });
        table.set_cols(num_cols as i32);
        table.set_col_header(true);
        table.set_col_header_height(36);
        table.set_col_resize(true);
        table.set_row_header(false);
        table.set_row_height_all(34);
        table.set_rows(data_rows.len() as i32);
        let state = Rc::new(RefCell::new(TableState {
            widget_id: widget_id.clone(),
            column_aligns: vec![Align::Left; num_cols],
            columns,
            rows: data_rows,
            column_weights: None,
            user_col_widths: None,
            last_applied_col_widths: Vec::new(),
            last_applied_table_w: iw,
            sortable,
            sort_col: None,
            sort_asc: true,
            selected_row: None,
            on_select: None,
            on_double_click: None,
        }));

        distribute_table_columns_from_state(&mut table, iw, &state);
        table.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let st_for_draw = Rc::clone(&state);
        table.draw(move |t| {
            let pal = runtime::current_theme_unchecked();
            capture_table_user_resized_columns(t, &st_for_draw);
            let vbar = t.scrollbar();
            let hbar = t.hscrollbar();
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

        let state_for_draw = Rc::clone(&state);
        table.draw_cell(move |t, ctx, row, col, x, y, w, h| match ctx {
            TableContext::StartPage => {
                draw::set_font(Font::Helvetica, 13);
            }
            TableContext::ColHeader => {
                let palette = runtime::current_theme_unchecked();
                draw::push_clip(x, y, w, h);
                draw::draw_rect_fill(x, y, w, h, palette.muted.to_fltk());
                draw::draw_rect_fill(x, y + h - 1, w, 1, palette.border.to_fltk());
                draw::draw_rect_fill(x + w - 1, y, 1, h, palette.border.to_fltk());

                let (header, col_align, sort_dir) = {
                    let st = state_for_draw.borrow();
                    let base = st.columns.get(col as usize).cloned().unwrap_or_default();
                    let al = st
                        .column_aligns
                        .get(col as usize)
                        .copied()
                        .unwrap_or(Align::Left);
                    let sdir = if st.sort_col == Some(col as usize) {
                        Some(st.sort_asc)
                    } else {
                        None
                    };
                    (base, al, sdir)
                };
                let arrow_pad = if sort_dir.is_some() { 18 } else { 0 };
                draw::set_font(Font::HelveticaBold, 13);
                draw::set_draw_color(palette.muted_foreground.to_fltk());
                draw::draw_text2(
                    &header,
                    x + 12,
                    y,
                    (w - 24 - arrow_pad).max(0),
                    h,
                    col_align | Align::Inside,
                );
                if let Some(asc) = sort_dir {
                    primitives::draw_sort_arrow(
                        x + w - 14,
                        y + h / 2,
                        asc,
                        palette.foreground,
                    );
                }
                draw::pop_clip();
            }
            TableContext::Cell => {
                let palette = runtime::current_theme_unchecked();
                let is_sel = t.row_selected(row);
                let sel_accent = palette.text_selection_bg();
                let bg = if is_sel {
                    sel_accent.blend(palette.secondary, 26)
                } else {
                    palette.card
                };
                draw::push_clip(x, y, w, h);
                draw::draw_rect_fill(x, y, w, h, bg.to_fltk());
                draw::draw_rect_fill(x, y + h - 1, w, 1, palette.border.to_fltk());
                if is_sel && col == 0 {
                    draw::draw_rect_fill(x, y + 2, 3, (h - 4).max(4), sel_accent.to_fltk());
                }

                let (cell_txt, col_align) = {
                    let st = state_for_draw.borrow();
                    let txt = st
                        .rows
                        .get(row as usize)
                        .and_then(|r| r.get(col as usize))
                        .cloned()
                        .unwrap_or_default();
                    let al = st
                        .column_aligns
                        .get(col as usize)
                        .copied()
                        .unwrap_or(Align::Left);
                    (txt, al)
                };
                let font = if is_sel {
                    Font::HelveticaBold
                } else {
                    Font::Helvetica
                };
                draw::set_font(font, 13);
                draw::set_draw_color(palette.foreground.to_fltk());
                draw::draw_text2(
                    &cell_txt,
                    x + 12,
                    y,
                    (w - 24).max(0),
                    h,
                    col_align | Align::Inside,
                );
                draw::pop_clip();
            }
            _ => {}
        });

        let state_for_cb = Rc::clone(&state);
        table.set_callback(move |t| match t.callback_context() {
            TableContext::ColHeader => {
                let col = t.callback_col();
                if col >= 0 {
                    let did_sort = {
                        let mut st = state_for_cb.borrow_mut();
                        if !st.sortable || (col as usize) >= st.columns.len() {
                            false
                        } else {
                            let c_idx = col as usize;
                            let next_asc = if st.sort_col == Some(c_idx) {
                                !st.sort_asc
                            } else {
                                true
                            };
                            sort_rows_in_state(&mut st, c_idx, next_asc);
                            true
                        }
                    };
                    if did_sort {
                        t.select_all_rows(TableRowSelectFlag::Deselect);
                        t.redraw();
                    }
                }
            }
            TableContext::Cell => {
                if runtime::is_simulating_event()
                    || runtime::ev_mouse_button() != app::MouseButton::Left
                {
                    return;
                }
                let r = t.callback_row();
                if r >= 0 {
                    let idx = r as usize;
                    let is_dbl = runtime::ev_clicks();
                    let extracted = Python::with_gil(|py| {
                        let mut st = state_for_cb.borrow_mut();
                        if idx >= st.rows.len() {
                            return None;
                        }
                        st.selected_row = Some(idx);
                        let row_vec = st.rows[idx].clone();
                        let wid = st.widget_id.clone();
                        let sel_cb = st.on_select.as_ref().map(|cb| cb.clone_ref(py));
                        let dbl_cb = if is_dbl {
                            st.on_double_click.as_ref().map(|cb| cb.clone_ref(py))
                        } else {
                            None
                        };
                        Some((wid, row_vec, sel_cb, dbl_cb))
                    });
                    if let Some((wid, row_vec, sel_cb, dbl_cb)) = extracted {
                        if let Some(cb) = sel_cb {
                            let ev = Event::new(wid.clone(), "select", None, None)
                                .with_row(row_vec.clone())
                                .with_index(Some(idx));
                            runtime::dispatch_event(&cb, ev);
                        }
                        if let Some(cb) = dbl_cb {
                            let ev = Event::new(wid, "double_click", None, None)
                                .with_row(row_vec)
                                .with_index(Some(idx));
                            runtime::dispatch_event(&cb, ev);
                        }
                    }
                }
            }
            _ => {}
        });

        let state_for_sim = Rc::clone(&state);
        table.handle(move |t, ev| {
            if ev == fltk::enums::Event::KeyDown || ev == fltk::enums::Event::Shortcut {
                let mods = runtime::ev_state();
                let ctrl_or_cmd = (mods.bits()
                    & (fltk::enums::Shortcut::Ctrl.bits()
                        | fltk::enums::Shortcut::Command.bits()))
                    != 0;
                let key = runtime::ev_key();
                if ctrl_or_cmd
                    && (key == fltk::enums::Key::from_char('c')
                        || key == fltk::enums::Key::from_char('C'))
                {
                    let tsv = format_table_selection_tsv(t, &state_for_sim.borrow(), false);
                    if !tsv.is_empty() {
                        let _ = runtime::clipboard_set_text(&tsv);
                        return true;
                    }
                }
            }
            if !runtime::is_simulating_event() {
                return false;
            }
            if ev == fltk::enums::Event::Released
                && runtime::ev_mouse_button() == app::MouseButton::Left
            {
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
                    // Hit-test column header
                    let mut acc_x = 0i32;
                    let ncols = t.cols();
                    for c in 0..ncols {
                        let cw = t.col_width(c);
                        if rel_x >= acc_x && rel_x < acc_x + cw {
                            let did_sort = {
                                let mut st = state_for_sim.borrow_mut();
                                if !st.sortable || (c as usize) >= st.columns.len() {
                                    false
                                } else {
                                    let c_idx = c as usize;
                                    let next_asc = if st.sort_col == Some(c_idx) {
                                        !st.sort_asc
                                    } else {
                                        true
                                    };
                                    sort_rows_in_state(&mut st, c_idx, next_asc);
                                    true
                                }
                            };
                            if did_sort {
                                t.select_all_rows(TableRowSelectFlag::Deselect);
                                request_widget_redraw(&t.as_base_widget());
                            }
                            return true;
                        }
                        acc_x += cw;
                    }
                } else {
                    let scroll_y = t.scrollbar().value() as i32;
                    let row = (rel_y - hdr_h + scroll_y) / 34;
                    if row >= 0 && row < t.rows() {
                        t.select_all_rows(TableRowSelectFlag::Deselect);
                        let _ = t.select_row(row, TableRowSelectFlag::Select);
                        let idx = row as usize;
                        let is_dbl = runtime::ev_clicks();
                        let extracted = Python::with_gil(|py| {
                            let mut st = state_for_sim.borrow_mut();
                            if idx >= st.rows.len() {
                                return None;
                            }
                            st.selected_row = Some(idx);
                            let row_vec = st.rows[idx].clone();
                            let wid = st.widget_id.clone();
                            let sel_cb = st.on_select.as_ref().map(|cb| cb.clone_ref(py));
                            let dbl_cb = if is_dbl {
                                st.on_double_click.as_ref().map(|cb| cb.clone_ref(py))
                            } else {
                                None
                            };
                            Some((wid, row_vec, sel_cb, dbl_cb))
                        });
                        request_widget_redraw(&t.as_base_widget());
                        if let Some((wid, row_vec, sel_cb, dbl_cb)) = extracted {
                            if let Some(cb) = sel_cb {
                                let ev_obj = Event::new(wid.clone(), "select", Some(mx), Some(my))
                                    .with_row(row_vec.clone())
                                    .with_index(Some(idx));
                                runtime::dispatch_event(&cb, ev_obj);
                            }
                            if let Some(cb) = dbl_cb {
                                let ev_obj = Event::new(wid, "double_click", Some(mx), Some(my))
                                    .with_row(row_vec)
                                    .with_index(Some(idx));
                                runtime::dispatch_event(&cb, ev_obj);
                            }
                        }
                        return true;
                    }
                }
            }
            if ev == fltk::enums::Event::Push {
                let _ = t.take_focus();
                return true;
            }
            false
        });

        let mut table_for_theme = table.clone();
        runtime::register_window_refresh_hook(lifecycle.window_id, move |tokens| {
            if !table_for_theme.was_deleted() {
                style_table_chrome(&mut table_for_theme, tokens);
                request_widget_redraw(&table_for_theme.as_base_widget());
            }
        })?;

        let state_for_cleanup = Rc::clone(&state);
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if let Ok(mut st) = state_for_cleanup.try_borrow_mut() {
                st.on_select = None;
                st.on_double_click = None;
            }
        })?;

        let constraints = Rc::new(RefCell::new(LayoutConstraints::new(iw, ih, true, true)));

        let table_for_relayout = table.clone();
        let state_for_relayout = Rc::clone(&state);
        parent.add_child(ChildElement::leaf_with_hook(
            table.as_base_widget(),
            Rc::clone(&constraints),
            move |_x, _y, w, _h| {
                let mut tbl = table_for_relayout.clone();
                if !tbl.was_deleted() {
                    capture_table_user_resized_columns(&tbl, &state_for_relayout);
                    distribute_table_columns_from_state(&mut tbl, w, &state_for_relayout);
                }
            },
        ))?;

        Ok(Self {
            widget_id,
            table,
            lifecycle,
            parent,
            constraints,
            state,
            i18n_header_keys: Rc::new(RefCell::new(None)),
            i18n_hook: Cell::new(false),
        })
    }

    #[getter]
    pub fn columns(&self) -> PyResult<Vec<String>> {
        self.ensure_alive()?;
        Ok(self.state.borrow().columns.clone())
    }

    pub fn set_columns<'py>(
        slf: Bound<'py, Self>,
        columns: Vec<String>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let ncols = this.state.borrow().columns.len();
            if columns.len() != ncols {
                return Err(MfltkError::Layout(format!(
                    "Table.set_columns length ({}) must match existing column count ({ncols}).",
                    columns.len()
                ))
                .into());
            }
            *this.i18n_header_keys.borrow_mut() = None;
            this.state.borrow_mut().columns = columns;
            this.table.clone().redraw();
        }
        Ok(slf)
    }

    pub fn set_headers<'py>(
        slf: Bound<'py, Self>,
        columns: Vec<String>,
    ) -> PyResult<Bound<'py, Self>> {
        Self::set_columns(slf, columns)
    }

    pub fn i18n_headers<'py>(
        slf: Bound<'py, Self>,
        keys: Vec<String>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let ncols = this.state.borrow().columns.len();
            if keys.len() != ncols {
                return Err(MfltkError::Layout(format!(
                    "Table.i18n_headers length ({}) must match column count ({ncols}).",
                    keys.len()
                ))
                .into());
            }
            let resolved: Vec<String> = keys
                .iter()
                .map(|k| crate::i18n::translate_key(k))
                .collect();
            *this.i18n_header_keys.borrow_mut() = Some(keys);
            this.state.borrow_mut().columns = resolved;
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
                        st_rc.borrow_mut().columns = cols;
                        request_widget_redraw(&tbl_clone.as_base_widget());
                    }
                })?;
            }
        }
        Ok(slf)
    }

    #[getter]
    pub fn row_count(&self) -> PyResult<usize> {
        self.ensure_alive()?;
        Ok(self.state.borrow().rows.len())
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
            let n = rows.len();
            let nrows = n as i32;
            let restored_sel = {
                let mut st = this.state.borrow_mut();
                let prev = if preserve_selection {
                    st.selected_row.filter(|&r| r < n)
                } else {
                    None
                };
                st.rows = rows;
                st.selected_row = prev;
                prev
            };
            let mut tbl = this.table.clone();
            let prev_sy = tbl.scrollbar().value();
            if tbl.rows() != nrows {
                tbl.set_rows(nrows);
                if nrows > 0 {
                    tbl.set_row_height_all(34);
                }
            }
            tbl.select_all_rows(TableRowSelectFlag::Deselect);
            if let Some(sr) = restored_sel {
                let _ = tbl.select_row(sr as i32, TableRowSelectFlag::Select);
            }
            if preserve_selection {
                let hdr_h = if tbl.col_header() { tbl.col_header_height() } else { 0 };
                let max_sy = f64::from((nrows * 34 - (tbl.h() - hdr_h).max(34)).max(0));
                let mut vbar = tbl.scrollbar();
                vbar.set_value(prev_sy.clamp(0.0, max_sy));
            }
            tbl.redraw();
        }
        Ok(slf)
    }

    pub fn append_row<'py>(slf: Bound<'py, Self>, row: Vec<String>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let nrows = {
                let mut st = this.state.borrow_mut();
                st.rows.push(row);
                st.rows.len() as i32
            };
            let mut tbl = this.table.clone();
            tbl.set_rows(nrows);
            tbl.set_row_height(nrows - 1, 34);
            tbl.redraw();
        }
        Ok(slf)
    }

    pub fn clear<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        Self::set_rows(slf, Vec::new(), false)
    }

    #[getter]
    pub fn selected_row(&self) -> PyResult<Option<usize>> {
        self.ensure_alive()?;
        Ok(self.state.borrow().selected_row)
    }

    #[getter]
    pub fn selected_data(&self) -> PyResult<Option<Vec<String>>> {
        self.ensure_alive()?;
        let st = self.state.borrow();
        Ok(st.selected_row.and_then(|i| st.rows.get(i).cloned()))
    }

    pub fn select_row<'py>(slf: Bound<'py, Self>, row: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                if row >= st.rows.len() {
                    return Err(MfltkError::Layout(format!(
                        "Table row index {row} out of range (row_count = {}).",
                        st.rows.len()
                    ))
                    .into());
                }
                st.selected_row = Some(row);
            }
            let mut tbl = this.table.clone();
            tbl.select_all_rows(TableRowSelectFlag::Deselect);
            let _ = tbl.select_row(row as i32, TableRowSelectFlag::Select);
            tbl.redraw();
        }
        Ok(slf)
    }

    pub fn fill<'py>(slf: Bound<'py, Self>, fill: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.constraints.borrow_mut().fill_main = fill;
            this.parent.request_relayout();
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(MfltkError::Layout(format!("Table width must be > 0, got {width}.")).into());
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
                MfltkError::Layout(format!("Table height must be > 0, got {height}.")).into(),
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

    #[getter]
    pub fn selected_rows(&self) -> PyResult<Vec<usize>> {
        self.ensure_alive()?;
        let nrows = self.state.borrow().rows.len();
        let mut tbl = self.table.clone();
        let mut out = Vec::new();
        for r in 0..nrows {
            if tbl.row_selected(r as i32) {
                out.push(r);
            }
        }
        Ok(out)
    }

    /// Copies selected row(s) as Tab-Separated Values (`\t` / `\n`) to the system clipboard and returns the TSV string.
    #[pyo3(signature = (include_headers=false))]
    pub fn copy_selection(&self, include_headers: bool) -> PyResult<String> {
        self.ensure_alive()?;
        let mut tbl = self.table.clone();
        let tsv = format_table_selection_tsv(&mut tbl, &self.state.borrow(), include_headers);
        if !tsv.is_empty() {
            runtime::clipboard_set_text(&tsv)?;
        }
        Ok(tsv)
    }

    #[pyo3(signature = (column, ascending=true))]
    pub fn sort_by<'py>(
        slf: Bound<'py, Self>,
        column: usize,
        ascending: bool,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                if column >= st.columns.len() {
                    return Err(MfltkError::Layout(format!(
                        "Table sort column {column} out of range (columns = {}).",
                        st.columns.len()
                    ))
                    .into());
                }
                sort_rows_in_state(&mut st, column, ascending);
            }
            let mut tbl = this.table.clone();
            tbl.select_all_rows(TableRowSelectFlag::Deselect);
            tbl.redraw();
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
            let ncols = this.state.borrow().columns.len();
            if weights.len() != ncols || weights.iter().any(|w| !w.is_finite() || *w <= 0.0) {
                return Err(MfltkError::Layout(format!(
                    "Table column_weights must have length {ncols} with positive finite values."
                ))
                .into());
            }
            {
                let mut st = this.state.borrow_mut();
                st.column_weights = Some(weights);
                st.user_col_widths = None;
            }
            let mut tbl = this.table.clone();
            let tw = tbl.w();
            distribute_table_columns_from_state(&mut tbl, tw, &this.state);
            tbl.redraw();
        }
        Ok(slf)
    }

    #[getter]
    pub fn column_widths(&self) -> PyResult<Vec<i32>> {
        self.ensure_alive()?;
        capture_table_user_resized_columns(&self.table, &self.state);
        let n = self.state.borrow().columns.len();
        Ok((0..n).map(|c| self.table.col_width(c as i32)).collect())
    }

    pub fn set_column_width<'py>(
        slf: Bound<'py, Self>,
        col: usize,
        width: i32,
    ) -> PyResult<Bound<'py, Self>> {
        if width < 36 {
            return Err(
                MfltkError::Layout(format!("Table.set_column_width must be >= 36, got {width}."))
                    .into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            capture_table_user_resized_columns(&this.table, &this.state);
            {
                let mut st = this.state.borrow_mut();
                let ncols = st.columns.len();
                if col >= ncols {
                    return Err(MfltkError::Layout(format!(
                        "Table.set_column_width column {col} out of bounds for {ncols} columns."
                    ))
                    .into());
                }
                let mut cur = st.user_col_widths.clone().unwrap_or_else(|| {
                    (0..ncols)
                        .map(|c| this.table.col_width(c as i32).max(36))
                        .collect()
                });
                cur[col] = width;
                st.last_applied_col_widths = cur.clone();
                st.user_col_widths = Some(cur);
            }
            let mut tbl = this.table.clone();
            tbl.set_col_width(col as i32, width);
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
            let tw = tbl.w();
            distribute_table_columns_from_state(&mut tbl, tw, &this.state);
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
            let ncols = this.state.borrow().columns.len();
            if aligns.len() != ncols {
                return Err(MfltkError::Layout(format!(
                    "Table column_aligns must have length {ncols}."
                ))
                .into());
            }
            let mut parsed = Vec::with_capacity(ncols);
            for a in &aligns {
                let fl = match a.trim() {
                    "left" | "start" => Align::Left,
                    "center" => Align::Center,
                    "right" | "end" => Align::Right,
                    other => {
                        return Err(MfltkError::Layout(format!(
                            "Invalid Table column align '{other}': expected 'left', 'center', or 'right'."
                        ))
                        .into());
                    }
                };
                parsed.push(fl);
            }
            this.state.borrow_mut().column_aligns = parsed;
            this.table.clone().redraw();
        }
        Ok(slf)
    }

    pub fn on_double_click<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "Table.on_double_click expects a callable accepting an Event parameter."
                        .to_string(),
                )
                .into());
            }
            this.state.borrow_mut().on_double_click = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_visible(
                &this.constraints,
                &this.table.as_base_widget(),
                &this.parent,
                visible,
            );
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
                this.table.as_base_widget(),
                menu.clone(),
            )?;
        }
        Ok(slf)
    }

    pub fn on_select<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "Table.on_select expects a callable accepting an Event parameter.".to_string(),
                )
                .into());
            }
            this.state.borrow_mut().on_select = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let t = &self.table;
        Ok((t.x(), t.y(), t.w(), t.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.widget_id.clone())
    }
}
