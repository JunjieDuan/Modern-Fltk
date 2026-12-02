use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::theme::{resolve_theme_by_name, ThemeTokens, ZINC_DARK};
use crate::widgets::ContainerFrame;
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;
use std::sync::Mutex;
use std::thread::{self, ThreadId};

struct GlobalState {
    gui_thread: ThreadId,
    app_created: bool,
    app_has_run: bool,
    app_is_running: bool,
}

type RustMainThreadTask = Box<dyn FnOnce() + Send + 'static>;

static GLOBAL_STATE: Mutex<Option<GlobalState>> = Mutex::new(None);
static POSTED_TASKS: Mutex<VecDeque<Py<PyAny>>> = Mutex::new(VecDeque::new());
static POSTED_RUST_TASKS: Mutex<VecDeque<RustMainThreadTask>> = Mutex::new(VecDeque::new());

fn with_global<R>(f: impl FnOnce(&mut Option<GlobalState>) -> R) -> R {
    match GLOBAL_STATE.lock() {
        Ok(mut guard) => f(&mut guard),
        Err(poisoned) => {
            let mut guard = poisoned.into_inner();
            f(&mut guard)
        }
    }
}

/// Shared lifecycle handle attached to a `Window` and every widget inside its tree.
#[derive(Debug)]
pub struct WindowLifecycle {
    pub window_id: u64,
    closed: Cell<bool>,
}

impl WindowLifecycle {
    pub fn new(window_id: u64) -> Rc<Self> {
        Rc::new(Self {
            window_id,
            closed: Cell::new(false),
        })
    }

    pub fn is_closed(&self) -> bool {
        self.closed.get()
    }

    pub fn mark_closed(&self) {
        self.closed.set(true);
    }

    pub fn ensure_open(&self, widget_id: &str) -> MfltkResult<()> {
        if self.closed.get() {
            return Err(MfltkError::Lifecycle(format!(
                "Widget '{widget_id}' belongs to a closed window and can no longer be accessed."
            )));
        }
        Ok(())
    }
}

pub type CleanupHook = Box<dyn FnOnce()>;
pub type RefreshHook = Rc<RefCell<dyn FnMut(&ThemeTokens)>>;
pub type LocaleHook = Rc<dyn Fn(&str)>;
pub type RelayoutHook = Rc<dyn Fn()>;

#[derive(Clone)]
pub struct WidgetContextMenuBinding {
    pub widget: fltk::widget::Widget,
    pub menu: crate::widgets::menu::ContextMenu,
}

pub struct ManagedWindowRecord {
    pub fltk_window: fltk::window::Window,
    pub overlay_host: crate::widgets::overlay::WindowOverlayHost,
    pub lifecycle: Rc<WindowLifecycle>,
    pub cleanup_hooks: Vec<CleanupHook>,
    pub refresh_hooks: Vec<RefreshHook>,
    pub locale_hooks: Vec<LocaleHook>,
    pub relayout_hook: Option<RelayoutHook>,
    pub present_hook: Option<RelayoutHook>,
    pub context_menus: Vec<WidgetContextMenuBinding>,
}

struct ThreadGuiRuntime {
    _fltk_app: fltk::app::App,
    theme: ThemeTokens,
    next_id: u64,
    container_stack: Vec<ContainerFrame>,
    windows: HashMap<u64, ManagedWindowRecord>,
    deferred_cleanup: Vec<ManagedWindowRecord>,
    callback_depth: usize,
    callback_error_count: usize,
    last_callback_error: Option<String>,
    quit_on_last_window_closed: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct SimEventData {
    pub x: i32,
    pub y: i32,
    pub x_root: i32,
    pub y_root: i32,
    pub button: fltk::app::MouseButton,
    pub key: fltk::enums::Key,
    pub state: fltk::enums::Shortcut,
    pub wheel_dy: fltk::app::MouseWheel,
    pub clicks: bool,
}

impl Default for SimEventData {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            x_root: 0,
            y_root: 0,
            button: fltk::app::MouseButton::Left,
            key: fltk::enums::Key::None,
            state: fltk::enums::Shortcut::None,
            wheel_dy: fltk::app::MouseWheel::None,
            clicks: false,
        }
    }
}

thread_local! {
    static SIM_EVENT: Cell<Option<SimEventData>> = const { Cell::new(None) };
}

struct SimEventResetGuard(Option<SimEventData>);

impl Drop for SimEventResetGuard {
    fn drop(&mut self) {
        SIM_EVENT.with(|c| c.set(self.0));
    }
}

pub fn with_sim_event<R>(data: SimEventData, f: impl FnOnce() -> R) -> R {
    let prev = SIM_EVENT.with(|c| {
        let old = c.get();
        c.set(Some(data));
        old
    });
    let _guard = SimEventResetGuard(prev);
    f()
}

pub fn is_simulating_event() -> bool {
    SIM_EVENT.with(|c| c.get().is_some())
}

pub fn ev_x() -> i32 {
    SIM_EVENT.with(|c| c.get().map_or_else(fltk::app::event_x, |d| d.x))
}

