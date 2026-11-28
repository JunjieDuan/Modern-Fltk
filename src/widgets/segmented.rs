use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::menu::ContextMenu;
use crate::widgets::{
    is_keyboard_focus_event, request_widget_redraw, set_constraints_col_span, set_constraints_flex,
    set_constraints_visible, set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::draw;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

const SEG_PAD: i32 = 3;
const SEG_H: i32 = 34;

struct SegmentedState {
    widget_id: String,
    options: Vec<String>,
    selected: usize,
    pad_x: i32,
    radius: Option<i32>,
    hovered: Option<usize>,
    focused: bool,
    disabled: bool,
    parent_is_card: bool,
    on_change: Option<Py<PyAny>>,
}

fn measure_segmented_width(options: &[String], pad_x: i32) -> i32 {
    draw::set_font(Font::HelveticaBold, 13);
    let mut sum = SEG_PAD * 2;
    let min_item = (pad_x * 2 + 12).min(40);
    for opt in options {
        let (mw, _) = draw::measure(opt, false);
        let est = if mw > 0 {
            mw + pad_x * 2
        } else {
            (opt.chars().count() as i32) * 8 + pad_x * 2
        };
        sum += est.max(min_item);
    }
    sum.max(72)
}

fn segment_at_x(mx: i32, wx: i32, ww: i32, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let inner_x = wx + SEG_PAD;
    let inner_w = (ww - SEG_PAD * 2).max(1);
    if mx < inner_x || mx >= inner_x + inner_w {
        return None;
    }
    let idx = (((mx - inner_x) * (count as i32)) / inner_w).clamp(0, (count as i32) - 1) as usize;
    Some(idx)
}

fn emit_segmented_change(state: &Rc<RefCell<SegmentedState>>) {
    let extracted = Python::with_gil(|py| {
        let st = state.borrow();
        let idx = st.selected;
        let val = st.options.get(idx)?.clone();
        st.on_change
            .as_ref()
            .map(|cb| (cb.clone_ref(py), st.widget_id.clone(), idx, val))
    });
    if let Some((cb, wid, idx, val)) = extracted {
        let ev = Event::new(wid, "change", None, None)
            .with_text(val)
            .with_index(Some(idx));
        runtime::dispatch_event(&cb, ev);
    }
}

/// Shadcn-inspired pill SegmentedControl for switching Dashboard time ranges or view modes
/// (e.g. `SegmentedControl(["1H", "6H", "24H", "7D"], value="24H")`).
#[pyclass(module = "modernfltk", unsendable)]
pub struct SegmentedControl {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<SegmentedState>>,
}

impl SegmentedControl {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "SegmentedControl '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl SegmentedControl {
    #[new]
    #[pyo3(signature = (options, value=None))]
    pub fn new(options: Vec<String>, value: Option<&str>) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if options.is_empty() {
            return Err(MfltkError::Layout(
                "SegmentedControl requires at least one option.".to_string(),
            )
            .into());
        }

        let selected = match value {
            Some(v) => options.iter().position(|o| o == v).ok_or_else(|| {
                MfltkError::General(format!(
                    "Initial SegmentedControl value '{v}' is not present in options."
                ))
            })?,
            None => 0,
        };

        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("segmented")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let iw = measure_segmented_width(&options, 12);
        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, SEG_H, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk_widget.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(SegmentedState {
            widget_id: widget_id.clone(),
            options,
            selected,
            pad_x: 12,
            radius: None,
            hovered: None,
            focused: false,
            disabled: false,
            parent_is_card,
            on_change: None,
        }));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let pal = runtime::current_theme_unchecked();
            let (opts, sel, custom_r, hov, foc, dis, is_card) = {
                let st = st_draw.borrow();
                (
                    st.options.clone(),
                    st.selected,
                    st.radius,
                    st.hovered,
                    st.focused,
                    st.disabled,
                    st.parent_is_card,
                )
            };

            let outer = if is_card { pal.card } else { pal.background };
            primitives::clear_surface(w.x(), w.y(), w.w(), w.h(), outer);

            let outer_r = custom_r.unwrap_or(pal.radius_small + 2);
            let inner_r = custom_r
                .map(|r| (r - 2).max(0))
                .unwrap_or(pal.radius_small);

            let track_bg = if dis { pal.disabled_bg } else { pal.muted };
            primitives::draw_rounded_box(
                w.x(),
                w.y(),
                w.w(),
                w.h(),
                outer_r,
                track_bg,
                Some(pal.border),
            );
            primitives::set_ambient_surface(track_bg);

            let count = opts.len().max(1);
            let inner_x = w.x() + SEG_PAD;
            let inner_y = w.y() + SEG_PAD;
            let inner_w = (w.w() - SEG_PAD * 2).max(count as i32);
            let inner_h = (w.h() - SEG_PAD * 2).max(4);

            for (idx, label) in opts.iter().enumerate() {
                let x0 = inner_x + (inner_w * (idx as i32)) / (count as i32);
                let x1 = inner_x + (inner_w * ((idx + 1) as i32)) / (count as i32);
                let sw = (x1 - x0).max(1);

                let is_active = idx == sel;
                let is_hov = hov == Some(idx) && !dis;

                if is_active {
                    primitives::draw_elevated_rounded_box(
                        x0,
                        inner_y,
                        sw,
                        inner_h,
                        inner_r,
                        pal.card,
                        Some(pal.border),
                        pal.subtle_shadow,
                    );
                } else if is_hov {
                    primitives::draw_rounded_box(
                        x0 + 1,
                        inner_y + 1,
                        (sw - 2).max(1),
                        (inner_h - 2).max(1),
                        inner_r,
                        pal.secondary.blend(pal.muted, 55),
                        None,
                    );
                }

                let fg = if dis {
                    pal.disabled_foreground
                } else if is_active {
                    pal.foreground
                } else {
                    pal.muted_foreground
                };
                primitives::draw_label_text(
                    label,
                    x0 + 4,
                    inner_y,
                    (sw - 8).max(1),
                    inner_h,
                    if is_active {
                        Font::HelveticaBold
                    } else {
                        Font::Helvetica
                    },
                    13,
                    fg,
                    Align::Center | Align::Inside | Align::Clip,
                );
            }

            if foc && !dis {
                primitives::draw_focus_ring(
                    w.x(),
                    w.y(),
                    w.w(),
                    w.h(),
                    pal.radius_small + 1,
                    pal.focus_ring,
                );
            }
        });

        let st_handle = Rc::clone(&state);
        let lc_handle = Rc::clone(&lifecycle);
        fltk_widget.handle(move |w, ev| {
            if lc_handle.is_closed() {
                return false;
            }
            match ev {
                FltkEvent::Enter | FltkEvent::Move => {
                    let (changed, can_hand) = {
                        let mut st = st_handle.borrow_mut();
                        if st.disabled {
                            (false, false)
                        } else {
                            let hit = segment_at_x(runtime::ev_x(), w.x(), w.w(), st.options.len());
                            let diff = st.hovered != hit;
                            st.hovered = hit;
                            (diff, hit.is_some())
                        }
                    };
                    if let Some(mut win) = w.window() {
                        win.set_cursor(if can_hand { Cursor::Hand } else { Cursor::Default });
                    }
                    if changed {
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Leave => {
                    st_handle.borrow_mut().hovered = None;
                    if let Some(mut win) = w.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    request_widget_redraw(w);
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
                        request_widget_redraw(w);
                    }
                    ok
                }
                FltkEvent::Unfocus => {
                    st_handle.borrow_mut().focused = false;
                    request_widget_redraw(w);
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    let changed = {
                        let mut st = st_handle.borrow_mut();
                        if st.disabled {
                            return false;
                        }
                        if let Some(hit) =
                            segment_at_x(runtime::ev_x(), w.x(), w.w(), st.options.len())
                        {
                            let diff = st.selected != hit;
                            st.selected = hit;
                            st.focused = false;
                            diff
                        } else {
                            false
                        }
                    };
                    let _ = w.take_focus();
                    request_widget_redraw(w);
                    if changed {
                        emit_segmented_change(&st_handle);
                    }
                    true
                }
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    let changed = {
                        let mut st = st_handle.borrow_mut();
                        if st.disabled || st.options.is_empty() {
                            false
                        } else {
                            let n = st.options.len();
                            let next = if key == Key::Right || key == Key::Down {
                                Some((st.selected + 1) % n)
                            } else if key == Key::Left || key == Key::Up {
                                Some((st.selected + n - 1) % n)
                            } else {
                                None
                            };
                            if let Some(ni) = next {
                                let diff = st.selected != ni;
                                st.selected = ni;
                                diff
                            } else {
                                false
                            }
                        }
                    };
                    if changed {
                        request_widget_redraw(w);
                        emit_segmented_change(&st_handle);
                        return true;
                    }
                    false
                }
                _ => false,
            }
        });

        let st_cleanup = Rc::clone(&state);
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if let Ok(mut st) = st_cleanup.try_borrow_mut() {
                st.on_change = None;
            }
        })?;

        let constraints = Rc::new(RefCell::new(LayoutConstraints::new(iw, SEG_H, false, false)));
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
            state,
        })
    }

    pub fn padding<'py>(slf: Bound<'py, Self>, pad_x: i32) -> PyResult<Bound<'py, Self>> {
        if pad_x < 0 {
            return Err(MfltkError::Layout(format!(
                "SegmentedControl padding must be >= 0, got {pad_x}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let iw = {
                let mut st = this.state.borrow_mut();
                st.pad_x = pad_x;
                measure_segmented_width(&st.options, pad_x)
            };
            this.constraints.borrow_mut().intrinsic_width = iw;
            this.parent.request_relayout();
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn radius<'py>(slf: Bound<'py, Self>, radius: i32) -> PyResult<Bound<'py, Self>> {
        if radius < 0 {
            return Err(MfltkError::Layout(format!(
                "SegmentedControl radius must be >= 0, got {radius}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().radius = Some(radius);
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    #[getter]
    pub fn value(&self) -> PyResult<String> {
        self.ensure_alive()?;
        let st = self.state.borrow();
        Ok(st.options.get(st.selected).cloned().unwrap_or_default())
    }

    #[getter]
    pub fn selected_index(&self) -> PyResult<usize> {
        self.ensure_alive()?;
        Ok(self.state.borrow().selected)
    }

    pub fn set_value<'py>(slf: Bound<'py, Self>, value: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                let pos = st.options.iter().position(|o| o == value).ok_or_else(|| {
                    MfltkError::General(format!(
                        "SegmentedControl value '{value}' is not present in options."
                    ))
                })?;
                st.selected = pos;
            }
            request_widget_redraw(&this.fltk_widget);
        }
        Ok(slf)
    }

    pub fn select<'py>(slf: Bound<'py, Self>, index: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            {
                let mut st = this.state.borrow_mut();
                if index >= st.options.len() {
                    return Err(MfltkError::Layout(format!(
                        "SegmentedControl index {index} out of range (len = {}).",
                        st.options.len()
                    ))
                    .into());
                }
                st.selected = index;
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
                    "SegmentedControl.on_change expects a callable accepting an Event parameter."
                        .to_string(),
                )
                .into());
            }
            this.state.borrow_mut().on_change = Some(callback.clone().unbind());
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

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(MfltkError::Layout(format!(
                "SegmentedControl width must be > 0, got {width}."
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
                "SegmentedControl height must be > 0, got {height}."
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
        Ok(self.widget_id.clone())
    }
}
