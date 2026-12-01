use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::theme::{RgbColor, ThemeTokens};
use crate::widgets::flex::FlexDirection;
use crate::widgets::image::{build_icon_svg_markup, draw_tinted_icon};
use crate::widgets::menu::ContextMenu;
use crate::widgets::text::FontWeight;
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
use std::collections::HashSet;
use std::rc::Rc;

// ============================================================================
// 1. Steps (Interactive Horizontal / Vertical Wizard Stepper)
// ============================================================================

#[derive(Clone)]
struct StepEntry {
    title: String,
    description: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StepStatus {
    Process,
    Finish,
    Error,
    Wait,
}

impl StepStatus {
    fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "process" | "active" => Ok(Self::Process),
            "finish" | "done" | "success" => Ok(Self::Finish),
            "error" | "danger" | "fail" => Ok(Self::Error),
            "wait" | "pending" => Ok(Self::Wait),
            other => Err(MfltkError::Layout(format!(
                "Invalid Steps status '{other}': expected 'process', 'finish', 'error', or 'wait'."
            ))),
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Process => "process",
            Self::Finish => "finish",
            Self::Error => "error",
            Self::Wait => "wait",
        }
    }
}

fn parse_py_steps(items: &Bound<'_, PyAny>) -> PyResult<Vec<StepEntry>> {
    let mut out = Vec::new();
    for raw in items.try_iter()? {
        let elem = raw?;
        if let Ok(title) = elem.extract::<String>() {
            out.push(StepEntry {
                title,
                description: String::new(),
            });
        } else if let Ok((title, desc)) = elem.extract::<(String, String)>() {
            out.push(StepEntry {
                title,
                description: desc,
            });
        } else {
            return Err(MfltkError::Layout(
                "Steps items must be `str` or `(title: str, description: str)` tuples.".to_string(),
            )
            .into());
        }
    }
    if out.is_empty() {
        return Err(MfltkError::Layout("Steps requires at least one step item.".to_string()).into());
    }
    Ok(out)
}

fn measure_steps_intrinsic(steps: &[StepEntry], dir: FlexDirection) -> (i32, i32) {
    let has_desc = steps.iter().any(|s| !s.description.trim().is_empty());
    match dir {
        FlexDirection::Row => {
            let w = ((steps.len() as i32) * 140).max(240);
            let h = if has_desc { 58 } else { 40 };
            (w, h)
        }
        FlexDirection::Column => {
            let row_h = if has_desc { 58 } else { 44 };
            (240, ((steps.len() as i32) * row_h).max(44))
        }
    }
}

struct StepsState {
    widget_id: String,
    steps: Vec<StepEntry>,
    current: usize,
    direction: FlexDirection,
    clickable: bool,
    status: StepStatus,
    hovered_idx: Option<usize>,
    disabled: bool,
    parent_is_card: bool,
    on_change: Option<Py<PyAny>>,
}

/// Interactive horizontal or vertical wizard stepper (`Steps`) with 4x4 MSAA checkmarks,
/// status states (`process` / `finish` / `error` / `wait`), optional subtitles, and clickable navigation.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Steps {
    fltk_widget: fltk::widget::Widget,
    state: Rc<RefCell<StepsState>>,
    constraints: Rc<RefCell<LayoutConstraints>>,
    parent: ContainerFrame,
    lifecycle: Rc<WindowLifecycle>,
}

impl Steps {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        self.lifecycle.ensure_open(&self.state.borrow().widget_id)?;
        if self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(
                "Underlying Steps widget was already deleted.".to_string(),
            ));
        }
        Ok(())
    }
}

#[pymethods]
impl Steps {
    #[new]
    #[pyo3(signature = (items, current=0, direction="horizontal", clickable=true, status="process"))]
    pub fn new(
        items: &Bound<'_, PyAny>,
        current: usize,
        direction: &str,
        clickable: bool,
        status: &str,
    ) -> PyResult<Self> {
        let parent = runtime::require_active_container("Steps")?;
        let steps = parse_py_steps(items)?;
        let dir = match direction.trim().to_ascii_lowercase().as_str() {
            "horizontal" | "row" | "h" => FlexDirection::Row,
            "vertical" | "column" | "v" => FlexDirection::Column,
            other => {
                return Err(MfltkError::Layout(format!(
                    "Invalid Steps direction '{other}': expected 'horizontal' or 'vertical'."
                ))
                .into());
            }
        };
        let parsed_status = StepStatus::parse(status)?;
        let clamped_cur = current.min(steps.len().saturating_sub(1));

        let (_id, widget_id) = runtime::next_entity_id("steps")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();
        let (iw, ih) = measure_steps_intrinsic(&steps, dir);

        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, ih, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(StepsState {
            widget_id,
            steps,
            current: clamped_cur,
            direction: dir,
            clickable,
            status: parsed_status,
            hovered_idx: None,
            disabled: false,
            parent_is_card,
            on_change: None,
        }));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let pal = runtime::current_theme_unchecked();
            let (steps, cur, dir, st_mode, hov, dis, is_card) = {
                let st = st_draw.borrow();
                (
                    st.steps.clone(),
                    st.current,
                    st.direction,
                    st.status,
                    st.hovered_idx,
                    st.disabled,
                    st.parent_is_card,
                )
            };
            let (wx, wy, ww, wh) = (w.x(), w.y(), w.w(), w.h());
            if ww <= 8 || wh <= 8 || steps.is_empty() {
                return;
            }
            let outer = if is_card { pal.card } else { pal.background };
            primitives::clear_surface(wx, wy, ww, wh, outer);
            draw::push_clip(wx, wy, ww, wh);

            let n = steps.len();
            let disc_d = 26;
            let has_desc = steps.iter().any(|s| !s.description.trim().is_empty());

            let step_visual = |idx: usize| -> (RgbColor, Option<(RgbColor, i32)>, RgbColor, u8) {
                // kind: 0 = number, 1 = checkmark, 2 = '!'
                if dis {
                    return (
                        pal.disabled_bg,
                        Some((pal.disabled_border, 2)),
                        pal.disabled_foreground,
                        if idx < cur { 1 } else { 0 },
                    );
                }
                if idx < cur || (idx == cur && st_mode == StepStatus::Finish) {
                    let c = if idx == cur && st_mode == StepStatus::Finish {
                        pal.success
                    } else {
                        pal.primary
                    };
                    (c, None, pal.primary_foreground, 1)
                } else if idx == cur {
                    match st_mode {
                        StepStatus::Error => (pal.danger, None, RgbColor::new(255, 255, 255), 2),
                        StepStatus::Wait => (
                            pal.card,
                            Some((pal.muted_foreground, 2)),
                            pal.foreground,
                            0,
                        ),
                        StepStatus::Process | StepStatus::Finish => {
                            (pal.primary, None, pal.primary_foreground, 0)
                        }
                    }
                } else {
                    let bdr = if hov == Some(idx) {
                        pal.muted_foreground
                    } else {
                        pal.border
                    };
                    (pal.card, Some((bdr, 2)), pal.muted_foreground, 0)
                }
            };

            let bold_font = FontWeight::Bold.to_fltk_font();
            let med_font = FontWeight::Medium.to_fltk_font();

