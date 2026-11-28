use pyo3::create_exception;
use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use std::fmt;

create_exception!(
    modernfltk,
    ModernFltkError,
    PyException,
    "Base exception for all ModernFltk errors."
);
create_exception!(
    modernfltk,
    ModernFltkThreadError,
    ModernFltkError,
    "Raised when GUI operations are executed outside the thread that created App."
);
create_exception!(
    modernfltk,
    ModernFltkLifecycleError,
    ModernFltkError,
    "Raised when operating on uninitialized App, repeated App runs, or destroyed Windows/Widgets."
);
create_exception!(
    modernfltk,
    ModernFltkLayoutError,
    ModernFltkError,
    "Raised when container contexts, nesting, or layout constraints are invalid."
);
create_exception!(
    modernfltk,
    ModernFltkCallbackError,
    ModernFltkError,
    "Raised when registering or executing invalid widget callbacks."
);

#[derive(Debug, Clone)]
pub enum MfltkError {
    General(String),
    Thread(String),
    Lifecycle(String),
    Layout(String),
    Callback(String),
}

pub type MfltkResult<T> = Result<T, MfltkError>;

impl fmt::Display for MfltkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::General(msg)
            | Self::Thread(msg)
            | Self::Lifecycle(msg)
            | Self::Layout(msg)
            | Self::Callback(msg) => f.write_str(msg),
        }
    }
}

impl std::error::Error for MfltkError {}

impl From<MfltkError> for PyErr {
    fn from(err: MfltkError) -> Self {
        match err {
            MfltkError::General(msg) => ModernFltkError::new_err(msg),
            MfltkError::Thread(msg) => ModernFltkThreadError::new_err(msg),
            MfltkError::Lifecycle(msg) => ModernFltkLifecycleError::new_err(msg),
            MfltkError::Layout(msg) => ModernFltkLayoutError::new_err(msg),
            MfltkError::Callback(msg) => ModernFltkCallbackError::new_err(msg),
        }
    }
}

pub fn register_exceptions(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    m.add("ModernFltkError", py.get_type::<ModernFltkError>())?;
    m.add(
        "ModernFltkThreadError",
        py.get_type::<ModernFltkThreadError>(),
    )?;
    m.add(
        "ModernFltkLifecycleError",
        py.get_type::<ModernFltkLifecycleError>(),
    )?;
    m.add(
        "ModernFltkLayoutError",
        py.get_type::<ModernFltkLayoutError>(),
    )?;
    m.add(
        "ModernFltkCallbackError",
        py.get_type::<ModernFltkCallbackError>(),
    )?;
    Ok(())
}
