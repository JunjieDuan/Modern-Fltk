use crate::error::{MfltkError, MfltkResult};
use crate::runtime;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use std::cell::RefCell;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::thread;

fn sanitize_app_id(raw: &str) -> MfltkResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(MfltkError::General(
            "AppStorage app_id cannot be empty.".to_string(),
        ));
    }
    let mut out = String::with_capacity(trimmed.len());
    for ch in trimmed.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_') {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    Ok(out)
}

fn default_storage_file_path(app_id: &str) -> MfltkResult<PathBuf> {
    let safe_id = sanitize_app_id(app_id)?;
    #[cfg(target_os = "windows")]
    let base = env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("AppData\\Roaming")))
        .unwrap_or_else(env::temp_dir);

    #[cfg(target_os = "macos")]
    let base = env::var_os("HOME")
        .map(|h| PathBuf::from(h).join("Library/Application Support"))
        .unwrap_or_else(env::temp_dir);

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(env::temp_dir);

    Ok(base.join(safe_id).join("state.json"))
}

struct StorageInner {
    file_path: PathBuf,
    dict: Py<PyDict>,
}

/// Atomic JSON key-value persistence store for remembering window geometry, theme, locale,
/// and arbitrary JSON-serializable application state across launches.
#[pyclass(module = "modernfltk", unsendable)]
#[derive(Clone)]
pub struct AppStorage {
    inner: Rc<RefCell<StorageInner>>,
}

impl AppStorage {
    pub fn write_to_disk(&self, py: Python<'_>) -> MfltkResult<()> {
        let (path, serialized) = {
            let st = self.inner.borrow();
            let json_mod = py
                .import("json")
                .map_err(|e| MfltkError::General(format!("Failed to import json: {e}")))?;
            let kwargs = PyDict::new(py);
            let _ = kwargs.set_item("ensure_ascii", false);
            let _ = kwargs.set_item("indent", 2);
            let dump_str: String = json_mod
                .call_method("dumps", (st.dict.bind(py),), Some(&kwargs))
                .and_then(|v| v.extract::<String>())
                .map_err(|e| {
                    MfltkError::General(format!(
                        "AppStorage contains non-JSON-serializable values: {e}"
                    ))
                })?;
            (st.file_path.clone(), dump_str)
        };

        if let Some(parent_dir) = path.parent() {
            fs::create_dir_all(parent_dir).map_err(|e| {
                MfltkError::General(format!(
                    "Failed to create AppStorage directory '{}': {e}",
                    parent_dir.display()
                ))
            })?;
        }

        let tmp_name = format!(
            ".{}.tmp",
            path.file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("state.json")
        );
        let tmp_path = path.with_file_name(tmp_name);
        fs::write(&tmp_path, serialized.as_bytes()).map_err(|e| {
            MfltkError::General(format!(
                "Failed to write temporary AppStorage file '{}': {e}",
                tmp_path.display()
            ))
        })?;

        if fs::rename(&tmp_path, &path).is_err() {
            let _ = fs::remove_file(&path);
            fs::rename(&tmp_path, &path).map_err(|e| {
                MfltkError::General(format!(
                    "Failed to atomically commit AppStorage file '{}': {e}",
                    path.display()
                ))
            })?;
        }
        Ok(())
    }