            match dir {
                FlexDirection::Row => {
                    let slot_w = (ww / (n.max(1) as i32)).max(48);
                    let disc_y = if has_desc {
                        wy + 6
                    } else {
                        wy + (wh - disc_d) / 2
                    };

                    for (idx, item) in steps.iter().enumerate() {
                        let sx = wx + (idx as i32) * slot_w;
                        let sw = if idx + 1 == n {
                            (wx + ww - sx).max(24)
                        } else {
                            slot_w
                        };
                        let dx = sx + 8;

                        // Draw Step Disc
                        let (dfill, dborder, dfg, sym_kind) = step_visual(idx);
                        primitives::set_ambient_surface(outer);
                        primitives::draw_circle_disc(dx, disc_y, disc_d, dfill, dborder);
                        match sym_kind {
                            1 => primitives::draw_checkmark(dx + 2, disc_y + 2, disc_d - 4, dfg),
                            2 => primitives::draw_label_text(
                                "!",
                                dx,
                                disc_y,
                                disc_d,
                                disc_d,
                                bold_font,
                                14,
                                dfg,
                                Align::Center | Align::Inside,
                            ),
                            _ => primitives::draw_label_text(
                                &(idx + 1).to_string(),
                                dx,
                                disc_y,
                                disc_d,
                                disc_d,
                                bold_font,
                                12,
                                dfg,
                                Align::Center | Align::Inside,
                            ),
                        }

                        // Title & Connector rail
                        draw::set_font(if idx == cur { bold_font } else { med_font }, 13);
                        let (tw, _) = draw::measure(&item.title, false);
                        let tx = dx + disc_d + 8;
                        let title_fg = if dis {
                            pal.disabled_foreground
                        } else if idx == cur && st_mode == StepStatus::Error {
                            pal.danger
                        } else if idx <= cur {
                            pal.foreground
                        } else {
                            pal.muted_foreground
                        };
                        let max_tw = (sx + sw - tx - 14).max(16);
                        let actual_tw = tw.min(max_tw);
                        primitives::draw_label_text(
                            &item.title,
                            tx,
                            disc_y,
                            actual_tw + 4,
                            disc_d,
                            if idx == cur { bold_font } else { med_font },
                            13,
                            title_fg,
                            Align::Left | Align::Inside | Align::Clip,
                        );

                        if !item.description.trim().is_empty() {
                            primitives::draw_label_text(
                                &item.description,
                                tx,
                                disc_y + disc_d - 1,
                                (sx + sw - tx - 8).max(16),
                                18,
                                Font::Helvetica,
                                11,
                                pal.muted_foreground,
                                Align::Left | Align::Inside | Align::Clip,
                            );
                        }

                        // Horizontal connector line to next step
                        if idx + 1 < n {
                            let line_x0 = tx + actual_tw + 10;
                            let line_x1 = sx + sw + 2;
                            if line_x1 > line_x0 + 6 {
                                let line_col = if idx < cur { pal.primary } else { pal.border };
                                draw::draw_rect_fill(
                                    line_x0,
                                    disc_y + disc_d / 2 - 1,
                                    line_x1 - line_x0,
                                    2,
                                    line_col.to_fltk(),
                                );
                            }
                        }
                    }
                }
                FlexDirection::Column => {
                    let row_h = (wh / (n.max(1) as i32)).max(38);
                    let dx = wx + 8;

                    for (idx, item) in steps.iter().enumerate() {
                        let ry = wy + (idx as i32) * row_h;
                        let dy = ry + 4;

                        // Vertical connector rail to next step
                        if idx + 1 < n {
                            let y0 = dy + disc_d + 3;
                            let y1 = ry + row_h + 1;
                            if y1 > y0 {
                                let line_col = if idx < cur { pal.primary } else { pal.border };
                                draw::draw_rect_fill(
                                    dx + disc_d / 2 - 1,
                                    y0,
                                    2,
                                    y1 - y0,
                                    line_col.to_fltk(),
                                );
                            }
                        }

                        let (dfill, dborder, dfg, sym_kind) = step_visual(idx);
                        primitives::set_ambient_surface(outer);
                        primitives::draw_circle_disc(dx, dy, disc_d, dfill, dborder);
                        match sym_kind {
                            1 => primitives::draw_checkmark(dx + 2, dy + 2, disc_d - 4, dfg),
                            2 => primitives::draw_label_text(
                                "!",
                                dx,
                                dy,
                                disc_d,
                                disc_d,
                                bold_font,
                                14,
                                dfg,
                                Align::Center | Align::Inside,
                            ),
                            _ => primitives::draw_label_text(
                                &(idx + 1).to_string(),
                                dx,
                                dy,
                                disc_d,
                                disc_d,
                                bold_font,
                                12,
                                dfg,
                                Align::Center | Align::Inside,
                            ),
                        }

                        let tx = dx + disc_d + 12;
                        let tw_avail = (ww - (tx - wx) - 8).max(16);
                        let title_fg = if dis {
                            pal.disabled_foreground
                        } else if idx == cur && st_mode == StepStatus::Error {
                            pal.danger
                        } else if idx <= cur {
                            pal.foreground
                        } else {
                            pal.muted_foreground
                        };
                        primitives::draw_label_text(
                            &item.title,
                            tx,
                            dy,
                            tw_avail,
                            20,
                            if idx == cur { bold_font } else { med_font },
                            13,
                            title_fg,
                            Align::Left | Align::Inside | Align::Clip,
                        );
                        if !item.description.trim().is_empty() {
                            primitives::draw_label_text(
                                &item.description,
                                tx,
                                dy + 20,
                                tw_avail,
                                18,
                                Font::Helvetica,
                                12,
                                pal.muted_foreground,
                                Align::Left | Align::Inside | Align::Clip,
                            );
                        }
                    }
                }
            }

