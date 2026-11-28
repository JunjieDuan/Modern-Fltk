use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::menu::ContextMenu;
use crate::widgets::{
    set_constraints_col_span, set_constraints_flex, set_constraints_visible, set_widget_tooltip,
    ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::draw;
use fltk::enums::{Align, Font, FrameType};
use fltk::prelude::*;
use fltk::table::{TableContext, TableRow, TableRowSelectFlag, TableRowSelectMode};
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

struct ListViewState {
    widget_id: String,
    items: Vec<String>,
    selected: Option<usize>,
    on_select: Option<Py<PyAny>>,
}

/// Scrollable selectable single-column ListView styled via Design Tokens.
#[pyclass(module = "modernfltk", unsendable)]
pub struct ListView {
    widget_id: String,
    table: TableRow,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<ListViewState>>,
}

impl ListView {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.table.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "ListView '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl ListView {
    #[new]
    #[pyo3(signature = (items=None, selected=None))]
    pub fn new(items: Option<Vec<String>>, selected: Option<usize>) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("list-view")?;
        let lifecycle = parent.lifecycle();
        let palette = runtime::current_theme()?;

        let list_items = items.unwrap_or_default();
        if let Some(sel) = selected {
            if sel >= list_items.len() {
                return Err(MfltkError::Layout(format!(
                    "Initial ListView selected index {sel} out of range (len = {}).",
                    list_items.len()
                ))
                .into());
            }
        }

        let iw = 240;
        let ih = 160;
        let mut table = TableRow::default().with_size(iw, ih);
        table.set_frame(FrameType::NoBox);
        table.set_table_frame(FrameType::NoBox);
        table.set_color(palette.card.to_fltk());
        {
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
        table.set_type(TableRowSelectMode::Single);
        table.set_cols(1);
        table.set_col_header(false);
        table.set_row_header(false);
        table.set_row_height_all(34);
        table.set_rows(list_items.len() as i32);
        table.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        table.draw(|t| {
            let pal = runtime::current_theme_unchecked();
            let vbar = t.scrollbar();
            let hbar = t.hscrollbar();
            crate::drawing::primitives::paint_capsule_scrollbar_pair(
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

        if let Some(sel) = selected {
            let _ = table.select_row(sel as i32, TableRowSelectFlag::Select);
        }

        let state = Rc::new(RefCell::new(ListViewState {
            widget_id: widget_id.clone(),
            items: list_items,
            selected,
            on_select: None,
        }));

        let state_for_draw = Rc::clone(&state);
        table.draw_cell(move |t, ctx, row, _col, x, y, w, h| match ctx {
            TableContext::StartPage => {
                let col_w = (t.w() - 14).max(40);
                t.set_col_width(0, col_w);
                draw::set_font(Font::Helvetica, 14);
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
                if is_sel {
                    draw::draw_rect_fill(x, y + 2, 3, (h - 4).max(4), sel_accent.to_fltk());
                }

                let txt = state_for_draw
                    .borrow()
                    .items
                    .get(row as usize)
                    .cloned()
                    .unwrap_or_default();
                let font = if is_sel {
                    Font::HelveticaBold
                } else {
                    Font::Helvetica
                };
                draw::set_font(font, 14);
                draw::set_draw_color(palette.foreground.to_fltk());
                draw::draw_text2(
                    &txt,
                    x + 12,
                    y,
                    (w - 24).max(0),
                    h,
                    Align::Left | Align::Inside,
                );
                draw::pop_clip();
            }
            _ => {}
        });

        let state_for_cb = Rc::clone(&state);
        table.set_callback(move |t| {
            if t.callback_context() == TableContext::Cell {
                let r = t.callback_row();
                if r >= 0 {
                    let idx = r as usize;
                    let extracted = Python::with_gil(|py| {
                        let mut st = state_for_cb.borrow_mut();
                        if idx >= st.items.len() {
                            return None;
                        }
                        st.selected = Some(idx);
                        let val = st.items[idx].clone();
                        st.on_select
                            .as_ref()
                            .map(|cb| (cb.clone_ref(py), st.widget_id.clone(), val))
                    });
                    if let Some((cb, wid, val)) = extracted {
                        let ev = Event::new(wid, "select", None, None)
                            .with_text(val)
                            .with_index(Some(idx));
                        runtime::dispatch_event(&cb, ev);
                    }
                }
            }
        });

        let state_for_sim = Rc::clone(&state);
        table.handle(move |t, ev| {
            if !runtime::is_simulating_event() {
                return false;
            }
            if ev == fltk::enums::Event::Released
                && runtime::ev_mouse_button() == fltk::app::MouseButton::Left
            {
                let my = runtime::ev_y();
                let rel_y = my - t.y();
                if rel_y >= 0 && rel_y < t.h() {
                    let scroll_y = t.scrollbar().value() as i32;
                    let row = (rel_y + scroll_y) / 34;
                    if row >= 0 && row < t.rows() {
                        t.select_all_rows(TableRowSelectFlag::Deselect);
                        let _ = t.select_row(row, TableRowSelectFlag::Select);
                        let idx = row as usize;
                        let extracted = Python::with_gil(|py| {
                            let mut st = state_for_sim.borrow_mut();
                            if idx >= st.items.len() {
                                return None;
                            }
                            st.selected = Some(idx);
                            let val = st.items[idx].clone();
                            st.on_select
                                .as_ref()
                                .map(|cb| (cb.clone_ref(py), st.widget_id.clone(), val))
                        });
                        t.redraw();
                        if let Some((cb, wid, val)) = extracted {
                            let ev_obj = Event::new(wid, "select", None, None)
                                .with_text(val)
                                .with_index(Some(idx));
                            runtime::dispatch_event(&cb, ev_obj);
                        }
                        return true;
                    }
                }
            }
            if ev == fltk::enums::Event::Push {
                return true;
            }
            false
        });

        let mut table_for_theme = table.clone();
        runtime::register_window_refresh_hook(lifecycle.window_id, move |tokens| {
            if !table_for_theme.was_deleted() {
                table_for_theme.set_color(tokens.card.to_fltk());
                let mut vbar = table_for_theme.scrollbar();
                vbar.set_color(tokens.card.to_fltk());
                vbar.set_selection_color(tokens.muted_foreground.to_fltk());
                let mut hbar = table_for_theme.hscrollbar();
                hbar.set_color(tokens.card.to_fltk());
                hbar.set_selection_color(tokens.muted_foreground.to_fltk());
                table_for_theme.redraw();
            }
        })?;

        let state_for_cleanup = Rc::clone(&state);
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if let Ok(mut st) = state_for_cleanup.try_borrow_mut() {
                st.on_select = None;
            }
        })?;

        let constraints = Rc::new(RefCell::new(LayoutConstraints::new(iw, ih, false, true)));

        let table_for_relayout = table.clone();
        parent.add_child(ChildElement::leaf_with_hook(
            table.as_base_widget(),
            Rc::clone(&constraints),
            move |_x, _y, w, _h| {
                let mut tbl = table_for_relayout.clone();
                if !tbl.was_deleted() {
                    tbl.set_col_width(0, (w - 14).max(40));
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
        })
    }

    #[getter]
    pub fn items(&self) -> PyResult<Vec<String>> {
        self.ensure_alive()?;
        Ok(self.state.borrow().items.clone())
    }

    #[pyo3(signature = (items, preserve_selection=true))]
    pub fn set_items<'py>(
        slf: Bound<'py, Self>,
        items: Vec<String>,
        preserve_selection: bool,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let n = items.len();
            let len = n as i32;
            let restored_sel = {
                let mut st = this.state.borrow_mut();
                let prev = if preserve_selection {
                    st.selected.filter(|&r| r < n)
                } else {
                    None
                };
                st.items = items;
                st.selected = prev;
                prev
            };
            let mut tbl = this.table.clone();
            if tbl.rows() != len {
                tbl.set_rows(len);
                if len > 0 {
                    tbl.set_row_height_all(34);
                }
            }
            tbl.select_all_rows(TableRowSelectFlag::Deselect);
            if let Some(sr) = restored_sel {
                let _ = tbl.select_row(sr as i32, TableRowSelectFlag::Select);
            }
            tbl.redraw();
        }
        Ok(slf)
    }

    pub fn append<'py>(slf: Bound<'py, Self>, item: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let new_len = {
                let mut st = this.state.borrow_mut();
                st.items.push(item.to_string());
                st.items.len() as i32
            };
            let mut tbl = this.table.clone();
            tbl.set_rows(new_len);
            tbl.set_row_height(new_len - 1, 34);
            tbl.redraw();
        }
        Ok(slf)
    }

    pub fn clear<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        Self::set_items(slf, Vec::new(), false)
    }

    #[getter]
    pub fn selected_index(&self) -> PyResult<Option<usize>> {
        self.ensure_alive()?;
        Ok(self.state.borrow().selected)
    }

    #[getter]
    pub fn selected_value(&self) -> PyResult<Option<String>> {
        self.ensure_alive()?;
        let st = self.state.borrow();
        Ok(st.selected.and_then(|i| st.items.get(i).cloned()))
    }

    pub fn select<'py>(slf: Bound<'py, Self>, index: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                if index >= st.items.len() {
                    return Err(MfltkError::Layout(format!(
                        "ListView index {index} out of range (len = {}).",
                        st.items.len()
                    ))
                    .into());
                }
                st.selected = Some(index);
            }
            let mut tbl = this.table.clone();
            tbl.select_all_rows(TableRowSelectFlag::Deselect);
            let _ = tbl.select_row(index as i32, TableRowSelectFlag::Select);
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
            return Err(
                MfltkError::Layout(format!("ListView width must be > 0, got {width}.")).into(),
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
                MfltkError::Layout(format!("ListView height must be > 0, got {height}.")).into(),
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

    pub fn on_select<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "ListView.on_select expects a callable accepting an Event parameter."
                        .to_string(),
                )
                .into());
            }
            this.state.borrow_mut().on_select = Some(callback.clone().unbind());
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
