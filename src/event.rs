use pyo3::prelude::*;
use pyo3::types::PyList;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone)]
pub enum EventPayload {
    None,
    Text(String),
    Bool(bool),
    Float(f64),
    FloatPair(f64, f64),
    Int(i64),
    Row(Vec<String>),
}

/// Unified event object passed to all ModernFltk Python event callbacks.
#[pyclass(module = "modernfltk", unsendable)]
#[derive(Debug, Clone)]
pub struct Event {
    #[pyo3(get)]
    pub widget_id: String,
    #[pyo3(get)]
    pub event_type: String,
    #[pyo3(get)]
    pub timestamp: f64,
    #[pyo3(get)]
    pub mouse_x: Option<i32>,
    #[pyo3(get)]
    pub mouse_y: Option<i32>,
    #[pyo3(get)]
    pub checked: Option<bool>,
    #[pyo3(get)]
    pub index: Option<usize>,
    #[pyo3(get)]
    pub column: Option<usize>,
    #[pyo3(get)]
    pub row: Option<Vec<String>>,
    pub payload: EventPayload,
}

impl Event {
    pub fn new(
        widget_id: impl Into<String>,
        event_type: impl Into<String>,
        mouse_x: Option<i32>,
        mouse_y: Option<i32>,
    ) -> Self {
        Self {
            widget_id: widget_id.into(),
            event_type: event_type.into(),
            timestamp: now_timestamp(),
            mouse_x,
            mouse_y,
            checked: None,
            index: None,
            column: None,
            row: None,
            payload: EventPayload::None,
        }
    }

    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.payload = EventPayload::Text(text.into());
        self
    }

    pub fn with_bool(mut self, flag: bool) -> Self {
        self.checked = Some(flag);
        self.payload = EventPayload::Bool(flag);
        self
    }

    pub fn with_float(mut self, val: f64) -> Self {
        self.payload = EventPayload::Float(val);
        self
    }

    pub fn with_float_pair(mut self, low: f64, high: f64) -> Self {
        self.payload = EventPayload::FloatPair(low, high);
        self
    }

    pub fn with_int(mut self, val: i64) -> Self {
        self.payload = EventPayload::Int(val);
        self
    }

    pub fn with_row(mut self, row: Vec<String>) -> Self {
        self.row = Some(row.clone());
        self.payload = EventPayload::Row(row);
        self
    }

    pub fn with_row_context(mut self, row: Vec<String>) -> Self {
        self.row = Some(row);
        self
    }

    pub fn with_index(mut self, index: Option<usize>) -> Self {
        self.index = index;
        self
    }

    pub fn with_column(mut self, column: Option<usize>) -> Self {
        self.column = column;
        self
    }
}

fn now_timestamp() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

#[pymethods]
impl Event {
    #[getter]
    pub fn value<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        match &self.payload {
            EventPayload::None => Ok(py.None().into_bound(py)),
            EventPayload::Text(s) => Ok(s.into_pyobject(py)?.into_any()),
            EventPayload::Bool(b) => Ok((*b).into_pyobject(py)?.to_owned().into_any()),
            EventPayload::Float(v) => Ok((*v).into_pyobject(py)?.into_any()),
            EventPayload::FloatPair(a, b) => Ok((*a, *b).into_pyobject(py)?.into_any()),
            EventPayload::Int(i) => Ok((*i).into_pyobject(py)?.into_any()),
            EventPayload::Row(items) => {
                let list = PyList::new(py, items)?;
                Ok(list.into_any())
            }
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "Event(widget_id={:?}, event_type={:?}, timestamp={:.6}, mouse_x={:?}, mouse_y={:?}, checked={:?}, index={:?})",
            self.widget_id,
            self.event_type,
            self.timestamp,
            self.mouse_x,
            self.mouse_y,
            self.checked,
            self.index,
        )
    }
}
