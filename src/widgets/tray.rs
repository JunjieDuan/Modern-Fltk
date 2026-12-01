use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime;
use crate::theme::RgbColor;
use crate::widgets::image::load_rgba_icon_bytes;
use crate::widgets::window::{Window, WindowNode};
use pyo3::prelude::*;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::{Rc, Weak};
use std::sync::{Mutex, Once};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{
    Icon as NativeTrayIcon, MouseButton as TrayMouseButton, MouseButtonState, TrayIcon,
    TrayIconBuilder, TrayIconEvent, TrayIconId,
};

static TRAY_HANDLER_INIT: Once = Once::new();
static TRAY_ICON_EVENTS: Mutex<VecDeque<TrayIconEvent>> = Mutex::new(VecDeque::new());
static TRAY_MENU_EVENTS: Mutex<VecDeque<MenuEvent>> = Mutex::new(VecDeque::new());

fn ensure_tray_global_handlers() {
    TRAY_HANDLER_INIT.call_once(|| {
        TrayIconEvent::set_event_handler(Some(|ev| {
            match TRAY_ICON_EVENTS.lock() {
                Ok(mut q) => q.push_back(ev),
                Err(p) => p.into_inner().push_back(ev),
            }
            fltk::app::awake();
        }));
        MenuEvent::set_event_handler(Some(|ev| {
            match TRAY_MENU_EVENTS.lock() {
                Ok(mut q) => q.push_back(ev),
                Err(p) => p.into_inner().push_back(ev),
            }
            fltk::app::awake();
        }));
    });
}

pub enum TrayMenuEntryKind {
    Action {
        label: String,
        i18n_key: Option<String>,
        item: MenuItem,
        callback: Py<PyAny>,
    },
    Check {
        label: String,
        i18n_key: Option<String>,
        item: CheckMenuItem,
        callback: Py<PyAny>,
    },
}

pub struct TrayNode {
    pub widget_id: String,
    pub tray_id: TrayIconId,
    pub native_tray: Option<TrayIcon>,
    pub tooltip_i18n: Option<crate::i18n::I18nBinding>,
    pub menu: Menu,
    pub menu_attached: bool,
    pub menu_entries: HashMap<MenuId, TrayMenuEntryKind>,
    pub menu_label_index: HashMap<String, MenuId>,
    pub bound_window: Option<Weak<RefCell<WindowNode>>>,
    pub toggle_bound_on_click: bool,
    pub on_click: Option<Py<PyAny>>,
    pub on_double_click: Option<Py<PyAny>>,
    pub destroyed: bool,
}

thread_local! {
    static ACTIVE_TRAYS: RefCell<Vec<Rc<RefCell<TrayNode>>>> = const { RefCell::new(Vec::new()) };
}

pub fn has_active_trays() -> bool {
    ACTIVE_TRAYS.with(|cell| cell.borrow().iter().any(|t| !t.borrow().destroyed))
}

pub fn refresh_trays_for_locale(_locale: &str) {
    ACTIVE_TRAYS.with(|cell| {
        for node_rc in cell.borrow().iter() {
            let Ok(mut n) = node_rc.try_borrow_mut() else {
                continue;
            };
            if n.destroyed {
                continue;
            }
            if let Some(ref binding) = n.tooltip_i18n {
                let resolved = binding.resolve();
                if let Some(ref tray) = n.native_tray {
                    let _ = tray.set_tooltip(Some(&resolved));
                }
            }
            let mut updated_index: Vec<(String, MenuId)> = Vec::new();
            for (menu_id, entry) in n.menu_entries.iter_mut() {
                match entry {
                    TrayMenuEntryKind::Action {
                        label,
                        i18n_key: Some(ref k),
                        item,
                        ..
                    } => {
                        let next_lbl = crate::i18n::translate_key(k);
                        item.set_text(&next_lbl);
                        *label = next_lbl.clone();
                        updated_index.push((next_lbl, menu_id.clone()));
                        updated_index.push((k.clone(), menu_id.clone()));
                    }
                    TrayMenuEntryKind::Check {
                        label,
                        i18n_key: Some(ref k),
                        item,
                        ..
                    } => {
                        let next_lbl = crate::i18n::translate_key(k);
                        item.set_text(&next_lbl);
                        *label = next_lbl.clone();
                        updated_index.push((next_lbl, menu_id.clone()));
                        updated_index.push((k.clone(), menu_id.clone()));
                    }
                    _ => {}
                }
            }
            for (k, mid) in updated_index {
                n.menu_label_index.insert(k, mid);
            }
        }
    });
}

