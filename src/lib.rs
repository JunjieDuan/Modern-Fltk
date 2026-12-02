#![forbid(unsafe_code)]

pub mod drawing;
pub mod error;
pub mod event;
pub mod i18n;
pub mod runtime;
pub mod state;
pub mod storage;
pub mod task_runner;
pub mod theme;
pub mod widgets;

use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::i18n::I18n;
use crate::state::State;
use crate::storage::{AppStorage, Notification};
use crate::task_runner::{TaskContext, TaskHandle};
use crate::theme::{
    resolve_theme_by_name, ColorSpec, RgbColor, SemanticColor, ThemeNameBuf, ThemeTokens,
    AVAILABLE_THEME_NAMES, BLUE_DARK, BLUE_LIGHT, EMERALD_DARK, EMERALD_LIGHT, ROSE_DARK,
    ROSE_LIGHT, SLATE_DARK, SLATE_LIGHT, ZINC_DARK, ZINC_LIGHT,
};
use crate::widgets::accordion::{Accordion, Collapsible};
use crate::widgets::alert::Alert;
use crate::widgets::badge::Badge;
use crate::widgets::button::{Button, PrimaryButton, SecondaryButton};
use crate::widgets::canvas::{Canvas, DrawContext};
use crate::widgets::card::Card;
use crate::widgets::charts::{BarChart, LineChart};
use crate::widgets::checkbox::Checkbox;
use crate::widgets::codeblock::CodeBlock;
use crate::widgets::colorpicker::ColorPicker;
use crate::widgets::combobox::ComboBox;
use crate::widgets::command_palette::CommandPalette;
use crate::widgets::composite::{Steps, Timeline, Transfer};
use crate::widgets::datagrid::DataGrid;
use crate::widgets::datepicker::{Calendar, DatePicker};
use crate::widgets::dialog::Dialog;
use crate::widgets::drawer::Drawer;
use crate::widgets::extras::{Avatar, EmptyState, Kbd};
use crate::widgets::filepicker::{FilePicker, FolderPicker};
use crate::widgets::flex::Flex;
use crate::widgets::form::{Form, FormField};
use crate::widgets::gauge::{DonutChart, Gauge};
use crate::widgets::grid::Grid;
use crate::widgets::hotkey::GlobalHotkey;
use crate::widgets::image::{Icon, Image};
use crate::widgets::input::Input;
use crate::widgets::listview::ListView;
use crate::widgets::loading::{Skeleton, Spinner};
use crate::widgets::markdown::MarkdownView;
use crate::widgets::menu::{ContextMenu, MenuBar};
use crate::widgets::modal::Modal;
use crate::widgets::multiselect::MultiSelect;
use crate::widgets::navigation::{Breadcrumb, Pagination};
use crate::widgets::number_input::NumberInput;
use crate::widgets::popover::Popover;
use crate::widgets::progress::ProgressBar;
use crate::widgets::radio::RadioGroup;
use crate::widgets::rangeslider::RangeSlider;
use crate::widgets::scroll::Scroll;
use crate::widgets::segmented::SegmentedControl;
use crate::widgets::select::Select;
use crate::widgets::separator::{Separator, Spacer};
use crate::widgets::sidebar::Sidebar;
use crate::widgets::slider::Slider;
use crate::widgets::split::SplitPane;
use crate::widgets::statcard::{Sparkline, StatCard};
use crate::widgets::statusbar::{StatusBar, Toast, Tooltip};
use crate::widgets::switch::Switch;
use crate::widgets::table::Table;
use crate::widgets::tabs::{Tab, Tabs};
use crate::widgets::tag_input::TagInput;
use crate::widgets::terminal::Terminal;
use crate::widgets::text::Text;
use crate::widgets::textarea::Textarea;
use crate::widgets::timepicker::TimePicker;
use crate::widgets::titlebar::TitleBar;
use crate::widgets::tray::SystemTray;
use crate::widgets::treeview::TreeView;
use crate::widgets::window::Window;
use pyo3::prelude::*;
use std::cell::Cell;
use std::rc::Rc;

/// Semantic or literal RGB color used across the ModernFltk design system.
#[pyclass(name = "Color", module = "modernfltk", unsendable)]
#[derive(Debug, Clone, Copy)]
pub struct PyColor {
    pub spec: ColorSpec,
}