pub fn ev_y() -> i32 {
    SIM_EVENT.with(|c| c.get().map_or_else(fltk::app::event_y, |d| d.y))
}

pub fn ev_x_root() -> i32 {
    SIM_EVENT.with(|c| c.get().map_or_else(fltk::app::event_x_root, |d| d.x_root))
}

pub fn ev_y_root() -> i32 {
    SIM_EVENT.with(|c| c.get().map_or_else(fltk::app::event_y_root, |d| d.y_root))
}

pub fn ev_mouse_button() -> fltk::app::MouseButton {
    SIM_EVENT.with(|c| c.get().map_or_else(fltk::app::event_mouse_button, |d| d.button))
}

pub fn ev_key() -> fltk::enums::Key {
    SIM_EVENT.with(|c| c.get().map_or_else(fltk::app::event_key, |d| d.key))
}

pub fn ev_state() -> fltk::enums::Shortcut {
    SIM_EVENT.with(|c| c.get().map_or_else(fltk::app::event_state, |d| d.state))
}

pub fn ev_dy() -> fltk::app::MouseWheel {
    SIM_EVENT.with(|c| c.get().map_or_else(fltk::app::event_dy, |d| d.wheel_dy))
}

pub fn ev_clicks() -> bool {
    SIM_EVENT.with(|c| c.get().map_or_else(fltk::app::event_clicks, |d| d.clicks))
}

thread_local! {
    static GUI_RUNTIME: RefCell<Option<ThreadGuiRuntime>> = const { RefCell::new(None) };
}

/// Initializes the global `App` singleton on the calling thread.
pub fn init_app(
    initial_theme: ThemeTokens,
    requested_font: Option<&str>,
    requested_mono: Option<&str>,
) -> MfltkResult<()> {
    let current_id = thread::current().id();
    with_global(|slot| {
        if let Some(existing) = slot.as_ref() {
            if existing.gui_thread != current_id {
                return Err(MfltkError::Thread(
                    "GUI operations must be executed on the thread that created App.".to_string(),
                ));
            }
            if existing.app_created {
                return Err(MfltkError::Lifecycle(
                    "App can only be initialized once per process.".to_string(),
                ));
            }
        }
        *slot = Some(GlobalState {
            gui_thread: current_id,
            app_created: true,
            app_has_run: false,
            app_is_running: false,
        });
        Ok(())
    })?;

    let fltk_app = fltk::app::App::default();
    let _ = fltk::app::enable_locks();
    if let Err(err) =
        crate::theme::typography::init_typography(&initial_theme, requested_font, requested_mono)
    {
        with_global(|slot| {
            *slot = None;
        });
        return Err(err);
    }
    fltk::app::set_scrollbar_size(10);
    fltk::app::background(
        initial_theme.background.r,
        initial_theme.background.g,
        initial_theme.background.b,
    );
    fltk::app::background2(
        initial_theme.input_bg.r,
        initial_theme.input_bg.g,
        initial_theme.input_bg.b,
    );
    fltk::app::foreground(
        initial_theme.foreground.r,
        initial_theme.foreground.g,
        initial_theme.foreground.b,
    );
    fltk::group::Group::set_current(None::<&fltk::group::Group>);

    GUI_RUNTIME.with(|cell| {
        *cell.borrow_mut() = Some(ThreadGuiRuntime {
            _fltk_app: fltk_app,
            theme: initial_theme,
            next_id: 1,
            container_stack: Vec::new(),
            windows: HashMap::new(),
            deferred_cleanup: Vec::new(),
            callback_depth: 0,
            callback_error_count: 0,
            last_callback_error: None,
            quit_on_last_window_closed: false,
        });
    });

    Ok(())
}

/// Ensures `App` has been created AND the caller is running on the thread that created `App`.
pub fn ensure_gui_thread() -> MfltkResult<()> {
    let current_id = thread::current().id();
    with_global(|slot| match slot.as_ref() {
        None => Err(MfltkError::Lifecycle(
            "App must be initialized before creating or operating on GUI widgets.".to_string(),
        )),
        Some(state) if state.gui_thread != current_id => Err(MfltkError::Thread(
            "GUI operations must be executed on the thread that created App.".to_string(),
        )),
        Some(_) => Ok(()),
    })
}

pub fn require_active_container(_widget_name: &str) -> MfltkResult<ContainerFrame> {
    ensure_gui_thread()?;
    current_container()
}

pub fn next_entity_id(prefix: &str) -> MfltkResult<(u64, String)> {
    ensure_gui_thread()?;
    GUI_RUNTIME.with(|cell| {
        let mut borrow = cell.borrow_mut();
        let rt = borrow.as_mut().ok_or_else(|| {
            MfltkError::Lifecycle("GUI runtime is not initialized on this thread.".to_string())
        })?;
        let id = rt.next_id;
        rt.next_id += 1;
        Ok((id, format!("{prefix}-{id}")))
    })
}

