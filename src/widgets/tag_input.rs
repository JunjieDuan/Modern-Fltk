use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::image::draw_tinted_icon;
use crate::widgets::{
    request_widget_redraw, set_constraints_col_span, set_constraints_flex, set_constraints_visible,
    set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::draw;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key, Shortcut};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

const PAD_X: i32 = 8;
const PAD_Y: i32 = 6;
const TAG_H: i32 = 24;
const TAG_GAP_X: i32 = 6;
const TAG_GAP_Y: i32 = 6;
const MIN_DRAFT_W: i32 = 84;

#[derive(Clone)]
struct TagPillGeom {
    index: usize,
    x: i32,
    y: i32,
    w: i32,
    close_x: i32,
}

struct TagLayoutResult {
    pills: Vec<TagPillGeom>,
    draft_x: i32,
    draft_y: i32,
    draft_w: i32,
    total_h: i32,
}

struct TagInputState {
    widget_id: String,
    tags: Vec<String>,
    draft: String,
    placeholder: String,
    max_tags: Option<usize>,
    invalid: bool,
    hovered_close: Option<usize>,
    focused: bool,
    disabled: bool,
    on_change: Option<Py<PyAny>>,
}

fn measure_tag_width(text: &str) -> i32 {
    draw::set_font(Font::Helvetica, 12);
    let (tw, _) = draw::measure(text, false);
    let base = if tw > 0 {
        tw
    } else {
        (text.chars().count() as i32) * 7
    };
    (base + 28).clamp(40, 260)
}

fn compute_tag_flow(tags: &[String], wx: i32, wy: i32, ww: i32) -> TagLayoutResult {
    let inner_w = (ww - PAD_X * 2).max(48);
    let start_x = wx + PAD_X;
    let mut cx = start_x;
    let mut cy = wy + PAD_Y;
    let mut pills = Vec::with_capacity(tags.len());

    for (idx, tag) in tags.iter().enumerate() {
        let pw = measure_tag_width(tag).min(inner_w);
        if cx > start_x && cx + pw > wx + ww - PAD_X {
            cx = start_x;
            cy += TAG_H + TAG_GAP_Y;
        }
        pills.push(TagPillGeom {
            index: idx,
            x: cx,
            y: cy,
            w: pw,
            close_x: cx + pw - 18,
        });
        cx += pw + TAG_GAP_X;
    }

    if cx > start_x && cx + MIN_DRAFT_W > wx + ww - PAD_X {
        cx = start_x;
        cy += TAG_H + TAG_GAP_Y;
    }
    let draft_w = (wx + ww - PAD_X - cx).max(24);
    let total_h = (cy - wy) + TAG_H + PAD_Y;

    TagLayoutResult {
        pills,
        draft_x: cx,
        draft_y: cy,
        draft_w,
        total_h: total_h.max(36),
    }
}

fn deduplicate_tags(raw: Vec<String>, max_tags: Option<usize>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in raw {
        let trimmed = item.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !out.iter().any(|existing| existing == trimmed) {
            out.push(trimmed.to_string());
            if let Some(limit) = max_tags {
                if out.len() >= limit {
                    break;
                }
            }
        }
    }
    out
}

/// Multi-tag capsule input supporting inline typing, `Enter`/`,` tag creation, `Backspace` tag pop,
/// clickable `x` pill removal, automatic multi-line flow wrapping, and `on_change(ev.value = list[str])`.
#[pyclass(module = "modernfltk", unsendable)]
pub struct TagInput {
    fltk_widget: fltk::widget::Widget,
    state: Rc<RefCell<TagInputState>>,
    constraints: Rc<RefCell<LayoutConstraints>>,
    parent: ContainerFrame,
    lifecycle: Rc<WindowLifecycle>,
}

impl TagInput {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        self.lifecycle.ensure_open(&self.state.borrow().widget_id)?;
        if self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(
                "Underlying TagInput widget was already deleted.".to_string(),
            ));
        }
        Ok(())
    }

    fn emit_tags_changed(state: &Rc<RefCell<TagInputState>>) {
        let extracted = Python::with_gil(|py| {
            let st = state.borrow();
            st.on_change.as_ref().map(|cb| {
                (
                    cb.clone_ref(py),
                    st.widget_id.clone(),
                    st.tags.clone(),
                )
            })
        });
        if let Some((cb, wid, tags)) = extracted {
            let ev_obj = Event::new(wid, "change", None, None).with_row(tags);
            runtime::dispatch_event(&cb, ev_obj);
        }
    }
}