impl PyColor {
    fn from_rgb_val(rgb: RgbColor) -> Self {
        Self {
            spec: ColorSpec::Literal(rgb),
        }
    }

    fn resolve_now(&self) -> RgbColor {
        let palette = runtime::current_theme().unwrap_or(ZINC_DARK);
        self.spec.resolve(&palette)
    }
}

#[pymethods]
impl PyColor {
    #[new]
    pub fn new(value: &str) -> PyResult<Self> {
        let spec = ColorSpec::parse_str(value)?;
        Ok(Self { spec })
    }

    #[staticmethod]
    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self {
            spec: ColorSpec::Literal(RgbColor::new(r, g, b)),
        }
    }

    #[staticmethod]
    pub fn hex(value: &str) -> PyResult<Self> {
        let rgb = RgbColor::from_hex(value)?;
        Ok(Self {
            spec: ColorSpec::Literal(rgb),
        })
    }

    #[staticmethod]
    pub fn semantic(name: &str) -> PyResult<Self> {
        let sem = SemanticColor::from_name(name).ok_or_else(|| {
            MfltkError::General(format!(
                "Invalid semantic color '{name}': unknown Design Token name."
            ))
        })?;
        Ok(Self {
            spec: ColorSpec::Semantic(sem),
        })
    }

    pub fn to_hex(&self) -> String {
        self.resolve_now().to_hex()
    }

    #[getter]
    pub fn r(&self) -> u8 {
        self.resolve_now().r
    }

    #[getter]
    pub fn g(&self) -> u8 {
        self.resolve_now().g
    }

    #[getter]
    pub fn b(&self) -> u8 {
        self.resolve_now().b
    }

    fn __repr__(&self) -> String {
        format!("Color('{}')", self.to_hex())
    }
}

/// 4px logical pixel spacing scale constants and helpers.
#[pyclass(name = "Spacing", module = "modernfltk", unsendable)]
#[derive(Debug, Clone, Copy)]
pub struct PySpacing;

#[pymethods]
impl PySpacing {
    #[classattr]
    pub const UNIT: i32 = 4;
    #[classattr]
    pub const XS: i32 = 4;
    #[classattr]
    pub const SM: i32 = 8;
    #[classattr]
    pub const MD: i32 = 12;
    #[classattr]
    pub const LG: i32 = 16;
    #[classattr]
    pub const XL: i32 = 20;
    #[classattr]
    pub const XXL: i32 = 24;
    #[classattr]
    pub const XXXL: i32 = 32;

    #[staticmethod]
    pub fn scale(units: i32) -> PyResult<i32> {
        if units < 0 {
            return Err(MfltkError::Layout(format!(
                "Spacing scale units must be >= 0, got {units}."
            ))
            .into());
        }
        Ok(units.saturating_mul(4))
    }
}

/// Immutable Design Token preset (`zinc-light` or `zinc-dark`).
#[pyclass(name = "Theme", module = "modernfltk", unsendable)]
#[derive(Debug, Clone, Copy)]
pub struct PyTheme {
    pub tokens: ThemeTokens,
}

#[pymethods]
impl PyTheme {
    #[new]
    #[pyo3(signature = (name="zinc-dark"))]
    pub fn new(name: &str) -> PyResult<Self> {
        let tokens = resolve_theme_by_name(name)?;
        Ok(Self { tokens })
    }

    #[staticmethod]
    pub fn zinc_light() -> Self {
        Self { tokens: ZINC_LIGHT }
    }

    #[staticmethod]
    pub fn zinc_dark() -> Self {
        Self { tokens: ZINC_DARK }
    }

    #[staticmethod]
    pub fn slate_light() -> Self {
        Self {
            tokens: SLATE_LIGHT,
        }
    }

    #[staticmethod]
    pub fn slate_dark() -> Self {
        Self { tokens: SLATE_DARK }
    }

    #[staticmethod]
    pub fn blue_light() -> Self {
        Self { tokens: BLUE_LIGHT }
    }

    #[staticmethod]
    pub fn blue_dark() -> Self {
        Self { tokens: BLUE_DARK }
    }