    pub fn load_window_geometry(
        &self,
        py: Python<'_>,
        key: &str,
    ) -> Option<(i32, i32, i32, i32, bool)> {
        let st = self.inner.borrow();
        let dict = st.dict.bind(py);
        let entry = dict.get_item(key).ok().flatten()?;
        let sub = entry.downcast::<PyDict>().ok()?;
        let x = sub.get_item("x").ok().flatten()?.extract::<i32>().ok()?;
        let y = sub.get_item("y").ok().flatten()?.extract::<i32>().ok()?;
        let w = sub
            .get_item("width")
            .ok()
            .flatten()?
            .extract::<i32>()
            .ok()?;
        let h = sub
            .get_item("height")
            .ok()
            .flatten()?
            .extract::<i32>()
            .ok()?;
        let maximized = sub
            .get_item("maximized")
            .ok()
            .flatten()
            .and_then(|v| v.extract::<bool>().ok())
            .unwrap_or(false);
        if w >= 120 && h >= 90 {
            Some((x, y, w, h, maximized))
        } else {
            None
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn save_window_geometry(
        &self,
        py: Python<'_>,
        key: &str,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        maximized: bool,
    ) {
        let sub = PyDict::new(py);
        let _ = sub.set_item("x", x);
        let _ = sub.set_item("y", y);
        let _ = sub.set_item("width", width);
        let _ = sub.set_item("height", height);
        let _ = sub.set_item("maximized", maximized);
        {
            let st = self.inner.borrow();
            let _ = st.dict.bind(py).set_item(key, sub);
        }
        let _ = self.write_to_disk(py);
    }

    pub fn read_string_pair(&self, py: Python<'_>, key: &str) -> (Option<String>, Option<String>) {
        let st = self.inner.borrow();
        let dict = st.dict.bind(py);
        let Some(entry) = dict.get_item(key).ok().flatten() else {
            return (None, None);
        };
        let Ok(sub) = entry.downcast::<PyDict>() else {
            return (None, None);
        };
        let theme = sub
            .get_item("theme")
            .ok()
            .flatten()
            .and_then(|v| v.extract::<String>().ok());
        let locale = sub
            .get_item("locale")
            .ok()
            .flatten()
            .and_then(|v| v.extract::<String>().ok());
        (theme, locale)
    }

    pub fn write_preferences(&self, py: Python<'_>, key: &str, theme: &str, locale: &str) {
        let sub = PyDict::new(py);
        let _ = sub.set_item("theme", theme);
        let _ = sub.set_item("locale", locale);
        {
            let st = self.inner.borrow();
            let _ = st.dict.bind(py).set_item(key, sub);
        }
        let _ = self.write_to_disk(py);
    }
}

/// Returns `true` if a window title/grab bar at `(x, y, width)` has at least `64x20` logical pixels
/// inside ANY currently connected display's work area (guarding against unplugged secondary monitors!).
pub fn is_window_grab_area_on_screen(x: i32, y: i32, width: i32) -> bool {
    let count = fltk::app::screen_count().max(1);
    let grab_left = x;
    let grab_right = x + width.max(120);
    let grab_top = y;
    let grab_bottom = y + 40;

    for sn in 0..count {
        let (sx, sy, sw, sh) = fltk::app::screen_work_area(sn);
        if sw <= 0 || sh <= 0 {
            continue;
        }
        let ix = grab_right.min(sx + sw) - grab_left.max(sx);
        let iy = grab_bottom.min(sy + sh) - grab_top.max(sy);
        if ix >= 64 && iy >= 20 {
            return true;
        }
    }
    false
}

#[pymethods]
impl AppStorage {
    #[new]
    #[pyo3(signature = (app_id, custom_path=None))]
    pub fn new(py: Python<'_>, app_id: &str, custom_path: Option<&str>) -> PyResult<Self> {
        let _ = sanitize_app_id(app_id)?;
        let file_path = match custom_path {
            Some(cp) => {
                let p = Path::new(cp);
                if p.as_os_str().is_empty() {
                    return Err(MfltkError::General(
                        "AppStorage custom_path cannot be empty.".to_string(),
                    )
                    .into());
                }
                p.to_path_buf()
            }
            None => default_storage_file_path(app_id)?,
        };

        let loaded_dict: Bound<'_, PyDict> = if file_path.is_file() {
            match fs::read_to_string(&file_path) {
                Ok(raw) => {
                    let clean = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
                    let json_mod = py.import("json")?;
                    match json_mod
                        .call_method1("loads", (clean,))
                        .and_then(|v| v.downcast_into::<PyDict>().map_err(Into::into))
                    {
                        Ok(d) => d,
                        Err(_) => {
                            let bak = file_path.with_extension("json.bak");
                            let _ = fs::copy(&file_path, bak);
                            PyDict::new(py)
                        }
                    }
                }
                Err(_) => PyDict::new(py),
            }
        } else {
            PyDict::new(py)
        };

        Ok(Self {
            inner: Rc::new(RefCell::new(StorageInner {
                file_path,
                dict: loaded_dict.unbind(),
            })),
        })
    }

    #[pyo3(signature = (key, default=None))]
    pub fn get<'py>(
        &self,
        py: Python<'py>,
        key: &str,
        default: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let st = self.inner.borrow();
        match st.dict.bind(py).get_item(key)? {
            Some(val) => Ok(val),
            None => Ok(match default {
                Some(d) => d.clone(),
                None => py.None().into_bound(py),
            }),
        }
    }

    #[pyo3(signature = (key, value, auto_save=true))]
    pub fn set<'py>(
        slf: Bound<'py, Self>,
        py: Python<'py>,
        key: &str,
        value: &Bound<'py, PyAny>,
        auto_save: bool,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            // Validate JSON serializability up-front before mutating in-memory store!
            let json_mod = py.import("json")?;
            let _ = json_mod.call_method1("dumps", (value,)).map_err(|e| {
                MfltkError::General(format!(
                    "AppStorage value for key '{key}' is not JSON-serializable: {e}"
                ))
            })?;
            this.inner.borrow().dict.bind(py).set_item(key, value)?;
            if auto_save {
                this.write_to_disk(py)?;
            }
        }
        Ok(slf)
    }

    #[pyo3(signature = (key, auto_save=true))]
    pub fn delete(&self, py: Python<'_>, key: &str, auto_save: bool) -> PyResult<bool> {
        let existed = {
            let st = self.inner.borrow();
            let d = st.dict.bind(py);
            if d.contains(key)? {
                d.del_item(key)?;
                true
            } else {
                false
            }
        };
        if existed && auto_save {
            self.write_to_disk(py)?;
        }
        Ok(existed)
    }

    pub fn has(&self, py: Python<'_>, key: &str) -> PyResult<bool> {
        self.inner.borrow().dict.bind(py).contains(key)
    }

    pub fn keys(&self, py: Python<'_>) -> PyResult<Vec<String>> {
        self.inner.borrow().dict.bind(py).keys().extract()
    }

    #[pyo3(signature = (auto_save=true))]
    pub fn clear<'py>(
        slf: Bound<'py, Self>,
        py: Python<'py>,
        auto_save: bool,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.inner.borrow().dict.bind(py).clear();
            if auto_save {
                this.write_to_disk(py)?;
            }
        }
        Ok(slf)
    }

    pub fn save(&self, py: Python<'_>) -> PyResult<()> {
        Ok(self.write_to_disk(py)?)
    }

    #[getter]
    pub fn path(&self) -> String {
        self.inner.borrow().file_path.to_string_lossy().into_owned()
    }
}