pub fn current_theme() -> MfltkResult<ThemeTokens> {
    ensure_gui_thread()?;
    Ok(GUI_RUNTIME.with(|cell| {
        cell.borrow()
            .as_ref()
            .map(|rt| rt.theme)
            .unwrap_or(ZINC_DARK)
    }))
}

pub fn current_theme_unchecked() -> ThemeTokens {
    GUI_RUNTIME.with(|cell| {
        cell.try_borrow()
            .ok()
            .and_then(|b| b.as_ref().map(|rt| rt.theme))
            .unwrap_or(ZINC_DARK)
    })
}

pub fn set_active_theme(tokens: ThemeTokens) -> MfltkResult<()> {
    ensure_gui_thread()?;
    crate::theme::typography::sync_tooltip_theme(&tokens);
    fltk::app::background(
        tokens.background.r,
        tokens.background.g,
        tokens.background.b,
    );
    fltk::app::background2(
        tokens.input_bg.r,
        tokens.input_bg.g,
        tokens.input_bg.b,
    );
    fltk::app::foreground(
        tokens.foreground.r,
        tokens.foreground.g,
        tokens.foreground.b,
    );

    let mut hooks_to_run: Vec<RefreshHook> = Vec::new();
    let mut windows_to_redraw: Vec<fltk::window::Window> = Vec::new();
    GUI_RUNTIME.with(|cell| {
        if let Some(rt) = cell.borrow_mut().as_mut() {
            rt.theme = tokens;
            for record in rt.windows.values_mut() {
                if !record.lifecycle.is_closed() && !record.fltk_window.was_deleted() {
                    record.fltk_window.set_color(tokens.background.to_fltk());
                    for hook in &record.refresh_hooks {
                        hooks_to_run.push(Rc::clone(hook));
                    }
                    windows_to_redraw.push(record.fltk_window.clone());
                }
            }
        }
    });

    for hook in hooks_to_run {
        if let Ok(mut f) = hook.try_borrow_mut() {
            f(&tokens);
        }
    }

    for mut win in windows_to_redraw {
        win.redraw();
    }
    fltk::app::redraw();
    sync_persisted_preferences_if_bound();
    Ok(())
}

thread_local! {
    static PREF_PERSIST_BINDING: RefCell<Option<(crate::storage::AppStorage, String)>> = const { RefCell::new(None) };
}

pub fn bind_app_preferences_storage(
    py: Python<'_>,
    storage: &crate::storage::AppStorage,
    key: &str,
) -> MfltkResult<()> {
    ensure_gui_thread()?;
    let (saved_theme, saved_locale) = storage.read_string_pair(py, key);
    if let Some(ref th_name) = saved_theme {
        if let Ok(tokens) = crate::theme::resolve_theme_by_name(th_name) {
            set_active_theme(tokens)?;
        }
    }
    if let Some(ref loc) = saved_locale {
        let _ = set_active_locale(loc);
    }
    PREF_PERSIST_BINDING.with(|cell| {
        *cell.borrow_mut() = Some((storage.clone(), key.to_string()));
    });
    sync_persisted_preferences_if_bound();
    Ok(())
}

fn sync_persisted_preferences_if_bound() {
    let maybe_pair = PREF_PERSIST_BINDING.with(|cell| cell.borrow().clone());
    if let Some((storage, key)) = maybe_pair {
        let th_name = current_theme_unchecked().name.as_str().to_string();
        let loc_name = crate::i18n::active_locale();
        Python::with_gil(|py| {
            storage.write_preferences(py, &key, &th_name, &loc_name);
        });
    }
}

pub fn is_app_initialized() -> bool {
    with_global(|slot| slot.as_ref().is_some_and(|st| st.app_created))
}

pub fn set_active_locale(locale: &str) -> MfltkResult<String> {
    ensure_gui_thread()?;
    let norm = crate::i18n::set_store_locale_only(locale)?;
    refresh_all_for_locale(&norm)?;
    crate::i18n::notify_locale_subscribers(&norm);
    sync_persisted_preferences_if_bound();
    Ok(norm)
}

pub fn refresh_all_for_locale(locale: &str) -> MfltkResult<()> {
    ensure_gui_thread()?;
    crate::theme::typography::sync_locale_font(locale);
    if let Ok(tokens) = current_theme() {
        crate::theme::typography::sync_tooltip_theme(&tokens);
    }

    let mut loc_hooks: Vec<LocaleHook> = Vec::new();
    let mut relayout_fns: Vec<RelayoutHook> = Vec::new();
    let mut windows_to_redraw: Vec<fltk::window::Window> = Vec::new();

    GUI_RUNTIME.with(|cell| {
        if let Some(rt) = cell.borrow().as_ref() {
            for record in rt.windows.values() {
                if !record.lifecycle.is_closed() && !record.fltk_window.was_deleted() {
                    for h in &record.locale_hooks {
                        loc_hooks.push(Rc::clone(h));
                    }
                    if let Some(ref relayout) = record.relayout_hook {
                        relayout_fns.push(Rc::clone(relayout));
                    }
                    windows_to_redraw.push(record.fltk_window.clone());
                }
            }
        }
    });

    for hook in loc_hooks {
        hook(locale);
    }
    crate::widgets::tray::refresh_trays_for_locale(locale);
    for relayout in relayout_fns {
        relayout();
    }
    for mut win in windows_to_redraw {
        win.redraw();
    }
    fltk::app::redraw();
    Ok(())
}