    #[staticmethod]
    pub fn emerald_light() -> Self {
        Self {
            tokens: EMERALD_LIGHT,
        }
    }

    #[staticmethod]
    pub fn emerald_dark() -> Self {
        Self {
            tokens: EMERALD_DARK,
        }
    }

    #[staticmethod]
    pub fn rose_light() -> Self {
        Self { tokens: ROSE_LIGHT }
    }

    #[staticmethod]
    pub fn rose_dark() -> Self {
        Self { tokens: ROSE_DARK }
    }

    #[staticmethod]
    pub fn available_themes() -> Vec<&'static str> {
        AVAILABLE_THEME_NAMES.to_vec()
    }

    /// Creates a customized `Theme` starting from `base` (e.g. `'zinc-dark'` or `'zinc-light'`)
    /// and overriding any specified Design Token colors or corner radii.
    #[staticmethod]
    #[pyo3(signature = (
        name="custom",
        base="zinc-dark",
        background=None,
        foreground=None,
        card=None,
        card_foreground=None,
        primary=None,
        primary_foreground=None,
        secondary=None,
        secondary_foreground=None,
        muted=None,
        muted_foreground=None,
        border=None,
        focus_ring=None,
        danger=None,
        success=None,
        warning=None,
        input_bg=None,
        radius_small=None,
        radius_medium=None
    ))]
    #[allow(clippy::too_many_arguments)]
    pub fn custom(
        name: &str,
        base: &str,
        background: Option<&str>,
        foreground: Option<&str>,
        card: Option<&str>,
        card_foreground: Option<&str>,
        primary: Option<&str>,
        primary_foreground: Option<&str>,
        secondary: Option<&str>,
        secondary_foreground: Option<&str>,
        muted: Option<&str>,
        muted_foreground: Option<&str>,
        border: Option<&str>,
        focus_ring: Option<&str>,
        danger: Option<&str>,
        success: Option<&str>,
        warning: Option<&str>,
        input_bg: Option<&str>,
        radius_small: Option<i32>,
        radius_medium: Option<i32>,
    ) -> PyResult<Self> {
        let mut t = resolve_theme_by_name(base)?;
        t.name = ThemeNameBuf::from_runtime(name);

        let is_dark = u16::from(t.background.r)
            + u16::from(t.background.g)
            + u16::from(t.background.b)
            < 384;

        if let Some(hex) = background {
            t.background = RgbColor::from_hex(hex)?;
        }
        if let Some(hex) = foreground {
            t.foreground = RgbColor::from_hex(hex)?;
        }
        if let Some(hex) = card {
            t.card = RgbColor::from_hex(hex)?;
        }
        if let Some(hex) = card_foreground {
            t.card_foreground = RgbColor::from_hex(hex)?;
        }
        if let Some(hex) = primary {
            let p = RgbColor::from_hex(hex)?;
            t.primary = p;
            t.primary_hover = p.shift(if is_dark { 18 } else { -18 });
            t.primary_pressed = p.shift(if is_dark { -16 } else { -34 });
        }
        if let Some(hex) = primary_foreground {
            t.primary_foreground = RgbColor::from_hex(hex)?;
        }
        if let Some(hex) = secondary {
            let s = RgbColor::from_hex(hex)?;
            t.secondary = s;
            t.secondary_hover = s.shift(if is_dark { 18 } else { -14 });
            t.secondary_pressed = s.shift(if is_dark { 32 } else { -28 });
        }
        if let Some(hex) = secondary_foreground {
            t.secondary_foreground = RgbColor::from_hex(hex)?;
        }
        if let Some(hex) = muted {
            t.muted = RgbColor::from_hex(hex)?;
        }
        if let Some(hex) = muted_foreground {
            t.muted_foreground = RgbColor::from_hex(hex)?;
        }
        if let Some(hex) = border {
            t.border = RgbColor::from_hex(hex)?;
        }
        if let Some(hex) = focus_ring {
            t.focus_ring = RgbColor::from_hex(hex)?;
        }
        if let Some(hex) = danger {
            let d = RgbColor::from_hex(hex)?;
            t.danger = d;
            t.danger_hover = d.shift(-16);
            t.danger_pressed = d.shift(-32);
        }
        if let Some(hex) = success {
            t.success = RgbColor::from_hex(hex)?;
        }
        if let Some(hex) = warning {
            t.warning = RgbColor::from_hex(hex)?;
        }
        if let Some(hex) = input_bg {
            t.input_bg = RgbColor::from_hex(hex)?;
        }
        if let Some(rs) = radius_small {
            if !(0..=64).contains(&rs) {
                return Err(MfltkError::Layout(format!(
                    "radius_small must be between 0 and 64, got {rs}."
                ))
                .into());
            }
            t.radius_small = rs;
        }
        if let Some(rm) = radius_medium {
            if !(0..=64).contains(&rm) {
                return Err(MfltkError::Layout(format!(
                    "radius_medium must be between 0 and 64, got {rm}."
                ))
                .into());
            }
            t.radius_medium = rm;
        }
        Ok(Self { tokens: t })
    }

    #[getter]
    pub fn name(&self) -> String {
        self.tokens.name.as_str().to_string()
    }

    #[getter]
    pub fn background(&self) -> PyColor {
        PyColor::from_rgb_val(self.tokens.background)
    }

    #[getter]
    pub fn foreground(&self) -> PyColor {
        PyColor::from_rgb_val(self.tokens.foreground)
    }

    #[getter]
    pub fn card(&self) -> PyColor {
        PyColor::from_rgb_val(self.tokens.card)
    }

    #[getter]
    pub fn card_foreground(&self) -> PyColor {
        PyColor::from_rgb_val(self.tokens.card_foreground)
    }

    #[getter]
    pub fn primary(&self) -> PyColor {
        PyColor::from_rgb_val(self.tokens.primary)
    }

    #[getter]
    pub fn primary_foreground(&self) -> PyColor {
        PyColor::from_rgb_val(self.tokens.primary_foreground)
    }

    #[getter]
    pub fn secondary(&self) -> PyColor {
        PyColor::from_rgb_val(self.tokens.secondary)
    }

    #[getter]
    pub fn secondary_foreground(&self) -> PyColor {
        PyColor::from_rgb_val(self.tokens.secondary_foreground)
    }

    #[getter]
    pub fn muted(&self) -> PyColor {
        PyColor::from_rgb_val(self.tokens.muted)
    }

    #[getter]
    pub fn muted_foreground(&self) -> PyColor {
        PyColor::from_rgb_val(self.tokens.muted_foreground)
    }

    #[getter]
    pub fn border(&self) -> PyColor {
        PyColor::from_rgb_val(self.tokens.border)
    }

    #[getter]
    pub fn focus_ring(&self) -> PyColor {
        PyColor::from_rgb_val(self.tokens.focus_ring)
    }

    #[getter]
    pub fn danger(&self) -> PyColor {
        PyColor::from_rgb_val(self.tokens.danger)
    }

    #[getter]
    pub fn success(&self) -> PyColor {
        PyColor::from_rgb_val(self.tokens.success)
    }

    #[getter]
    pub fn warning(&self) -> PyColor {
        PyColor::from_rgb_val(self.tokens.warning)
    }

    #[getter]
    pub fn radius_small(&self) -> i32 {
        self.tokens.radius_small
    }

    #[getter]
    pub fn radius_medium(&self) -> i32 {
        self.tokens.radius_medium
    }

    #[getter]
    pub fn spacing_unit(&self) -> i32 {
        self.tokens.spacing_unit
    }

    fn __repr__(&self) -> String {
        format!("Theme({:?})", self.tokens.name.as_str())
    }
}

