use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::{
    request_widget_redraw, set_constraints_visible, set_widget_tooltip, ChildElement,
    ContainerFrame, LayoutConstraints,
};
use fltk::draw;
use fltk::enums::{Align, Font, FrameType};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

struct StatusBarState {
    text: String,
    right_text: String,
}

/// Sleek 28px bottom StatusBar displaying primary status on the left and metadata on the right.
#[pyclass(module = "modernfltk", unsendable)]
pub struct StatusBar {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<StatusBarState>>,
    i18n_left_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_right_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_hook: Cell<bool>,
}

impl StatusBar {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "StatusBar '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl StatusBar {
    #[new]
    #[pyo3(signature = (text="Ready", right_text=""))]
    pub fn new(text: &str, right_text: &str) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("status-bar")?;
        let lifecycle = parent.lifecycle();

        let iw = 320;
        let ih = 28;
        let mut fltk_widget = fltk::widget::Widget::default().with_size(iw, ih);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(StatusBarState {
            text: text.to_string(),
            right_text: right_text.to_string(),
        }));

        let state_for_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let palette = runtime::current_theme_unchecked();
            let (left_txt, right_txt) = {
                let st = state_for_draw.borrow();
                (st.text.clone(), st.right_text.clone())
            };
            draw::draw_rect_fill(w.x(), w.y(), w.w(), w.h(), palette.muted.to_fltk());
            draw::draw_rect_fill(w.x(), w.y(), w.w(), 1, palette.border.to_fltk());

            primitives::draw_label_text(
                &left_txt,
                w.x() + 12,
                w.y(),
                (w.w() - 24).max(0),
                w.h(),
                Font::Helvetica,
                12,
                palette.muted_foreground,
                Align::Left | Align::Inside | Align::Clip,
            );
            if !right_txt.is_empty() {
                primitives::draw_label_text(
                    &right_txt,
                    w.x() + 12,
                    w.y(),
                    (w.w() - 24).max(0),
                    w.h(),
                    Font::Helvetica,
                    12,
                    palette.muted_foreground,
                    Align::Right | Align::Inside | Align::Clip,
                );
            }
        });

        let mut c = LayoutConstraints::new(iw, ih, false, true);
        c.explicit_height = Some(ih);
        let constraints = Rc::new(RefCell::new(c));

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
            i18n_left_slot: Rc::new(RefCell::new(None)),
            i18n_right_slot: Rc::new(RefCell::new(None)),
            i18n_hook: Cell::new(false),
        })
    }

    #[getter]
    pub fn text(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.state.borrow().text.clone())
    }

    pub fn set_text<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_left_slot.borrow_mut() = None;
            this.state.borrow_mut().text = text.to_string();
            this.fltk_widget.clone().redraw();
        }
        Ok(slf)
    }

    pub fn set_right_text<'py>(
        slf: Bound<'py, Self>,
        right_text: &str,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_right_slot.borrow_mut() = None;
            this.state.borrow_mut().right_text = right_text.to_string();
            this.fltk_widget.clone().redraw();
        }
        Ok(slf)
    }

    #[pyo3(signature = (left_key, right_key=None, **kwargs))]
    pub fn i18n<'py>(
        slf: Bound<'py, Self>,
        left_key: &str,
        right_key: Option<&str>,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let params = crate::i18n::extract_i18n_kwargs(kwargs);
        let l_bind = crate::i18n::I18nBinding::new(left_key, params.clone());
        let r_bind = right_key.map(|rk| crate::i18n::I18nBinding::new(rk, params));
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let init_l = l_bind.resolve();
            let init_r = r_bind.as_ref().map(crate::i18n::I18nBinding::resolve);
            *this.i18n_left_slot.borrow_mut() = Some(l_bind);
            *this.i18n_right_slot.borrow_mut() = r_bind;
            {
                let mut st = this.state.borrow_mut();
                st.text = init_l;
                if let Some(r) = init_r {
                    st.right_text = r;
                }
            }
            request_widget_redraw(&this.fltk_widget);

            if !this.i18n_hook.replace(true) {
                let l_slot = Rc::clone(&this.i18n_left_slot);
                let r_slot = Rc::clone(&this.i18n_right_slot);
                let st_rc = Rc::clone(&this.state);
                let w_clone = this.fltk_widget.clone();
                runtime::register_window_locale_hook(this.lifecycle.window_id, move |_loc| {
                    let next_l = l_slot.borrow().as_ref().map(crate::i18n::I18nBinding::resolve);
                    let next_r = r_slot.borrow().as_ref().map(crate::i18n::I18nBinding::resolve);
                    {
                        let mut st = st_rc.borrow_mut();
                        if let Some(l) = next_l {
                            st.text = l;
                        }
                        if let Some(r) = next_r {
                            st.right_text = r;
                        }
                    }
                    request_widget_redraw(&w_clone);
                })?;
            }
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