            draw::pop_clip();
        });

        let st_handle = Rc::clone(&state);
        let lc_handle = Rc::clone(&lifecycle);
        fltk_widget.handle(move |w, ev| {
            if lc_handle.is_closed() {
                return false;
            }
            let (clickable, disabled, count, dir) = {
                let st = st_handle.borrow();
                (st.clickable, st.disabled, st.steps.len(), st.direction)
            };
            if !clickable || disabled || count == 0 {
                return false;
            }

            let hit_step = |mx: i32, my: i32| -> Option<usize> {
                if mx < w.x() || mx >= w.x() + w.w() || my < w.y() || my >= w.y() + w.h() {
                    return None;
                }
                match dir {
                    FlexDirection::Row => {
                        let slot_w = (w.w() / (count as i32)).max(1);
                        Some((((mx - w.x()) / slot_w) as usize).min(count - 1))
                    }
                    FlexDirection::Column => {
                        let row_h = (w.h() / (count as i32)).max(1);
                        Some((((my - w.y()) / row_h) as usize).min(count - 1))
                    }
                }
            };

            match ev {
                FltkEvent::Enter => true,
                FltkEvent::Leave => {
                    let changed = st_handle.borrow_mut().hovered_idx.take().is_some();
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
                    let hit = hit_step(mx, my);
                    let changed = {
                        let mut st = st_handle.borrow_mut();
                        let d = st.hovered_idx != hit;
                        st.hovered_idx = hit;
                        d
                    };
                    if let Some(mut win) = w.window() {
                        win.set_cursor(if hit.is_some() {
                            Cursor::Hand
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
                    if let Some(idx) = hit_step(mx, my) {
                        let cb_info = Python::with_gil(|py| {
                            let mut st = st_handle.borrow_mut();
                            if st.current == idx {
                                return None;
                            }
                            st.current = idx;
                            Some((
                                st.widget_id.clone(),
                                st.steps[idx].title.clone(),
                                st.on_change.as_ref().map(|c| c.clone_ref(py)),
                            ))
                        });
                        request_widget_redraw(w);
                        if let Some((wid, title, Some(cb))) = cb_info {
                            let ev_obj = Event::new(wid, "change", Some(mx), Some(my))
                                .with_text(title)
                                .with_index(Some(idx));
                            runtime::dispatch_event(&cb, ev_obj);
                        }
                        return true;
                    }
                    false
                }
                FltkEvent::Released => true,
                _ => false,
            }
        });

        let st_clean = Rc::clone(&state);
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if let Ok(mut st) = st_clean.try_borrow_mut() {
                st.on_change = None;
            }
        })?;

        let mut lc = LayoutConstraints::new(iw, ih, false, true);
        if dir == FlexDirection::Column {
            lc.stretch_in_row = true;
        }
        let constraints = Rc::new(RefCell::new(lc));
        parent.add_child(ChildElement::leaf(
            fltk_widget.clone(),
            Rc::clone(&constraints),
        ))?;

        Ok(Self {
            fltk_widget,
            state,
            constraints,
            parent,
            lifecycle,
        })
    }

    #[getter]
    pub fn current(&self) -> PyResult<usize> {
        self.ensure_alive()?;
        Ok(self.state.borrow().current)
    }

    #[getter]
    pub fn step_count(&self) -> PyResult<usize> {
        self.ensure_alive()?;
        Ok(self.state.borrow().steps.len())
    }

    #[getter]
    pub fn status(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.state.borrow().status.as_str().to_string())
    }

    pub fn set_current<'py>(slf: Bound<'py, Self>, index: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            if index >= st.steps.len() {
                return Err(MfltkError::Layout(format!(
                    "Steps.set_current({index}) out of range for {} steps.",
                    st.steps.len()
                ))
                .into());
            }
            st.current = index;
            drop(st);
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn next<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            if st.current + 1 < st.steps.len() {
                st.current += 1;
            }
            drop(st);
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn prev<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            st.current = st.current.saturating_sub(1);
            drop(st);
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn set_status<'py>(slf: Bound<'py, Self>, status: &str) -> PyResult<Bound<'py, Self>> {
        let parsed = StepStatus::parse(status)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().status = parsed;
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn set_items<'py>(
        slf: Bound<'py, Self>,
        items: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        let parsed = parse_py_steps(items)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let dir = {
                let mut st = this.state.borrow_mut();
                st.steps = parsed;
                st.current = st.current.min(st.steps.len().saturating_sub(1));
                st.direction
            };
            let (iw, ih) = measure_steps_intrinsic(&this.state.borrow().steps, dir);
            {
                let mut c = this.constraints.borrow_mut();
                c.intrinsic_width = iw;
                c.intrinsic_height = ih;
            }
            this.parent.request_relayout();
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[pyo3(signature = (enabled=true))]
    pub fn clickable<'py>(slf: Bound<'py, Self>, enabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().clickable = enabled;
        }
        Ok(slf)
    }

    pub fn on_change<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "Steps.on_change expects a callable accepting an Event parameter.".to_string(),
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
            return Err(MfltkError::Layout(format!("Steps width must be > 0, got {width}.")).into());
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
                MfltkError::Layout(format!("Steps height must be > 0, got {height}.")).into(),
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
        menu: &ContextMenu,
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

// ============================================================================
// 2. Timeline (Vertical Audit / Activity Timeline with Height-For-Width Wrap)
// ============================================================================

#[derive(Clone)]
struct TimelineEntry {
    title: String,
    description: String,
    time: String,
    variant: String,
    icon: Option<String>,
}

fn parse_py_timeline_items(items: &Bound<'_, PyAny>) -> PyResult<Vec<TimelineEntry>> {
    let mut out = Vec::new();
    for raw in items.try_iter()? {
        let elem = raw?;
        if let Ok((title, desc)) = elem.extract::<(String, String)>() {
            out.push(TimelineEntry {
                title,
                description: desc,
                time: String::new(),
                variant: "default".to_string(),
                icon: None,
            });
        } else if let Ok((title, desc, tm)) = elem.extract::<(String, String, String)>() {
            out.push(TimelineEntry {
                title,
                description: desc,
                time: tm,
                variant: "default".to_string(),
                icon: None,
            });
        } else if let Ok((title, desc, tm, var)) =
            elem.extract::<(String, String, String, String)>()
        {
            out.push(TimelineEntry {
                title,
                description: desc,
                time: tm,
                variant: var,
                icon: None,
            });
        } else {
            return Err(MfltkError::Layout(
                "Timeline items must be 2-, 3-, or 4-tuples `(title, description[, time[, variant]])`."
                    .to_string(),
            )
            .into());
        }
    }
    Ok(out)
}

fn wrap_timeline_desc(desc: &str, max_w: i32) -> Vec<String> {
    let trimmed = desc.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    draw::set_font(Font::Helvetica, 12);
    let eff_w = max_w.max(48);
    let mut lines = Vec::new();
    for para in trimmed.split('\n') {
        let mut cur = String::new();
        for ch in para.chars() {
            let mut cand = cur.clone();
            cand.push(ch);
            let (cw, _) = draw::measure(&cand, false);
            if !cur.is_empty() && cw > eff_w {
                lines.push(cur);
                cur = ch.to_string();
            } else {
                cur = cand;
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
    }
    lines
}

fn resolve_timeline_color(variant: &str, pal: &ThemeTokens) -> RgbColor {
    match variant.trim().to_ascii_lowercase().as_str() {
        "primary" | "info" => pal.primary,
        "success" => pal.success,
        "warning" => pal.warning,
        "danger" | "error" => pal.danger,
        _ => pal.muted_foreground,
    }
}

fn measure_or_draw_timeline(
    entries: &[TimelineEntry],
    wx: i32,
    wy: i32,
    ww: i32,
    outer_bg: RgbColor,
    pal: &ThemeTokens,
    paint: bool,
) -> i32 {
    if entries.is_empty() {
        return 36;
    }
    let gutter_w = 34;
    let text_x = wx + gutter_w;
    let text_avail_w = (ww - gutter_w - 8).max(48);
    let rail_cx = wx + 15;
    let bold_font = FontWeight::Bold.to_fltk_font();
    let mut cur_y = wy + 6;

    for (idx, item) in entries.iter().enumerate() {
        let desc_lines = wrap_timeline_desc(&item.description, text_avail_w);
        let item_h = (22 + (desc_lines.len() as i32) * 18 + 12).max(38);
        let next_y = cur_y + item_h;

        if paint {
            let accent = resolve_timeline_color(&item.variant, pal);
            let has_icon = item.icon.is_some();
            let node_d = if has_icon { 22 } else { 12 };
            let node_y = cur_y + if has_icon { 0 } else { 4 };

            // Connector rail down to next timeline node
            if idx + 1 < entries.len() {
                let r_top = node_y + node_d + 2;
                let r_bot = next_y + 2;
                if r_bot > r_top {
                    draw::draw_rect_fill(rail_cx - 1, r_top, 2, r_bot - r_top, pal.border.to_fltk());
                }
            }

            primitives::set_ambient_surface(outer_bg);
            if let Some(ref ic_name) = item.icon {
                let disc_bg = accent.blend(pal.card, 38);
                primitives::draw_circle_disc(
                    rail_cx - node_d / 2,
                    node_y,
                    node_d,
                    disc_bg,
                    Some((accent, 1)),
                );
                draw_tinted_icon(
                    ic_name,
                    rail_cx - 6,
                    node_y + (node_d - 12) / 2,
                    12,
                    accent,
                );
            } else {
                primitives::draw_circle_disc(
                    rail_cx - node_d / 2,
                    node_y,
                    node_d,
                    outer_bg,
                    Some((accent, 3)),
                );
            }

            // Optional right-aligned timestamp pill
            let time_reserve = if !item.time.trim().is_empty() {
                draw::set_font(Font::Helvetica, 11);
                let (tm_w, _) = draw::measure(&item.time, false);
                let pw = (tm_w + 14).min((text_avail_w / 2).max(48));
                let px = wx + ww - pw - 6;
                primitives::set_ambient_surface(outer_bg);
                primitives::draw_rounded_box(px, cur_y + 1, pw, 19, 5, pal.muted, None);
                primitives::draw_label_text(
                    &item.time,
                    px + 4,
                    cur_y + 1,
                    (pw - 8).max(4),
                    19,
                    Font::Helvetica,
                    11,
                    pal.muted_foreground,
                    Align::Center | Align::Inside | Align::Clip,
                );
                pw + 10
            } else {
                0
            };

            primitives::draw_label_text(
                &item.title,
                text_x,
                cur_y,
                (text_avail_w - time_reserve).max(16),
                20,
                bold_font,
                13,
                pal.foreground,
                Align::Left | Align::Inside | Align::Clip,
            );

            let mut dy = cur_y + 22;
            for ln in &desc_lines {
                primitives::draw_label_text(
                    ln,
                    text_x,
                    dy,
                    text_avail_w,
                    18,
                    Font::Helvetica,
                    12,
                    pal.muted_foreground,
                    Align::Left | Align::Inside | Align::Clip,
                );
                dy += 18;
            }
        }

        cur_y = next_y;
    }

    (cur_y - wy + 4).max(36)
}

struct TimelineState {
    widget_id: String,
    entries: Vec<TimelineEntry>,
    parent_is_card: bool,
}

/// Vertical activity / audit / workflow timeline (`Timeline`) with height-for-width wrapped
/// descriptions, semantic 4x4 MSAA rings or vector icons, and optional timestamp badges.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Timeline {
    fltk_widget: fltk::widget::Widget,
    state: Rc<RefCell<TimelineState>>,
    constraints: Rc<RefCell<LayoutConstraints>>,
    parent: ContainerFrame,
    lifecycle: Rc<WindowLifecycle>,
}

impl Timeline {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        self.lifecycle.ensure_open(&self.state.borrow().widget_id)?;
        if self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(
                "Underlying Timeline widget was already deleted.".to_string(),
            ));
        }
        Ok(())
    }

    fn sync_intrinsic_height(&self) {
        let pal = runtime::current_theme_unchecked();
        let st = self.state.borrow();
        let outer = if st.parent_is_card {
            pal.card
        } else {
            pal.background
        };
        let w = self.fltk_widget.w().max(260);
        let ih = measure_or_draw_timeline(&st.entries, 0, 0, w, outer, &pal, false);
        drop(st);
        self.constraints.borrow_mut().intrinsic_height = ih;
    }
}