fn extract_theme_tokens(theme: Option<&Bound<'_, PyAny>>) -> MfltkResult<ThemeTokens> {
    let Some(obj) = theme else {
        return Ok(ZINC_DARK);
    };
    if let Ok(name) = obj.extract::<String>() {
        return resolve_theme_by_name(&name);
    }
    if let Ok(py_theme) = obj.extract::<PyRef<'_, PyTheme>>() {
        return Ok(py_theme.tokens);
    }
    Err(MfltkError::General(
        "Invalid theme: expected 'zinc-light', 'zinc-dark', or a Theme instance.".to_string(),
    ))
}

/// Cancellable handle returned by `App.every(...)` for repeating GUI timers.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Timer {
    active: Rc<Cell<bool>>,
}

#[pymethods]
impl Timer {
    pub fn stop(&self) -> PyResult<()> {
        runtime::ensure_gui_thread()?;
        self.active.set(false);
        Ok(())
    }

    #[getter]
    pub fn is_active(&self) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        Ok(self.active.get())
    }

    fn __repr__(&self) -> String {
        format!("Timer(active={})", self.active.get())
    }
}

/// Singleton GUI application controller bound to the initializing main thread.
#[pyclass(module = "modernfltk", unsendable)]
pub struct App;

#[pymethods]
impl App {
    #[new]
    #[pyo3(signature = (theme=None, font=None, mono_font=None, locale=None))]
    pub fn new(
        theme: Option<&Bound<'_, PyAny>>,
        font: Option<&str>,
        mono_font: Option<&str>,
        locale: Option<&str>,
    ) -> PyResult<Self> {
        let initial_tokens = extract_theme_tokens(theme)?;
        if let Some(loc) = locale {
            crate::i18n::set_store_locale_only(loc)?;
        }
        runtime::init_app(initial_tokens, font, mono_font)?;
        Ok(Self)
    }

