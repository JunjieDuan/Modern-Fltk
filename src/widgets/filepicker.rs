use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::dialog::run_native_file_dialog;
use crate::widgets::image::draw_tinted_icon;
use crate::widgets::menu::ContextMenu;
use crate::widgets::{
    is_keyboard_focus_event, request_widget_redraw, set_constraints_col_span, set_constraints_flex,
    set_constraints_visible, set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::dialog::FileDialogType;
use fltk::draw;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerMode {
    OpenFile,
    SaveFile,
    Folder,
}

impl PickerMode {
    pub fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "open" | "file" | "open_file" => Ok(Self::OpenFile),
            "save" | "save_file" => Ok(Self::SaveFile),
            "folder" | "dir" | "directory" | "choose_folder" => Ok(Self::Folder),
            other => Err(MfltkError::General(format!(
                "Invalid FilePicker mode '{other}': expected 'open', 'save', or 'folder'."
            ))),
        }
    }

    pub fn dialog_type(self) -> FileDialogType {
        match self {
            Self::OpenFile => FileDialogType::BrowseFile,
            Self::SaveFile => FileDialogType::BrowseSaveFile,
            Self::Folder => FileDialogType::BrowseDir,
        }
    }

    pub fn icon_name(self) -> &'static str {
        match self {
            Self::OpenFile | Self::SaveFile => "file",
            Self::Folder => "folder",
        }
    }

    pub fn default_placeholder_key(self) -> &'static str {
        match self {
            Self::OpenFile | Self::SaveFile => "@mfltk.filepicker.placeholder_file",
            Self::Folder => "@mfltk.filepicker.placeholder_folder",
        }
    }

    pub fn default_title_key(self) -> &'static str {
        match self {
            Self::OpenFile => "@mfltk.filepicker.title_open",
            Self::SaveFile => "@mfltk.filepicker.title_save",
            Self::Folder => "@mfltk.filepicker.title_folder",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PickerHoverZone {
    None,
    Body,
    ClearBtn,
    BrowseBtn,
}

struct FilePickerState {
    widget_id: String,
    mode: PickerMode,
    value: String,
    placeholder_override: Option<String>,
    button_override: Option<String>,
    dialog_title: Option<String>,
    filter: Option<String>,
    directory: Option<String>,
    clearable: bool,
    radius: Option<i32>,
    invalid: bool,
    hover_zone: PickerHoverZone,
    focused: bool,
    disabled: bool,
    parent_is_card: bool,
    on_change: Option<Py<PyAny>>,
}

impl FilePickerState {
    fn resolved_placeholder(&self) -> String {
        match self.placeholder_override {
            Some(ref s) => s.clone(),
            None => crate::i18n::translate_key(self.mode.default_placeholder_key()),
        }
    }

    fn resolved_button_label(&self) -> String {
        match self.button_override {
            Some(ref s) => s.clone(),
            None => crate::i18n::translate_key("@mfltk.filepicker.browse"),
        }
    }

    fn resolved_dialog_title(&self) -> String {
        match self.dialog_title {
            Some(ref s) => s.clone(),
            None => crate::i18n::translate_key(self.mode.default_title_key()),
        }
    }
}

fn measure_browse_btn_width(label: &str) -> i32 {
    draw::set_font(Font::HelveticaBold, 12);
    let (mw, _) = draw::measure(label, false);
    let fb = (label.chars().count() as i32) * 8;
    let tw = if mw > 0 { mw } else { fb };
    (tw + 20).clamp(52, 136)
}

fn elide_middle_path(path: &str, max_w: i32) -> String {
    if path.is_empty() || max_w <= 16 {
        return path.to_string();
    }
    draw::set_font(Font::Helvetica, 13);
    let (full_w, _) = draw::measure(path, false);
    if full_w <= max_w {
        return path.to_string();
    }
    let chars: Vec<char> = path.chars().collect();
    if chars.len() <= 10 {
        return path.to_string();
    }
    // Keep filename tail visible while eliding middle segments (`D:\...\models\weights.bin`)
    let mut keep_tail = (chars.len() / 2).clamp(6, 28);
    let mut keep_head = (chars.len() / 4).clamp(4, 18);
    while keep_head + keep_tail >= chars.len() && keep_tail > 4 {
        keep_tail -= 1;
    }
    loop {
        let head: String = chars[..keep_head].iter().collect();
        let tail: String = chars[chars.len() - keep_tail..].iter().collect();
        let candidate = format!("{head}...{tail}");
        let (cw, _) = draw::measure(&candidate, false);
        if cw <= max_w || (keep_head <= 3 && keep_tail <= 5) {
            return candidate;
        }
        if keep_tail > keep_head + 4 && keep_tail > 6 {
            keep_tail -= 2;
        } else if keep_head > 3 {
            keep_head -= 1;
        } else {
            keep_tail = keep_tail.saturating_sub(2).max(4);
            break;
        }
    }
    let head: String = chars[..keep_head.min(chars.len())].iter().collect();
    let tail: String = chars[chars.len().saturating_sub(keep_tail)..].iter().collect();
    format!("{head}...{tail}")
}

type ZoneRect = (i32, i32, i32, i32);

fn compute_picker_zones(
    wx: i32,
    wy: i32,
    ww: i32,
    wh: i32,
    btn_label: &str,
    has_clear: bool,
) -> (ZoneRect, Option<ZoneRect>) {
    let bw = measure_browse_btn_width(btn_label).min((ww / 2).max(44));
    let bh = (wh - 8).max(20);
    let bx = wx + ww - bw - 4;
    let by = wy + (wh - bh) / 2;
    let browse_rect = (bx, by, bw, bh);

    let clear_rect = if has_clear && ww > bw + 72 {
        let cs = 20;
        let cx = bx - cs - 6;
        let cy = wy + (wh - cs) / 2;
        Some((cx, cy, cs, cs))
    } else {
        None
    };
    (browse_rect, clear_rect)
}

fn emit_picker_change(
    state: &Rc<RefCell<FilePickerState>>,
    mx: Option<i32>,
    my: Option<i32>,
) {
    let extracted = Python::with_gil(|py| {
        let st = state.borrow();
        st.on_change
            .as_ref()
            .map(|cb| (cb.clone_ref(py), st.widget_id.clone(), st.value.clone()))
    });
    if let Some((cb, wid, val)) = extracted {
        let ev = Event::new(wid, "change", mx, my).with_text(val);
        runtime::dispatch_event(&cb, ev);
    }
}

fn trigger_browse_dialog(
    state: &Rc<RefCell<FilePickerState>>,
    widget: &fltk::widget::Widget,
    mx: Option<i32>,
    my: Option<i32>,
) -> MfltkResult<Option<String>> {
    let (kind, title, filter, directory) = {
        let st = state.borrow();
        if st.disabled {
            return Ok(None);
        }
        (
            st.mode.dialog_type(),
            st.resolved_dialog_title(),
            if st.mode == PickerMode::Folder {
                None
            } else {
                st.filter.clone()
            },
            st.directory.clone(),
        )
    };
    let chosen = run_native_file_dialog(
        kind,
        &title,
        filter.as_deref(),
        directory.as_deref(),
    )?;
    if let Some(ref new_path) = chosen {
        let changed = {
            let mut st = state.borrow_mut();
            let diff = st.value != *new_path;
            st.value = new_path.clone();
            diff
        };
        request_widget_redraw(widget);
        if changed {
            emit_picker_change(state, mx, my);
        }
    }
    Ok(chosen)
}

#[derive(Clone)]
struct FilePickerCore {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<FilePickerState>>,
    i18n_ph_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_ph_hook: Rc<Cell<bool>>,
    i18n_btn_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_btn_hook: Rc<Cell<bool>>,
}

impl FilePickerCore {
    #[allow(clippy::too_many_arguments)]
    fn create(
        value: &str,
        placeholder: Option<&str>,
        mode: PickerMode,
        filter: Option<&str>,
        directory: Option<&str>,
        clearable: bool,
        title: Option<&str>,
        id_prefix: &str,
    ) -> MfltkResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id(id_prefix)?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let iw = 320;
        let ih = 36;
        let mut fltk_widget = fltk::widget::Widget::new(0, 0, iw, ih, None);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk_widget.visible_focus(true);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(FilePickerState {
            widget_id: widget_id.clone(),
            mode,
            value: value.to_string(),
            placeholder_override: placeholder.map(str::to_string),
            button_override: None,
            dialog_title: title.map(str::to_string),
            filter: filter.map(str::to_string),
            directory: directory.map(str::to_string),
            clearable,
            radius: None,
            invalid: false,
            hover_zone: PickerHoverZone::None,
            focused: false,
            disabled: false,
            parent_is_card,
            on_change: None,
        }));

        let st_draw = Rc::clone(&state);
        fltk_widget.draw(move |w| {
            let pal = runtime::current_theme_unchecked();
            let (mode, val, ph, btn_lbl, clearable_flag, custom_r, inv, hov, foc, dis, is_card) = {
                let st = st_draw.borrow();
                (
                    st.mode,
                    st.value.clone(),
                    st.resolved_placeholder(),
                    st.resolved_button_label(),
                    st.clearable,
                    st.radius,
                    st.invalid,
                    st.hover_zone,
                    st.focused,
                    st.disabled,
                    st.parent_is_card,
                )
            };

            let outer_surface = if is_card { pal.card } else { pal.background };
            primitives::clear_surface(w.x(), w.y(), w.w(), w.h(), outer_surface);

            let r = custom_r.unwrap_or(pal.radius_small);
            let box_bg = if dis { pal.disabled_bg } else { pal.input_bg };
            let box_border = if dis {
                pal.disabled_border
            } else if inv {
                pal.danger
            } else if hov != PickerHoverZone::None {
                pal.muted_foreground
            } else {
                pal.border
            };

            primitives::draw_rounded_box(
                w.x(),
                w.y(),
                w.w(),
                w.h(),
                r,
                box_bg,
                Some(box_border),
            );

            if foc && !dis {
                primitives::draw_focus_ring(
                    w.x(),
                    w.y(),
                    w.w(),
                    w.h(),
                    r,
                    if inv { pal.danger } else { pal.focus_ring },
                );
            }

            // Left leading file/folder icon
            let ic_col = if dis {
                pal.disabled_foreground
            } else if val.is_empty() {
                pal.muted_foreground
            } else {
                pal.primary
            };
            let ic_x = w.x() + 10;
            let ic_y = w.y() + (w.h() - 16) / 2;
            draw_tinted_icon(mode.icon_name(), ic_x, ic_y, 16, ic_col);

            let show_clear = clearable_flag && !val.is_empty() && !dis;
            let (browse_rect, clear_rect) =
                compute_picker_zones(w.x(), w.y(), w.w(), w.h(), &btn_lbl, show_clear);

            // Text region between icon and clear/browse buttons
            let right_limit = clear_rect.map_or(browse_rect.0 - 8, |cr| cr.0 - 4);
            let tx = ic_x + 22;
            let tw = (right_limit - tx).max(0);
            if tw > 8 {
                if val.is_empty() {
                    primitives::draw_label_text(
                        &ph,
                        tx,
                        w.y(),
                        tw,
                        w.h(),
                        Font::Helvetica,
                        13,
                        if dis {
                            pal.disabled_foreground
                        } else {
                            pal.muted_foreground
                        },
                        Align::Left | Align::Inside | Align::Clip,
                    );
                } else {
                    let disp = elide_middle_path(&val, tw);
                    primitives::draw_label_text(
                        &disp,
                        tx,
                        w.y(),
                        tw,
                        w.h(),
                        Font::Helvetica,
                        13,
                        if dis {
                            pal.disabled_foreground
                        } else {
                            pal.foreground
                        },
                        Align::Left | Align::Inside | Align::Clip,
                    );
                }
            }

            // Optional clear 'x' button
            if let Some((cx, cy, cs, _)) = clear_rect {
                if hov == PickerHoverZone::ClearBtn {
                    primitives::draw_rounded_box(
                        cx,
                        cy,
                        cs,
                        cs,
                        cs / 2,
                        pal.secondary_hover,
                        None,
                    );
                }
                let xcol = if hov == PickerHoverZone::ClearBtn {
                    pal.foreground
                } else {
                    pal.muted_foreground
                };
                draw_tinted_icon("close", cx + (cs - 12) / 2, cy + (cs - 12) / 2, 12, xcol);
            }

            // Right integrated Browse pill button
            let (bx, by, bw, bh) = browse_rect;
            let btn_r = (r - 2).max(3);
            let (btn_bg, btn_fg, btn_bdr) = if dis {
                (pal.disabled_bg, pal.disabled_foreground, Some(pal.disabled_border))
            } else if hov == PickerHoverZone::BrowseBtn {
                (pal.secondary_hover, pal.foreground, Some(pal.border))
            } else {
                (pal.secondary, pal.secondary_foreground, Some(pal.border))
            };
            primitives::draw_rounded_box(bx, by, bw, bh, btn_r, btn_bg, btn_bdr);
            primitives::draw_label_text(
                &btn_lbl,
                bx + 6,
                by,
                (bw - 12).max(4),
                bh,
                Font::HelveticaBold,
                12,
                btn_fg,
                Align::Center | Align::Inside | Align::Clip,
            );
        });

        let st_handle = Rc::clone(&state);
        let lc_handle = Rc::clone(&lifecycle);
        fltk_widget.handle(move |w, ev| {
            if lc_handle.is_closed() {
                return false;
            }
            let hit_zone = |mx: i32, my: i32, st: &FilePickerState| -> PickerHoverZone {
                if mx < w.x() || mx >= w.x() + w.w() || my < w.y() || my >= w.y() + w.h() {
                    return PickerHoverZone::None;
                }
                let btn_lbl = st.resolved_button_label();
                let show_clear = st.clearable && !st.value.is_empty() && !st.disabled;
                let (br, cr) =
                    compute_picker_zones(w.x(), w.y(), w.w(), w.h(), &btn_lbl, show_clear);
                if mx >= br.0 && mx < br.0 + br.2 && my >= br.1 && my < br.1 + br.3 {
                    return PickerHoverZone::BrowseBtn;
                }
                if let Some(c) = cr {
                    if mx >= c.0 && mx < c.0 + c.2 && my >= c.1 && my < c.1 + c.3 {
                        return PickerHoverZone::ClearBtn;
                    }
                }
                PickerHoverZone::Body
            };

            match ev {
                FltkEvent::Enter | FltkEvent::Move => {
                    let (changed, active) = {
                        let mut st = st_handle.borrow_mut();
                        if st.disabled {
                            (false, false)
                        } else {
                            let z = hit_zone(runtime::ev_x(), runtime::ev_y(), &st);
                            let diff = st.hover_zone != z;
                            st.hover_zone = z;
                            (diff, z != PickerHoverZone::None)
                        }
                    };
                    if let Some(mut win) = w.window() {
                        win.set_cursor(if active { Cursor::Hand } else { Cursor::Default });
                    }
                    if changed {
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Leave => {
                    let changed = {
                        let mut st = st_handle.borrow_mut();
                        let diff = st.hover_zone != PickerHoverZone::None;
                        st.hover_zone = PickerHoverZone::None;
                        diff
                    };
                    if let Some(mut win) = w.window() {
                        win.set_cursor(Cursor::Default);
                    }
                    if changed {
                        request_widget_redraw(w);
                    }
                    true
                }
                FltkEvent::Focus => {
                    let ok = {
                        let mut st = st_handle.borrow_mut();
                        if st.disabled {
                            false
                        } else {
                            st.focused = is_keyboard_focus_event();
                            true
                        }
                    };
                    if ok {
                        request_widget_redraw(w);
                    }
                    ok
                }
                FltkEvent::Unfocus => {
                    st_handle.borrow_mut().focused = false;
                    request_widget_redraw(w);
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    let mx = runtime::ev_x();
                    let my = runtime::ev_y();
                    let zone = {
                        let mut st = st_handle.borrow_mut();
                        if st.disabled {
                            return false;
                        }
                        st.focused = false;
                        hit_zone(mx, my, &st)
                    };
                    let _ = w.take_focus();
                    if zone == PickerHoverZone::ClearBtn {
                        {
                            let mut st = st_handle.borrow_mut();
                            st.value.clear();
                            st.hover_zone = PickerHoverZone::Body;
                        }
                        request_widget_redraw(w);
                        emit_picker_change(&st_handle, Some(mx), Some(my));
                        return true;
                    }
                    if zone != PickerHoverZone::None && !runtime::is_simulating_event() {
                        let _ = trigger_browse_dialog(&st_handle, w, Some(mx), Some(my));
                    }
                    true
                }
                FltkEvent::Released if runtime::ev_mouse_button() == MouseButton::Left => true,
                FltkEvent::KeyDown => {
                    let key = runtime::ev_key();
                    if key == Key::BackSpace || key == Key::Delete {
                        let cleared = {
                            let mut st = st_handle.borrow_mut();
                            if !st.disabled && st.clearable && !st.value.is_empty() {
                                st.value.clear();
                                true
                            } else {
                                false
                            }
                        };
                        if cleared {
                            request_widget_redraw(w);
                            emit_picker_change(&st_handle, None, None);
                            return true;
                        }
                    }
                    if (key == Key::Enter || key == Key::from_char(' '))
                        && !runtime::is_simulating_event()
                    {
                        let _ = trigger_browse_dialog(&st_handle, w, None, None);
                        return true;
                    }
                    false
                }
                _ => false,
            }
        });

        let st_cleanup = Rc::clone(&state);
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if let Ok(mut st) = st_cleanup.try_borrow_mut() {
                st.on_change = None;
            }
        })?;

        let mut lc = LayoutConstraints::new(iw, ih, false, true);
        let st_inv = Rc::clone(&state);
        let w_inv = fltk_widget.clone();
        lc.set_invalid_hook = Some(Rc::new(move |inv| {
            st_inv.borrow_mut().invalid = inv;
            request_widget_redraw(&w_inv);
        }));
        let constraints = Rc::new(RefCell::new(lc));
        parent.add_child(ChildElement::leaf(
            fltk_widget.clone(),
            Rc::clone(&constraints),
        ))?;

        Ok(Self {
            widget_id,
            fltk_widget,
            lifecycle,
            parent,
            constraints,
            state,
            i18n_ph_slot: Rc::new(RefCell::new(None)),
            i18n_ph_hook: Rc::new(Cell::new(false)),
            i18n_btn_slot: Rc::new(RefCell::new(None)),
            i18n_btn_hook: Rc::new(Cell::new(false)),
        })
    }

    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "FilePicker '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }

    fn set_value(&self, path: &str) -> MfltkResult<()> {
        self.ensure_alive()?;
        self.state.borrow_mut().value = path.to_string();
        request_widget_redraw(&self.fltk_widget);
        Ok(())
    }

    fn clear_value(&self) -> MfltkResult<()> {
        self.set_value("")
    }

    fn set_placeholder(&self, placeholder: Option<&str>) -> MfltkResult<()> {
        self.ensure_alive()?;
        *self.i18n_ph_slot.borrow_mut() = None;
        self.state.borrow_mut().placeholder_override = placeholder.map(str::to_string);
        request_widget_redraw(&self.fltk_widget);
        Ok(())
    }

    fn bind_i18n_placeholder(&self, binding: crate::i18n::I18nBinding) -> MfltkResult<()> {
        self.ensure_alive()?;
        let st_rc = Rc::clone(&self.state);
        let w_clone = self.fltk_widget.clone();
        crate::i18n::bind_widget_i18n(
            self.lifecycle.window_id,
            &self.i18n_ph_slot,
            &self.i18n_ph_hook,
            binding,
            move |txt| {
                st_rc.borrow_mut().placeholder_override = Some(txt);
                request_widget_redraw(&w_clone);
            },
        )
    }

    fn set_button_label(&self, label: Option<&str>) -> MfltkResult<()> {
        self.ensure_alive()?;
        *self.i18n_btn_slot.borrow_mut() = None;
        self.state.borrow_mut().button_override = label.map(str::to_string);
        request_widget_redraw(&self.fltk_widget);
        Ok(())
    }

    fn bind_i18n_button(&self, binding: crate::i18n::I18nBinding) -> MfltkResult<()> {
        self.ensure_alive()?;
        let st_rc = Rc::clone(&self.state);
        let w_clone = self.fltk_widget.clone();
        crate::i18n::bind_widget_i18n(
            self.lifecycle.window_id,
            &self.i18n_btn_slot,
            &self.i18n_btn_hook,
            binding,
            move |txt| {
                st_rc.borrow_mut().button_override = Some(txt);
                request_widget_redraw(&w_clone);
            },
        )
    }

    fn set_radius(&self, radius: i32) -> MfltkResult<()> {
        if radius < 0 {
            return Err(MfltkError::Layout(format!(
                "FilePicker radius must be >= 0, got {radius}."
            )));
        }
        self.ensure_alive()?;
        self.state.borrow_mut().radius = Some(radius);
        request_widget_redraw(&self.fltk_widget);
        Ok(())
    }
}

