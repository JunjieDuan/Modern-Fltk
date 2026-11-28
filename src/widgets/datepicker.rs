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
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

const CAL_W: i32 = 258;
const CAL_H: i32 = 256;
const CAL_PAD: i32 = 10;
const CAL_HDR_H: i32 = 34;
const CAL_DOW_H: i32 = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct IsoDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 30,
    }
}

/// Returns Monday-based weekday index (`0 = Mon .. 6 = Sun`) using Sakamoto's proleptic Gregorian formula.
pub fn weekday_mon0(year: i32, month: u8, day: u8) -> usize {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut y = year;
    if month < 3 {
        y -= 1;
    }
    let m_idx = (month.saturating_sub(1) as usize).min(11);
    let sun0 = (y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + T[m_idx] + i32::from(day))
        .rem_euclid(7) as usize;
    (sun0 + 6) % 7
}

impl IsoDate {
    pub fn parse(raw: &str) -> MfltkResult<Self> {
        let trimmed = raw.trim();
        let parts: Vec<&str> = trimmed.split('-').collect();
        if parts.len() != 3 || parts[0].len() != 4 {
            return Err(MfltkError::General(format!(
                "Invalid date '{raw}': expected ISO 'YYYY-MM-DD' format."
            )));
        }
        let year = parts[0].parse::<i32>().map_err(|_| {
            MfltkError::General(format!("Invalid year in date '{raw}': expected 4 digits."))
        })?;
        let month = parts[1].parse::<u8>().map_err(|_| {
            MfltkError::General(format!("Invalid month in date '{raw}'."))
        })?;
        let day = parts[2].parse::<u8>().map_err(|_| {
            MfltkError::General(format!("Invalid day in date '{raw}'."))
        })?;
        if !(1..=9999).contains(&year) || !(1..=12).contains(&month) {
            return Err(MfltkError::General(format!(
                "Date '{raw}' out of valid calendar range (year 0001..9999, month 01..12)."
            )));
        }
        let max_d = days_in_month(year, month);
        if day < 1 || day > max_d {
            return Err(MfltkError::General(format!(
                "Invalid day {day} for {year:04}-{month:02} (max {max_d})."
            )));
        }
        Ok(Self { year, month, day })
    }
}

impl fmt::Display for IsoDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CalHoverPart {
    None,
    PrevMonth,
    NextMonth,
    Day(u8),
}

struct CalendarGridState {
    view_year: i32,
    view_month: u8,
    selected: Option<IsoDate>,
    min_date: Option<IsoDate>,
    max_date: Option<IsoDate>,
    hover: CalHoverPart,
    disabled: bool,
    parent_is_card: bool,
    elevated: bool,
}

impl CalendarGridState {
    fn is_day_allowed(&self, d: u8) -> bool {
        let cand = IsoDate {
            year: self.view_year,
            month: self.view_month,
            day: d,
        };
        if let Some(lo) = self.min_date {
            if cand < lo {
                return false;
            }
        }
        if let Some(hi) = self.max_date {
            if cand > hi {
                return false;
            }
        }
        true
    }

    fn step_month(&mut self, delta: i32) {
        let total = self.view_year * 12 + (i32::from(self.view_month) - 1) + delta;
        let clamped = total.clamp(12, 9999 * 12 + 11);
        self.view_year = clamped.div_euclid(12);
        self.view_month = (clamped.rem_euclid(12) + 1) as u8;
        self.hover = CalHoverPart::None;
    }
}

fn hit_test_calendar(st: &CalendarGridState, wx: i32, wy: i32, ww: i32, wh: i32, mx: i32, my: i32) -> CalHoverPart {
    if st.disabled || mx < wx || mx > wx + ww || my < wy || my > wy + wh {
        return CalHoverPart::None;
    }
    let hdr_y = wy + CAL_PAD;
    let prev_x = wx + CAL_PAD;
    let next_x = wx + ww - CAL_PAD - 28;
    if my >= hdr_y && my <= hdr_y + 28 {
        if mx >= prev_x && mx <= prev_x + 28 {
            return CalHoverPart::PrevMonth;
        }
        if mx >= next_x && mx <= next_x + 28 {
            return CalHoverPart::NextMonth;
        }
    }

    let grid_x = wx + CAL_PAD;
    let grid_y = wy + CAL_PAD + CAL_HDR_H + CAL_DOW_H;
    let grid_w = (ww - CAL_PAD * 2).max(7);
    let grid_h = (wh - CAL_PAD * 2 - CAL_HDR_H - CAL_DOW_H).max(6);
    if mx < grid_x || mx >= grid_x + grid_w || my < grid_y || my >= grid_y + grid_h {
        return CalHoverPart::None;
    }

    let col = (((mx - grid_x) * 7) / grid_w).clamp(0, 6) as usize;
    let row = (((my - grid_y) * 6) / grid_h).clamp(0, 5) as usize;
    let cell_idx = row * 7 + col;
    let first_wd = weekday_mon0(st.view_year, st.view_month, 1);
    let max_d = days_in_month(st.view_year, st.view_month) as usize;
    if cell_idx >= first_wd && cell_idx < first_wd + max_d {
        let day = (cell_idx - first_wd + 1) as u8;
        if st.is_day_allowed(day) {
            return CalHoverPart::Day(day);
        }
    }
    CalHoverPart::None
}

