use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::theme::ThemeTokens;
use crate::widgets::{ChildElement, ContainerFrame, LayoutConstraints};
use fltk::enums::{Font, FrameType, Key, Shortcut};
use fltk::menu::MenuFlag;
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

/// Parses human-friendly shortcut specs like `"Ctrl+S"`, `"Ctrl+Shift+P"`, `"Alt+F4"`, `"F5"`, `"Escape"`.
pub fn parse_shortcut_spec(spec: &str) -> MfltkResult<Shortcut> {
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return Ok(Shortcut::None);
    }
    let mut shortcut = Shortcut::None;
    let mut has_primary_key = false;

    for raw_part in trimmed.split('+') {
        let part = raw_part.trim();
        let lower = part.to_ascii_lowercase();
        match lower.as_str() {
            "ctrl" | "control" => shortcut |= Shortcut::Ctrl,
            "cmd" | "command" | "meta" | "super" => shortcut |= Shortcut::Command,
            "shift" => shortcut |= Shortcut::Shift,
            "alt" | "option" => shortcut |= Shortcut::Alt,
            "enter" | "return" => {
                shortcut = shortcut | Key::Enter;
                has_primary_key = true;
            }
            "esc" | "escape" => {
                shortcut = shortcut | Key::Escape;
                has_primary_key = true;
            }
            "tab" => {
                shortcut = shortcut | Key::Tab;
                has_primary_key = true;
            }
            "space" => {
                shortcut = shortcut | ' ';
                has_primary_key = true;
            }
            "backspace" => {
                shortcut = shortcut | Key::BackSpace;
                has_primary_key = true;
            }
            "del" | "delete" => {
                shortcut = shortcut | Key::Delete;
                has_primary_key = true;
            }
            "up" => {
                shortcut = shortcut | Key::Up;
                has_primary_key = true;
            }
            "down" => {
                shortcut = shortcut | Key::Down;
                has_primary_key = true;
            }
            "left" => {
                shortcut = shortcut | Key::Left;
                has_primary_key = true;
            }
            "right" => {
                shortcut = shortcut | Key::Right;
                has_primary_key = true;
            }
            "home" => {
                shortcut = shortcut | Key::Home;
                has_primary_key = true;
            }
            "end" => {
                shortcut = shortcut | Key::End;
                has_primary_key = true;
            }
            "pageup" | "pgup" => {
                shortcut = shortcut | Key::PageUp;
                has_primary_key = true;
            }
            "pagedown" | "pgdn" => {
                shortcut = shortcut | Key::PageDown;
                has_primary_key = true;
            }
            s if s.starts_with('f') && s.len() >= 2 => {
                if let Ok(fnum) = s[1..].parse::<i32>() {
                    if (1..=12).contains(&fnum) {
                        shortcut = shortcut | Key::from_i32(Key::F1.bits() + fnum - 1);
                        has_primary_key = true;
                        continue;
                    }
                }
                return Err(MfltkError::General(format!(
                    "Invalid function key '{part}' in shortcut '{spec}'."
                )));
            }
            s if s.chars().count() == 1 => {
                if let Some(ch) = s.chars().next() {
                    shortcut = shortcut | ch.to_ascii_lowercase();
                    has_primary_key = true;
                }
            }
            _ => {
                return Err(MfltkError::General(format!(
                    "Invalid key token '{part}' in shortcut '{spec}'."
                )));
            }
        }
    }

    if !has_primary_key {
        return Err(MfltkError::General(format!(
            "Shortcut '{spec}' must include a non-modifier key (e.g. 'Ctrl+S', 'F5')."
        )));
    }
    Ok(shortcut)
}

fn style_menubar(bar: &mut fltk::menu::MenuBar, palette: &ThemeTokens) {
    bar.set_frame(FrameType::FlatBox);
    bar.set_color(palette.card.to_fltk());
    bar.set_text_color(palette.foreground.to_fltk());
    bar.set_selection_color(palette.secondary.to_fltk());
    bar.set_text_font(Font::Helvetica);
    bar.set_text_size(14);
}

/// Themed desktop application MenuBar supporting hierarchical `"File/Save"` paths and keyboard shortcuts.
#[pyclass(module = "modernfltk", unsendable)]
pub struct MenuBar {
    widget_id: String,
    bar: fltk::menu::MenuBar,
    lifecycle: Rc<WindowLifecycle>,
    #[allow(dead_code)]
    parent: ContainerFrame,
    #[allow(dead_code)]
    constraints: Rc<RefCell<LayoutConstraints>>,
    callbacks: Rc<RefCell<Vec<Py<PyAny>>>>,
}

