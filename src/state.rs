use crate::error::{MfltkError, MfltkResult};
use crate::runtime;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

struct Subscriber {
    id: u64,
    callback: Py<PyAny>,
}

struct StateInner {
    value: Py<PyAny>,
    next_sub_id: u64,
    subscribers: Vec<Subscriber>,
}

/// Lightweight main-thread reactive signal container `State(initial_value)`.
///
/// Calling `.set(new_value)` or `.update(fn)` updates the held Python value and synchronously
/// notifies all subscribed callbacks on the GUI main thread without introducing virtual DOM overhead.
#[pyclass(module = "modernfltk", unsendable)]
pub struct State {
    inner: Rc<RefCell<StateInner>>,
}

impl State {
    fn notify_subscribers(&self, py: Python<'_>) {
        let (val_clone, callbacks): (Py<PyAny>, Vec<Py<PyAny>>) = {
            let st = self.inner.borrow();
            (
                st.value.clone_ref(py),
                st.subscribers
                    .iter()
                    .map(|s| s.callback.clone_ref(py))
                    .collect(),
            )
        };
        for cb in callbacks {
            if let Err(py_err) = cb.bind(py).call1((val_clone.bind(py),)) {
                py_err.print(py);
            }
        }
    }
}

#[pymethods]
impl State {
    #[new]
    pub fn new(initial: &Bound<'_, PyAny>) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        Ok(Self {
            inner: Rc::new(RefCell::new(StateInner {
                value: initial.clone().unbind(),
                next_sub_id: 1,
                subscribers: Vec::new(),
            })),
        })
    }

    #[getter]
    pub fn value<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        runtime::ensure_gui_thread()?;
        Ok(self.inner.borrow().value.bind(py).clone())
    }

    pub fn get<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.value(py)
    }

    pub fn set<'py>(
        slf: Bound<'py, Self>,
        py: Python<'py>,
        new_value: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        runtime::ensure_gui_thread()?;
        {
            let this = slf.borrow();
            this.inner.borrow_mut().value = new_value.clone().unbind();
            this.notify_subscribers(py);
        }
        Ok(slf)
    }

    pub fn update<'py>(
        slf: Bound<'py, Self>,
        py: Python<'py>,
        updater: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        runtime::ensure_gui_thread()?;
        if !updater.is_callable() {
            return Err(MfltkError::Callback(
                "State.update expects a callable taking the current value and returning the next value."
                    .to_string(),
            )
            .into());
        }
        let next_val = {
            let this = slf.borrow();
            let cur = this.inner.borrow().value.clone_ref(py);
            updater.call1((cur.bind(py),))?
        };
        Self::set(slf, py, &next_val)
    }

    /// Registers a listener `callback(new_value)` and returns a subscription ID that can be passed to `unsubscribe`.
    #[pyo3(signature = (callback, immediate=false))]
    pub fn subscribe(
        &self,
        py: Python<'_>,
        callback: &Bound<'_, PyAny>,
        immediate: bool,
    ) -> PyResult<u64> {
        runtime::ensure_gui_thread()?;
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "State.subscribe expects a callable taking one value parameter.".to_string(),
            )
            .into());
        }
        let (sub_id, cur_val) = {
            let mut st = self.inner.borrow_mut();
            let id = st.next_sub_id;
            st.next_sub_id += 1;
            st.subscribers.push(Subscriber {
                id,
                callback: callback.clone().unbind(),
            });
            (id, st.value.clone_ref(py))
        };
        if immediate {
            callback.call1((cur_val.bind(py),))?;
        }
        Ok(sub_id)
    }

    pub fn unsubscribe(&self, subscription_id: u64) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        let mut st = self.inner.borrow_mut();
        let before = st.subscribers.len();
        st.subscribers.retain(|s| s.id != subscription_id);
        Ok(st.subscribers.len() < before)
    }

    pub fn clear_subscribers(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        self.inner.borrow_mut().subscribers.clear();
        Ok(())
    }

    fn __repr__(&self, py: Python<'_>) -> String {
        let val_repr = self
            .inner
            .borrow()
            .value
            .bind(py)
            .repr()
            .map(|s| s.to_string())
            .unwrap_or_else(|_| "<value>".to_string());
        format!("State({val_repr})")
    }
}