pub fn set_active_theme_by_name(name: &str) -> MfltkResult<ThemeTokens> {
    let tokens = resolve_theme_by_name(name)?;
    set_active_theme(tokens)?;
    Ok(tokens)
}

pub fn set_active_fonts(
    family: Option<&str>,
    bold_family: Option<&str>,
    mono_family: Option<&str>,
) -> MfltkResult<()> {
    ensure_gui_thread()?;
    crate::theme::typography::configure_fonts(family, bold_family, mono_family)?;
    let tokens = current_theme()?;
    crate::theme::typography::sync_tooltip_theme(&tokens);

    let mut hooks_to_run: Vec<RefreshHook> = Vec::new();
    let mut relayout_fns: Vec<RelayoutHook> = Vec::new();
    let mut windows_to_redraw: Vec<fltk::window::Window> = Vec::new();
    GUI_RUNTIME.with(|cell| {
        if let Some(rt) = cell.borrow().as_ref() {
            for record in rt.windows.values() {
                if !record.lifecycle.is_closed() && !record.fltk_window.was_deleted() {
                    for hook in &record.refresh_hooks {
                        hooks_to_run.push(Rc::clone(hook));
                    }
                    if let Some(ref relayout) = record.relayout_hook {
                        relayout_fns.push(Rc::clone(relayout));
                    }
                    windows_to_redraw.push(record.fltk_window.clone());
                }
            }
        }
    });
    for hook in hooks_to_run {
        if let Ok(mut f) = hook.try_borrow_mut() {
            f(&tokens);
        }
    }
    for relayout in relayout_fns {
        relayout();
    }
    for mut win in windows_to_redraw {
        win.redraw();
    }
    fltk::app::redraw();
    Ok(())
}

pub fn load_custom_font(path: &str) -> MfltkResult<String> {
    ensure_gui_thread()?;
    crate::theme::typography::load_font_file(path)
}

pub fn available_fonts() -> MfltkResult<Vec<String>> {
    ensure_gui_thread()?;
    Ok(crate::theme::typography::available_font_families())
}

pub fn active_fonts() -> MfltkResult<(String, String)> {
    ensure_gui_thread()?;
    Ok(crate::theme::typography::active_font_families())
}

pub fn push_container(frame: ContainerFrame) -> MfltkResult<()> {
    ensure_gui_thread()?;
    GUI_RUNTIME.with(|cell| {
        let mut borrow = cell.borrow_mut();
        let rt = borrow.as_mut().ok_or_else(|| {
            MfltkError::Lifecycle("GUI runtime is not initialized.".to_string())
        })?;
        rt.container_stack.push(frame);
        Ok(())
    })
}

pub fn container_stack_is_empty() -> MfltkResult<bool> {
    ensure_gui_thread()?;
    GUI_RUNTIME.with(|cell| {
        let borrow = cell.borrow();
        let rt = borrow.as_ref().ok_or_else(|| {
            MfltkError::Lifecycle("GUI runtime is not initialized.".to_string())
        })?;
        Ok(rt.container_stack.is_empty())
    })
}

pub fn current_container() -> MfltkResult<ContainerFrame> {
    ensure_gui_thread()?;
    GUI_RUNTIME.with(|cell| {
        let borrow = cell.borrow();
        let rt = borrow.as_ref().ok_or_else(|| {
            MfltkError::Lifecycle("GUI runtime is not initialized.".to_string())
        })?;
        rt.container_stack.last().cloned().ok_or_else(|| {
            MfltkError::Layout(
                "Widget must be created inside an active 'with Window(...):' or 'with Flex(...):' context."
                    .to_string(),
            )
        })
    })
}

pub fn pop_expected_container(expected_id: u64) -> MfltkResult<()> {
    ensure_gui_thread()?;
    GUI_RUNTIME.with(|cell| {
        let mut borrow = cell.borrow_mut();
        let rt = borrow.as_mut().ok_or_else(|| {
            MfltkError::Lifecycle("GUI runtime is not initialized.".to_string())
        })?;
        match rt.container_stack.last() {
            Some(top) if top.container_id() == expected_id => {
                rt.container_stack.pop();
                Ok(())
            }
            Some(_) => {
                if let Some(pos) = rt
                    .container_stack
                    .iter()
                    .rposition(|entry| entry.container_id() == expected_id)
                {
                    rt.container_stack.truncate(pos);
                }
                Err(MfltkError::Layout(
                    "Container context exited out of order; nested 'with' blocks must close LIFO."
                        .to_string(),
                ))
            }
            None => Err(MfltkError::Layout(
                "Cannot exit container context: no container context is currently active."
                    .to_string(),
            )),
        }
    })
}