impl MenuBar {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.bar.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "MenuBar '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl MenuBar {
    #[new]
    pub fn new() -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("menubar")?;
        let lifecycle = parent.lifecycle();
        let palette = runtime::current_theme()?;

        let mut bar = fltk::menu::MenuBar::default().with_size(240, 32);
        style_menubar(&mut bar, &palette);
        bar.super_draw(true);
        bar.super_draw_first(true);
        bar.draw(|b| {
            let tokens = runtime::current_theme_unchecked();
            fltk::draw::draw_rect_fill(
                b.x(),
                b.y() + b.h() - 1,
                b.w(),
                1,
                tokens.border.to_fltk(),
            );
        });
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let callbacks: Rc<RefCell<Vec<Py<PyAny>>>> = Rc::new(RefCell::new(Vec::new()));

        let mut bar_for_theme = bar.clone();
        runtime::register_window_refresh_hook(lifecycle.window_id, move |tokens| {
            if !bar_for_theme.was_deleted() {
                style_menubar(&mut bar_for_theme, tokens);
                bar_for_theme.redraw();
            }
        })?;

        let cbs_for_cleanup = Rc::clone(&callbacks);
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if let Ok(mut list) = cbs_for_cleanup.try_borrow_mut() {
                list.clear();
            }
        })?;

        let mut constraints_val = LayoutConstraints::new(240, 32, false, true);
        constraints_val.explicit_height = Some(32);
        let constraints = Rc::new(RefCell::new(constraints_val));

        parent.add_child(ChildElement::leaf(
            bar.as_base_widget(),
            Rc::clone(&constraints),
        ))?;

        Ok(Self {
            widget_id,
            bar,
            lifecycle,
            parent,
            constraints,
            callbacks,
        })
    }

    #[pyo3(signature = (path, callback, shortcut=None, divider=false))]
    pub fn add<'py>(
        slf: Bound<'py, Self>,
        path: &str,
        callback: &Bound<'py, PyAny>,
        shortcut: Option<&str>,
        divider: bool,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "MenuBar.add expects a callable accepting an Event parameter.".to_string(),
                )
                .into());
            }
            let (clean_path, parsed_sc) = if let Some(sc_str) = shortcut {
                (path.to_string(), parse_shortcut_spec(sc_str)?)
            } else if let Some((left, right)) = path.split_once('\t') {
                (left.to_string(), parse_shortcut_spec(right)?)
            } else {
                (path.to_string(), Shortcut::None)
            };

            let cb_py = callback.clone().unbind();
            let cb_slot_idx = {
                let mut list = this.callbacks.borrow_mut();
                let idx = list.len();
                list.push(cb_py);
                idx
            };

            let cbs_ref = Rc::clone(&this.callbacks);
            let wid = this.widget_id.clone();
            let path_label = clean_path.clone();
            let flag = if divider {
                MenuFlag::MenuDivider
            } else {
                MenuFlag::Normal
            };

            let mut bar = this.bar.clone();
            bar.add(&clean_path, parsed_sc, flag, move |_m| {
                let maybe_cb = Python::with_gil(|py| {
                    cbs_ref
                        .borrow()
                        .get(cb_slot_idx)
                        .map(|c| c.clone_ref(py))
                });
                if let Some(cb) = maybe_cb {
                    let ev = Event::new(wid.clone(), "menu", None, None).with_text(path_label.clone());
                    runtime::dispatch_event(&cb, ev);
                }
            });
            bar.redraw();
        }
        Ok(slf)
    }

    pub fn clear<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.callbacks.borrow_mut().clear();
            let mut bar = this.bar.clone();
            bar.clear();
            bar.redraw();
        }
        Ok(slf)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let b = &self.bar;
        Ok((b.x(), b.y(), b.w(), b.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.widget_id.clone())
    }
}

#[derive(Clone)]
pub struct ContextMenuItemSpec {
    pub label: String,
    pub icon: Option<String>,
    pub shortcut: Shortcut,
    pub shortcut_hint: Option<String>,
    pub disabled: bool,
    pub divider_after: bool,
    pub callback: Option<Rc<dyn Fn()>>,
}

/// Reusable right-click ContextMenu attachable to any Window or Widget, rendered via ModernFltk's
/// custom rounded `WindowOverlayHost` with optional vector icons, shortcuts, and disabled states.
#[pyclass(module = "modernfltk", unsendable)]
#[derive(Clone)]
pub struct ContextMenu {
    pub items: Rc<RefCell<Vec<ContextMenuItemSpec>>>,
    callbacks: Rc<RefCell<Vec<Py<PyAny>>>>,
}