#[pymethods]
impl Timeline {
    #[new]
    #[pyo3(signature = (items=None))]
    pub fn new(items: Option<&Bound<'_, PyAny>>) -> PyResult<Self> {
        let parent = runtime::require_active_container("Timeline")?;
        let entries = match items {
            Some(py_it) => parse_py_timeline_items(py_it)?,
            None => Vec::new(),
        };
        let (_id, widget_id) = runtime::next_entity_id("timeline")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();
        let pal = runtime::current_theme()?;
        let outer = if parent_is_card { pal.card } else { pal.background };

        let iw = 320;
        let ih = measure_or_draw_timeline(&entries, 0, 0, iw, outer, &pal, false);
        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, ih, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(TimelineState {
            widget_id,
            entries,
            parent_is_card,
        }));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let pal = runtime::current_theme_unchecked();
            let (entries, is_card) = {
                let st = st_draw.borrow();
                (st.entries.clone(), st.parent_is_card)
            };
            let (wx, wy, ww, wh) = (w.x(), w.y(), w.w(), w.h());
            if ww <= 8 || wh <= 8 {
                return;
            }
            let outer_bg = if is_card { pal.card } else { pal.background };
            primitives::clear_surface(wx, wy, ww, wh, outer_bg);
            draw::push_clip(wx, wy, ww, wh);
            let _ = measure_or_draw_timeline(&entries, wx, wy, ww, outer_bg, &pal, true);
            draw::pop_clip();
        });

        let mut lc = LayoutConstraints::new(iw, ih, false, true);
        lc.stretch_in_row = true;
        let st_hfw = Rc::clone(&state);
        lc.height_for_width = Some(Rc::new(move |avail_w: i32| {
            let pal = runtime::current_theme_unchecked();
            let st = st_hfw.borrow();
            let outer_bg = if st.parent_is_card {
                pal.card
            } else {
                pal.background
            };
            measure_or_draw_timeline(&st.entries, 0, 0, avail_w.max(80), outer_bg, &pal, false)
        }));
        let constraints = Rc::new(RefCell::new(lc));
        parent.add_child(ChildElement::leaf(
            fltk_widget.clone(),
            Rc::clone(&constraints),
        ))?;

        Ok(Self {
            fltk_widget,
            state,
            constraints,
            parent,
            lifecycle,
        })
    }

    #[pyo3(signature = (title, description="", time="", variant="default", icon=None))]
    pub fn add<'py>(
        slf: Bound<'py, Self>,
        title: &str,
        description: &str,
        time: &str,
        variant: &str,
        icon: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        if let Some(ic) = icon {
            let pal = runtime::current_theme()?;
            let _ = build_icon_svg_markup(ic, pal.foreground)?;
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().entries.push(TimelineEntry {
                title: title.to_string(),
                description: description.to_string(),
                time: time.to_string(),
                variant: variant.to_string(),
                icon: icon.map(|s| s.trim().to_string()),
            });
            this.sync_intrinsic_height();
            this.parent.request_relayout();
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn set_items<'py>(
        slf: Bound<'py, Self>,
        items: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        let parsed = parse_py_timeline_items(items)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().entries = parsed;
            this.sync_intrinsic_height();
            this.parent.request_relayout();
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn clear<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().entries.clear();
            this.sync_intrinsic_height();
            this.parent.request_relayout();
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[getter]
    pub fn count(&self) -> PyResult<usize> {
        self.ensure_alive()?;
        Ok(self.state.borrow().entries.len())
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("Timeline width must be > 0, got {width}.")).into(),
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
                MfltkError::Layout(format!("Timeline height must be > 0, got {height}.")).into(),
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
        menu: &ContextMenu,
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

// ============================================================================
// 3. Transfer (Searchable Dual-List Shuttle Box for RBAC / Column Assignment)
// ============================================================================

const TRANSFER_HDR_H: i32 = 34;
const TRANSFER_SEARCH_H: i32 = 32;
const TRANSFER_ROW_H: i32 = 30;
const TRANSFER_MID_W: i32 = 52;

#[derive(Clone, Copy, PartialEq, Eq)]
enum TransferFocusSide {
    None,
    SourceSearch,
    TargetSearch,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TransferHoverZone {
    None,
    SourceHeaderCheck,
    TargetHeaderCheck,
    SourceRow(usize),
    TargetRow(usize),
    ShuttleBtn(usize), // 0 = '>', 1 = '>>', 2 = '<', 3 = '<<'
}

struct TransferState {
    widget_id: String,
    options: Vec<String>,
    selected: Vec<String>,
    titles_override: Option<(String, String)>,
    searchable: bool,
    src_query: String,
    dst_query: String,
    focus_side: TransferFocusSide,
    src_checked: HashSet<String>,
    dst_checked: HashSet<String>,
    src_scroll: usize,
    dst_scroll: usize,
    hover: TransferHoverZone,
    invalid: bool,
    disabled: bool,
    parent_is_card: bool,
    on_change: Option<Py<PyAny>>,
}

impl TransferState {
    fn resolved_titles(&self) -> (String, String) {
        match self.titles_override {
            Some((ref l, ref r)) => (l.clone(), r.clone()),
            None => (
                crate::i18n::translate_key("@mfltk.transfer.source"),
                crate::i18n::translate_key("@mfltk.transfer.target"),
            ),
        }
    }

    fn filtered_source(&self) -> Vec<String> {
        let q = self.src_query.trim().to_lowercase();
        self.options
            .iter()
            .filter(|o| !self.selected.contains(o))
            .filter(|o| q.is_empty() || o.to_lowercase().contains(&q))
            .cloned()
            .collect()
    }

    fn filtered_target(&self) -> Vec<String> {
        let q = self.dst_query.trim().to_lowercase();
        self.selected
            .iter()
            .filter(|o| q.is_empty() || o.to_lowercase().contains(&q))
            .cloned()
            .collect()
    }

    fn total_source_count(&self) -> usize {
        self.options
            .iter()
            .filter(|o| !self.selected.contains(o))
            .count()
    }
}

#[derive(Clone, Copy)]
struct TransferGeom {
    left_rect: (i32, i32, i32, i32),
    right_rect: (i32, i32, i32, i32),
    shuttle_btns: [(i32, i32, i32, i32); 4],
    list_offset_y: i32,
    visible_rows: usize,
}

fn compute_transfer_geom(wx: i32, wy: i32, ww: i32, wh: i32, searchable: bool) -> TransferGeom {
    let pane_w = ((ww - TRANSFER_MID_W) / 2).max(80);
    let right_x = wx + pane_w + TRANSFER_MID_W;
    let right_w = (wx + ww - right_x).max(80);
    let left_rect = (wx, wy, pane_w, wh);
    let right_rect = (right_x, wy, right_w, wh);

    let btn_w = 34;
    let btn_h = 28;
    let gap = 6;
    let stack_h = btn_h * 4 + gap * 3;
    let bx = wx + pane_w + (TRANSFER_MID_W - btn_w) / 2;
    let by0 = wy + (wh - stack_h) / 2;
    let shuttle_btns = [
        (bx, by0, btn_w, btn_h),
        (bx, by0 + (btn_h + gap), btn_w, btn_h),
        (bx, by0 + (btn_h + gap) * 2, btn_w, btn_h),
        (bx, by0 + (btn_h + gap) * 3, btn_w, btn_h),
    ];

    let list_offset_y = TRANSFER_HDR_H + if searchable { TRANSFER_SEARCH_H } else { 0 } + 4;
    let list_h = (wh - list_offset_y - 4).max(TRANSFER_ROW_H);
    let visible_rows = ((list_h / TRANSFER_ROW_H) as usize).max(1);

    TransferGeom {
        left_rect,
        right_rect,
        shuttle_btns,
        list_offset_y,
        visible_rows,
    }
}

fn emit_transfer_change(state: &Rc<RefCell<TransferState>>, mx: Option<i32>, my: Option<i32>) {
    let extracted = Python::with_gil(|py| {
        let st = state.borrow();
        st.on_change
            .as_ref()
            .map(|cb| (cb.clone_ref(py), st.widget_id.clone(), st.selected.clone()))
    });
    if let Some((cb, wid, sel)) = extracted {
        let ev = Event::new(wid, "change", mx, my).with_row(sel);
        runtime::dispatch_event(&cb, ev);
    }
}

/// Dual-list shuttle transfer box (`Transfer`) with independent source/target search filters,
/// select-all headers, multi-check rows, and `[ > ] [ >> ] [ < ] [ << ]` shuttle actions.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Transfer {
    fltk_widget: fltk::widget::Widget,
    state: Rc<RefCell<TransferState>>,
    constraints: Rc<RefCell<LayoutConstraints>>,
    parent: ContainerFrame,
    lifecycle: Rc<WindowLifecycle>,
}

impl Transfer {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        self.lifecycle.ensure_open(&self.state.borrow().widget_id)?;
        if self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(
                "Underlying Transfer widget was already deleted.".to_string(),
            ));
        }
        Ok(())
    }
}