pub fn register_window(window_id: u64, record: ManagedWindowRecord) -> MfltkResult<()> {
    ensure_gui_thread()?;
    GUI_RUNTIME.with(|cell| {
        let mut borrow = cell.borrow_mut();
        let rt = borrow.as_mut().ok_or_else(|| {
            MfltkError::Lifecycle("GUI runtime is not initialized.".to_string())
        })?;
        rt.windows.insert(window_id, record);
        Ok(())
    })
}

pub fn register_window_cleanup_hook(
    window_id: u64,
    hook: impl FnOnce() + 'static,
) -> MfltkResult<()> {
    ensure_gui_thread()?;
    GUI_RUNTIME.with(|cell| {
        if let Some(rt) = cell.borrow_mut().as_mut() {
            if let Some(record) = rt.windows.get_mut(&window_id) {
                record.cleanup_hooks.push(Box::new(hook));
            }
        }
        Ok(())
    })
}

pub fn register_window_refresh_hook(
    window_id: u64,
    hook: impl FnMut(&ThemeTokens) + 'static,
) -> MfltkResult<()> {
    ensure_gui_thread()?;
    GUI_RUNTIME.with(|cell| {
        if let Some(rt) = cell.borrow_mut().as_mut() {
            if let Some(record) = rt.windows.get_mut(&window_id) {
                record.refresh_hooks.push(Rc::new(RefCell::new(hook)));
            }
        }
        Ok(())
    })
}

pub fn register_window_locale_hook(
    window_id: u64,
    hook: impl Fn(&str) + 'static,
) -> MfltkResult<()> {
    ensure_gui_thread()?;
    GUI_RUNTIME.with(|cell| {
        if let Some(rt) = cell.borrow_mut().as_mut() {
            if let Some(record) = rt.windows.get_mut(&window_id) {
                record.locale_hooks.push(Rc::new(hook));
            }
        }
        Ok(())
    })
}

pub fn register_widget_context_menu(
    window_id: u64,
    widget: fltk::widget::Widget,
    menu: crate::widgets::menu::ContextMenu,
) -> MfltkResult<()> {
    ensure_gui_thread()?;
    GUI_RUNTIME.with(|cell| {
        if let Some(rt) = cell.borrow_mut().as_mut() {
            if let Some(record) = rt.windows.get_mut(&window_id) {
                record
                    .context_menus
                    .push(WidgetContextMenuBinding { widget, menu });
            }
        }
        Ok(())
    })
}

pub fn is_window_alive(window_id: u64) -> bool {
    GUI_RUNTIME.with(|cell| {
        cell.borrow()
            .as_ref()
            .and_then(|rt| rt.windows.get(&window_id))
            .is_some_and(|rec| !rec.lifecycle.is_closed() && !rec.fltk_window.was_deleted())
    })
}

pub fn window_overlay_and_size(
    window_id: u64,
) -> Option<(crate::widgets::overlay::WindowOverlayHost, i32, i32)> {
    GUI_RUNTIME.with(|cell| {
        let borrow = cell.borrow();
        let rt = borrow.as_ref()?;
        let rec = rt.windows.get(&window_id)?;
        if rec.lifecycle.is_closed() || rec.fltk_window.was_deleted() {
            return None;
        }
        Some((
            rec.overlay_host.clone(),
            rec.fltk_window.w(),
            rec.fltk_window.h(),
        ))
    })
}

pub fn first_open_window_id() -> Option<u64> {
    GUI_RUNTIME.with(|cell| {
        let borrow = cell.borrow();
        let rt = borrow.as_ref()?;
        rt.windows
            .iter()
            .find(|(_, rec)| {
                !rec.lifecycle.is_closed()
                    && !rec.fltk_window.was_deleted()
                    && rec.fltk_window.shown()
            })
            .or_else(|| {
                rt.windows
                    .iter()
                    .find(|(_, rec)| !rec.lifecycle.is_closed() && !rec.fltk_window.was_deleted())
            })
            .map(|(&wid, _)| wid)
    })
}

pub fn try_popup_window_context_menu(window_id: u64, mx: i32, my: i32) -> bool {
    let matched = GUI_RUNTIME.with(|cell| {
        let borrow = cell.borrow();
        let rt = borrow.as_ref()?;
        let record = rt.windows.get(&window_id)?;
        // Search reverse registration order so innermost child widgets win over outer containers.
        for binding in record.context_menus.iter().rev() {
            if !binding.widget.was_deleted() && binding.widget.visible_r() {
                let wx = binding.widget.x();
                let wy = binding.widget.y();
                let ww = binding.widget.w();
                let wh = binding.widget.h();
                if mx >= wx && mx <= wx + ww && my >= wy && my <= wy + wh {
                    return Some(binding.menu.clone());
                }
            }
        }
        None
    });

    if let Some(menu) = matched {
        menu.popup_in_window_id(window_id, mx, my);
        true
    } else {
        false
    }
}