pub fn destroy_all_trays() {
    let all: Vec<Rc<RefCell<TrayNode>>> = ACTIVE_TRAYS.with(|cell| {
        let mut list = cell.borrow_mut();
        std::mem::take(&mut *list)
    });
    for node_rc in all {
        if let Ok(mut n) = node_rc.try_borrow_mut() {
            n.destroyed = true;
            n.native_tray = None;
            n.menu_entries.clear();
            n.menu_label_index.clear();
            n.bound_window = None;
            n.on_click = None;
            n.on_double_click = None;
        }
    }
}

enum TrayClickAction {
    PythonCallback(Py<PyAny>, String, &'static str, i32, i32),
    BoundWindow(Weak<RefCell<WindowNode>>, bool),
}

pub fn drain_tray_events() {
    loop {
        let next_icon_ev = match TRAY_ICON_EVENTS.lock() {
            Ok(mut q) => q.pop_front(),
            Err(p) => p.into_inner().pop_front(),
        };
        let Some(ev) = next_icon_ev else {
            break;
        };

        let dispatch_info = ACTIVE_TRAYS.with(|cell| {
            let list = cell.borrow();
            for node_rc in list.iter() {
                let n = node_rc.borrow();
                if n.destroyed || n.tray_id != *ev.id() {
                    continue;
                }
                match &ev {
                    TrayIconEvent::Click {
                        button: TrayMouseButton::Left,
                        button_state: MouseButtonState::Up,
                        position,
                        ..
                    } => {
                        if let Some(cb) = Python::with_gil(|py| n.on_click.as_ref().map(|c| c.clone_ref(py))) {
                            return Some(TrayClickAction::PythonCallback(
                                cb,
                                n.widget_id.clone(),
                                "click",
                                position.x.round() as i32,
                                position.y.round() as i32,
                            ));
                        }
                        if let Some(ref weak_win) = n.bound_window {
                            return Some(TrayClickAction::BoundWindow(
                                Weak::clone(weak_win),
                                n.toggle_bound_on_click,
                            ));
                        }
                        return None;
                    }
                    TrayIconEvent::DoubleClick {
                        button: TrayMouseButton::Left,
                        position,
                        ..
                    } => {
                        if let Some(cb) = Python::with_gil(|py| {
                            n.on_double_click.as_ref().map(|c| c.clone_ref(py))
                        }) {
                            return Some(TrayClickAction::PythonCallback(
                                cb,
                                n.widget_id.clone(),
                                "double_click",
                                position.x.round() as i32,
                                position.y.round() as i32,
                            ));
                        }
                        if let Some(ref weak_win) = n.bound_window {
                            return Some(TrayClickAction::BoundWindow(Weak::clone(weak_win), false));
                        }
                        return None;
                    }
                    _ => {}
                }
            }
            None
        });

        match dispatch_info {
            Some(TrayClickAction::PythonCallback(cb, wid, ev_kind, mx, my)) => {
                runtime::dispatch_event(&cb, Event::new(wid, ev_kind, Some(mx), Some(my)));
            }
            Some(TrayClickAction::BoundWindow(weak_win, toggle)) => {
                if let Some(strong) = weak_win.upgrade() {
                    if !strong.borrow().lifecycle.is_closed() {
                        if toggle {
                            let _ = WindowNode::toggle_visible(&strong);
                        } else {
                            WindowNode::present_window(&strong);
                        }
                    }
                }
            }
            None => {}
        }
    }

    loop {
        let next_menu_ev = match TRAY_MENU_EVENTS.lock() {
            Ok(mut q) => q.pop_front(),
            Err(p) => p.into_inner().pop_front(),
        };
        let Some(mev) = next_menu_ev else {
            break;
        };

        let dispatch_menu = ACTIVE_TRAYS.with(|cell| {
            let list = cell.borrow();
            for node_rc in list.iter() {
                let n = node_rc.borrow();
                if n.destroyed {
                    continue;
                }
                if let Some(entry) = n.menu_entries.get(mev.id()) {
                    return Python::with_gil(|py| match entry {
                        TrayMenuEntryKind::Action {
                            label, callback, ..
                        } => Some((
                            callback.clone_ref(py),
                            Event::new(n.widget_id.clone(), "menu", None, None)
                                .with_text(label.clone()),
                        )),
                        TrayMenuEntryKind::Check {
                            label,
                            item,
                            callback,
                            ..
                        } => {
                            let is_chk = item.is_checked();
                            let mut ev_obj = Event::new(n.widget_id.clone(), "menu", None, None)
                                .with_bool(is_chk);
                            ev_obj.payload = crate::event::EventPayload::Text(label.clone());
                            Some((callback.clone_ref(py), ev_obj))
                        }
                    });
                }
            }
            None
        });

        if let Some((cb, ev_obj)) = dispatch_menu {
            runtime::dispatch_event(&cb, ev_obj);
        }
    }

    #[cfg(target_os = "linux")]
    if has_active_trays() && gtk::is_initialized() {
        while gtk::events_pending() {
            let _ = gtk::main_iteration_do(false);
        }
    }
}

fn build_native_tray_icon(icon_source: &str) -> MfltkResult<NativeTrayIcon> {
    // High-contrast electric blue default tint so vector tray icons stand out on both dark & light OS taskbars
    let tint = RgbColor::new(59, 130, 246);
    let (rgba, w, h) = load_rgba_icon_bytes(icon_source, tint)?;
    NativeTrayIcon::from_rgba(rgba, w, h)
        .map_err(|e| MfltkError::General(format!("Failed to create native SystemTray icon: {e}")))
}

/// Cross-platform OS SystemTray icon & context menu supporting built-in vector icons, SVGs,
/// PNGs, click/double-click callbacks, and background resident mode when windows are hidden.
#[pyclass(module = "modernfltk", unsendable)]
pub struct SystemTray {
    node: Rc<RefCell<TrayNode>>,
}

impl SystemTray {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        let n = self.node.borrow();
        if n.destroyed {
            return Err(MfltkError::Lifecycle(format!(
                "SystemTray '{}' has been destroyed.",
                n.widget_id
            )));
        }
        Ok(())
    }