/// Inline modern FilePicker form control supporting `'open'`, `'save'`, and `'folder'` modes,
/// localized placeholders & Browse button (`zh-CN` / `en-US` / `ja-JP`), middle-elided paths, and one-click clear.
#[pyclass(module = "modernfltk", unsendable)]
pub struct FilePicker {
    core: FilePickerCore,
}

#[pymethods]
impl FilePicker {
    #[new]
    #[pyo3(signature = (value="", placeholder=None, mode="open", filter=None, directory=None, clearable=true, title=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        value: &str,
        placeholder: Option<&str>,
        mode: &str,
        filter: Option<&str>,
        directory: Option<&str>,
        clearable: bool,
        title: Option<&str>,
    ) -> PyResult<Self> {
        let parsed_mode = PickerMode::parse(mode)?;
        let core = FilePickerCore::create(
            value,
            placeholder,
            parsed_mode,
            filter,
            directory,
            clearable,
            title,
            "file-picker",
        )?;
        Ok(Self { core })
    }

    #[getter]
    pub fn value(&self) -> PyResult<String> {
        self.core.ensure_alive()?;
        Ok(self.core.state.borrow().value.clone())
    }

    pub fn set_value<'py>(slf: Bound<'py, Self>, value: &str) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_value(value)?;
        Ok(slf)
    }

    pub fn clear<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.clear_value()?;
        Ok(slf)
    }

    #[pyo3(signature = (placeholder=None))]
    pub fn placeholder<'py>(
        slf: Bound<'py, Self>,
        placeholder: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_placeholder(placeholder)?;
        Ok(slf)
    }

    #[pyo3(signature = (placeholder=None))]
    pub fn set_placeholder<'py>(
        slf: Bound<'py, Self>,
        placeholder: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_placeholder(placeholder)?;
        Ok(slf)
    }

    #[pyo3(signature = (key, **kwargs))]
    pub fn i18n_placeholder<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let b = crate::i18n::I18nBinding::new(key, crate::i18n::extract_i18n_kwargs(kwargs));
        slf.borrow().core.bind_i18n_placeholder(b)?;
        Ok(slf)
    }

    #[pyo3(signature = (label=None))]
    pub fn button_label<'py>(
        slf: Bound<'py, Self>,
        label: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_button_label(label)?;
        Ok(slf)
    }

    #[pyo3(signature = (key, **kwargs))]
    pub fn i18n_button<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let b = crate::i18n::I18nBinding::new(key, crate::i18n::extract_i18n_kwargs(kwargs));
        slf.borrow().core.bind_i18n_button(b)?;
        Ok(slf)
    }

    #[pyo3(signature = (filter=None))]
    pub fn filter<'py>(slf: Bound<'py, Self>, filter: Option<&str>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            this.core.state.borrow_mut().filter = filter.map(str::to_string);
        }
        Ok(slf)
    }

    #[pyo3(signature = (directory=None))]
    pub fn directory<'py>(
        slf: Bound<'py, Self>,
        directory: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            this.core.state.borrow_mut().directory = directory.map(str::to_string);
        }
        Ok(slf)
    }

    pub fn browse(&self) -> PyResult<Option<String>> {
        self.core.ensure_alive()?;
        Ok(trigger_browse_dialog(
            &self.core.state,
            &self.core.fltk_widget,
            None,
            None,
        )?)
    }

    pub fn radius<'py>(slf: Bound<'py, Self>, radius: i32) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_radius(radius)?;
        Ok(slf)
    }

    #[pyo3(signature = (invalid=true))]
    pub fn invalid<'py>(slf: Bound<'py, Self>, invalid: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            this.core.state.borrow_mut().invalid = invalid;
            request_widget_redraw(&this.core.fltk_widget);
        }
        Ok(slf)
    }

    #[getter]
    pub fn is_invalid(&self) -> PyResult<bool> {
        self.core.ensure_alive()?;
        Ok(self.core.state.borrow().invalid)
    }

    pub fn on_change<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "FilePicker.on_change expects a callable accepting an Event parameter.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            this.core.state.borrow_mut().on_change = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    #[pyo3(signature = (disabled=true))]
    pub fn disabled<'py>(slf: Bound<'py, Self>, disabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            let mut st = this.core.state.borrow_mut();
            st.disabled = disabled;
            if disabled {
                st.hover_zone = PickerHoverZone::None;
                st.focused = false;
            }
            drop(st);
            request_widget_redraw(&this.core.fltk_widget);
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("FilePicker width must be > 0, got {width}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            this.core.constraints.borrow_mut().explicit_width = Some(width);
            this.core.parent.request_relayout();
        }
        Ok(slf)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if height <= 0 {
            return Err(
                MfltkError::Layout(format!("FilePicker height must be > 0, got {height}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            this.core.constraints.borrow_mut().explicit_height = Some(height);
            this.core.parent.request_relayout();
        }
        Ok(slf)
    }

    pub fn flex<'py>(slf: Bound<'py, Self>, weight: f32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_constraints_flex(&this.core.constraints, &this.core.parent, weight)?;
        }
        Ok(slf)
    }

    pub fn col_span<'py>(slf: Bound<'py, Self>, span: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_constraints_col_span(&this.core.constraints, &this.core.parent, span)?;
        }
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_constraints_visible(
                &this.core.constraints,
                &this.core.fltk_widget,
                &this.core.parent,
                visible,
            );
        }
        Ok(slf)
    }

    pub fn tooltip<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_widget_tooltip(&this.core.fltk_widget, text);
        }
        Ok(slf)
    }

    pub fn context_menu<'py>(
        slf: Bound<'py, Self>,
        menu: &ContextMenu,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            runtime::register_widget_context_menu(
                this.core.lifecycle.window_id,
                this.core.fltk_widget.clone(),
                menu.clone(),
            )?;
        }
        Ok(slf)
    }

    #[getter]
    pub fn is_disabled(&self) -> PyResult<bool> {
        self.core.ensure_alive()?;
        Ok(self.core.state.borrow().disabled)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.core.ensure_alive()?;
        let w = &self.core.fltk_widget;
        Ok((w.x(), w.y(), w.w(), w.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.core.ensure_alive()?;
        Ok(self.core.widget_id.clone())
    }
}

/// Dedicated Folder / Directory Picker form control (`mode='folder'` with folder icon).
#[pyclass(module = "modernfltk", unsendable)]
pub struct FolderPicker {
    core: FilePickerCore,
}

#[pymethods]
impl FolderPicker {
    #[new]
    #[pyo3(signature = (value="", placeholder=None, directory=None, clearable=true, title=None))]
    pub fn new(
        value: &str,
        placeholder: Option<&str>,
        directory: Option<&str>,
        clearable: bool,
        title: Option<&str>,
    ) -> PyResult<Self> {
        let core = FilePickerCore::create(
            value,
            placeholder,
            PickerMode::Folder,
            None,
            directory,
            clearable,
            title,
            "folder-picker",
        )?;
        Ok(Self { core })
    }

    #[getter]
    pub fn value(&self) -> PyResult<String> {
        self.core.ensure_alive()?;
        Ok(self.core.state.borrow().value.clone())
    }

    pub fn set_value<'py>(slf: Bound<'py, Self>, value: &str) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_value(value)?;
        Ok(slf)
    }

    pub fn clear<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.clear_value()?;
        Ok(slf)
    }

    #[pyo3(signature = (placeholder=None))]
    pub fn placeholder<'py>(
        slf: Bound<'py, Self>,
        placeholder: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_placeholder(placeholder)?;
        Ok(slf)
    }

    #[pyo3(signature = (placeholder=None))]
    pub fn set_placeholder<'py>(
        slf: Bound<'py, Self>,
        placeholder: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_placeholder(placeholder)?;
        Ok(slf)
    }

    #[pyo3(signature = (key, **kwargs))]
    pub fn i18n_placeholder<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let b = crate::i18n::I18nBinding::new(key, crate::i18n::extract_i18n_kwargs(kwargs));
        slf.borrow().core.bind_i18n_placeholder(b)?;
        Ok(slf)
    }

    #[pyo3(signature = (label=None))]
    pub fn button_label<'py>(
        slf: Bound<'py, Self>,
        label: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_button_label(label)?;
        Ok(slf)
    }

    #[pyo3(signature = (key, **kwargs))]
    pub fn i18n_button<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let b = crate::i18n::I18nBinding::new(key, crate::i18n::extract_i18n_kwargs(kwargs));
        slf.borrow().core.bind_i18n_button(b)?;
        Ok(slf)
    }

    #[pyo3(signature = (directory=None))]
    pub fn directory<'py>(
        slf: Bound<'py, Self>,
        directory: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            this.core.state.borrow_mut().directory = directory.map(str::to_string);
        }
        Ok(slf)
    }

    pub fn browse(&self) -> PyResult<Option<String>> {
        self.core.ensure_alive()?;
        Ok(trigger_browse_dialog(
            &self.core.state,
            &self.core.fltk_widget,
            None,
            None,
        )?)
    }

    pub fn radius<'py>(slf: Bound<'py, Self>, radius: i32) -> PyResult<Bound<'py, Self>> {
        slf.borrow().core.set_radius(radius)?;
        Ok(slf)
    }

    #[pyo3(signature = (invalid=true))]
    pub fn invalid<'py>(slf: Bound<'py, Self>, invalid: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            this.core.state.borrow_mut().invalid = invalid;
            request_widget_redraw(&this.core.fltk_widget);
        }
        Ok(slf)
    }

    #[getter]
    pub fn is_invalid(&self) -> PyResult<bool> {
        self.core.ensure_alive()?;
        Ok(self.core.state.borrow().invalid)
    }

    pub fn on_change<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "FolderPicker.on_change expects a callable accepting an Event parameter."
                    .to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            this.core.state.borrow_mut().on_change = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    #[pyo3(signature = (disabled=true))]
    pub fn disabled<'py>(slf: Bound<'py, Self>, disabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            let mut st = this.core.state.borrow_mut();
            st.disabled = disabled;
            if disabled {
                st.hover_zone = PickerHoverZone::None;
                st.focused = false;
            }
            drop(st);
            request_widget_redraw(&this.core.fltk_widget);
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(MfltkError::Layout(format!(
                "FolderPicker width must be > 0, got {width}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            this.core.constraints.borrow_mut().explicit_width = Some(width);
            this.core.parent.request_relayout();
        }
        Ok(slf)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if height <= 0 {
            return Err(MfltkError::Layout(format!(
                "FolderPicker height must be > 0, got {height}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            this.core.constraints.borrow_mut().explicit_height = Some(height);
            this.core.parent.request_relayout();
        }
        Ok(slf)
    }

    pub fn flex<'py>(slf: Bound<'py, Self>, weight: f32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_constraints_flex(&this.core.constraints, &this.core.parent, weight)?;
        }
        Ok(slf)
    }

    pub fn col_span<'py>(slf: Bound<'py, Self>, span: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_constraints_col_span(&this.core.constraints, &this.core.parent, span)?;
        }
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_constraints_visible(
                &this.core.constraints,
                &this.core.fltk_widget,
                &this.core.parent,
                visible,
            );
        }
        Ok(slf)
    }

    pub fn tooltip<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            set_widget_tooltip(&this.core.fltk_widget, text);
        }
        Ok(slf)
    }

    pub fn context_menu<'py>(
        slf: Bound<'py, Self>,
        menu: &ContextMenu,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.core.ensure_alive()?;
            runtime::register_widget_context_menu(
                this.core.lifecycle.window_id,
                this.core.fltk_widget.clone(),
                menu.clone(),
            )?;
        }
        Ok(slf)
    }

    #[getter]
    pub fn is_disabled(&self) -> PyResult<bool> {
        self.core.ensure_alive()?;
        Ok(self.core.state.borrow().disabled)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.core.ensure_alive()?;
        let w = &self.core.fltk_widget;
        Ok((w.x(), w.y(), w.w(), w.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.core.ensure_alive()?;
        Ok(self.core.widget_id.clone())
    }
}