fn draw_calendar_surface(w: &fltk::widget::Widget, st: &CalendarGridState) {
    let pal = runtime::current_theme_unchecked();
    let wx = w.x();
    let wy = w.y();
    let ww = w.w();
    let wh = w.h();

    if st.elevated {
        primitives::draw_elevated_rounded_box(
            wx,
            wy,
            ww,
            wh,
            pal.radius_medium,
            pal.card,
            Some(pal.border),
            pal.subtle_shadow,
        );
    } else {
        let outer = if st.parent_is_card {
            pal.card
        } else {
            pal.background
        };
        primitives::clear_surface(wx, wy, ww, wh, outer);
        primitives::draw_rounded_box(
            wx,
            wy,
            ww,
            wh,
            pal.radius_medium,
            pal.card,
            Some(pal.border),
        );
    }

    let hdr_y = wy + CAL_PAD;
    let prev_x = wx + CAL_PAD;
    let next_x = wx + ww - CAL_PAD - 28;
    if st.hover == CalHoverPart::PrevMonth {
        primitives::draw_rounded_box(prev_x, hdr_y, 28, 28, pal.radius_small, pal.secondary, None);
    }
    if st.hover == CalHoverPart::NextMonth {
        primitives::draw_rounded_box(next_x, hdr_y, 28, 28, pal.radius_small, pal.secondary, None);
    }
    let nav_col = if st.disabled {
        pal.disabled_foreground
    } else {
        pal.foreground
    };
    primitives::draw_chevron_left(prev_x + 14, hdr_y + 14, 4, nav_col);
    primitives::draw_chevron_right(next_x + 14, hdr_y + 14, 4, nav_col);

    let month_title = crate::i18n::format_calendar_header(st.view_year, st.view_month as u32);
    primitives::draw_label_text(
        &month_title,
        prev_x + 30,
        hdr_y,
        (next_x - prev_x - 32).max(16),
        28,
        Font::HelveticaBold,
        14,
        nav_col,
        Align::Center | Align::Inside,
    );

    let dow_labels = crate::i18n::calendar_weekdays();
    let grid_x = wx + CAL_PAD;
    let dow_y = wy + CAL_PAD + CAL_HDR_H;
    let grid_w = (ww - CAL_PAD * 2).max(7);
    let cell_w = grid_w / 7;
    for (c, label) in dow_labels.iter().enumerate() {
        let cx = grid_x + (c as i32) * cell_w;
        primitives::draw_label_text(
            label,
            cx,
            dow_y,
            cell_w,
            CAL_DOW_H,
            Font::HelveticaBold,
            11,
            pal.muted_foreground,
            Align::Center | Align::Inside,
        );
    }

    let grid_y = dow_y + CAL_DOW_H;
    let grid_h = (wh - CAL_PAD * 2 - CAL_HDR_H - CAL_DOW_H).max(6);
    let cell_h = grid_h / 6;

    let first_wd = weekday_mon0(st.view_year, st.view_month, 1);
    let max_d = days_in_month(st.view_year, st.view_month);

    for d in 1..=max_d {
        let idx = first_wd + (d as usize) - 1;
        let row = (idx / 7) as i32;
        let col = (idx % 7) as i32;
        let cx = grid_x + col * cell_w;
        let cy = grid_y + row * cell_h;

        let cand = IsoDate {
            year: st.view_year,
            month: st.view_month,
            day: d,
        };
        let is_sel = st.selected == Some(cand);
        let is_hov = st.hover == CalHoverPart::Day(d);
        let allowed = !st.disabled && st.is_day_allowed(d);

        let box_s = cell_w.min(cell_h).saturating_sub(2).max(16);
        let bx = cx + (cell_w - box_s) / 2;
        let by = cy + (cell_h - box_s) / 2;

        if is_sel {
            primitives::draw_rounded_box(bx, by, box_s, box_s, pal.radius_small, pal.primary, None);
        } else if is_hov && allowed {
            primitives::draw_rounded_box(
                bx,
                by,
                box_s,
                box_s,
                pal.radius_small,
                pal.secondary,
                None,
            );
        }

        let fg = if is_sel {
            pal.primary_foreground
        } else if !allowed {
            pal.disabled_foreground
        } else {
            pal.foreground
        };
        let day_txt = d.to_string();
        primitives::draw_label_text(
            &day_txt,
            bx,
            by,
            box_s,
            box_s,
            if is_sel {
                Font::HelveticaBold
            } else {
                Font::Helvetica
            },
            13,
            fg,
            Align::Center | Align::Inside,
        );
    }
}