#[pymethods]
impl Transfer {
    #[new]
    #[pyo3(signature = (options, selected=None, titles=None, searchable=true))]
    pub fn new(
        options: Vec<String>,
        selected: Option<Vec<String>>,
        titles: Option<(String, String)>,
        searchable: bool,
    ) -> PyResult<Self> {
        let parent = runtime::require_active_container("Transfer")?;
        let mut init_sel = Vec::new();
        if let Some(sel) = selected {
            for s in sel {
                if !options.iter().any(|o| o == &s) {
                    return Err(MfltkError::General(format!(
                        "Initial Transfer selected item '{s}' is not in options."
                    ))
                    .into());
                }
                if !init_sel.contains(&s) {
                    init_sel.push(s);
                }
            }
        }

        let (_id, widget_id) = runtime::next_entity_id("transfer")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();
        let iw = 520;
        let ih = if searchable { 268 } else { 236 };

        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, ih, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk_widget.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(TransferState {
            widget_id,
            options,
            selected: init_sel,
            titles_override: titles,
            searchable,
            src_query: String::new(),
            dst_query: String::new(),
            focus_side: TransferFocusSide::None,
            src_checked: HashSet::new(),
            dst_checked: HashSet::new(),
            src_scroll: 0,
            dst_scroll: 0,
            hover: TransferHoverZone::None,
            invalid: false,
            disabled: false,
            parent_is_card,
            on_change: None,
        }));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let pal = runtime::current_theme_unchecked();
            let (wx, wy, ww, wh) = (w.x(), w.y(), w.w(), w.h());
            if ww <= 48 || wh <= 60 {
                return;
            }
            let st = st_draw.borrow();
            let outer = if st.parent_is_card {
                pal.card
            } else {
                pal.background
            };
            primitives::clear_surface(wx, wy, ww, wh, outer);

            let geom = compute_transfer_geom(wx, wy, ww, wh, st.searchable);
            let (src_title, dst_title) = st.resolved_titles();
            let src_items = st.filtered_source();
            let dst_items = st.filtered_target();
            let src_total = st.total_source_count();
            let dst_total = st.selected.len();
            let search_ph = crate::i18n::translate_key("@mfltk.transfer.search");