/// Copies UTF-8 text to the system clipboard on the GUI thread.
pub fn clipboard_set_text(text: &str) -> MfltkResult<()> {
    ensure_gui_thread()?;
    fltk::app::copy(text);
    Ok(())
}

/// Reads UTF-8 text synchronously from the system clipboard on the GUI thread.
pub fn clipboard_get_text() -> MfltkResult<String> {
    ensure_gui_thread()?;
    let captured: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let mut probe = fltk::widget::Widget::new(0, 0, 1, 1, None);
    probe.hide();
    fltk::group::Group::set_current(None::<&fltk::group::Group>);

    let slot = Rc::clone(&captured);
    probe.handle(move |_w, ev| {
        if ev == fltk::enums::Event::Paste {
            *slot.borrow_mut() = Some(fltk::app::event_text());
            true
        } else {
            false
        }
    });
    fltk::app::paste_text(&probe);
    fltk::widget::Widget::delete(probe);

    let out = captured.borrow().clone().unwrap_or_default();
    Ok(out)
}

/// Marks a window closed, hides it immediately, and safely schedules native teardown.
pub fn request_close_window(window_id: u64) -> MfltkResult<()> {
    ensure_gui_thread()?;
    let (maybe_win, can_drain_now) = GUI_RUNTIME.with(|cell| {
        let mut borrow = cell.borrow_mut();
        let Some(rt) = borrow.as_mut() else {
            return (None, false);
        };
        let in_cb = rt.callback_depth > 0;
        if let Some(record) = rt.windows.remove(&window_id) {
            record.lifecycle.mark_closed();
            let win_clone = record.fltk_window.clone();
            rt.deferred_cleanup.push(record);
            (Some(win_clone), !in_cb)
        } else {
            (None, !in_cb)
        }
    });

    if let Some(mut win) = maybe_win {
        if !win.was_deleted() {
            win.hide();
        }
        fltk::app::awake();
    }

    if can_drain_now {
        drain_deferred_cleanup();
    }

    Ok(())
}

pub fn close_all_windows() -> MfltkResult<()> {
    ensure_gui_thread()?;
    crate::widgets::tray::destroy_all_trays();
    crate::widgets::hotkey::unregister_all_hotkeys();
    let ids: Vec<u64> = GUI_RUNTIME.with(|cell| {
        cell.borrow()
            .as_ref()
            .map(|rt| rt.windows.keys().copied().collect())
            .unwrap_or_default()
    });
    for id in ids {
        request_close_window(id)?;
    }
    Ok(())
}

pub fn drain_deferred_cleanup() {
    let records: Vec<ManagedWindowRecord> = GUI_RUNTIME.with(|cell| {
        cell.borrow_mut()
            .as_mut()
            .map(|rt| std::mem::take(&mut rt.deferred_cleanup))
            .unwrap_or_default()
    });

    let deleted_any = !records.is_empty();
    for mut record in records {
        for hook in record.cleanup_hooks.drain(..) {
            hook();
        }
        record.overlay_host.clear_for_cleanup();
        record.refresh_hooks.clear();
        record.locale_hooks.clear();
        record.relayout_hook = None;
        record.present_hook = None;
        record.context_menus.clear();
        if !record.fltk_window.was_deleted() {
            fltk::window::Window::delete(record.fltk_window);
        }
    }

    if deleted_any {
        let remaining: Vec<fltk::window::Window> = GUI_RUNTIME.with(|cell| {
            cell.borrow()
                .as_ref()
                .map(|rt| {
                    rt.windows
                        .values()
                        .filter(|r| !r.lifecycle.is_closed() && !r.fltk_window.was_deleted())
                        .map(|r| r.fltk_window.clone())
                        .collect()
                })
                .unwrap_or_default()
        });
        for mut win in remaining {
            win.redraw();
        }
    }
}

pub fn open_window_count() -> usize {
    GUI_RUNTIME.with(|cell| {
        cell.borrow()
            .as_ref()
            .map(|rt| {
                rt.windows
                    .values()
                    .filter(|rec| {
                        !rec.lifecycle.is_closed()
                            && !rec.fltk_window.was_deleted()
                            && rec.fltk_window.shown()
                    })
                    .count()
            })
            .unwrap_or(0)
    })
}

pub fn has_open_windows() -> bool {
    open_window_count() > 0
}

pub fn set_quit_on_last_window_closed(enabled: bool) -> MfltkResult<()> {
    ensure_gui_thread()?;
    GUI_RUNTIME.with(|cell| {
        if let Some(rt) = cell.borrow_mut().as_mut() {
            rt.quit_on_last_window_closed = enabled;
        }
    });
    fltk::app::awake();
    Ok(())
}

pub fn is_quit_on_last_window_closed() -> bool {
    GUI_RUNTIME.with(|cell| {
        cell.borrow()
            .as_ref()
            .map(|rt| rt.quit_on_last_window_closed)
            .unwrap_or(false)
    })
}