fn build_calendar_widget(
    grid_state: Rc<RefCell<CalendarGridState>>,
    lifecycle: Rc<WindowLifecycle>,
    on_day_picked: Rc<dyn Fn(IsoDate)>,
) -> fltk::widget::Widget {
    let mut w = fltk::widget::Widget::new(0, 0, CAL_W, CAL_H, None);
    w.set_frame(FrameType::NoBox);
    fltk::group::Group::set_current(None::<&fltk::group::Group>);

    let st_draw = Rc::clone(&grid_state);
    w.draw(move |wid| {
        let st = st_draw.borrow();
        draw_calendar_surface(wid, &st);
    });

    let st_handle = Rc::clone(&grid_state);
    w.handle(move |wid, ev| {
        if lifecycle.is_closed() {
            return false;
        }
        let mx = runtime::ev_x();
        let my = runtime::ev_y();
        match ev {
            FltkEvent::Enter | FltkEvent::Move => {
                let (changed, is_hand) = {
                    let mut st = st_handle.borrow_mut();
                    let next = hit_test_calendar(&st, wid.x(), wid.y(), wid.w(), wid.h(), mx, my);
                    let diff = st.hover != next;
                    st.hover = next;
                    (diff, next != CalHoverPart::None)
                };
                if let Some(mut win) = wid.window() {
                    win.set_cursor(if is_hand {
                        Cursor::Hand
                    } else {
                        Cursor::Default
                    });
                }
                if changed {
                    request_widget_redraw(wid);
                }
                true
            }
            FltkEvent::Leave => {
                let changed = {
                    let mut st = st_handle.borrow_mut();
                    let diff = st.hover != CalHoverPart::None;
                    st.hover = CalHoverPart::None;
                    diff
                };
                if let Some(mut win) = wid.window() {
                    win.set_cursor(Cursor::Default);
                }
                if changed {
                    request_widget_redraw(wid);
                }
                true
            }
            FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                let picked = {
                    let mut st = st_handle.borrow_mut();
                    let hit = hit_test_calendar(&st, wid.x(), wid.y(), wid.w(), wid.h(), mx, my);
                    match hit {
                        CalHoverPart::PrevMonth => {
                            st.step_month(-1);
                            None
                        }
                        CalHoverPart::NextMonth => {
                            st.step_month(1);
                            None
                        }
                        CalHoverPart::Day(d) => {
                            let chosen = IsoDate {
                                year: st.view_year,
                                month: st.view_month,
                                day: d,
                            };
                            st.selected = Some(chosen);
                            Some(chosen)
                        }
                        CalHoverPart::None => return true,
                    }
                };
                request_widget_redraw(wid);
                if let Some(date) = picked {
                    on_day_picked(date);
                }
                true
            }
            _ => false,
        }
    });

    w
}

/// Inline monthly Calendar widget with month navigation, min/max date bounds, and ISO `'YYYY-MM-DD'` value.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Calendar {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    grid_state: Rc<RefCell<CalendarGridState>>,
    on_change: Rc<RefCell<Option<Py<PyAny>>>>,
}

