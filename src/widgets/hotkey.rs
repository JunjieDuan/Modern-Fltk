use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime;
use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use pyo3::prelude::*;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::{Mutex, Once};

static HOTKEY_HANDLER_INIT: Once = Once::new();
static HOTKEY_EVENTS: Mutex<VecDeque<u32>> = Mutex::new(VecDeque::new());

fn ensure_hotkey_global_handler() {
    HOTKEY_HANDLER_INIT.call_once(|| {
        GlobalHotKeyEvent::set_event_handler(Some(|ev: GlobalHotKeyEvent| {
            if ev.state == HotKeyState::Pressed {
                match HOTKEY_EVENTS.lock() {
                    Ok(mut q) => q.push_back(ev.id),
                    Err(p) => p.into_inner().push_back(ev.id),
                }
                fltk::app::awake();
            }
        }));
    });
}

struct HotkeyEntry {
    widget_id: String,
    accelerator: String,
    hotkey: HotKey,
    callback: Option<Py<PyAny>>,
    registered: bool,
}

struct ThreadHotkeyRegistry {
    manager: Option<GlobalHotKeyManager>,
    entries: Vec<Rc<RefCell<HotkeyEntry>>>,
}

thread_local! {
    static HOTKEY_REGISTRY: RefCell<ThreadHotkeyRegistry> = const {
        RefCell::new(ThreadHotkeyRegistry {
            manager: None,
            entries: Vec::new(),
        })
    };
}

pub fn has_active_hotkeys() -> bool {
    HOTKEY_REGISTRY.with(|cell| cell.borrow().entries.iter().any(|e| e.borrow().registered))
}

pub fn unregister_all_hotkeys() {
    HOTKEY_REGISTRY.with(|cell| {
        let mut reg = cell.borrow_mut();
        let taken = std::mem::take(&mut reg.entries);
        for entry_rc in taken {
            if let Ok(mut e) = entry_rc.try_borrow_mut() {
                if e.registered {
                    if let Some(ref mgr) = reg.manager {
                        let _ = mgr.unregister(e.hotkey);
                    }
                    e.registered = false;
                }
                e.callback = None;
            }
        }
    });
}

pub fn drain_hotkey_events() {
    loop {
        let next_id = match HOTKEY_EVENTS.lock() {
            Ok(mut q) => q.pop_front(),
            Err(p) => p.into_inner().pop_front(),
        };
        let Some(hk_id) = next_id else {
            break;
        };

        let dispatch_info = HOTKEY_REGISTRY.with(|cell| {
            let reg = cell.borrow();
            for entry_rc in &reg.entries {
                let e = entry_rc.borrow();
                if e.registered && e.hotkey.id() == hk_id {
                    return Python::with_gil(|py| {
                        e.callback.as_ref().map(|cb| {
                            (
                                cb.clone_ref(py),
                                e.widget_id.clone(),
                                e.accelerator.clone(),
                            )
                        })
                    });
                }
            }
            None
        });

        if let Some((cb, wid, accel)) = dispatch_info {
            let ev = Event::new(wid, "hotkey", None, None).with_text(accel);
            runtime::dispatch_event(&cb, ev);
        }
    }
}

/// Cross-platform OS-wide global keyboard shortcut (`Ctrl+Alt+M`, `Shift+Alt+Space`, etc.)
/// dispatching callbacks safely on the GUI main thread even while windows are hidden in `SystemTray`.
/// Note: Supported on Windows, macOS, and Linux X11; Wayland compositors isolate global key grabs.
#[pyclass(module = "modernfltk", unsendable)]
pub struct GlobalHotkey {
    entry: Rc<RefCell<HotkeyEntry>>,
}

impl GlobalHotkey {
    fn ensure_registered(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        let e = self.entry.borrow();
        if !e.registered {
            return Err(MfltkError::Lifecycle(format!(
                "GlobalHotkey '{}' ('{}') has already been unregistered.",
                e.widget_id, e.accelerator
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl GlobalHotkey {
    #[new]
    pub fn new(accelerator: &str, callback: &Bound<'_, PyAny>) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "GlobalHotkey expects a callable accepting an Event parameter.".to_string(),
            )
            .into());
        }
        let trimmed = accelerator.trim();
        if trimmed.is_empty() {
            return Err(
                MfltkError::General("GlobalHotkey accelerator cannot be empty.".to_string()).into(),
            );
        }

        let parsed: HotKey = trimmed.parse().map_err(|err| {
            MfltkError::General(format!(
                "Invalid GlobalHotkey accelerator '{trimmed}': {err}"
            ))
        })?;

        ensure_hotkey_global_handler();
        let (_id, widget_id) = runtime::next_entity_id("hotkey")?;

        let entry_rc = HOTKEY_REGISTRY.with(|cell| -> MfltkResult<Rc<RefCell<HotkeyEntry>>> {
            let mut reg = cell.borrow_mut();
            if reg.manager.is_none() {
                let mgr = GlobalHotKeyManager::new().map_err(|err| {
                    MfltkError::General(format!(
                        "Failed to initialize OS GlobalHotKeyManager (note: Linux Wayland restricts global key grabs): {err}"
                    ))
                })?;
                reg.manager = Some(mgr);
            }
            if let Some(ref mgr) = reg.manager {
                mgr.register(parsed).map_err(|err| {
                    MfltkError::General(format!(
                        "Failed to register global hotkey '{trimmed}' (may already be in use by another app): {err}"
                    ))
                })?;
            }

            let entry = Rc::new(RefCell::new(HotkeyEntry {
                widget_id,
                accelerator: trimmed.to_string(),
                hotkey: parsed,
                callback: Some(callback.clone().unbind()),
                registered: true,
            }));
            reg.entries.push(Rc::clone(&entry));
            Ok(entry)
        })?;

        Ok(Self { entry: entry_rc })
    }

    pub fn unregister(&self) -> PyResult<()> {
        runtime::ensure_gui_thread()?;
        let maybe_hk = {
            let mut e = self.entry.borrow_mut();
            e.callback = None;
            if e.registered {
                e.registered = false;
                Some(e.hotkey)
            } else {
                None
            }
        };
        if let Some(hk) = maybe_hk {
            HOTKEY_REGISTRY.with(|cell| {
                let mut reg = cell.borrow_mut();
                if let Some(ref mgr) = reg.manager {
                    let _ = mgr.unregister(hk);
                }
                reg.entries.retain(|rc| rc.borrow().registered);
            });
            fltk::app::awake();
        }
        Ok(())
    }

    /// Deterministically triggers this `GlobalHotkey`'s callback on the GUI thread for automated testing.
    pub fn simulate_trigger(&self) -> PyResult<bool> {
        self.ensure_registered()?;
        let extracted = Python::with_gil(|py| {
            let e = self.entry.borrow();
            e.callback.as_ref().map(|cb| {
                (
                    cb.clone_ref(py),
                    e.widget_id.clone(),
                    e.accelerator.clone(),
                )
            })
        });
        if let Some((cb, wid, accel)) = extracted {
            let ev = Event::new(wid, "hotkey", None, None).with_text(accel);
            runtime::dispatch_event(&cb, ev);
            return Ok(true);
        }
        Ok(false)
    }

    #[getter]
    pub fn accelerator(&self) -> PyResult<String> {
        runtime::ensure_gui_thread()?;
        Ok(self.entry.borrow().accelerator.clone())
    }

    #[getter]
    pub fn is_registered(&self) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        Ok(self.entry.borrow().registered)
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_registered()?;
        Ok(self.entry.borrow().widget_id.clone())
    }
}