    fn attach_menu_if_needed(&self) {
        let mut n = self.node.borrow_mut();
        if !n.menu_attached {
            if let Some(ref tray) = n.native_tray {
                tray.set_menu(Some(Box::new(n.menu.clone())));
                n.menu_attached = true;
            }
        }
    }
}

#[pymethods]
impl SystemTray {
    #[new]
    #[pyo3(signature = (icon="activity", tooltip="ModernFltk", menu_on_left_click=false))]
    pub fn new(icon: &str, tooltip: &str, menu_on_left_click: bool) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        #[cfg(target_os = "linux")]
        if !gtk::is_initialized() {
            gtk::init().map_err(|e| {
                MfltkError::General(format!("Failed to initialize GTK for Linux SystemTray: {e}"))
            })?;
        }
        ensure_tray_global_handlers();

        let (_id, widget_id) = runtime::next_entity_id("system-tray")?;
        let native_icon = build_native_tray_icon(icon)?;
        let menu = Menu::new();

        let native_tray = TrayIconBuilder::new()
            .with_icon(native_icon)
            .with_tooltip(tooltip)
            .with_menu_on_left_click(menu_on_left_click)
            .with_menu_on_right_click(true)
            .build()
            .map_err(|e| MfltkError::General(format!("Failed to initialize SystemTray: {e}")))?;

        let tray_id = native_tray.id().clone();
        let node = Rc::new(RefCell::new(TrayNode {
            widget_id,
            tray_id,
            native_tray: Some(native_tray),
            tooltip_i18n: None,
            menu,
            menu_attached: false,
            menu_entries: HashMap::new(),
            menu_label_index: HashMap::new(),
            bound_window: None,
            toggle_bound_on_click: true,
            on_click: None,
            on_double_click: None,
            destroyed: false,
        }));

        ACTIVE_TRAYS.with(|cell| {
            cell.borrow_mut().push(Rc::clone(&node));
        });