#[pymethods]
impl TagInput {
    #[new]
    #[pyo3(signature = (tags=None, placeholder="Add tag...", max_tags=None))]
    pub fn new(
        tags: Option<Vec<String>>,
        placeholder: &str,
        max_tags: Option<usize>,
    ) -> PyResult<Self> {
        let parent = runtime::require_active_container("TagInput")?;
        if let Some(m) = max_tags {
            if m == 0 {
                return Err(
                    MfltkError::General("TagInput max_tags must be >= 1.".to_string()).into(),
                );
            }
        }

        let (_id, widget_id) = runtime::next_entity_id("tag-input")?;
        let lifecycle = parent.lifecycle();
        let clean_tags = deduplicate_tags(tags.unwrap_or_default(), max_tags);

        let mut fltk_widget = fltk::widget::Widget::new(0, 0, 260, 36, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk_widget.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(TagInputState {
            widget_id,
            tags: clean_tags,
            draft: String::new(),
            placeholder: placeholder.to_string(),
            max_tags,
            invalid: false,
            hovered_close: None,
            focused: false,
            disabled: false,
            on_change: None,
        }));

        let st_hfw = Rc::clone(&state);
        let mut lc = LayoutConstraints::new(240, 36, false, true);
        lc.height_for_width = Some(Rc::new(move |avail_w: i32| {
            let st = st_hfw.borrow();
            compute_tag_flow(&st.tags, 0, 0, avail_w.max(64)).total_h
        }));
        let st_inv = Rc::clone(&state);
        let w_inv = fltk_widget.clone();
        lc.set_invalid_hook = Some(Rc::new(move |inv| {
            st_inv.borrow_mut().invalid = inv;
            request_widget_redraw(&w_inv);
        }));
        let constraints = Rc::new(RefCell::new(lc));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let palette = runtime::current_theme_unchecked();
            let st = st_draw.borrow();
            let (wx, wy, ww, wh) = (w.x(), w.y(), w.w(), w.h());
            if ww <= 8 || wh <= 8 {
                return;
            }
            draw::push_clip(wx, wy, ww, wh);

            let bg = if st.disabled {
                palette.muted
            } else {
                palette.input_bg
            };
            let border_c = if st.disabled {
                palette.disabled_border
            } else if st.invalid {
                palette.danger
            } else if st.focused {
                palette.focus_ring
            } else {
                palette.border
            };
            primitives::draw_rounded_box(
                wx,
                wy,
                ww,
                wh,
                palette.radius_small,
                bg,
                Some(border_c),
            );

            let flow = compute_tag_flow(&st.tags, wx, wy, ww);

            for pill in &flow.pills {
                primitives::draw_rounded_box(
                    pill.x,
                    pill.y,
                    pill.w,
                    TAG_H,
                    palette.radius_small.min(6),
                    palette.secondary,
                    Some(palette.border),
                );
                primitives::draw_label_text(
                    &st.tags[pill.index],
                    pill.x + 8,
                    pill.y,
                    (pill.w - 26).max(8),
                    TAG_H,
                    Font::Helvetica,
                    12,
                    if st.disabled {
                        palette.disabled_foreground
                    } else {
                        palette.foreground
                    },
                    Align::Left | Align::Inside | Align::Clip,
                );
                let close_hov = st.hovered_close == Some(pill.index) && !st.disabled;
                draw_tinted_icon(
                    "close",
                    pill.close_x,
                    pill.y + (TAG_H - 12) / 2,
                    12,
                    if st.disabled {
                        palette.disabled_foreground
                    } else if close_hov {
                        palette.danger
                    } else {
                        palette.muted_foreground
                    },
                );
            }

            // Draw inline draft text or placeholder + caret
            let at_capacity = st.max_tags.is_some_and(|m| st.tags.len() >= m);
            if !st.draft.is_empty() {
                primitives::draw_label_text(
                    &st.draft,
                    flow.draft_x + 4,
                    flow.draft_y,
                    (flow.draft_w - 8).max(8),
                    TAG_H,
                    Font::Helvetica,
                    13,
                    palette.foreground,
                    Align::Left | Align::Inside | Align::Clip,
                );
                if st.focused && !st.disabled {
                    draw::set_font(Font::Helvetica, 13);
                    let (dw, _) = draw::measure(&st.draft, false);
                    let caret_x = (flow.draft_x + 5 + dw.max(0)).min(wx + ww - PAD_X - 2);
                    draw::draw_rect_fill(
                        caret_x,
                        flow.draft_y + 4,
                        2,
                        TAG_H - 8,
                        palette.primary.to_fltk(),
                    );
                }
            } else if st.focused && !st.disabled && !at_capacity {
                draw::draw_rect_fill(
                    flow.draft_x + 4,
                    flow.draft_y + 4,
                    2,
                    TAG_H - 8,
                    palette.primary.to_fltk(),
                );
                if st.tags.is_empty() && !st.placeholder.is_empty() {
                    primitives::draw_label_text(
                        &st.placeholder,
                        flow.draft_x + 10,
                        flow.draft_y,
                        (flow.draft_w - 14).max(8),
                        TAG_H,
                        Font::Helvetica,
                        13,
                        palette.muted_foreground,
                        Align::Left | Align::Inside | Align::Clip,
                    );
                }
            } else if !at_capacity && !st.placeholder.is_empty() {
                primitives::draw_label_text(
                    &st.placeholder,
                    flow.draft_x + 4,
                    flow.draft_y,
                    (flow.draft_w - 8).max(8),
                    TAG_H,
                    Font::Helvetica,
                    13,
                    palette.muted_foreground,
                    Align::Left | Align::Inside | Align::Clip,
                );
            }

            draw::pop_clip();
        });

        let st_handle = Rc::clone(&state);
        let par_handle = parent.clone();
        fltk_widget.handle(move |w, ev| {
            if st_handle.borrow().disabled {
                return false;
            }
            let (wx, wy, ww, wh) = (w.x(), w.y(), w.w(), w.h());

            match ev {
                FltkEvent::Enter => true,
                FltkEvent::Leave => {
                    let changed = st_handle.borrow_mut().hovered_close.take().is_some();
                    if let Some(mut win) = w.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    if changed {
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Move => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let (changed, on_close_btn, inside_box) = {
                        let mut st = st_handle.borrow_mut();
                        let inside = mx >= wx && mx < wx + ww && my >= wy && my < wy + wh;
                        let flow = compute_tag_flow(&st.tags, wx, wy, ww);
                        let hit_close = flow.pills.iter().find_map(|p| {
                            if mx >= p.close_x - 3
                                && mx <= p.x + p.w
                                && my >= p.y
                                && my < p.y + TAG_H
                            {
                                Some(p.index)
                            } else {
                                None
                            }
                        });
                        let diff = st.hovered_close != hit_close;
                        st.hovered_close = hit_close;
                        (diff, hit_close.is_some(), inside)
                    };
                    if let Some(mut win) = w.window() {
                        win.set_cursor(if on_close_btn {
                            Cursor::Hand
                        } else if inside_box {
                            Cursor::Insert
                        } else {
                            Cursor::Default
                        });
                    }
                    if changed {
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let prev_h = wh;
                    let removed = {
                        let mut st = st_handle.borrow_mut();
                        st.focused = true;
                        let flow = compute_tag_flow(&st.tags, wx, wy, ww);
                        let hit_close = flow.pills.iter().find_map(|p| {
                            if mx >= p.close_x - 3
                                && mx <= p.x + p.w
                                && my >= p.y
                                && my < p.y + TAG_H
                            {
                                Some(p.index)
                            } else {
                                None
                            }
                        });
                        if let Some(idx) = hit_close {
                            if idx < st.tags.len() {
                                st.tags.remove(idx);
                                st.hovered_close = None;
                                true
                            } else {
                                false
                            }
                        } else {
                            false
                        }
                    };
                    let _ = w.take_focus();
                    if removed {
                        let next_h =
                            compute_tag_flow(&st_handle.borrow().tags, wx, wy, ww).total_h;
                        if next_h != prev_h {
                            par_handle.request_relayout();
                        }
                        request_widget_redraw(w);
                        TagInput::emit_tags_changed(&st_handle);
                    } else {
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Focus => {
                    st_handle.borrow_mut().focused = true;
                    request_widget_redraw(w);
                    true
                }
                FltkEvent::Unfocus => {
                    st_handle.borrow_mut().focused = false;
                    request_widget_redraw(w);
                    true
                }
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    let mods = runtime::ev_state();
                    let ctrl = (mods.bits() & Shortcut::Ctrl.bits()) != 0;

                    if ctrl && (key.bits() == b'v' as i32 || key.bits() == b'V' as i32) {
                        fltk::app::paste_text(w);
                        return true;
                    }

                    if key == Key::Enter || key == Key::KPEnter {
                        let committed = {
                            let mut st = st_handle.borrow_mut();
                            let trimmed = st.draft.trim().to_string();
                            st.draft.clear();
                            if trimmed.is_empty()
                                || st.max_tags.is_some_and(|m| st.tags.len() >= m)
                                || st.tags.iter().any(|t| t == &trimmed)
                            {
                                false
                            } else {
                                st.tags.push(trimmed);
                                true
                            }
                        };
                        if committed {
                            let next_h =
                                compute_tag_flow(&st_handle.borrow().tags, wx, wy, ww).total_h;
                            if next_h != wh {
                                par_handle.request_relayout();
                            }
                            TagInput::emit_tags_changed(&st_handle);
                        }
                        request_widget_redraw(w);
                        return true;
                    }

                    if key == Key::BackSpace {
                        let popped_tag = {
                            let mut st = st_handle.borrow_mut();
                            if !st.draft.is_empty() {
                                st.draft.pop();
                                false
                            } else {
                                st.tags.pop().is_some()
                            }
                        };
                        if popped_tag {
                            let next_h =
                                compute_tag_flow(&st_handle.borrow().tags, wx, wy, ww).total_h;
                            if next_h != wh {
                                par_handle.request_relayout();
                            }
                            TagInput::emit_tags_changed(&st_handle);
                        }
                        request_widget_redraw(w);
                        return true;
                    }

                    // Extract typed character(s) from either OS event_text or simulated key code
                    let typed_text = if runtime::is_simulating_event() {
                        let bits = key.bits();
                        if (32..=126).contains(&bits) && !ctrl {
                            (bits as u8 as char).to_string()
                        } else {
                            String::new()
                        }
                    } else {
                        fltk::app::event_text()
                    };

                    if !typed_text.is_empty() && !ctrl {
                        let mut tags_mutated = false;
                        {
                            let mut st = st_handle.borrow_mut();
                            for ch in typed_text.chars() {
                                if ch.is_control() {
                                    continue;
                                }
                                if ch == ',' {
                                    let trimmed = st.draft.trim().to_string();
                                    st.draft.clear();
                                    if !trimmed.is_empty()
                                        && !st.max_tags.is_some_and(|m| st.tags.len() >= m)
                                        && !st.tags.iter().any(|t| t == &trimmed)
                                    {
                                        st.tags.push(trimmed);
                                        tags_mutated = true;
                                    }
                                } else if !st.max_tags.is_some_and(|m| st.tags.len() >= m) {
                                    st.draft.push(ch);
                                }
                            }
                        }
                        if tags_mutated {
                            let next_h =
                                compute_tag_flow(&st_handle.borrow().tags, wx, wy, ww).total_h;
                            if next_h != wh {
                                par_handle.request_relayout();
                            }
                            TagInput::emit_tags_changed(&st_handle);
                        }
                        request_widget_redraw(w);
                        return true;
                    }
                    false
                }
                FltkEvent::Paste => {
                    let pasted = fltk::app::event_text();
                    let mut tags_mutated = false;
                    {
                        let mut st = st_handle.borrow_mut();
                        for part in pasted.split(',') {
                            let clean: String =
                                part.chars().filter(|c| !c.is_control()).collect();
                            if pasted.contains(',') {
                                let trimmed = format!("{}{}", st.draft, clean).trim().to_string();
                                st.draft.clear();
                                if !trimmed.is_empty()
                                    && !st.max_tags.is_some_and(|m| st.tags.len() >= m)
                                    && !st.tags.iter().any(|t| t == &trimmed)
                                {
                                    st.tags.push(trimmed);
                                    tags_mutated = true;
                                }
                            } else {
                                st.draft.push_str(&clean);
                            }
                        }
                    }
                    if tags_mutated {
                        let next_h =
                            compute_tag_flow(&st_handle.borrow().tags, wx, wy, ww).total_h;
                        if next_h != wh {
                            par_handle.request_relayout();
                        }
                        TagInput::emit_tags_changed(&st_handle);
                    }
                    request_widget_redraw(w);
                    true
                }
                _ => false,
            }
        });

        parent.add_child(ChildElement::leaf(
            fltk_widget.clone(),
            Rc::clone(&constraints),
        ))?;

        let win_id = lifecycle.window_id;
        let w_ref = fltk_widget.clone();
        runtime::register_window_refresh_hook(win_id, move |_tokens| {
            if !w_ref.was_deleted() {
                request_widget_redraw(&w_ref);
            }
        })?;
        let st_clean = Rc::clone(&state);
        runtime::register_window_cleanup_hook(win_id, move || {
            if let Ok(mut st) = st_clean.try_borrow_mut() {
                st.on_change = None;
            }
        })?;

        Ok(Self {
            fltk_widget,
            state,
            constraints,
            parent,
            lifecycle,
        })
    }

    pub fn add_tag<'py>(slf: Bound<'py, Self>, tag: &str) -> PyResult<Bound<'py, Self>> {
        let trimmed = tag.trim();
        if trimmed.is_empty() {
            return Err(MfltkError::General("TagInput tag cannot be empty.".to_string()).into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut added = false;
            {
                let mut st = this.state.borrow_mut();
                if !st.max_tags.is_some_and(|m| st.tags.len() >= m)
                    && !st.tags.iter().any(|t| t == trimmed)
                {
                    st.tags.push(trimmed.to_string());
                    added = true;
                }
            }
            if added {
                this.parent.request_relayout();
                request_widget_redraw(&this.fltk_widget);
            }
        }
        Ok(slf)
    }

    pub fn remove_tag<'py>(slf: Bound<'py, Self>, tag: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let removed = {
                let mut st = this.state.borrow_mut();
                let before = st.tags.len();
                st.tags.retain(|t| t != tag);
                st.tags.len() != before
            };
            if removed {
                this.parent.request_relayout();
                request_widget_redraw(&this.fltk_widget);
            }
        }
        Ok(slf)
    }

    pub fn set_tags<'py>(slf: Bound<'py, Self>, tags: Vec<String>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                let max_t = st.max_tags;
                st.tags = deduplicate_tags(tags, max_t);
                st.hovered_close = None;
            }
            this.parent.request_relayout();
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn clear<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                st.tags.clear();
                st.draft.clear();
                st.hovered_close = None;
            }
            this.parent.request_relayout();
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[pyo3(signature = (invalid=true))]
    pub fn invalid<'py>(slf: Bound<'py, Self>, invalid: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().invalid = invalid;
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[getter]
    pub fn is_invalid(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.state.borrow().invalid)
    }

    pub fn on_change<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "TagInput.on_change expects a callable accepting an Event parameter.".to_string(),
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
                MfltkError::Layout(format!("TagInput width must be > 0, got {width}.")).into(),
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
                MfltkError::Layout(format!("TagInput height must be > 0, got {height}.")).into(),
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
            set_constraints_visible(&this.constraints, &this.fltk_widget, &this.parent, visible);
        }
        Ok(slf)
    }

    #[pyo3(signature = (disabled=true))]
    pub fn disabled<'py>(slf: Bound<'py, Self>, disabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().disabled = disabled;
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn tooltip<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_widget_tooltip(&this.fltk_widget, text);
        }
        Ok(slf)
    }

    pub fn context_menu<'py>(
        slf: Bound<'py, Self>,
        menu: &crate::widgets::menu::ContextMenu,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            runtime::register_widget_context_menu(
                this.lifecycle.window_id,
                this.fltk_widget.clone(),
                menu.clone(),
            )?;
        }
        Ok(slf)
    }

    #[getter]
    pub fn tags(&self) -> PyResult<Vec<String>> {
        self.ensure_alive()?;
        Ok(self.state.borrow().tags.clone())
    }

    #[getter]
    pub fn draft(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.state.borrow().draft.clone())
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let w = &self.fltk_widget;
        Ok((w.x(), w.y(), w.w(), w.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.state.borrow().widget_id.clone())
    }
}