pub fn is_app_running() -> bool {
    with_global(|slot| slot.as_ref().is_some_and(|st| st.app_is_running))
}

fn present_open_windows_on_loop_start() {
    let hooks: Vec<RelayoutHook> = GUI_RUNTIME.with(|cell| {
        cell.borrow()
            .as_ref()
            .map(|rt| {
                rt.windows
                    .values()
                    .filter(|rec| {
                        !rec.lifecycle.is_closed()
                            && !rec.fltk_window.was_deleted()
                            && rec.fltk_window.shown()
                    })
                    .filter_map(|rec| rec.present_hook.clone())
                    .collect()
            })
            .unwrap_or_default()
    });
    for hook in hooks {
        hook();
    }
    fltk::app::flush();
}

fn should_keep_event_loop_running() -> bool {
    if has_open_windows() {
        return true;
    }
    if is_quit_on_last_window_closed() {
        return false;
    }
    crate::widgets::tray::has_active_trays() || crate::widgets::hotkey::has_active_hotkeys()
}

struct CallbackDepthGuard;

impl CallbackDepthGuard {
    fn enter() -> Self {
        GUI_RUNTIME.with(|cell| {
            if let Some(rt) = cell.borrow_mut().as_mut() {
                rt.callback_depth += 1;
            }
        });
        Self
    }
}

impl Drop for CallbackDepthGuard {
    fn drop(&mut self) {
        GUI_RUNTIME.with(|cell| {
            if let Some(rt) = cell.borrow_mut().as_mut() {
                rt.callback_depth = rt.callback_depth.saturating_sub(1);
            }
        });
    }
}

fn record_python_callback_error(py: Python<'_>, py_err: PyErr) {
    let rendered = py_err.to_string();
    GUI_RUNTIME.with(|cell| {
        if let Some(rt) = cell.borrow_mut().as_mut() {
            rt.callback_error_count += 1;
            rt.last_callback_error = Some(rendered);
        }
    });
    py_err.print(py);
}

/// Safely invokes a Python event callback with a pre-built `Event` object.
pub fn dispatch_event(callback: &Py<PyAny>, event: Event) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let _depth = CallbackDepthGuard::enter();
        Python::with_gil(|py| match Py::new(py, event) {
            Ok(py_ev) => {
                if let Err(py_err) = callback.bind(py).call1((py_ev,)) {
                    record_python_callback_error(py, py_err);
                }
            }
            Err(py_err) => {
                py_err.print(py);
            }
        });
    }));
}

/// Safely invokes a Python event callback by re-acquiring the GIL, catching any Python or Rust
/// errors so exceptions never unwind across FLTK's C++ callback frames.
pub fn dispatch_event_callback(
    callback: &Py<PyAny>,
    widget_id: &str,
    event_type: &str,
    mouse_x: Option<i32>,
    mouse_y: Option<i32>,
) {
    dispatch_event(
        callback,
        Event::new(widget_id.to_string(), event_type.to_string(), mouse_x, mouse_y),
    );
}

/// Thread-safe queue entry point callable from ANY Python thread after `App` initialization.
/// Enqueues a zero-argument callable to run on the GUI main thread and wakes the event loop.
pub fn post_to_main_thread(callback: Py<PyAny>) -> MfltkResult<()> {
    let initialized = with_global(|slot| slot.as_ref().is_some_and(|s| s.app_created));
    if !initialized {
        return Err(MfltkError::Lifecycle(
            "App must be initialized before posting tasks to the GUI thread.".to_string(),
        ));
    }
    match POSTED_TASKS.lock() {
        Ok(mut queue) => queue.push_back(callback),
        Err(poisoned) => poisoned.into_inner().push_back(callback),
    }
    fltk::app::awake();
    Ok(())
}

/// Enqueues a native Rust closure to run on the GUI main thread without acquiring the Python GIL
/// on the producer thread, waking the FLTK event loop immediately.
pub fn post_rust_callback(task: impl FnOnce() + Send + 'static) {
    let initialized = with_global(|slot| slot.as_ref().is_some_and(|s| s.app_created));
    if !initialized {
        return;
    }
    match POSTED_RUST_TASKS.lock() {
        Ok(mut queue) => queue.push_back(Box::new(task)),
        Err(poisoned) => poisoned.into_inner().push_back(Box::new(task)),
    }
    fltk::app::awake();
}

/// Executes all pending cross-thread tasks and tray events on the GUI main thread.
pub fn drain_posted_tasks() -> MfltkResult<()> {
    ensure_gui_thread()?;
    crate::widgets::tray::drain_tray_events();
    crate::widgets::hotkey::drain_hotkey_events();
    loop {
        let next_rust = match POSTED_RUST_TASKS.lock() {
            Ok(mut queue) => queue.pop_front(),
            Err(poisoned) => poisoned.into_inner().pop_front(),
        };
        let Some(rtask) = next_rust else {
            break;
        };
        let _ = catch_unwind(AssertUnwindSafe(|| {
            let _depth = CallbackDepthGuard::enter();
            rtask();
        }));
    }
    loop {
        let next_task = match POSTED_TASKS.lock() {
            Ok(mut queue) => queue.pop_front(),
            Err(poisoned) => poisoned.into_inner().pop_front(),
        };
        let Some(task) = next_task else {
            break;
        };
        let _ = catch_unwind(AssertUnwindSafe(|| {
            let _depth = CallbackDepthGuard::enter();
            Python::with_gil(|py| {
                if let Err(py_err) = task.bind(py).call0() {
                    record_python_callback_error(py, py_err);
                }
            });
        }));
    }
    Ok(())
}