            let draw_pane = |rect: (i32, i32, i32, i32),
                             title: &str,
                             items: &[String],
                             total_cnt: usize,
                             checked_set: &HashSet<String>,
                             query: &str,
                             search_focused: bool,
                             scroll_r: usize,
                             is_src: bool| {
                let (px, py, pw, ph) = rect;
                let bdr = if st.disabled {
                    pal.disabled_border
                } else if st.invalid {
                    pal.danger
                } else {
                    pal.border
                };
                primitives::set_ambient_surface(outer);
                primitives::draw_rounded_box(
                    px,
                    py,
                    pw,
                    ph,
                    pal.radius_medium,
                    pal.card,
                    Some(bdr),
                );
                draw::push_clip(px + 1, py + 1, (pw - 2).max(1), (ph - 2).max(1));

                // Header band
                draw::draw_rect_fill(px + 1, py + 1, pw - 2, TRANSFER_HDR_H - 1, pal.muted.to_fltk());
                draw::draw_rect_fill(
                    px + 1,
                    py + TRANSFER_HDR_H,
                    pw - 2,
                    1,
                    pal.border.to_fltk(),
                );
                primitives::set_ambient_surface(pal.muted);

                let cbx = px + 10;
                let cby = py + (TRANSFER_HDR_H - 16) / 2;
                let checked_in_vis = items.iter().filter(|i| checked_set.contains(*i)).count();
                if !items.is_empty() && checked_in_vis == items.len() {
                    primitives::draw_rounded_box(cbx, cby, 16, 16, 4, pal.primary, None);
                    primitives::draw_checkmark(cbx, cby, 16, pal.primary_foreground);
                } else if checked_in_vis > 0 {
                    primitives::draw_rounded_box(cbx, cby, 16, 16, 4, pal.primary, None);
                    draw::draw_rect_fill(
                        cbx + 4,
                        cby + 7,
                        8,
                        2,
                        pal.primary_foreground.to_fltk(),
                    );
                } else {
                    primitives::draw_rounded_box(
                        cbx,
                        cby,
                        16,
                        16,
                        4,
                        pal.card,
                        Some(pal.border),
                    );
                }

                let cnt_str = format!("{checked_in_vis}/{total_cnt}");
                draw::set_font(Font::Helvetica, 11);
                let (cnt_w, _) = draw::measure(&cnt_str, false);
                primitives::draw_label_text(
                    &cnt_str,
                    px + pw - cnt_w - 14,
                    py,
                    cnt_w + 6,
                    TRANSFER_HDR_H,
                    Font::Helvetica,
                    11,
                    pal.muted_foreground,
                    Align::Right | Align::Inside,
                );
                primitives::draw_label_text(
                    title,
                    px + 32,
                    py,
                    (pw - 48 - cnt_w).max(16),
                    TRANSFER_HDR_H,
                    FontWeight::Bold.to_fltk_font(),
                    12,
                    pal.foreground,
                    Align::Left | Align::Inside | Align::Clip,
                );

                // Optional Search Bar
                if st.searchable {
                    let sy = py + TRANSFER_HDR_H + 1;
                    primitives::set_ambient_surface(pal.card);
                    draw_tinted_icon(
                        "search",
                        px + 10,
                        sy + (TRANSFER_SEARCH_H - 13) / 2,
                        13,
                        if search_focused {
                            pal.primary
                        } else {
                            pal.muted_foreground
                        },
                    );
                    let sx_t = px + 28;
                    let sw_t = (pw - 36).max(12);
                    if query.is_empty() {
                        primitives::draw_label_text(
                            &search_ph,
                            sx_t,
                            sy,
                            sw_t,
                            TRANSFER_SEARCH_H,
                            Font::Helvetica,
                            12,
                            pal.muted_foreground,
                            Align::Left | Align::Inside | Align::Clip,
                        );
                        if search_focused {
                            draw::draw_rect_fill(sx_t, sy + 8, 2, 16, pal.primary.to_fltk());
                        }
                    } else {
                        draw::set_font(Font::Helvetica, 12);
                        let (qtw, _) = draw::measure(query, false);
                        primitives::draw_label_text(
                            query,
                            sx_t,
                            sy,
                            sw_t,
                            TRANSFER_SEARCH_H,
                            Font::Helvetica,
                            12,
                            pal.foreground,
                            Align::Left | Align::Inside | Align::Clip,
                        );
                        if search_focused {
                            let cx_caret = (sx_t + qtw + 1).min(sx_t + sw_t - 2);
                            draw::draw_rect_fill(cx_caret, sy + 8, 2, 16, pal.primary.to_fltk());
                        }
                    }
                    draw::draw_rect_fill(
                        px + 1,
                        sy + TRANSFER_SEARCH_H - 1,
                        pw - 2,
                        1,
                        if search_focused {
                            pal.primary.to_fltk()
                        } else {
                            pal.border.to_fltk()
                        },
                    );
                }

                // Scrollable checkbox list
                let list_y0 = py + geom.list_offset_y;
                let has_sb = items.len() > geom.visible_rows;
                let row_w = (pw - 8 - if has_sb { 8 } else { 0 }).max(20);
                let end_i = (scroll_r + geom.visible_rows).min(items.len());

                for (vi, idx) in (scroll_r..end_i).enumerate() {
                    let ry = list_y0 + (vi as i32) * TRANSFER_ROW_H;
                    let rx = px + 4;
                    let lbl = &items[idx];
                    let is_chk = checked_set.contains(lbl);
                    let is_hov = if is_src {
                        st.hover == TransferHoverZone::SourceRow(idx)
                    } else {
                        st.hover == TransferHoverZone::TargetRow(idx)
                    };

                    let rbg = if is_hov {
                        primitives::set_ambient_surface(pal.card);
                        primitives::draw_rounded_box(
                            rx,
                            ry,
                            row_w,
                            TRANSFER_ROW_H,
                            5,
                            pal.secondary,
                            None,
                        );
                        pal.secondary
                    } else {
                        pal.card
                    };

                    primitives::set_ambient_surface(rbg);
                    let rcbx = rx + 6;
                    let rcby = ry + (TRANSFER_ROW_H - 15) / 2;
                    if is_chk {
                        primitives::draw_rounded_box(rcbx, rcby, 15, 15, 4, pal.primary, None);
                        primitives::draw_checkmark(rcbx, rcby, 15, pal.primary_foreground);
                    } else {
                        primitives::draw_rounded_box(
                            rcbx,
                            rcby,
                            15,
                            15,
                            4,
                            pal.input_bg,
                            Some(pal.muted_foreground.blend(pal.border, 70)),
                        );
                    }
                    primitives::draw_label_text(
                        lbl,
                        rx + 27,
                        ry,
                        (row_w - 32).max(8),
                        TRANSFER_ROW_H,
                        if is_chk {
                            FontWeight::Medium.to_fltk_font()
                        } else {
                            Font::Helvetica
                        },
                        12,
                        pal.foreground,
                        Align::Left | Align::Inside | Align::Clip,
                    );
                }

                if has_sb {
                    let track_h = ((geom.visible_rows as i32) * TRANSFER_ROW_H - 4).max(12);
                    let ratio_vis =
                        (geom.visible_rows as f64 / (items.len() as f64)).clamp(0.1, 1.0);
                    let thumb_h = ((track_h as f64 * ratio_vis) as i32).clamp(14, track_h);
                    let max_sc = items.len().saturating_sub(geom.visible_rows).max(1);
                    let sc_ratio = (scroll_r as f64 / (max_sc as f64)).clamp(0.0, 1.0);
                    let thumb_y =
                        list_y0 + 2 + ((track_h - thumb_h) as f64 * sc_ratio).round() as i32;
                    primitives::set_ambient_surface(pal.card);
                    primitives::draw_rounded_box(
                        px + pw - 7,
                        thumb_y,
                        4,
                        thumb_h,
                        2,
                        pal.muted_foreground,
                        None,
                    );
                }

                draw::pop_clip();
            };

            draw_pane(
                geom.left_rect,
                &src_title,
                &src_items,
                src_total,
                &st.src_checked,
                &st.src_query,
                st.focus_side == TransferFocusSide::SourceSearch,
                st.src_scroll,
                true,
            );
            draw_pane(
                geom.right_rect,
                &dst_title,
                &dst_items,
                dst_total,
                &st.dst_checked,
                &st.dst_query,
                st.focus_side == TransferFocusSide::TargetSearch,
                st.dst_scroll,
                false,
            );