        Ok(Self { node })
    }

    #[pyo3(signature = (label, callback, enabled=true, i18n_key=None))]
    pub fn add<'py>(
        slf: Bound<'py, Self>,
        label: &str,
        callback: &Bound<'py, PyAny>,
        enabled: bool,
        i18n_key: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "SystemTray.add expects a callable accepting an Event parameter.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let init_label = match i18n_key {
                Some(k) => crate::i18n::translate_key(k),
                None => label.to_string(),
            };
            let item = MenuItem::new(&init_label, enabled, None);
            let item_id = item.id().clone();
            {
                let mut n = this.node.borrow_mut();
                n.menu.append(&item).map_err(|e| {
                    MfltkError::General(format!(
                        "Failed to append tray menu item '{init_label}': {e}"
                    ))
                })?;
                n.menu_label_index.insert(init_label.clone(), item_id.clone());
                if !label.is_empty() {
                    n.menu_label_index.insert(label.to_string(), item_id.clone());
                }
                if let Some(k) = i18n_key {
                    n.menu_label_index.insert(k.to_string(), item_id.clone());
                }
                n.menu_entries.insert(
                    item_id,
                    TrayMenuEntryKind::Action {
                        label: init_label,
                        i18n_key: i18n_key.map(str::to_string),
                        item,
                        callback: callback.clone().unbind(),
                    },
                );
            }
            this.attach_menu_if_needed();
        }
        Ok(slf)
    }

    #[pyo3(signature = (label, checked, callback, enabled=true, i18n_key=None))]
    pub fn add_check<'py>(
        slf: Bound<'py, Self>,
        label: &str,
        checked: bool,
        callback: &Bound<'py, PyAny>,
        enabled: bool,
        i18n_key: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "SystemTray.add_check expects a callable accepting an Event parameter.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let init_label = match i18n_key {
                Some(k) => crate::i18n::translate_key(k),
                None => label.to_string(),
            };
            let item = CheckMenuItem::new(&init_label, enabled, checked, None);
            let item_id = item.id().clone();
            {
                let mut n = this.node.borrow_mut();
                n.menu.append(&item).map_err(|e| {
                    MfltkError::General(format!(
                        "Failed to append tray check item '{init_label}': {e}"
                    ))
                })?;
                n.menu_label_index.insert(init_label.clone(), item_id.clone());
                if !label.is_empty() {
                    n.menu_label_index.insert(label.to_string(), item_id.clone());
                }
                if let Some(k) = i18n_key {
                    n.menu_label_index.insert(k.to_string(), item_id.clone());
                }
                n.menu_entries.insert(
                    item_id,
                    TrayMenuEntryKind::Check {
                        label: init_label,
                        i18n_key: i18n_key.map(str::to_string),
                        item,
                        callback: callback.clone().unbind(),
                    },
                );
            }
            this.attach_menu_if_needed();
        }
        Ok(slf)
    }

    pub fn add_separator<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let sep = PredefinedMenuItem::separator();
            this.node
                .borrow()
                .menu
                .append(&sep)
                .map_err(|e| MfltkError::General(format!("Failed to append tray separator: {e}")))?;
            this.attach_menu_if_needed();
        }
        Ok(slf)
    }

    /// Binds a `Window` to this `SystemTray`. Clicking the tray icon toggles (or presents) the
    /// window cleanly across monitors without crashing even if `force_close()` was called later.
    #[pyo3(signature = (window, toggle_on_click=true))]
    pub fn bind_window<'py>(
        slf: Bound<'py, Self>,
        window: &Window,
        toggle_on_click: bool,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            window.ensure_alive()?;
            let mut n = this.node.borrow_mut();
            n.bound_window = Some(Rc::downgrade(&window.node));
            n.toggle_bound_on_click = toggle_on_click;
        }
        Ok(slf)
    }

    pub fn on_click<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "SystemTray.on_click expects a callable accepting an Event parameter.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.node.borrow_mut().on_click = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    pub fn on_double_click<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "SystemTray.on_double_click expects a callable accepting an Event parameter."
                    .to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.node.borrow_mut().on_double_click = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    #[pyo3(signature = (key, **kwargs))]
    pub fn i18n_tooltip<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let binding = crate::i18n::I18nBinding::new(key, crate::i18n::extract_i18n_kwargs(kwargs));
        let resolved = binding.resolve();
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut n = this.node.borrow_mut();
            n.tooltip_i18n = Some(binding);
            if let Some(ref tray) = n.native_tray {
                tray.set_tooltip(Some(&resolved)).map_err(|e| {
                    MfltkError::General(format!("Failed to set SystemTray tooltip: {e}"))
                })?;
            }
        }
        Ok(slf)
    }

    pub fn set_item_label<'py>(
        slf: Bound<'py, Self>,
        key_or_label: &str,
        new_label: &str,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut n = this.node.borrow_mut();
            let Some(menu_id) = n.menu_label_index.get(key_or_label).cloned() else {
                return Err(MfltkError::General(format!(
                    "Unknown SystemTray menu item '{key_or_label}'."
                ))
                .into());
            };
            if let Some(entry) = n.menu_entries.get_mut(&menu_id) {
                match entry {
                    TrayMenuEntryKind::Action { label, item, .. } => {
                        item.set_text(new_label);
                        *label = new_label.to_string();
                    }
                    TrayMenuEntryKind::Check { label, item, .. } => {
                        item.set_text(new_label);
                        *label = new_label.to_string();
                    }
                }
            }
            n.menu_label_index.insert(new_label.to_string(), menu_id);
        }
        Ok(slf)
    }

    pub fn set_tooltip<'py>(slf: Bound<'py, Self>, tooltip: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let n = this.node.borrow();
            if let Some(ref tray) = n.native_tray {
                tray.set_tooltip(Some(tooltip)).map_err(|e| {
                    MfltkError::General(format!("Failed to set SystemTray tooltip: {e}"))
                })?;
            }
        }
        Ok(slf)
    }

    pub fn set_icon<'py>(slf: Bound<'py, Self>, icon: &str) -> PyResult<Bound<'py, Self>> {
        let native_icon = build_native_tray_icon(icon)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let n = this.node.borrow();
            if let Some(ref tray) = n.native_tray {
                tray.set_icon(Some(native_icon)).map_err(|e| {
                    MfltkError::General(format!("Failed to update SystemTray icon: {e}"))
                })?;
            }
        }
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn set_visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let n = this.node.borrow();
            if let Some(ref tray) = n.native_tray {
                tray.set_visible(visible).map_err(|e| {
                    MfltkError::General(format!("Failed to set SystemTray visibility: {e}"))
                })?;
            }
        }
        Ok(slf)
    }

    pub fn destroy(&self) -> PyResult<()> {
        runtime::ensure_gui_thread()?;
        {
            let mut n = self.node.borrow_mut();
            n.destroyed = true;
            n.native_tray = None;
            n.menu_entries.clear();
            n.menu_label_index.clear();
            n.bound_window = None;
            n.on_click = None;
            n.on_double_click = None;
        }
        ACTIVE_TRAYS.with(|cell| {
            cell.borrow_mut().retain(|rc| !rc.borrow().destroyed);
        });
        fltk::app::awake();
        Ok(())
    }

    /// Deterministically simulates a left click on the tray icon for automated testing.
    pub fn simulate_click(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        let action = Python::with_gil(|py| {
            let n = self.node.borrow();
            if let Some(ref cb) = n.on_click {
                Some(TrayClickAction::PythonCallback(
                    cb.clone_ref(py),
                    n.widget_id.clone(),
                    "click",
                    0,
                    0,
                ))
            } else {
                n.bound_window
                    .as_ref()
                    .map(|w| TrayClickAction::BoundWindow(Weak::clone(w), n.toggle_bound_on_click))
            }
        });
        match action {
            Some(TrayClickAction::PythonCallback(cb, wid, kind, mx, my)) => {
                runtime::dispatch_event(&cb, Event::new(wid, kind, Some(mx), Some(my)));
                Ok(true)
            }
            Some(TrayClickAction::BoundWindow(weak_win, toggle)) => {
                if let Some(strong) = weak_win.upgrade() {
                    if !strong.borrow().lifecycle.is_closed() {
                        if toggle {
                            let _ = WindowNode::toggle_visible(&strong);
                        } else {
                            WindowNode::present_window(&strong);
                        }
                        return Ok(true);
                    }
                }
                Ok(false)
            }
            None => Ok(false),
        }
    }

    /// Deterministically simulates clicking a tray menu item by its label for automated testing.
    pub fn simulate_menu(&self, label: &str) -> PyResult<bool> {
        self.ensure_alive()?;
        let extracted = Python::with_gil(|py| {
            let n = self.node.borrow();
            let menu_id = n.menu_label_index.get(label)?;
            let entry = n.menu_entries.get(menu_id)?;
            match entry {
                TrayMenuEntryKind::Action {
                    label: lbl,
                    callback,
                    ..
                } => Some((
                    callback.clone_ref(py),
                    Event::new(n.widget_id.clone(), "menu", None, None).with_text(lbl.clone()),
                )),
                TrayMenuEntryKind::Check {
                    label: lbl,
                    item,
                    callback,
                    ..
                } => {
                    let next_chk = !item.is_checked();
                    item.set_checked(next_chk);
                    let mut ev_obj =
                        Event::new(n.widget_id.clone(), "menu", None, None).with_bool(next_chk);
                    ev_obj.payload = crate::event::EventPayload::Text(lbl.clone());
                    Some((callback.clone_ref(py), ev_obj))
                }
            }
        });
        if let Some((cb, ev_obj)) = extracted {
            runtime::dispatch_event(&cb, ev_obj);
            return Ok(true);
        }
        Ok(false)
    }

    #[getter]
    pub fn is_destroyed(&self) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        Ok(self.node.borrow().destroyed)
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.node.borrow().widget_id.clone())
    }
}