    pub fn set_locale<'py>(slf: Bound<'py, Self>, locale: &str) -> PyResult<Bound<'py, Self>> {
        runtime::set_active_locale(locale)?;
        Ok(slf)
    }

    #[getter]
    pub fn locale(&self) -> PyResult<String> {
        runtime::ensure_gui_thread()?;
        Ok(crate::i18n::active_locale())
    }

    #[pyo3(signature = (family=None, bold_family=None, mono_family=None))]
    pub fn set_font<'py>(
        slf: Bound<'py, Self>,
        family: Option<&str>,
        bold_family: Option<&str>,
        mono_family: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        if family.is_none() && mono_family.is_none() {
            return Err(MfltkError::General(
                "App.set_font requires at least 'family' or 'mono_family'.".to_string(),
            )
            .into());
        }
        runtime::set_active_fonts(family, bold_family, mono_family)?;
        Ok(slf)
    }

    #[staticmethod]
    pub fn load_font(path: &str) -> PyResult<String> {
        Ok(runtime::load_custom_font(path)?)
    }

    #[staticmethod]
    pub fn available_fonts() -> PyResult<Vec<String>> {
        Ok(runtime::available_fonts()?)
    }

    #[getter]
    pub fn font_family(&self) -> PyResult<String> {
        let (ui, _) = runtime::active_fonts()?;
        Ok(ui)
    }

    #[getter]
    pub fn mono_font_family(&self) -> PyResult<String> {
        let (_, mono) = runtime::active_fonts()?;
        Ok(mono)
    }

    pub fn set_theme<'py>(
        slf: Bound<'py, Self>,
        theme: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        runtime::ensure_gui_thread()?;
        let tokens = extract_theme_tokens(Some(theme))?;
        runtime::set_active_theme(tokens)?;
        Ok(slf)
    }

    #[getter]
    pub fn theme(&self) -> PyResult<PyTheme> {
        let tokens = runtime::current_theme()?;
        Ok(PyTheme { tokens })
    }

    #[getter]
    pub fn theme_name(&self) -> PyResult<String> {
        let tokens = runtime::current_theme()?;
        Ok(tokens.name.as_str().to_string())
    }

    pub fn after<'py>(
        slf: Bound<'py, Self>,
        delay_ms: u64,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        runtime::ensure_gui_thread()?;
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "App.after expects a zero-argument callable.".to_string(),
            )
            .into());
        }
        runtime::schedule_after(delay_ms, callback.clone().unbind())?;
        Ok(slf)
    }

    /// Registers a repeating interval timer on the GUI thread and returns a cancellable `Timer`.
    pub fn every(&self, interval_ms: u64, callback: &Bound<'_, PyAny>) -> PyResult<Timer> {
        runtime::ensure_gui_thread()?;
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "App.every expects a zero-argument callable.".to_string(),
            )
            .into());
        }
        let active = runtime::schedule_repeating(interval_ms, callback.clone().unbind())?;
        Ok(Timer { active })
    }

    /// Thread-safe static method: posts a zero-argument callable from ANY thread (such as a background
    /// worker thread) to be executed safely on the GUI main thread.
    #[staticmethod]
    pub fn post(callback: &Bound<'_, PyAny>) -> PyResult<()> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "App.post expects a zero-argument callable.".to_string(),
            )
            .into());
        }
        runtime::post_to_main_thread(callback.clone().unbind())?;
        Ok(())
    }

    /// Spawns `func` on a background worker thread while the GUI event loop releases the GIL,
    /// delivering `on_progress`, `on_done`, and `on_error` safely on the GUI main thread.
    #[pyo3(signature = (func, *args, window=None, on_progress=None, on_done=None, on_error=None, pass_context=None, **kwargs))]
    #[allow(clippy::too_many_arguments)]
    pub fn spawn<'py>(
        &self,
        py: Python<'py>,
        func: &Bound<'py, PyAny>,
        args: &Bound<'py, pyo3::types::PyTuple>,
        window: Option<&Window>,
        on_progress: Option<&Bound<'py, PyAny>>,
        on_done: Option<&Bound<'py, PyAny>>,
        on_error: Option<&Bound<'py, PyAny>>,
        pass_context: Option<&Bound<'py, PyAny>>,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<TaskHandle> {
        task_runner::spawn_background_task(
            py,
            func,
            args,
            window,
            on_progress,
            on_done,
            on_error,
            pass_context,
            kwargs,
        )
    }

    /// Restores and continuously persists the active `theme` and `locale` in `storage`.
    #[pyo3(signature = (storage, key="app_preferences"))]
    pub fn persist_preferences<'py>(
        slf: Bound<'py, Self>,
        py: Python<'py>,
        storage: &AppStorage,
        key: &str,
    ) -> PyResult<Bound<'py, Self>> {
        let trimmed = key.trim();
        if trimmed.is_empty() {
            return Err(MfltkError::General(
                "App.persist_preferences key cannot be empty.".to_string(),
            )
            .into());
        }
        runtime::bind_app_preferences_storage(py, storage, trimmed)?;
        Ok(slf)
    }

    /// Drains any pending tasks posted via `App.post` on the GUI main thread.
    pub fn flush(&self) -> PyResult<()> {
        runtime::drain_posted_tasks()?;
        Ok(())
    }

    #[staticmethod]
    pub fn clipboard_set(text: &str) -> PyResult<()> {
        runtime::clipboard_set_text(text)?;
        Ok(())
    }

    #[staticmethod]
    pub fn clipboard_get() -> PyResult<String> {
        Ok(runtime::clipboard_get_text()?)
    }

    /// Configures whether closing/hiding the last visible window terminates `App.run()` even when
    /// a `SystemTray` is active (`False` by default so tray apps stay resident in the background).
    #[pyo3(signature = (enabled=true))]
    pub fn quit_on_last_window_closed<'py>(
        slf: Bound<'py, Self>,
        enabled: bool,
    ) -> PyResult<Bound<'py, Self>> {
        runtime::set_quit_on_last_window_closed(enabled)?;
        Ok(slf)
    }

    #[getter]
    pub fn quits_on_last_window_closed(&self) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        Ok(runtime::is_quit_on_last_window_closed())
    }

    #[getter]
    pub fn open_window_count(&self) -> PyResult<usize> {
        runtime::ensure_gui_thread()?;
        Ok(runtime::open_window_count())
    }

    #[getter]
    pub fn has_active_trays(&self) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        Ok(crate::widgets::tray::has_active_trays())
    }

    pub fn quit(&self) -> PyResult<()> {
        runtime::close_all_windows()?;
        Ok(())
    }

    #[pyo3(signature = (allow_restart=false))]
    pub fn run(&self, py: Python<'_>, allow_restart: bool) -> PyResult<()> {
        runtime::run_event_loop(py, allow_restart)
    }

    #[getter]
    pub fn callback_error_count(&self) -> PyResult<usize> {
        let (count, _) = runtime::callback_error_stats()?;
        Ok(count)
    }

    #[getter]
    pub fn last_callback_error(&self) -> PyResult<Option<String>> {
        let (_, msg) = runtime::callback_error_stats()?;
        Ok(msg)
    }

    fn __repr__(&self) -> String {
        let name = runtime::current_theme()
            .map(|t| t.name.as_str().to_string())
            .unwrap_or_else(|_| "uninitialized".to_string());
        format!("App(theme={name:?})")
    }
}