impl ContextMenu {
    pub fn popup_in_window_id(&self, window_id: u64, x: i32, y: i32) {
        let specs = self.items.borrow().clone();
        if specs.is_empty() {
            return;
        }
        let Some((overlay_host, win_w, win_h)) = runtime::window_overlay_and_size(window_id) else {
            return;
        };

        let menu_items: Vec<crate::widgets::overlay::OverlayMenuItem> = specs
            .iter()
            .map(|it| crate::widgets::overlay::OverlayMenuItem {
                label: it.label.clone(),
                icon: it.icon.clone(),
                shortcut_hint: it.shortcut_hint.clone(),
                checked: false,
                disabled: it.disabled,
                divider_after: it.divider_after,
            })
            .collect();

        let specs_for_pick = specs;
        let on_pick: Rc<dyn Fn(usize)> = Rc::new(move |idx: usize| {
            if let Some(spec) = specs_for_pick.get(idx) {
                if !spec.disabled {
                    if let Some(ref action) = spec.callback {
                        action();
                    }
                }
            }
        });

        overlay_host.open_menu(x, y, 160, 0, win_w, win_h, menu_items, None, on_pick, None);
    }
}

#[pymethods]
impl ContextMenu {
    #[new]
    pub fn new() -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        Ok(Self {
            items: Rc::new(RefCell::new(Vec::new())),
            callbacks: Rc::new(RefCell::new(Vec::new())),
        })
    }

    #[pyo3(signature = (label, callback, shortcut=None, divider=false, icon=None, disabled=false))]
    pub fn add<'py>(
        slf: Bound<'py, Self>,
        label: &str,
        callback: &Bound<'py, PyAny>,
        shortcut: Option<&str>,
        divider: bool,
        icon: Option<&str>,
        disabled: bool,
    ) -> PyResult<Bound<'py, Self>> {
        runtime::ensure_gui_thread()?;
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "ContextMenu.add expects a callable accepting an Event parameter.".to_string(),
            )
            .into());
        }
        if let Some(ic) = icon {
            let pal = runtime::current_theme()?;
            let _ = crate::widgets::image::build_icon_svg_markup(ic, pal.foreground)?;
        }
        let (parsed_sc, sc_hint) = match shortcut {
            Some(s) if !s.trim().is_empty() => (parse_shortcut_spec(s)?, Some(s.trim().to_string())),
            _ => (Shortcut::None, None),
        };
        {
            let this = slf.borrow();
            let cb_py = callback.clone().unbind();
            let cb_idx = {
                let mut list = this.callbacks.borrow_mut();
                let idx = list.len();
                list.push(cb_py);
                idx
            };
            let cbs_rc = Rc::clone(&this.callbacks);
            let lbl = label.to_string();
            this.items.borrow_mut().push(ContextMenuItemSpec {
                label: label.to_string(),
                icon: icon.map(|s| s.trim().to_string()),
                shortcut: parsed_sc,
                shortcut_hint: sc_hint,
                disabled,
                divider_after: divider,
                callback: Some(Rc::new(move || {
                    let maybe_cb = Python::with_gil(|py| {
                        cbs_rc.borrow().get(cb_idx).map(|c| c.clone_ref(py))
                    });
                    if let Some(cb) = maybe_cb {
                        let ev = Event::new("context-menu", "menu", None, None)
                            .with_text(lbl.clone());
                        runtime::dispatch_event(&cb, ev);
                    }
                })),
            });
        }
        Ok(slf)
    }

    pub fn separator<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        runtime::ensure_gui_thread()?;
        {
            let this = slf.borrow();
            let mut items = this.items.borrow_mut();
            if let Some(last) = items.last_mut() {
                last.divider_after = true;
            }
        }
        Ok(slf)
    }

    pub fn add_separator<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        Self::separator(slf)
    }

    #[pyo3(signature = (x=None, y=None))]
    pub fn popup(&self, x: Option<i32>, y: Option<i32>) -> PyResult<()> {
        runtime::ensure_gui_thread()?;
        if let Some(win_id) = runtime::first_open_window_id() {
            let px = x.unwrap_or_else(fltk::app::event_x);
            let py = y.unwrap_or_else(fltk::app::event_y);
            self.popup_in_window_id(win_id, px, py);
        }
        Ok(())
    }

    pub fn clear<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        runtime::ensure_gui_thread()?;
        {
            let this = slf.borrow();
            this.items.borrow_mut().clear();
            this.callbacks.borrow_mut().clear();
        }
        Ok(slf)
    }

    #[getter]
    pub fn item_count(&self) -> PyResult<usize> {
        runtime::ensure_gui_thread()?;
        Ok(self.items.borrow().len())
    }
}