pub fn callback_error_stats() -> MfltkResult<(usize, Option<String>)> {
    ensure_gui_thread()?;
    Ok(GUI_RUNTIME.with(|cell| {
        cell.borrow()
            .as_ref()
            .map(|rt| (rt.callback_error_count, rt.last_callback_error.clone()))
            .unwrap_or((0, None))
    }))
}

struct AppRunResetGuard;

impl Drop for AppRunResetGuard {
    fn drop(&mut self) {
        with_global(|slot| {
            if let Some(st) = slot.as_mut() {
                st.app_is_running = false;
            }
        });
    }
}

/// Runs the FLTK GUI event loop while releasing the Python GIL during native OS waits.
pub fn run_event_loop(py: Python<'_>, allow_restart: bool) -> PyResult<()> {
    ensure_gui_thread()?;
    let unclosed_containers = !container_stack_is_empty()?;
    if unclosed_containers {
        return Err(MfltkError::Layout(
            "Cannot call App.run() inside an unclosed 'with Window(...)' or 'with Flex(...)' block."
                .to_string(),
        )
        .into());
    }

    with_global(|slot| {
        let st = slot.as_mut().ok_or_else(|| {
            MfltkError::Lifecycle("App must be initialized before calling run().".to_string())
        })?;
        if st.app_is_running {
            return Err(MfltkError::Lifecycle(
                "App.run() is already running and cannot be entered recursively.".to_string(),
            ));
        }
        if st.app_has_run && !allow_restart {
            return Err(MfltkError::Lifecycle(
                "App.run() can only be executed once (pass allow_restart=True for multi-stage sequential loops)."
                    .to_string(),
            ));
        }
        st.app_has_run = true;
        st.app_is_running = true;
        Ok(())
    })?;

    let _run_guard = AppRunResetGuard;
    present_open_windows_on_loop_start();

    while should_keep_event_loop_running() {
        let _ = py.allow_threads(|| fltk::app::wait_for(0.016));
        crate::widgets::tray::drain_tray_events();
        let _ = drain_posted_tasks();
        drain_deferred_cleanup();
        py.check_signals()?;
    }

    if is_quit_on_last_window_closed() && !has_open_windows() {
        crate::widgets::tray::destroy_all_trays();
        crate::widgets::hotkey::unregister_all_hotkeys();
    }
    crate::widgets::tray::drain_tray_events();
    let _ = drain_posted_tasks();
    drain_deferred_cleanup();
    Ok(())
}

/// Schedules a one-shot Python callable to run after `delay_ms` milliseconds on the GUI thread.
pub fn schedule_after(delay_ms: u64, callback: Py<PyAny>) -> MfltkResult<()> {
    ensure_gui_thread()?;
    let delay_secs = (delay_ms as f64) / 1000.0;
    let mut cb_opt = Some(callback);
    fltk::app::add_timeout3(delay_secs, move |_handle| {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            if let Some(cb) = cb_opt.take() {
                let _depth = CallbackDepthGuard::enter();
                Python::with_gil(|py| {
                    if let Err(py_err) = cb.bind(py).call0() {
                        record_python_callback_error(py, py_err);
                    }
                });
            }
        }));
    });
    Ok(())
}

/// Schedules a repeating Python callable every `interval_ms` milliseconds on the GUI thread.
/// Returns a cancellation flag cell (`true` = active, `false` = stopped).
pub fn schedule_repeating(interval_ms: u64, callback: Py<PyAny>) -> MfltkResult<Rc<Cell<bool>>> {
    ensure_gui_thread()?;
    if interval_ms == 0 {
        return Err(MfltkError::General(
            "Repeating timer interval_ms must be >= 1.".to_string(),
        ));
    }
    let active = Rc::new(Cell::new(true));
    let active_for_cb = Rc::clone(&active);
    let interval_secs = (interval_ms as f64) / 1000.0;

    fltk::app::add_timeout3(interval_secs, move |handle| {
        if !active_for_cb.get() {
            return;
        }
        let _ = catch_unwind(AssertUnwindSafe(|| {
            let _depth = CallbackDepthGuard::enter();
            Python::with_gil(|py| {
                if let Err(py_err) = callback.bind(py).call0() {
                    record_python_callback_error(py, py_err);
                }
            });
        }));
        if active_for_cb.get() {
            fltk::app::repeat_timeout3(interval_secs, handle);
        }
    });

    Ok(active)
}