            // Center 4 shuttle buttons: [ > ] [ >> ] [ < ] [ << ]
            let btn_enabled = [
                !st.disabled && src_items.iter().any(|i| st.src_checked.contains(i)),
                !st.disabled && !src_items.is_empty(),
                !st.disabled && dst_items.iter().any(|i| st.dst_checked.contains(i)),
                !st.disabled && !dst_items.is_empty(),
            ];
            let labels = [">", ">>", "<", "<<"];
            let bold_font = FontWeight::Bold.to_fltk_font();

            for bi in 0..4 {
                let (bx, by, bw, bh) = geom.shuttle_btns[bi];
                let en = btn_enabled[bi];
                let hov = en && st.hover == TransferHoverZone::ShuttleBtn(bi);
                let is_primary = (bi == 0 || bi == 2) && en;
                let (bfill, bfg, bbdr) = if !en {
                    (
                        pal.disabled_bg,
                        pal.disabled_foreground,
                        Some(pal.disabled_border),
                    )
                } else if is_primary {
                    (
                        if hov { pal.primary_hover } else { pal.primary },
                        pal.primary_foreground,
                        None,
                    )
                } else {
                    (
                        if hov {
                            pal.secondary_hover
                        } else {
                            pal.secondary
                        },
                        pal.foreground,
                        Some(pal.border),
                    )
                };
                primitives::set_ambient_surface(outer);
                primitives::draw_rounded_box(bx, by, bw, bh, 6, bfill, bbdr);
                primitives::draw_label_text(
                    labels[bi],
                    bx,
                    by,
                    bw,
                    bh,
                    bold_font,
                    12,
                    bfg,
                    Align::Center | Align::Inside,
                );
            }
        });

        let st_handle = Rc::clone(&state);
        let lc_handle = Rc::clone(&lifecycle);
        fltk_widget.handle(move |w, ev| {
            if lc_handle.is_closed() || st_handle.borrow().disabled {
                return false;
            }
            let (wx, wy, ww, wh) = (w.x(), w.y(), w.w(), w.h());
            let searchable = st_handle.borrow().searchable;
            let geom = compute_transfer_geom(wx, wy, ww, wh, searchable);

            let hit_zone = |mx: i32, my: i32, st: &TransferState| -> TransferHoverZone {
                for bi in 0..4 {
                    let (bx, by, bw, bh) = geom.shuttle_btns[bi];
                    if mx >= bx && mx < bx + bw && my >= by && my < by + bh {
                        return TransferHoverZone::ShuttleBtn(bi);
                    }
                }
                let check_pane = |rect: (i32, i32, i32, i32),
                                  items_len: usize,
                                  scroll_r: usize,
                                  is_src: bool|
                 -> Option<TransferHoverZone> {
                    let (px, py, pw, ph) = rect;
                    if mx < px || mx >= px + pw || my < py || my >= py + ph {
                        return None;
                    }
                    if my < py + TRANSFER_HDR_H {
                        return Some(if is_src {
                            TransferHoverZone::SourceHeaderCheck
                        } else {
                            TransferHoverZone::TargetHeaderCheck
                        });
                    }
                    let list_y0 = py + geom.list_offset_y;
                    if my >= list_y0 {
                        let vi = ((my - list_y0) / TRANSFER_ROW_H) as usize;
                        let idx = scroll_r + vi;
                        if vi < geom.visible_rows && idx < items_len {
                            return Some(if is_src {
                                TransferHoverZone::SourceRow(idx)
                            } else {
                                TransferHoverZone::TargetRow(idx)
                            });
                        }
                    }
                    None
                };

                let src_len = st.filtered_source().len();
                if let Some(z) = check_pane(geom.left_rect, src_len, st.src_scroll, true) {
                    return z;
                }
                let dst_len = st.filtered_target().len();
                if let Some(z) = check_pane(geom.right_rect, dst_len, st.dst_scroll, false) {
                    return z;
                }
                TransferHoverZone::None
            };

            match ev {
                FltkEvent::Enter | FltkEvent::Focus => true,
                FltkEvent::Unfocus => {
                    st_handle.borrow_mut().focus_side = TransferFocusSide::None;
                    request_widget_redraw(w);
                    true
                }
                FltkEvent::Leave => {
                    let changed = {
                        let mut st = st_handle.borrow_mut();
                        let d = st.hover != TransferHoverZone::None;
                        st.hover = TransferHoverZone::None;
                        d
                    };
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
                    let next_z = {
                        let st = st_handle.borrow();
                        hit_zone(mx, my, &st)
                    };
                    let changed = {
                        let mut st = st_handle.borrow_mut();
                        let d = st.hover != next_z;
                        st.hover = next_z;
                        d
                    };
                    if let Some(mut win) = w.window() {
                        win.set_cursor(if next_z != TransferHoverZone::None {
                            Cursor::Hand
                        } else {
                            Cursor::Default
                        });
                    }
                    if changed {
                        request_widget_redraw(w);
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
                        let mut st = st_handle.borrow_mut();
                        if mx >= geom.left_rect.0 && mx < geom.left_rect.0 + geom.left_rect.2 {
                            let max_sc =
                                st.filtered_source().len().saturating_sub(geom.visible_rows) as isize;
                            st.src_scroll =
                                ((st.src_scroll as isize) + dy).clamp(0, max_sc) as usize;
                            drop(st);
                            request_widget_redraw(w);
                            return true;
                        } else if mx >= geom.right_rect.0
                            && mx < geom.right_rect.0 + geom.right_rect.2
                        {
                            let max_sc =
                                st.filtered_target().len().saturating_sub(geom.visible_rows) as isize;
                            st.dst_scroll =
                                ((st.dst_scroll as isize) + dy).clamp(0, max_sc) as usize;
                            drop(st);
                            request_widget_redraw(w);
                            return true;
                        }
                    }
                    false
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let _ = w.take_focus();

                    // Check search input bar focus first
                    if searchable {
                        let sy0 = wy + TRANSFER_HDR_H;
                        let sy1 = sy0 + TRANSFER_SEARCH_H;
                        if my >= sy0 && my < sy1 {
                            if mx >= geom.left_rect.0 && mx < geom.left_rect.0 + geom.left_rect.2 {
                                st_handle.borrow_mut().focus_side = TransferFocusSide::SourceSearch;
                                request_widget_redraw(w);
                                return true;
                            }
                            if mx >= geom.right_rect.0 && mx < geom.right_rect.0 + geom.right_rect.2
                            {
                                st_handle.borrow_mut().focus_side = TransferFocusSide::TargetSearch;
                                request_widget_redraw(w);
                                return true;
                            }
                        }
                    }
                    st_handle.borrow_mut().focus_side = TransferFocusSide::None;

                    let zone = {
                        let st = st_handle.borrow();
                        hit_zone(mx, my, &st)
                    };
                    let mut selection_mutated = false;

                    {
                        let mut st = st_handle.borrow_mut();
                        match zone {
                            TransferHoverZone::SourceHeaderCheck => {
                                let vis = st.filtered_source();
                                let all_chk =
                                    !vis.is_empty() && vis.iter().all(|i| st.src_checked.contains(i));
                                if all_chk {
                                    for i in vis {
                                        st.src_checked.remove(&i);
                                    }
                                } else {
                                    for i in vis {
                                        st.src_checked.insert(i);
                                    }
                                }
                            }
                            TransferHoverZone::TargetHeaderCheck => {
                                let vis = st.filtered_target();
                                let all_chk =
                                    !vis.is_empty() && vis.iter().all(|i| st.dst_checked.contains(i));
                                if all_chk {
                                    for i in vis {
                                        st.dst_checked.remove(&i);
                                    }
                                } else {
                                    for i in vis {
                                        st.dst_checked.insert(i);
                                    }
                                }
                            }
                            TransferHoverZone::SourceRow(idx) => {
                                let vis = st.filtered_source();
                                if let Some(lbl) = vis.get(idx) {
                                    if !st.src_checked.remove(lbl) {
                                        st.src_checked.insert(lbl.clone());
                                    }
                                }
                            }
                            TransferHoverZone::TargetRow(idx) => {
                                let vis = st.filtered_target();
                                if let Some(lbl) = vis.get(idx) {
                                    if !st.dst_checked.remove(lbl) {
                                        st.dst_checked.insert(lbl.clone());
                                    }
                                }
                            }
                            TransferHoverZone::ShuttleBtn(0) => {
                                // Move checked source -> selected
                                let vis = st.filtered_source();
                                for item in vis {
                                    if st.src_checked.remove(&item) && !st.selected.contains(&item)
                                    {
                                        st.selected.push(item);
                                        selection_mutated = true;
                                    }
                                }
                                st.src_scroll = 0;
                            }
                            TransferHoverZone::ShuttleBtn(1) => {
                                // Move ALL filtered source -> selected
                                let vis = st.filtered_source();
                                for item in vis {
                                    st.src_checked.remove(&item);
                                    if !st.selected.contains(&item) {
                                        st.selected.push(item);
                                        selection_mutated = true;
                                    }
                                }
                                st.src_scroll = 0;
                            }
                            TransferHoverZone::ShuttleBtn(2) => {
                                // Move checked target -> source
                                let vis = st.filtered_target();
                                let drop_set: HashSet<String> = vis
                                    .into_iter()
                                    .filter(|i| st.dst_checked.remove(i))
                                    .collect();
                                if !drop_set.is_empty() {
                                    st.selected.retain(|s| !drop_set.contains(s));
                                    selection_mutated = true;
                                    st.dst_scroll = 0;
                                }
                            }
                            TransferHoverZone::ShuttleBtn(3) => {
                                // Move ALL filtered target -> source
                                let vis: HashSet<String> =
                                    st.filtered_target().into_iter().collect();
                                if !vis.is_empty() {
                                    for v in &vis {
                                        st.dst_checked.remove(v);
                                    }
                                    st.selected.retain(|s| !vis.contains(s));
                                    selection_mutated = true;
                                    st.dst_scroll = 0;
                                }
                            }
                            _ => {}
                        }
                    }

                    request_widget_redraw(w);
                    if selection_mutated {
                        emit_transfer_change(&st_handle, Some(mx), Some(my));
                    }
                    true
                }
                FltkEvent::Released => true,
                FltkEvent::KeyDown => {
                    let focus_side = st_handle.borrow().focus_side;
                    if focus_side == TransferFocusSide::None {
                        return false;
                    }
                    let key = runtime::ev_key();
                    let mods = runtime::ev_state();
                    let ctrl = (mods.bits() & Shortcut::Ctrl.bits()) != 0;

                    if key == Key::Escape {
                        st_handle.borrow_mut().focus_side = TransferFocusSide::None;
                        request_widget_redraw(w);
                        return true;
                    }
                    if key == Key::BackSpace || key == Key::Delete {
                        {
                            let mut st = st_handle.borrow_mut();
                            match focus_side {
                                TransferFocusSide::SourceSearch => {
                                    st.src_query.pop();
                                    st.src_scroll = 0;
                                }
                                TransferFocusSide::TargetSearch => {
                                    st.dst_query.pop();
                                    st.dst_scroll = 0;
                                }
                                TransferFocusSide::None => {}
                            }
                        }
                        request_widget_redraw(w);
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
                            let target_q = match focus_side {
                                TransferFocusSide::SourceSearch => {
                                    st.src_scroll = 0;
                                    &mut st.src_query
                                }
                                TransferFocusSide::TargetSearch => {
                                    st.dst_scroll = 0;
                                    &mut st.dst_query
                                }
                                TransferFocusSide::None => return false,
                            };
                            for ch in typed.chars().filter(|c| !c.is_control()) {
                                target_q.push(ch);
                            }
                        }
                        request_widget_redraw(w);
                        return true;
                    }
                    true
                }
                _ => false,
            }
        });

        let st_clean = Rc::clone(&state);
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if let Ok(mut st) = st_clean.try_borrow_mut() {
                st.on_change = None;
            }
        })?;

        let w_loc = fltk_widget.clone();
        runtime::register_window_locale_hook(lifecycle.window_id, move |_loc| {
            if !w_loc.was_deleted() {
                request_widget_redraw(&w_loc);
            }
        })?;

        let mut lc = LayoutConstraints::new(iw, ih, false, true);
        lc.stretch_in_row = true;
        let st_inv = Rc::clone(&state);
        let w_inv = fltk_widget.clone();
        lc.set_invalid_hook = Some(Rc::new(move |inv| {
            st_inv.borrow_mut().invalid = inv;
            request_widget_redraw(&w_inv);
        }));
        let constraints = Rc::new(RefCell::new(lc));
        parent.add_child(ChildElement::leaf(
            fltk_widget.clone(),
            Rc::clone(&constraints),
        ))?;

        Ok(Self {
            fltk_widget,
            state,
            constraints,
            parent,
            lifecycle,
        })
    }

    #[getter]
    pub fn value(&self) -> PyResult<Vec<String>> {
        self.ensure_alive()?;
        Ok(self.state.borrow().selected.clone())
    }

    #[getter]
    pub fn selected(&self) -> PyResult<Vec<String>> {
        self.value()
    }

    pub fn set_value<'py>(
        slf: Bound<'py, Self>,
        selected: Vec<String>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            let mut clean = Vec::new();
            for s in selected {
                if !st.options.iter().any(|o| o == &s) {
                    return Err(MfltkError::General(format!(
                        "Transfer value '{s}' is not in options."
                    ))
                    .into());
                }
                if !clean.contains(&s) {
                    clean.push(s);
                }
            }
            st.selected = clean;
            st.src_checked.clear();
            st.dst_checked.clear();
            st.src_scroll = 0;
            st.dst_scroll = 0;
            drop(st);
            request_widget_redraw(&this.fltk_widget);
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
            let mut st = this.state.borrow_mut();
            st.selected.retain(|s| options.contains(s));
            st.src_checked.retain(|s| options.contains(s));
            st.dst_checked.retain(|s| options.contains(s));
            st.options = options;
            drop(st);
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn set_titles<'py>(
        slf: Bound<'py, Self>,
        source_title: &str,
        target_title: &str,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().titles_override =
                Some((source_title.to_string(), target_title.to_string()));
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn move_all_right<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            let all_opts = st.options.clone();
            for o in all_opts {
                if !st.selected.contains(&o) {
                    st.selected.push(o);
                }
            }
            st.src_checked.clear();
            st.src_scroll = 0;
            drop(st);
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn move_all_left<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut st = this.state.borrow_mut();
            st.selected.clear();
            st.dst_checked.clear();
            st.dst_scroll = 0;
            drop(st);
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

    #[getter]
    pub fn is_disabled(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.state.borrow().disabled)
    }

    pub fn on_change<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "Transfer.on_change expects a callable accepting an Event parameter.".to_string(),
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
                MfltkError::Layout(format!("Transfer width must be > 0, got {width}.")).into(),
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
                MfltkError::Layout(format!("Transfer height must be > 0, got {height}.")).into(),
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
        menu: &ContextMenu,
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