thread_local! {
    static LAST_NOTIFICATION: RefCell<Option<(String, String, String)>> = const { RefCell::new(None) };
}

/// Cross-platform native desktop OS Notification sender (non-blocking, headless-safe).
#[pyclass(module = "modernfltk", unsendable)]
pub struct Notification;

#[pymethods]
impl Notification {
    /// Sends a desktop notification to the host OS notification center without blocking the GUI thread.
    /// In simulated/headless environments, records the notification cleanly and returns `True`/`False`.
    #[staticmethod]
    #[pyo3(signature = (title, body="", level="info", app_name="ModernFltk", dispatch_os=true))]
    pub fn send(
        title: &str,
        body: &str,
        level: &str,
        app_name: &str,
        dispatch_os: bool,
    ) -> PyResult<bool> {
        let norm_level = match level.trim().to_ascii_lowercase().as_str() {
            "info" | "default" | "success" => "info",
            "warning" | "warn" => "warning",
            "error" | "danger" | "critical" => "error",
            other => {
                return Err(MfltkError::General(format!(
                    "Invalid Notification level '{other}': expected 'info', 'warning', or 'error'."
                ))
                .into());
            }
        };

        LAST_NOTIFICATION.with(|cell| {
            *cell.borrow_mut() = Some((
                title.to_string(),
                body.to_string(),
                norm_level.to_string(),
            ));
        });

        if !dispatch_os || runtime::is_simulating_event() {
            return Ok(true);
        }

        let t_owned = title.to_string();
        let b_owned = body.to_string();
        let a_owned = app_name.to_string();
        let l_owned = norm_level.to_string();

        #[cfg(all(unix, not(target_os = "macos")))]
        if env::var_os("DISPLAY").is_none() && env::var_os("WAYLAND_DISPLAY").is_none() {
            let _ = (t_owned, b_owned, a_owned, l_owned);
            return Ok(false);
        }

        thread::spawn(move || {
            dispatch_platform_notification(&t_owned, &b_owned, &l_owned, &a_owned);
        });
        Ok(true)
    }

    /// Returns `(title, body, level)` of the most recently sent notification on this thread (for testing).
    #[staticmethod]
    pub fn last_sent() -> Option<(String, String, String)> {
        LAST_NOTIFICATION.with(|cell| cell.borrow().clone())
    }
}

#[cfg(target_os = "windows")]
fn dispatch_platform_notification(title: &str, body: &str, _level: &str, app_name: &str) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let esc_t = title.replace('\'', "''");
    let esc_b = body.replace('\'', "''");
    let esc_a = app_name.replace('\'', "''");
    let ps_script = format!(
        "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null; \
         $xml = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02); \
         $nodes = $xml.GetElementsByTagName('text'); \
         $nodes.Item(0).AppendChild($xml.CreateTextNode('{esc_t}')) > $null; \
         $nodes.Item(1).AppendChild($xml.CreateTextNode('{esc_b}')) > $null; \
         $toast = [Windows.UI.Notifications.ToastNotification]::new($xml); \
         [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('{esc_a}').Show($toast)"
    );
    let _ = Command::new("powershell")
        .creation_flags(CREATE_NO_WINDOW)
        .args(["-NoProfile", "-NonInteractive", "-Command", &ps_script])
        .output();
}

#[cfg(target_os = "macos")]
fn dispatch_platform_notification(title: &str, body: &str, _level: &str, app_name: &str) {
    let esc_t = title.replace('\\', "\\\\").replace('"', "\\\"");
    let esc_b = body.replace('\\', "\\\\").replace('"', "\\\"");
    let esc_a = app_name.replace('\\', "\\\\").replace('"', "\\\"");
    let script = format!(
        "display notification \"{esc_b}\" with title \"{esc_a}\" subtitle \"{esc_t}\""
    );
    let _ = Command::new("osascript").args(["-e", &script]).output();
}

#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
fn dispatch_platform_notification(title: &str, body: &str, level: &str, app_name: &str) {
    let urgency = match level {
        "error" => "critical",
        _ => "normal",
    };
    let _ = Command::new("notify-send")
        .args(["-a", app_name, "-u", urgency, title, body])
        .output();
}