impl Calendar {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Calendar '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl Calendar {
    #[new]
    #[pyo3(signature = (value=None, min_date=None, max_date=None))]
    pub fn new(
        value: Option<&str>,
        min_date: Option<&str>,
        max_date: Option<&str>,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parsed_val = value.map(IsoDate::parse).transpose()?;
        let parsed_min = min_date.map(IsoDate::parse).transpose()?;
        let parsed_max = max_date.map(IsoDate::parse).transpose()?;
        if let (Some(lo), Some(hi)) = (parsed_min, parsed_max) {
            if lo > hi {
                return Err(MfltkError::General(format!(
                    "Calendar min_date '{lo}' cannot be greater than max_date '{hi}'."
                ))
                .into());
            }
        }

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("calendar")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let (vy, vm) = match parsed_val.or(parsed_min) {
            Some(d) => (d.year, d.month),
            None => (2026, 11),
        };

        let grid_state = Rc::new(RefCell::new(CalendarGridState {
            view_year: vy,
            view_month: vm,
            selected: parsed_val,
            min_date: parsed_min,
            max_date: parsed_max,
            hover: CalHoverPart::None,
            disabled: false,
            parent_is_card,
            elevated: false,
        }));

        let on_change: Rc<RefCell<Option<Py<PyAny>>>> = Rc::new(RefCell::new(None));
        let cb_slot = Rc::clone(&on_change);
        let wid_for_cb = widget_id.clone();
        let fltk_widget = build_calendar_widget(
            Rc::clone(&grid_state),
            Rc::clone(&lifecycle),
            Rc::new(move |chosen: IsoDate| {
                let extracted = Python::with_gil(|py| {
                    cb_slot
                        .borrow()
                        .as_ref()
                        .map(|cb| cb.clone_ref(py))
                });
                if let Some(cb) = extracted {
                    let ev = Event::new(wid_for_cb.clone(), "change", None, None)
                        .with_text(chosen.to_string());
                    runtime::dispatch_event(&cb, ev);
                }
            }),
        );

        let cb_cleanup = Rc::clone(&on_change);
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if let Ok(mut slot) = cb_cleanup.try_borrow_mut() {
                *slot = None;
            }
        })?;

        let constraints = Rc::new(RefCell::new(LayoutConstraints::new(
            CAL_W, CAL_H, false, false,
        )));
        parent.add_child(ChildElement::leaf(
            fltk_widget.clone(),
            Rc::clone(&constraints),
        ))?;

        Ok(Self {
            widget_id,
            fltk_widget,
            lifecycle,
            parent,
            constraints,
            grid_state,
            on_change,
        })
    }

    #[getter]
    pub fn value(&self) -> PyResult<Option<String>> {
        self.ensure_alive()?;
        Ok(self.grid_state.borrow().selected.map(|d| d.to_string()))
    }

    #[pyo3(signature = (value=None))]
    pub fn set_value<'py>(slf: Bound<'py, Self>, value: Option<&str>) -> PyResult<Bound<'py, Self>> {
        let parsed = value.map(IsoDate::parse).transpose()?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.grid_state.borrow_mut();
                st.selected = parsed;
                if let Some(d) = parsed {
                    st.view_year = d.year;
                    st.view_month = d.month;
                }
            }
            request_widget_redraw(&this.fltk_widget);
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
                    "Calendar.on_change expects a callable accepting an Event parameter."
                        .to_string(),
                )
                .into());
            }
            *this.on_change.borrow_mut() = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    #[pyo3(signature = (disabled=true))]
    pub fn disabled<'py>(slf: Bound<'py, Self>, disabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.grid_state.borrow_mut().disabled = disabled;
            request_widget_redraw(&this.fltk_widget);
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

    pub fn col_span<'py>(slf: Bound<'py, Self>, span: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_col_span(&this.constraints, &this.parent, span)?;
        }
        Ok(slf)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        Ok((
            self.fltk_widget.x(),
            self.fltk_widget.y(),
            self.fltk_widget.w(),
            self.fltk_widget.h(),
        ))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.widget_id.clone())
    }
}

struct DatePickerState {
    widget_id: String,
    placeholder: String,
    invalid: bool,
    hovered: bool,
    focused: bool,
    popup_open: bool,
    disabled: bool,
    parent_is_card: bool,
    on_change: Option<Py<PyAny>>,
}

/// Dropdown DatePicker control combining a sleek input trigger with a floating `Calendar` overlay.
#[pyclass(module = "modernfltk", unsendable)]
pub struct DatePicker {
    widget_id: String,
    trigger: fltk::widget::Widget,
    popup_cal: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    cal_state: Rc<RefCell<CalendarGridState>>,
    state: Rc<RefCell<DatePickerState>>,
}