/// Non-blocking stacked floating Toast notification queue rendered inside an open `Window`.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Toast;

#[pymethods]
impl Toast {
    #[staticmethod]
    #[pyo3(signature = (window, message, variant="default", duration_ms=2500))]
    pub fn show(
        window: &crate::widgets::window::Window,
        message: &str,
        variant: &str,
        duration_ms: u64,
    ) -> PyResult<()> {
        let accent_kind = match variant.trim() {
            "default" | "info" => 0u8,
            "success" => 1u8,
            "warning" => 2u8,
            "danger" | "error" => 3u8,
            other => {
                return Err(MfltkError::General(format!(
                    "Invalid Toast variant '{other}': expected 'default', 'info', 'success', 'warning', or 'danger'."
                ))
                .into());
            }
        };
        window.show_toast_overlay(message, accent_kind, duration_ms)?;
        Ok(())
    }

    #[staticmethod]
    pub fn clear(window: &crate::widgets::window::Window) -> PyResult<()> {
        window.clear_toasts()?;
        Ok(())
    }

    #[staticmethod]
    pub fn active_count(window: &crate::widgets::window::Window) -> PyResult<usize> {
        Ok(window.active_toast_count()?)
    }

    #[staticmethod]
    pub fn set_max_visible(window: &crate::widgets::window::Window, count: usize) -> PyResult<()> {
        window.set_toast_max_visible(count)?;
        Ok(())
    }
}

/// Controller for ModernFltk's rounded 4x4 MSAA theme-aware floating Tooltip bubble.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Tooltip;

#[pymethods]
impl Tooltip {
    #[staticmethod]
    #[pyo3(signature = (enabled=true))]
    pub fn enable(enabled: bool) -> PyResult<()> {
        runtime::ensure_gui_thread()?;
        crate::widgets::window::set_global_tooltip_enabled(enabled);
        Ok(())
    }

    #[staticmethod]
    pub fn is_enabled() -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        Ok(crate::widgets::window::is_global_tooltip_enabled())
    }

    #[staticmethod]
    pub fn set_delay(delay_ms: u64) -> PyResult<()> {
        runtime::ensure_gui_thread()?;
        crate::widgets::window::set_global_tooltip_delay_ms(delay_ms);
        Ok(())
    }

    #[staticmethod]
    pub fn delay_ms() -> PyResult<u64> {
        runtime::ensure_gui_thread()?;
        Ok(crate::widgets::window::global_tooltip_delay_ms())
    }

    #[staticmethod]
    pub fn show(
        window: &crate::widgets::window::Window,
        x: i32,
        y: i32,
        text: &str,
    ) -> PyResult<()> {
        window.show_tooltip_manual(x, y, text)?;
        Ok(())
    }

    #[staticmethod]
    pub fn hide(window: &crate::widgets::window::Window) -> PyResult<()> {
        window.hide_tooltip_manual()?;
        Ok(())
    }

    #[staticmethod]
    pub fn active_text(window: &crate::widgets::window::Window) -> PyResult<Option<String>> {
        Ok(window.active_tooltip_text()?)
    }
}