#[pymodule]
#[pyo3(name = "_core")]
fn _core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    error::register_exceptions(m)?;
    m.add_class::<App>()?;
    m.add_class::<I18n>()?;
    m.add_class::<AppStorage>()?;
    m.add_class::<Notification>()?;
    m.add_class::<TaskContext>()?;
    m.add_class::<TaskHandle>()?;
    m.add_class::<Timer>()?;
    m.add_class::<State>()?;
    m.add_class::<Window>()?;
    m.add_class::<Modal>()?;
    m.add_class::<TitleBar>()?;
    m.add_class::<SystemTray>()?;
    m.add_class::<GlobalHotkey>()?;
    m.add_class::<CommandPalette>()?;
    m.add_class::<Sidebar>()?;
    m.add_class::<Drawer>()?;
    m.add_class::<Breadcrumb>()?;
    m.add_class::<Pagination>()?;
    m.add_class::<TagInput>()?;
    m.add_class::<Spinner>()?;
    m.add_class::<Skeleton>()?;
    m.add_class::<DataGrid>()?;
    m.add_class::<CodeBlock>()?;
    m.add_class::<Terminal>()?;
    m.add_class::<MarkdownView>()?;
    m.add_class::<FilePicker>()?;
    m.add_class::<FolderPicker>()?;
    m.add_class::<ComboBox>()?;
    m.add_class::<MultiSelect>()?;
    m.add_class::<Steps>()?;
    m.add_class::<Timeline>()?;
    m.add_class::<Transfer>()?;
    m.add_class::<Form>()?;
    m.add_class::<FormField>()?;
    m.add_class::<TimePicker>()?;
    m.add_class::<RangeSlider>()?;
    m.add_class::<EmptyState>()?;
    m.add_class::<Avatar>()?;
    m.add_class::<Kbd>()?;
    m.add_class::<MenuBar>()?;
    m.add_class::<ContextMenu>()?;
    m.add_class::<Flex>()?;
    m.add_class::<Card>()?;
    m.add_class::<Grid>()?;
    m.add_class::<Scroll>()?;
    m.add_class::<SplitPane>()?;
    m.add_class::<Tabs>()?;
    m.add_class::<Tab>()?;
    m.add_class::<Accordion>()?;
    m.add_class::<Collapsible>()?;
    m.add_class::<Popover>()?;
    m.add_class::<Calendar>()?;
    m.add_class::<DatePicker>()?;
    m.add_class::<ColorPicker>()?;
    m.add_class::<Canvas>()?;
    m.add_class::<DrawContext>()?;
    m.add_class::<SegmentedControl>()?;
    m.add_class::<StatCard>()?;
    m.add_class::<Sparkline>()?;
    m.add_class::<LineChart>()?;
    m.add_class::<BarChart>()?;
    m.add_class::<DonutChart>()?;
    m.add_class::<Gauge>()?;
    m.add_class::<Separator>()?;
    m.add_class::<Spacer>()?;
    m.add_class::<StatusBar>()?;
    m.add_class::<Toast>()?;
    m.add_class::<Tooltip>()?;
    m.add_class::<Text>()?;
    m.add_class::<Icon>()?;
    m.add_class::<Image>()?;
    m.add_class::<Badge>()?;
    m.add_class::<Alert>()?;
    m.add_class::<ProgressBar>()?;
    m.add_class::<Button>()?;
    m.add_class::<PrimaryButton>()?;
    m.add_class::<SecondaryButton>()?;
    m.add_class::<Input>()?;
    m.add_class::<Textarea>()?;
    m.add_class::<Checkbox>()?;
    m.add_class::<Switch>()?;
    m.add_class::<RadioGroup>()?;
    m.add_class::<Select>()?;
    m.add_class::<Slider>()?;
    m.add_class::<NumberInput>()?;
    m.add_class::<ListView>()?;
    m.add_class::<Table>()?;
    m.add_class::<TreeView>()?;
    m.add_class::<Dialog>()?;
    m.add_class::<PyTheme>()?;
    m.add_class::<PyColor>()?;
    m.add_class::<PySpacing>()?;
    m.add_class::<Event>()?;
    Ok(())
}