impl DatePicker {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.trigger.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "DatePicker '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl DatePicker {
    #[new]
    #[pyo3(signature = (value=None, placeholder="Select date...", min_date=None, max_date=None))]
    pub fn new(
        value: Option<&str>,
        placeholder: &str,
        min_date: Option<&str>,
        max_date: Option<&str>,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parsed_val = value.map(IsoDate::parse).transpose()?;
        let parsed_min = min_date.map(IsoDate::parse).transpose()?;
        let parsed_max = max_date.map(IsoDate::parse).transpose()?;
        if let (Some(lo), Some(hi)) = (parsed_min, parsed_max) {
            if lo > hi {
                return Err(MfltkError::General(format!(
                    "DatePicker min_date '{lo}' cannot be greater than max_date '{hi}'."
                ))
                .into());
            }
        }

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("date-picker")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let (vy, vm) = match parsed_val.or(parsed_min) {
            Some(d) => (d.year, d.month),
            None => (2026, 11),
        };

        let cal_state = Rc::new(RefCell::new(CalendarGridState {
            view_year: vy,
            view_month: vm,
            selected: parsed_val,
            min_date: parsed_min,
            max_date: parsed_max,
            hover: CalHoverPart::None,
            disabled: false,
            parent_is_card: true,
            elevated: true,
        }));

        let state = Rc::new(RefCell::new(DatePickerState {
            widget_id: widget_id.clone(),
            placeholder: placeholder.to_string(),
            invalid: false,
            hovered: false,
            focused: false,
            popup_open: false,
            disabled: false,
            parent_is_card,
            on_change: None,
        }));

        let mut trigger = fltk::widget::Widget::new(0, 0, 200, 36, None);
        trigger.set_frame(FrameType::NoBox);
        trigger.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let st_for_pick = Rc::clone(&state);
        let trig_for_pick = trigger.clone();
        let win_id = lifecycle.window_id;
        let mut popup_cal = build_calendar_widget(
            Rc::clone(&cal_state),
            Rc::clone(&lifecycle),
            Rc::new(move |chosen: IsoDate| {
                st_for_pick.borrow_mut().popup_open = false;
                if let Some((ov, _, _)) = runtime::window_overlay_and_size(win_id) {
                    ov.dismiss_popup();
                }
                request_widget_redraw(&trig_for_pick);
                let extracted = Python::with_gil(|py| {
                    let st = st_for_pick.borrow();
                    st.on_change
                        .as_ref()
                        .map(|cb| (cb.clone_ref(py), st.widget_id.clone()))
                });
                if let Some((cb, wid)) = extracted {
                    let ev = Event::new(wid, "change", None, None).with_text(chosen.to_string());
                    runtime::dispatch_event(&cb, ev);
                }
            }),
        );
        popup_cal.hide();

        let cal_cleanup = popup_cal.clone();
        let st_cleanup = Rc::clone(&state);
        runtime::register_window_cleanup_hook(win_id, move || {
            if let Ok(mut st) = st_cleanup.try_borrow_mut() {
                st.on_change = None;
            }
            if !cal_cleanup.was_deleted() && cal_cleanup.parent().is_none() {
                fltk::widget::Widget::delete(cal_cleanup);
            }
        })?;

        let st_draw = Rc::clone(&state);
        let cs_draw = Rc::clone(&cal_state);
        trigger.draw(move |t| {
            let pal = runtime::current_theme_unchecked();
            let (ph_txt, is_inv, is_hov, is_foc, is_open, is_dis, is_card) = {
                let st = st_draw.borrow();
                (
                    st.placeholder.clone(),
                    st.invalid,
                    st.hovered,
                    st.focused,
                    st.popup_open,
                    st.disabled,
                    st.parent_is_card,
                )
            };
            let sel_opt = cs_draw.borrow().selected;
            let outer = if is_card { pal.card } else { pal.background };
            primitives::clear_surface(t.x(), t.y(), t.w(), t.h(), outer);

            let fill = if is_dis { pal.disabled_bg } else { pal.input_bg };
            let border = if is_dis {
                pal.disabled_border
            } else if is_inv {
                pal.danger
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
                    if is_inv { pal.danger } else { pal.focus_ring },
                );
            }

            let (label, fg) = match sel_opt {
                Some(d) => (
                    d.to_string(),
                    if is_dis {
                        pal.disabled_foreground
                    } else {
                        pal.foreground
                    },
                ),
                None => (
                    ph_txt,
                    if is_dis {
                        pal.disabled_foreground
                    } else {
                        pal.muted_foreground
                    },
                ),
            };
            primitives::draw_label_text(
                &label,
                t.x() + 12,
                t.y(),
                (t.w() - 38).max(0),
                t.h(),
                Font::Helvetica,
                14,
                fg,
                Align::Left | Align::Inside | Align::Clip,
            );

            draw_tinted_icon(
                "calendar",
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
            let cs_open = Rc::clone(&cal_state);
            let cal_w = popup_cal.clone();
            move |trig: &fltk::widget::Widget| {
                if st_open.borrow().disabled {
                    return;
                }
                let Some((ov, win_w, win_h)) = runtime::window_overlay_and_size(win_id) else {
                    return;
                };
                {
                    let mut cs = cs_open.borrow_mut();
                    cs.hover = CalHoverPart::None;
                    if let Some(sel) = cs.selected {
                        cs.view_year = sel.year;
                        cs.view_month = sel.month;
                    }
                }
                st_open.borrow_mut().popup_open = true;
                request_widget_redraw(trig);

                let rect = compute_overlay_rect(
                    trig.x(),
                    trig.y(),
                    trig.w(),
                    trig.h(),
                    CAL_W,
                    CAL_H,
                    win_w,
                    win_h,
                );
                let st_dis = Rc::clone(&st_open);
                let trig_dis = trig.clone();
                ov.open_hosted_panel(
                    rect,
                    win_w,
                    win_h,
                    cal_w.clone(),
                    false,
                    Some(Rc::new(move || {
                        st_dis.borrow_mut().popup_open = false;
                        request_widget_redraw(&trig_dis);
                    })),
                );
            }
        };

        let st_handle = Rc::clone(&state);
        let lc_handle = Rc::clone(&lifecycle);
        trigger.handle(move |t, ev| {
            if lc_handle.is_closed() {
                return false;
            }
            match ev {
                FltkEvent::Enter => {
                    let ok = {
                        let mut st = st_handle.borrow_mut();
                        if st.disabled {
                            false
                        } else {
                            st.hovered = true;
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
                    st_handle.borrow_mut().hovered = false;
                    if let Some(mut win) = t.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    request_widget_redraw(t);
                    true
                }
                FltkEvent::Focus => {
                    let ok = {
                        let mut st = st_handle.borrow_mut();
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
                    st_handle.borrow_mut().focused = false;
                    request_widget_redraw(t);
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    if st_handle.borrow().disabled {
                        return false;
                    }
                    open_popup(t);
                    true
                }
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    if key == Key::Enter || key == Key::from_char(' ') {
                        if !st_handle.borrow().disabled {
                            open_popup(t);
                        }
                        return true;
                    }
                    false
                }
                _ => false,
            }
        });

        let mut lc = LayoutConstraints::new(200, 36, false, true);
        let st_inv = Rc::clone(&state);
        let t_inv = trigger.clone();
        lc.set_invalid_hook = Some(Rc::new(move |inv| {
            st_inv.borrow_mut().invalid = inv;
            request_widget_redraw(&t_inv);
        }));
        let constraints = Rc::new(RefCell::new(lc));
        parent.add_child(ChildElement::leaf(trigger.clone(), Rc::clone(&constraints)))?;

        Ok(Self {
            widget_id,
            trigger,
            popup_cal,
            lifecycle,
            parent,
            constraints,
            cal_state,
            state,
        })
    }

    #[getter]
    pub fn value(&self) -> PyResult<Option<String>> {
        self.ensure_alive()?;
        Ok(self.cal_state.borrow().selected.map(|d| d.to_string()))
    }

    #[pyo3(signature = (value=None))]
    pub fn set_value<'py>(slf: Bound<'py, Self>, value: Option<&str>) -> PyResult<Bound<'py, Self>> {
        let parsed = value.map(IsoDate::parse).transpose()?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut cs = this.cal_state.borrow_mut();
                cs.selected = parsed;
                if let Some(d) = parsed {
                    cs.view_year = d.year;
                    cs.view_month = d.month;
                }
            }
            request_widget_redraw(&this.trigger);
            request_widget_redraw(&this.popup_cal);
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

    pub fn on_change<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "DatePicker.on_change expects a callable accepting an Event parameter."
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
                "DatePicker width must be > 0, got {width}."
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
                "DatePicker height must be > 0, got {height}."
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
