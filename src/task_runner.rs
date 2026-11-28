use crate::error::MfltkError;
use crate::runtime;
use crate::widgets::window::Window;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

fn should_inject_task_context(
    py: Python<'_>,
    func: &Bound<'_, PyAny>,
    pass_context: Option<&Bound<'_, PyAny>>,
) -> PyResult<bool> {
    if let Some(pc) = pass_context {
        if let Ok(flag) = pc.extract::<bool>() {
            return Ok(flag);
        }
        if let Ok(mode) = pc.extract::<String>() {
            match mode.trim().to_ascii_lowercase().as_str() {
                "true" | "yes" | "always" => return Ok(true),
                "false" | "no" | "never" => return Ok(false),
                "auto" => {}
                other => {
                    return Err(MfltkError::General(format!(
                        "Invalid pass_context '{other}': expected bool or 'auto'."
                    ))
                    .into());
                }
            }
        } else {
            return Err(MfltkError::General(
                "Invalid pass_context: expected bool or 'auto'.".to_string(),
            )
            .into());
        }
    }

    // Auto-detect via `inspect.signature(func)` first parameter name / annotation
    let Ok(inspect) = py.import("inspect") else {
        return Ok(false);
    };
    let Ok(sig) = inspect.call_method1("signature", (func,)) else {
        return Ok(false);
    };
    let Ok(params) = sig.getattr("parameters") else {
        return Ok(false);
    };
    let Ok(values) = params.call_method0("values") else {
        return Ok(false);
    };
    let Ok(mut iter) = values.try_iter() else {
        return Ok(false);
    };
    let Some(Ok(first_param)) = iter.next() else {
        return Ok(false);
    };

    if let Ok(name) = first_param.getattr("name").and_then(|n| n.extract::<String>()) {
        let lower = name.to_ascii_lowercase();
        if matches!(lower.as_str(), "ctx" | "context" | "task_ctx" | "task_context") {
            return Ok(true);
        }
    }
    if let Ok(ann) = first_param.getattr("annotation") {
        let ann_str = ann.to_string();
        if ann_str.contains("TaskContext") {
            return Ok(true);
        }
    }
    Ok(false)
}

#[pyclass(module = "modernfltk")]
struct PostedProgressThunk {
    callback: Py<PyAny>,
    window_id: Option<u64>,
    cancelled: Arc<AtomicBool>,
    progress: f64,
    message: String,
}

#[pymethods]
impl PostedProgressThunk {
    fn __call__(&self, py: Python<'_>) -> PyResult<()> {
        if self.cancelled.load(Ordering::SeqCst) {
            return Ok(());
        }
        if let Some(wid) = self.window_id {
            if !runtime::is_window_alive(wid) {
                return Ok(());
            }
        }
        let cb = self.callback.bind(py);
        // Support both `(pct, msg)` and single-arg `(pct,)` progress callbacks seamlessly
        if cb.call1((self.progress, &self.message)).is_err() {
            cb.call1((self.progress,))?;
        }
        Ok(())
    }
}

enum TaskOutcome {
    Done(Py<PyAny>),
    Error(String),
}

#[pyclass(module = "modernfltk")]
struct PostedCompletionThunk {
    window_id: Option<u64>,
    cancelled: Arc<AtomicBool>,
    on_done: Option<Py<PyAny>>,
    on_error: Option<Py<PyAny>>,
    outcome: Option<TaskOutcome>,
}

#[pymethods]
impl PostedCompletionThunk {
    fn __call__(&mut self, py: Python<'_>) -> PyResult<()> {
        if self.cancelled.load(Ordering::SeqCst) {
            return Ok(());
        }
        if let Some(wid) = self.window_id {
            if !runtime::is_window_alive(wid) {
                return Ok(());
            }
        }
        let Some(outcome) = self.outcome.take() else {
            return Ok(());
        };
        match outcome {
            TaskOutcome::Done(result_obj) => {
                if let Some(ref cb) = self.on_done {
                    cb.bind(py).call1((result_obj.bind(py),))?;
                }
            }
            TaskOutcome::Error(err_msg) => {
                if let Some(ref cb) = self.on_error {
                    cb.bind(py).call1((err_msg,))?;
                } else {
                    return Err(MfltkError::Callback(format!(
                        "Unhandled background task error: {err_msg}"
                    ))
                    .into());
                }
            }
        }
        Ok(())
    }
}

/// Thread-safe cooperative context passed into background `App.spawn` workers (holds zero FLTK
/// pointers — only atomic cancellation state and the main-thread `App.post` wake channel).
#[pyclass(module = "modernfltk")]
#[derive(Clone)]
pub struct TaskContext {
    cancelled: Arc<AtomicBool>,
    window_id: Option<u64>,
    on_progress: Option<Arc<Py<PyAny>>>,
}

#[pymethods]
impl TaskContext {
    #[getter]
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    /// Posts a progress update `(progress, message)` safely back to the GUI main thread.
    #[pyo3(signature = (progress, message=""))]
    pub fn report(&self, py: Python<'_>, progress: f64, message: &str) -> PyResult<()> {
        if !progress.is_finite() {
            return Err(
                MfltkError::General("TaskContext.report progress must be finite.".to_string())
                    .into(),
            );
        }
        if self.cancelled.load(Ordering::SeqCst) {
            return Ok(());
        }
        if let Some(ref cb_arc) = self.on_progress {
            let thunk = Py::new(
                py,
                PostedProgressThunk {
                    callback: cb_arc.clone_ref(py),
                    window_id: self.window_id,
                    cancelled: Arc::clone(&self.cancelled),
                    progress,
                    message: message.to_string(),
                },
            )?;
            runtime::post_to_main_thread(thunk.into_any())?;
        }
        Ok(())
    }
}

