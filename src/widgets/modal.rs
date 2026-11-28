use crate::error::MfltkError;
use crate::runtime;
use crate::widgets::window::{Window, WindowClosePolicy, WindowNode};
use crate::widgets::ContainerFrame;
use fltk::prelude::*;
use pyo3::prelude::*;
use std::rc::Rc;

/// Custom-layout Modal child dialog window blocking interaction with background windows until closed.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Modal {
    inner: Window,
}

#[pymethods]
impl Modal {
    #[new]
    #[pyo3(signature = (title="Dialog", width=420, height=260, resizable=false, frameless=false, corner_radius=None))]
    pub fn new(
        title: &str,
        width: i32,
        height: i32,
        resizable: bool,
        frameless: bool,
        corner_radius: Option<i32>,
    ) -> PyResult<Self> {
        let inner = Window::create_internal(
            title,
            width,
            height,
            resizable,
            frameless,
            corner_radius,
            true,
            true,
            WindowClosePolicy::Destroy,
            "modal",
        )?;
        Ok(Self { inner })
    }

    fn __enter__<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.inner.ensure_alive()?;
            if !runtime::container_stack_is_empty()? {
                return Err(MfltkError::Layout(
                    "Modal context cannot be nested inside another active container context."
                        .to_string(),
                )
                .into());
            }
            let mut node = this.inner.node.borrow_mut();
            if node.entered {
                return Err(MfltkError::Layout(
                    "Modal context has already been entered and cannot be entered again."
                        .to_string(),
                )
                .into());
            }
            node.entered = true;
            node.active_in_context = true;
        }
        let node_rc = Rc::clone(&slf.borrow().inner.node);
        runtime::push_container(ContainerFrame::Window(node_rc))?;
        Ok(slf)
    }

    #[pyo3(signature = (exc_type=None, _exc_value=None, _traceback=None))]
    fn __exit__(
        &self,
        exc_type: Option<&Bound<'_, PyAny>>,
        _exc_value: Option<&Bound<'_, PyAny>>,
        _traceback: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        let container_id = {
            let mut node = self.inner.node.borrow_mut();
            node.active_in_context = false;
            node.container_id
        };
        let pop_res = runtime::pop_expected_container(container_id);
        if exc_type.is_some() {
            let _ = runtime::request_close_window(container_id);
            pop_res?;
            return Ok(false);
        }
        pop_res?;

        WindowNode::relayout(&self.inner.node);
        let mut maybe_show = {
            let b = self.inner.node.borrow();
            if !b.lifecycle.is_closed() && !b.fltk_window.was_deleted() {
                Some(b.fltk_window.clone())
            } else {
                None
            }
        };
        if let Some(ref mut win) = maybe_show {
            win.show();
        }
        WindowNode::relayout(&self.inner.node);
        Ok(false)
    }

    pub fn title<'py>(slf: Bound<'py, Self>, value: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.inner.ensure_alive()?;
            let mut win = {
                let mut b = this.inner.node.borrow_mut();
                *b.title_i18n_slot.borrow_mut() = None;
                b.title_text = value.to_string();
                b.fltk_window.clone()
            };
            win.set_label(value);
            win.redraw();
        }
        Ok(slf)
    }

    pub fn set_title<'py>(slf: Bound<'py, Self>, value: &str) -> PyResult<Bound<'py, Self>> {
        Self::title(slf, value)
    }

    #[pyo3(signature = (key, **kwargs))]
    pub fn i18n_title<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let binding = crate::i18n::I18nBinding::new(key, crate::i18n::extract_i18n_kwargs(kwargs));
        {
            let this = slf.borrow();
            this.inner.ensure_alive()?;
            let (win_id, slot, already_hooked) = {
                let b = this.inner.node.borrow();
                (
                    b.container_id,
                    Rc::clone(&b.title_i18n_slot),
                    b.title_i18n_hook.replace(true),
                )
            };
            let initial = binding.resolve();
            *slot.borrow_mut() = Some(binding);
            {
                let mut win = {
                    let mut b = this.inner.node.borrow_mut();
                    b.title_text = initial.clone();
                    b.fltk_window.clone()
                };
                win.set_label(&initial);
                win.redraw();
            }
            if !already_hooked {
                let weak_node = Rc::downgrade(&this.inner.node);
                let slot_rc = Rc::clone(&slot);
                runtime::register_window_locale_hook(win_id, move |_loc| {
                    let Some(txt) = slot_rc.borrow().as_ref().map(crate::i18n::I18nBinding::resolve)
                    else {
                        return;
                    };
                    if let Some(strong) = weak_node.upgrade() {
                        let mut maybe_win = {
                            let Ok(mut b) = strong.try_borrow_mut() else {
                                return;
                            };
                            if b.lifecycle.is_closed() || b.fltk_window.was_deleted() {
                                None
                            } else {
                                b.title_text = txt.clone();
                                Some(b.fltk_window.clone())
                            }
                        };
                        if let Some(ref mut w) = maybe_win {
                            w.set_label(&txt);
                            w.redraw();
                        }
                    }
                })?;
            }
        }
        Ok(slf)
    }

    pub fn close(&self) -> PyResult<bool> {
        self.inner.close()
    }

    pub fn corner_radius<'py>(
        slf: Bound<'py, Self>,
        radius: i32,
    ) -> PyResult<Bound<'py, Self>> {
        if radius < 0 {
            return Err(MfltkError::Layout(format!(
                "Modal corner_radius must be >= 0, got {radius}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.inner.ensure_alive()?;
            this.inner.node.borrow_mut().corner_radius = Some(radius);
            WindowNode::sync_platform_taskbar_style(&this.inner.node);
        }
        Ok(slf)
    }

    pub fn force_close(&self) -> PyResult<()> {
        self.inner.force_close()
    }

    pub fn on_close<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.inner.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "Modal.on_close expects a callable accepting an Event parameter.".to_string(),
                )
                .into());
            }
            this.inner.node.borrow_mut().on_close = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    #[getter]
    pub fn is_closed(&self) -> PyResult<bool> {
        self.inner.is_closed()
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.inner.bounds()
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.inner.id()
    }
}
