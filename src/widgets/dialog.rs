use crate::error::{MfltkError, MfltkResult};
use crate::runtime;
use fltk::dialog::{self, FileDialogType, NativeFileChooser};
use pyo3::prelude::*;
use std::path::Path;

pub(crate) fn run_native_file_dialog(
    kind: FileDialogType,
    title: &str,
    filter: Option<&str>,
    directory: Option<&str>,
) -> MfltkResult<Option<String>> {
    runtime::ensure_gui_thread()?;
    let mut chooser = NativeFileChooser::new(kind);
    chooser.set_title(title);
    if let Some(f) = filter {
        chooser.set_filter(f);
    }
    if let Some(dir) = directory {
        chooser
            .set_directory(&Path::new(dir))
            .map_err(|e| MfltkError::General(format!("Invalid dialog directory '{dir}': {e}")))?;
    }
    chooser.show();
    let chosen = chooser.filename();
    if chosen.as_os_str().is_empty() {
        Ok(None)
    } else {
        Ok(Some(chosen.to_string_lossy().into_owned()))
    }
}

/// Native OS / FLTK modal dialogs guarded by the ModernFltk main-thread rule.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Dialog;

#[pymethods]
impl Dialog {
    #[staticmethod]
    #[pyo3(signature = (message, title="Information"))]
    pub fn info(message: &str, title: &str) -> PyResult<()> {
        runtime::ensure_gui_thread()?;
        dialog::message_title(title);
        dialog::message_default(message);
        Ok(())
    }

    #[staticmethod]
    #[pyo3(signature = (message, title="Alert"))]
    pub fn alert(message: &str, title: &str) -> PyResult<()> {
        runtime::ensure_gui_thread()?;
        dialog::message_title(title);
        dialog::alert_default(message);
        Ok(())
    }

    #[staticmethod]
    #[pyo3(signature = (message, title="Confirm", confirm_label=None, cancel_label=None))]
    pub fn confirm(
        message: &str,
        title: &str,
        confirm_label: Option<&str>,
        cancel_label: Option<&str>,
    ) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        dialog::message_title(title);
        let ok_lbl = confirm_label
            .map(str::to_string)
            .unwrap_or_else(|| crate::i18n::translate_key("@mfltk.dialog.confirm"));
        let cancel_lbl = cancel_label
            .map(str::to_string)
            .unwrap_or_else(|| crate::i18n::translate_key("@mfltk.dialog.cancel"));
        let choice = dialog::choice2_default(message, &cancel_lbl, &ok_lbl, "");
        Ok(choice == Some(1))
    }

    #[staticmethod]
    #[pyo3(signature = (title="Open File", filter=None, directory=None))]
    pub fn open_file(
        title: &str,
        filter: Option<&str>,
        directory: Option<&str>,
    ) -> PyResult<Option<String>> {
        Ok(run_native_file_dialog(
            FileDialogType::BrowseFile,
            title,
            filter,
            directory,
        )?)
    }

    #[staticmethod]
    #[pyo3(signature = (title="Save File", filter=None, directory=None))]
    pub fn save_file(
        title: &str,
        filter: Option<&str>,
        directory: Option<&str>,
    ) -> PyResult<Option<String>> {
        Ok(run_native_file_dialog(
            FileDialogType::BrowseSaveFile,
            title,
            filter,
            directory,
        )?)
    }

    #[staticmethod]
    #[pyo3(signature = (title="Choose Folder", directory=None))]
    pub fn choose_folder(title: &str, directory: Option<&str>) -> PyResult<Option<String>> {
        Ok(run_native_file_dialog(
            FileDialogType::BrowseDir,
            title,
            None,
            directory,
        )?)
    }
}