/// Main-thread handle returned by `App.spawn(...)` to inspect or cooperatively cancel a background task.
#[pyclass(module = "modernfltk", unsendable)]
pub struct TaskHandle {
    running: Arc<AtomicBool>,
    cancelled: Arc<AtomicBool>,
}

#[pymethods]
impl TaskHandle {
    pub fn cancel(&self) -> PyResult<()> {
        runtime::ensure_gui_thread()?;
        self.cancelled.store(true, Ordering::SeqCst);
        Ok(())
    }

    #[getter]
    pub fn is_running(&self) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        Ok(self.running.load(Ordering::SeqCst))
    }

    #[getter]
    pub fn is_cancelled(&self) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        Ok(self.cancelled.load(Ordering::SeqCst))
    }
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_background_task<'py>(
    py: Python<'py>,
    func: &Bound<'py, PyAny>,
    args: &Bound<'py, PyTuple>,
    window: Option<&Window>,
    on_progress: Option<&Bound<'py, PyAny>>,
    on_done: Option<&Bound<'py, PyAny>>,
    on_error: Option<&Bound<'py, PyAny>>,
    pass_context: Option<&Bound<'py, PyAny>>,
    kwargs: Option<&Bound<'py, PyDict>>,
) -> PyResult<TaskHandle> {
    runtime::ensure_gui_thread()?;
    if !func.is_callable() {
        return Err(
            MfltkError::Callback("App.spawn expects a callable worker function.".to_string())
                .into(),
        );
    }
    if let Some(cb) = on_progress {
        if !cb.is_callable() {
            return Err(
                MfltkError::Callback("App.spawn on_progress must be callable.".to_string()).into(),
            );
        }
    }
    if let Some(cb) = on_done {
        if !cb.is_callable() {
            return Err(
                MfltkError::Callback("App.spawn on_done must be callable.".to_string()).into(),
            );
        }
    }
    if let Some(cb) = on_error {
        if !cb.is_callable() {
            return Err(
                MfltkError::Callback("App.spawn on_error must be callable.".to_string()).into(),
            );
        }
    }

    let window_id = match window {
        Some(w) => {
            w.ensure_alive()?;
            Some(w.node.borrow().container_id)
        }
        None => None,
    };

    let inject_ctx = should_inject_task_context(py, func, pass_context)?;
    let cancelled = Arc::new(AtomicBool::new(false));
    let running = Arc::new(AtomicBool::new(true));

    let ctx = TaskContext {
        cancelled: Arc::clone(&cancelled),
        window_id,
        on_progress: on_progress.map(|cb| Arc::new(cb.clone().unbind())),
    };

    let func_py: Py<PyAny> = func.clone().unbind();
    let args_py: Py<PyTuple> = args.clone().unbind();
    let kwargs_py: Option<Py<PyDict>> = kwargs.map(|d| d.clone().unbind());
    let done_py: Option<Py<PyAny>> = on_done.map(|cb| cb.clone().unbind());
    let err_py: Option<Py<PyAny>> = on_error.map(|cb| cb.clone().unbind());

    let running_bg = Arc::clone(&running);
    let cancelled_bg = Arc::clone(&cancelled);

    thread::spawn(move || {
        let outcome = Python::with_gil(|py| -> TaskOutcome {
            let bound_fn = func_py.bind(py);
            let bound_args = args_py.bind(py);
            let bound_kwargs = kwargs_py.as_ref().map(|d| d.bind(py));

            let call_res = if inject_ctx {
                match Py::new(py, ctx) {
                    Ok(py_ctx) => {
                        let mut full_items: Vec<Bound<'_, PyAny>> =
                            Vec::with_capacity(bound_args.len() + 1);
                        full_items.push(py_ctx.into_bound(py).into_any());
                        for item in bound_args.iter() {
                            full_items.push(item);
                        }
                        match PyTuple::new(py, full_items) {
                            Ok(full_tuple) => bound_fn.call(full_tuple, bound_kwargs),
                            Err(e) => Err(e),
                        }
                    }
                    Err(e) => Err(e),
                }
            } else {
                bound_fn.call(bound_args, bound_kwargs)
            };

            match call_res {
                Ok(val) => TaskOutcome::Done(val.unbind()),
                Err(py_err) => TaskOutcome::Error(py_err.to_string()),
            }
        });

        running_bg.store(false, Ordering::SeqCst);
        if cancelled_bg.load(Ordering::SeqCst) {
            return;
        }

        Python::with_gil(|py| {
            if let Ok(thunk) = Py::new(
                py,
                PostedCompletionThunk {
                    window_id,
                    cancelled: cancelled_bg,
                    on_done: done_py,
                    on_error: err_py,
                    outcome: Some(outcome),
                },
            ) {
                let _ = runtime::post_to_main_thread(thunk.into_any());
            }
        });
    });

    Ok(TaskHandle { running, cancelled })
}
