use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, ManagedWindowRecord, WindowLifecycle};
use crate::widgets::image::load_window_rgb_icon;
use crate::widgets::menu::{parse_shortcut_spec, ContextMenu};
use crate::widgets::overlay::WindowOverlayHost;
use crate::widgets::titlebar::{
    build_default_frameless_titlebar, layout_default_frameless_titlebar, DEFAULT_TITLEBAR_H,
};
use crate::widgets::{ChildElement, ContainerFrame};
use fltk::app::{self, MouseButton};
use fltk::draw;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key, Shortcut};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

const RESIZE_GRIP_THICKNESS: i32 = 5;
const RESIZE_CORNER_SPAN: i32 = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResizeEdge {
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl ResizeEdge {
    fn cursor(self) -> Cursor {
        match self {
            Self::Left | Self::Right => Cursor::WE,
            Self::Top | Self::Bottom => Cursor::NS,
            Self::TopLeft | Self::BottomRight => Cursor::NWSE,
            Self::TopRight | Self::BottomLeft => Cursor::NESW,
        }
    }
}

#[derive(Clone)]
pub struct FramelessResizeGrips {
    pub left: fltk::widget::Widget,
    pub right: fltk::widget::Widget,
    pub top: fltk::widget::Widget,
    pub bottom: fltk::widget::Widget,
}

pub struct WindowShortcutBinding {
    pub spec: String,
    pub shortcut: Shortcut,
    pub callback: Py<PyAny>,
}

#[derive(Clone)]
pub struct ToastEntry {
    pub id: u64,
    pub message: String,
    pub accent_kind: u8,
}

pub struct ToastState {
    pub next_id: u64,
    pub max_visible: usize,
    pub entries: Vec<ToastEntry>,
    pub hovered_close_id: Option<u64>,
}

pub struct WindowTooltipState {
    pub hover_seq: u64,
    pub hovered_anchor: Option<(i32, i32, i32, i32)>,
    pub last_cursor: (i32, i32),
    pub text: String,
    pub lines: Vec<String>,
    pub active: bool,
}

thread_local! {
    static GLOBAL_TOOLTIP_CFG: Cell<(bool, u64)> = const { Cell::new((true, 260)) };
}

pub fn set_global_tooltip_enabled(enabled: bool) {
    GLOBAL_TOOLTIP_CFG.with(|c| {
        let (_, delay) = c.get();
        c.set((enabled, delay));
    });
}

pub fn is_global_tooltip_enabled() -> bool {
    GLOBAL_TOOLTIP_CFG.with(|c| c.get().0)
}

pub fn set_global_tooltip_delay_ms(delay_ms: u64) {
    GLOBAL_TOOLTIP_CFG.with(|c| {
        let (en, _) = c.get();
        c.set((en, delay_ms.min(10_000)));
    });
}

pub fn global_tooltip_delay_ms() -> u64 {
    GLOBAL_TOOLTIP_CFG.with(|c| c.get().1)
}

const TOAST_ITEM_H: i32 = 42;
const TOAST_GAP: i32 = 8;

fn wrap_tooltip_lines(raw: &str, max_line_w: i32) -> (Vec<String>, i32) {
    draw::set_font(Font::Helvetica, 12);
    let mut lines: Vec<String> = Vec::new();
    let mut widest = 0i32;
    for para in raw.split('\n') {
        let trimmed = para.trim_end();
        if trimmed.is_empty() {
            lines.push(String::new());
            continue;
        }
        let mut cur = String::new();
        for ch in trimmed.chars() {
            let mut cand = cur.clone();
            cand.push(ch);
            let (cw, _) = draw::measure(&cand, false);
            if !cur.is_empty() && cw > max_line_w {
                let (lw, _) = draw::measure(&cur, false);
                widest = widest.max(lw);
                lines.push(cur);
                cur = ch.to_string();
            } else {
                cur = cand;
            }
        }
        if !cur.is_empty() {
            let (lw, _) = draw::measure(&cur, false);
            widest = widest.max(lw);
            lines.push(cur);
        }
    }
    if lines.is_empty() {
        lines.push(raw.trim().to_string());
    }
    (lines, widest.max(16))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowClosePolicy {
    Auto,
    Hide,
    Destroy,
    Quit,
}

impl WindowClosePolicy {
    pub fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "hide" => Ok(Self::Hide),
            "destroy" => Ok(Self::Destroy),
            "quit" => Ok(Self::Quit),
            other => Err(MfltkError::General(format!(
                "Invalid close_policy '{other}': expected 'auto', 'hide', 'destroy', or 'quit'."
            ))),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Hide => "hide",
            Self::Destroy => "destroy",
            Self::Quit => "quit",
        }
    }
}

pub struct WindowNode {
    pub container_id: u64,
    pub widget_id: String,
    pub title_text: String,
    pub title_i18n_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    pub title_i18n_hook: Cell<bool>,
    pub icon_source: Option<String>,
    pub frameless: bool,
    pub corner_radius: Option<i32>,
    pub is_fullscreen: bool,
    pub resizable: bool,
    pub is_modal: bool,
    pub skip_taskbar: bool,
    pub close_policy: WindowClosePolicy,
    pub is_iconized: bool,
    pub saved_hidden_geom: Option<(i32, i32, i32)>,
    pub logical_w: i32,
    pub logical_h: i32,
    pub in_titlebar_drag: bool,
    pub min_w: i32,
    pub min_h: i32,
    pub is_maximized: bool,
    pub restore_rect: Option<(i32, i32, i32, i32, i32)>,
    pub has_custom_titlebar: bool,
    pub default_titlebar: fltk::group::Group,
    pub resize_grips: FramelessResizeGrips,
    pub fltk_window: fltk::window::Window,
    pub overlay_host: WindowOverlayHost,
    pub toast_widget: fltk::widget::Widget,
    pub toast_state: Rc<RefCell<ToastState>>,
    pub tooltip_widget: fltk::widget::Widget,
    pub tooltip_state: Rc<RefCell<WindowTooltipState>>,
    pub lifecycle: Rc<WindowLifecycle>,
    pub children: Vec<ChildElement>,
    pub entered: bool,
    pub active_in_context: bool,
    pub on_close: Option<Py<PyAny>>,
    pub on_file_drop: Option<Py<PyAny>>,
    pub shortcuts: Vec<WindowShortcutBinding>,
    pub persist_binding: Option<(crate::storage::AppStorage, String)>,
    pub pending_maximize_on_show: bool,
}

fn match_fltk_shortcut(sc: Shortcut) -> bool {
    let ev_key = runtime::ev_key();
    let base_bits = sc.bits() & 0x0000_FFFF;
    let mod_bits = sc.bits() & !0x0000_FFFF;
    let key_matches = if base_bits >= 0xFF00 {
        ev_key.bits() == base_bits
    } else if (0..=127).contains(&base_bits) {
        let ch = (base_bits as u8 as char).to_ascii_lowercase();
        let ev_bits = ev_key.bits();
        if (0..=127).contains(&ev_bits) {
            (ev_bits as u8 as char).to_ascii_lowercase() == ch
        } else {
            false
        }
    } else {
        ev_key.bits() == base_bits
    };
    if !key_matches {
        return false;
    }
    let state_bits = runtime::ev_state().bits();
    let expected_ctrl = (mod_bits & Shortcut::Ctrl.bits()) != 0;
    let expected_shift = (mod_bits & Shortcut::Shift.bits()) != 0;
    let expected_alt = (mod_bits & Shortcut::Alt.bits()) != 0;
    let actual_ctrl = (state_bits & Shortcut::Ctrl.bits()) != 0;
    let actual_shift = (state_bits & Shortcut::Shift.bits()) != 0;
    let actual_alt = (state_bits & Shortcut::Alt.bits()) != 0;
    expected_ctrl == actual_ctrl && expected_shift == actual_shift && expected_alt == actual_alt
}

/// Collects visible, active widgets containing `(x, y)` ordered from innermost leaf outward,
/// matching C++ `Fl_Group::handle` reverse Z-order hit-testing and viewport clipping.
fn collect_hit_chain_in_group(
    grp: &fltk::group::Group,
    x: i32,
    y: i32,
    out: &mut Vec<fltk::widget::Widget>,
) {
    let count = grp.children();
    for i in (0..count).rev() {
        let Some(child) = grp.child(i) else {
            continue;
        };
        if !child.visible() || !child.active() {
            continue;
        }
        let cx = child.x();
        let cy = child.y();
        let cw = child.w();
        let ch = child.h();
        if cw <= 0 || ch <= 0 || x < cx || x >= cx + cw || y < cy || y >= cy + ch {
            continue;
        }

        // Stop recursion at TableRow / Tree so their unified widget handler processes cells/headers.
        let is_composite_table_or_tree = fltk::table::TableRow::from_dyn_widget(&child).is_some()
            || fltk::tree::Tree::from_dyn_widget(&child).is_some();

        if !is_composite_table_or_tree {
            if let Some(sub_grp) = fltk::group::Group::from_dyn_widget(&child) {
                let before_len = out.len();
                collect_hit_chain_in_group(&sub_grp, x, y, out);
                out.push(child);
                if out.len() > before_len {
                    return;
                }
                continue;
            }
        }

        out.push(child);
        return;
    }
}

fn parse_mouse_button_name(button: &str) -> MfltkResult<MouseButton> {
    match button.trim().to_ascii_lowercase().as_str() {
        "left" | "primary" => Ok(MouseButton::Left),
        "right" | "secondary" | "context" => Ok(MouseButton::Right),
        "middle" => Ok(MouseButton::Middle),
        other => Err(MfltkError::General(format!(
            "Invalid mouse button '{other}': expected 'left', 'right', or 'middle'."
        ))),
    }
}

fn resolve_active_cursor_screen() -> i32 {
    #[cfg(target_os = "windows")]
    {
        if !runtime::is_simulating_event() {
            if let Some((px, py)) = win32_physical_cursor_pos() {
                let count = app::screen_count();
                for sn in 0..count {
                    let s = f64::from(app::screen_scale(sn)).max(0.25);
                    let (sx, sy, sw, sh) = app::screen_xywh(sn);
                    let lx = f64::from(sx) * s;
                    let ty = f64::from(sy) * s;
                    let rx = lx + f64::from(sw) * s;
                    let by = ty + f64::from(sh) * s;
                    let fpx = f64::from(px);
                    let fpy = f64::from(py);
                    if fpx >= lx && fpx < rx && fpy >= ty && fpy < by {
                        return sn;
                    }
                }
            }
        }
    }
    let (mx, my) = app::get_mouse();
    app::screen_num(mx, my).max(0)
}

fn clamp_and_center_in_work_area(win: &mut fltk::window::Window, req_w: i32, req_h: i32) {
    let sn = resolve_active_cursor_screen();
    let (sx, sy, sw, sh) = app::screen_work_area(sn);
    if sw > 160 && sh > 160 {
        let eff_w = req_w.min((sw - 24).max(160));
        let eff_h = req_h.min((sh - 56).max(120));
        let wx = sx + (sw - eff_w) / 2;
        let wy = sy + ((sh - eff_h - 24).max(0)) / 2 + 12;
        win.set_screen_num(sn);
        win.resize(wx, wy, eff_w, eff_h);
    } else {
        win.set_size(req_w, req_h);
    }
}

fn parse_dropped_paths(raw: &str) -> Vec<String> {
    raw.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.strip_prefix("file:///")
                .or_else(|| line.strip_prefix("file://"))
                .unwrap_or(line)
                .to_string()
        })
        .collect()
}

type GripStartGeom = (f64, f64, i32, i32, i32, i32, f64);

fn build_single_resize_grip(
    side: u8,
    win_weak: Weak<RefCell<WindowNode>>,
) -> fltk::widget::Widget {
    let mut grip = fltk::widget::Widget::new(0, 0, 1, 1, None);
    grip.set_frame(FrameType::NoBox);
    grip.hide();
    grip.draw(|_| {});
    fltk::group::Group::set_current(None::<&fltk::group::Group>);

    let active_edge: Rc<Cell<Option<ResizeEdge>>> = Rc::new(Cell::new(None));
    let start_geom: Rc<Cell<GripStartGeom>> =
        Rc::new(Cell::new((0.0, 0.0, 0, 0, 0, 0, 1.0)));

    grip.handle(move |g, ev| {
        let Some(strong) = win_weak.upgrade() else {
            return false;
        };
        if strong.borrow().lifecycle.is_closed() {
            return false;
        }
        let resolve_edge = |ly: i32, gh: i32| -> ResizeEdge {
            match side {
                0 => {
                    if ly < RESIZE_CORNER_SPAN {
                        ResizeEdge::TopLeft
                    } else if ly >= gh - RESIZE_CORNER_SPAN {
                        ResizeEdge::BottomLeft
                    } else {
                        ResizeEdge::Left
                    }
                }
                1 => {
                    if ly < RESIZE_CORNER_SPAN {
                        ResizeEdge::TopRight
                    } else if ly >= gh - RESIZE_CORNER_SPAN {
                        ResizeEdge::BottomRight
                    } else {
                        ResizeEdge::Right
                    }
                }
                2 => ResizeEdge::Top,
                _ => ResizeEdge::Bottom,
            }
        };

        match ev {
            FltkEvent::Enter | FltkEvent::Move => {
                let ly = runtime::ev_y() - g.y();
                let edge = resolve_edge(ly, g.h());
                if let Some(mut win) = g.window() {
                    win.set_cursor(edge.cursor());
                }
                true
            }
            FltkEvent::Leave => {
                if active_edge.get().is_none() {
                    if let Some(mut win) = g.window() {
                        win.set_cursor(Cursor::Default);
                    }
                }
                true
            }
            FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                let (can_resize, wx, wy, ww, wh, scale) = {
                    let b = strong.borrow();
                    let s = if runtime::is_simulating_event() {
                        1.0
                    } else {
                        f64::from(app::screen_scale(b.fltk_window.screen_num())).max(0.25)
                    };
                    (
                        b.frameless && b.resizable && !b.is_maximized,
                        b.fltk_window.x(),
                        b.fltk_window.y(),
                        b.logical_w,
                        b.logical_h,
                        s,
                    )
                };
                if !can_resize {
                    return false;
                }
                let ly = runtime::ev_y() - g.y();
                let edge = resolve_edge(ly, g.h());
                active_edge.set(Some(edge));
                let pmx = f64::from(runtime::ev_x_root()) * scale;
                let pmy = f64::from(runtime::ev_y_root()) * scale;
                start_geom.set((pmx, pmy, wx, wy, ww, wh, scale));
                if let Some(mut win) = g.window() {
                    win.set_cursor(edge.cursor());
                }
                true
            }
            FltkEvent::Drag => {
                let Some(edge) = active_edge.get() else {
                    return false;
                };
                let (s_pmx, s_pmy, sx, sy, sw, sh, start_scale) = start_geom.get();
                let (min_w, min_h, mut fl_win) = {
                    let b = strong.borrow();
                    (b.min_w.max(120), b.min_h.max(80), b.fltk_window.clone())
                };
                let cur_scale = if runtime::is_simulating_event() {
                    1.0
                } else {
                    f64::from(app::screen_scale(fl_win.screen_num())).max(0.25)
                };
                let cur_pmx = f64::from(runtime::ev_x_root()) * cur_scale;
                let cur_pmy = f64::from(runtime::ev_y_root()) * cur_scale;
                // Keep resize delta anchored in start_scale logical units for smooth continuous drag
                let dx = ((cur_pmx - s_pmx) / start_scale).round() as i32;
                let dy = ((cur_pmy - s_pmy) / start_scale).round() as i32;

                let mut nx = sx;
                let mut ny = sy;
                let mut nw = sw;
                let mut nh = sh;

                match edge {
                    ResizeEdge::Right | ResizeEdge::TopRight | ResizeEdge::BottomRight => {
                        nw = (sw + dx).max(min_w);
                    }
                    ResizeEdge::Left | ResizeEdge::TopLeft | ResizeEdge::BottomLeft => {
                        let right = sx + sw;
                        nw = (sw - dx).max(min_w);
                        nx = right - nw;
                    }
                    _ => {}
                }
                match edge {
                    ResizeEdge::Bottom | ResizeEdge::BottomLeft | ResizeEdge::BottomRight => {
                        nh = (sh + dy).max(min_h);
                    }
                    ResizeEdge::Top | ResizeEdge::TopLeft | ResizeEdge::TopRight => {
                        let bottom = sy + sh;
                        nh = (sh - dy).max(min_h);
                        ny = bottom - nh;
                    }
                    _ => {}
                }

                {
                    let mut b = strong.borrow_mut();
                    b.logical_w = nw;
                    b.logical_h = nh;
                }
                if !fl_win.was_deleted() {
                    fl_win.resize(nx, ny, nw, nh);
                }
                WindowNode::relayout_with_size(&strong, nw, nh);
                true
            }
            FltkEvent::Released => {
                active_edge.set(None);
                if let Some(mut win) = g.window() {
                    win.set_cursor(Cursor::Default);
                }
                true
            }
            _ => false,
        }
    });

    grip
}

#[cfg(target_os = "windows")]
fn win32_shell_module(py: Python<'_>) -> Option<Bound<'_, PyAny>> {
    use std::ffi::CString;
    use std::sync::OnceLock;

    static WIN32_SHELL: OnceLock<Py<PyAny>> = OnceLock::new();
    let mod_ref = WIN32_SHELL.get_or_init(|| {
        let code = CString::new(concat!(
            "import ctypes\n",
            "from ctypes import wintypes\n",
            "_u32 = ctypes.windll.user32\n",
            "_k32 = ctypes.windll.kernel32\n",
            "_gdi = ctypes.windll.gdi32\n",
            "try:\n",
            "    _dwm = ctypes.windll.dwmapi\n",
            "    _dwm.DwmSetWindowAttribute.argtypes = [wintypes.HWND, wintypes.DWORD, ctypes.c_void_p, wintypes.DWORD]\n",
            "    _dwm.DwmSetWindowAttribute.restype = ctypes.c_long\n",
            "except Exception:\n",
            "    _dwm = None\n",
            "_gdi.CreateRoundRectRgn.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_int]\n",
            "_gdi.CreateRoundRectRgn.restype = wintypes.HANDLE\n",
            "_u32.SetWindowRgn.argtypes = [wintypes.HWND, wintypes.HANDLE, wintypes.BOOL]\n",
            "_u32.SetWindowRgn.restype = ctypes.c_int\n",
            "_rgn_active = set()\n",
            "_u32.GetWindowLongW.argtypes = [wintypes.HWND, ctypes.c_int]\n",
            "_u32.GetWindowLongW.restype = ctypes.c_long\n",
            "_u32.SetWindowLongW.argtypes = [wintypes.HWND, ctypes.c_int, ctypes.c_long]\n",
            "_u32.SetWindowLongW.restype = ctypes.c_long\n",
            "_u32.SetWindowPos.argtypes = [wintypes.HWND, wintypes.HWND, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_int, wintypes.UINT]\n",
            "_u32.SetWindowPos.restype = wintypes.BOOL\n",
            "_u32.ShowWindow.argtypes = [wintypes.HWND, ctypes.c_int]\n",
            "_u32.ShowWindow.restype = wintypes.BOOL\n",
            "_u32.IsWindowVisible.argtypes = [wintypes.HWND]\n",
            "_u32.IsWindowVisible.restype = wintypes.BOOL\n",
            "_u32.IsIconic.argtypes = [wintypes.HWND]\n",
            "_u32.IsIconic.restype = wintypes.BOOL\n",
            "_u32.GetForegroundWindow.argtypes = []\n",
            "_u32.GetForegroundWindow.restype = wintypes.HWND\n",
            "_u32.SetForegroundWindow.argtypes = [wintypes.HWND]\n",
            "_u32.SetForegroundWindow.restype = wintypes.BOOL\n",
            "_u32.BringWindowToTop.argtypes = [wintypes.HWND]\n",
            "_u32.BringWindowToTop.restype = wintypes.BOOL\n",
            "_u32.GetWindowThreadProcessId.argtypes = [wintypes.HWND, ctypes.c_void_p]\n",
            "_u32.GetWindowThreadProcessId.restype = wintypes.DWORD\n",
            "_u32.AttachThreadInput.argtypes = [wintypes.DWORD, wintypes.DWORD, wintypes.BOOL]\n",
            "_u32.AttachThreadInput.restype = wintypes.BOOL\n",
            "_u32.GetWindow.argtypes = [wintypes.HWND, wintypes.UINT]\n",
            "_u32.GetWindow.restype = wintypes.HWND\n",
            "_u32.GetWindowRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]\n",
            "_u32.GetWindowRect.restype = wintypes.BOOL\n",
            "_u32.GetCursorPos.argtypes = [ctypes.POINTER(wintypes.POINT)]\n",
            "_u32.GetCursorPos.restype = wintypes.BOOL\n",
            "_GWL_STYLE = -16\n",
            "_GWL_EXSTYLE = -20\n",
            "_WS_MINIMIZEBOX = 0x00020000\n",
            "_WS_SYSMENU = 0x00080000\n",
            "_WS_EX_TOPMOST = 0x00000008\n",
            "_WS_EX_TOOLWINDOW = 0x00000080\n",
            "_WS_EX_WINDOWEDGE = 0x00000100\n",
            "_WS_EX_APPWINDOW = 0x00040000\n",
            "_SWP_FRAME_ONLY = 0x0001 | 0x0002 | 0x0004 | 0x0010 | 0x0020\n",
            "_SWP_RAISE = 0x0001 | 0x0002 | 0x0040\n",
            "_HWND_TOPMOST = wintypes.HWND(-1)\n",
            "_HWND_NOTOPMOST = wintypes.HWND(-2)\n",
            "def cursor_pos():\n",
            "    pt = wintypes.POINT()\n",
            "    if _u32.GetCursorPos(ctypes.byref(pt)):\n",
            "        return (int(pt.x), int(pt.y))\n",
            "    return None\n",
            "def sync_hwnd(hwnd, frameless, skip_taskbar, eff_radius, scale, border_r, border_g, border_b):\n",
            "    if not hwnd:\n",
            "        return\n",
            "    st = _u32.GetWindowLongW(hwnd, _GWL_STYLE) & 0xFFFFFFFF\n",
            "    ex = _u32.GetWindowLongW(hwnd, _GWL_EXSTYLE) & 0xFFFFFFFF\n",
            "    if skip_taskbar:\n",
            "        want_ex = (ex & ~_WS_EX_APPWINDOW) | _WS_EX_TOOLWINDOW\n",
            "        want_st = st\n",
            "    elif frameless:\n",
            "        want_ex = (ex & ~(_WS_EX_TOOLWINDOW | _WS_EX_WINDOWEDGE)) | _WS_EX_APPWINDOW\n",
            "        want_st = st | _WS_MINIMIZEBOX | _WS_SYSMENU\n",
            "    else:\n",
            "        want_ex = ex & ~_WS_EX_TOOLWINDOW\n",
            "        want_st = st\n",
            "    if want_ex != ex or want_st != st:\n",
            "        if want_st != st:\n",
            "            _u32.SetWindowLongW(hwnd, _GWL_STYLE, ctypes.c_long(want_st).value)\n",
            "        if want_ex != ex:\n",
            "            _u32.SetWindowLongW(hwnd, _GWL_EXSTYLE, ctypes.c_long(want_ex).value)\n",
            "        _u32.SetWindowPos(hwnd, 0, 0, 0, 0, 0, _SWP_FRAME_ONLY)\n",
            "        if _u32.IsWindowVisible(hwnd):\n",
            "            _u32.ShowWindow(hwnd, 5)\n",
            "    if not frameless:\n",
            "        if hwnd in _rgn_active:\n",
            "            _rgn_active.discard(hwnd)\n",
            "            _u32.SetWindowRgn(hwnd, 0, True)\n",
            "        return\n",
            "    dwm_ok = False\n",
            "    if _dwm is not None:\n",
            "        pref_val = 1 if eff_radius <= 0 else (3 if eff_radius <= 5 else 2)\n",
            "        pref = ctypes.c_int(pref_val)\n",
            "        hr = _dwm.DwmSetWindowAttribute(hwnd, 33, ctypes.byref(pref), 4)\n",
            "        dwm_ok = (hr == 0)\n",
            "        if dwm_ok:\n",
            "            col_val = 0xFFFFFFFE if eff_radius <= 0 else ((border_r & 0xFF) | ((border_g & 0xFF) << 8) | ((border_b & 0xFF) << 16))\n",
            "            col = wintypes.DWORD(col_val)\n",
            "            _dwm.DwmSetWindowAttribute(hwnd, 34, ctypes.byref(col), 4)\n",
            "    need_rgn = (eff_radius > 0) and ((not dwm_ok) or eff_radius > 10)\n",
            "    if need_rgn:\n",
            "        rc = wintypes.RECT()\n",
            "        if _u32.GetWindowRect(hwnd, ctypes.byref(rc)):\n",
            "            pw = max(1, rc.right - rc.left)\n",
            "            ph = max(1, rc.bottom - rc.top)\n",
            "            d = max(2, int(round(eff_radius * 2.0 * max(0.5, scale))))\n",
            "            rgn = _gdi.CreateRoundRectRgn(0, 0, pw + 1, ph + 1, d, d)\n",
            "            if rgn:\n",
            "                _rgn_active.add(hwnd)\n",
            "                _u32.SetWindowRgn(hwnd, rgn, True)\n",
            "    elif hwnd in _rgn_active:\n",
            "        _rgn_active.discard(hwnd)\n",
            "        _u32.SetWindowRgn(hwnd, 0, True)\n",
            "def raise_hwnd(hwnd):\n",
            "    if not hwnd:\n",
            "        return\n",
            "    if _u32.IsIconic(hwnd):\n",
            "        _u32.ShowWindow(hwnd, 9)\n",
            "    else:\n",
            "        _u32.ShowWindow(hwnd, 5)\n",
            "    _u32.SetWindowPos(hwnd, _HWND_TOPMOST, 0, 0, 0, 0, _SWP_RAISE)\n",
            "    _u32.SetWindowPos(hwnd, _HWND_NOTOPMOST, 0, 0, 0, 0, _SWP_RAISE)\n",
            "    fg = _u32.GetForegroundWindow()\n",
            "    fg_tid = _u32.GetWindowThreadProcessId(fg, None) if fg else 0\n",
            "    cur_tid = _k32.GetCurrentThreadId()\n",
            "    attached = False\n",
            "    if fg_tid and fg_tid != cur_tid:\n",
            "        attached = bool(_u32.AttachThreadInput(fg_tid, cur_tid, True))\n",
            "    _u32.BringWindowToTop(hwnd)\n",
            "    _u32.SetForegroundWindow(hwnd)\n",
            "    if attached:\n",
            "        _u32.AttachThreadInput(fg_tid, cur_tid, False)\n",
            "def is_obscured_or_hidden(hwnd):\n",
            "    if not hwnd or not _u32.IsWindowVisible(hwnd) or _u32.IsIconic(hwnd):\n",
            "        return True\n",
            "    r0 = wintypes.RECT()\n",
            "    if not _u32.GetWindowRect(hwnd, ctypes.byref(r0)):\n",
            "        return False\n",
            "    cur = hwnd\n",
            "    while cur:\n",
            "        cur = _u32.GetWindow(cur, 3)\n",
            "        if cur and _u32.IsWindowVisible(cur):\n",
            "            cex = _u32.GetWindowLongW(cur, _GWL_EXSTYLE) & 0xFFFFFFFF\n",
            "            if (cex & _WS_EX_TOPMOST) != 0 or (cex & _WS_EX_TOOLWINDOW) != 0:\n",
            "                continue\n",
            "            rc = wintypes.RECT()\n",
            "            if _u32.GetWindowRect(cur, ctypes.byref(rc)):\n",
            "                ix = min(r0.right, rc.right) - max(r0.left, rc.left)\n",
            "                iy = min(r0.bottom, rc.bottom) - max(r0.top, rc.top)\n",
            "                if ix > 24 and iy > 24:\n",
            "                    return True\n",
            "    return False\n",
        ));
        let fname = CString::new("_win32_shell.py");
        let mname = CString::new("_win32_shell");
        match (code, fname, mname) {
            (Ok(c), Ok(f), Ok(m)) => PyModule::from_code(py, &c, &f, &m)
                .map(|m| m.into_any().unbind())
                .unwrap_or_else(|_| py.None()),
            _ => py.None(),
        }
    });
    let bound = mod_ref.bind(py);
    if bound.is_none() {
        None
    } else {
        Some(bound.clone())
    }
}

#[cfg(target_os = "windows")]
fn win32_physical_cursor_pos() -> Option<(i32, i32)> {
    Python::with_gil(|py| {
        let m = win32_shell_module(py)?;
        m.call_method0("cursor_pos")
            .ok()
            .and_then(|v| v.extract::<Option<(i32, i32)>>().ok())
            .flatten()
    })
}

#[cfg(target_os = "windows")]
#[allow(clippy::too_many_arguments)]
fn apply_win32_taskbar_style(
    hwnd: usize,
    frameless: bool,
    skip_taskbar: bool,
    eff_radius: i32,
    scale: f64,
    border_r: u8,
    border_g: u8,
    border_b: u8,
) {
    if hwnd == 0 {
        return;
    }
    Python::with_gil(|py| {
        if let Some(m) = win32_shell_module(py) {
            let _ = m.call_method1(
                "sync_hwnd",
                (
                    hwnd,
                    frameless,
                    skip_taskbar,
                    eff_radius,
                    scale,
                    border_r,
                    border_g,
                    border_b,
                ),
            );
        }
    });
}

#[cfg(not(target_os = "windows"))]
#[allow(clippy::too_many_arguments)]
fn apply_win32_taskbar_style(
    _hwnd: usize,
    _frameless: bool,
    _skip_taskbar: bool,
    _eff_radius: i32,
    _scale: f64,
    _border_r: u8,
    _border_g: u8,
    _border_b: u8,
) {
}

#[cfg(target_os = "windows")]
fn raise_win32_foreground(hwnd: usize) {
    if hwnd == 0 || runtime::is_simulating_event() {
        return;
    }
    Python::with_gil(|py| {
        if let Some(m) = win32_shell_module(py) {
            let _ = m.call_method1("raise_hwnd", (hwnd,));
        }
    });
}

#[cfg(not(target_os = "windows"))]
fn raise_win32_foreground(_hwnd: usize) {}

#[cfg(target_os = "windows")]
fn is_win32_obscured_or_hidden(hwnd: usize) -> bool {
    if hwnd == 0 {
        return true;
    }
    Python::with_gil(|py| {
        win32_shell_module(py)
            .and_then(|m| m.call_method1("is_obscured_or_hidden", (hwnd,)).ok())
            .and_then(|v| v.extract::<bool>().ok())
            .unwrap_or(false)
    })
}

#[cfg(not(target_os = "windows"))]
fn is_win32_obscured_or_hidden(_hwnd: usize) -> bool {
    false
}

impl WindowNode {
    pub fn effective_corner_radius(&self) -> i32 {
        if !self.frameless || self.is_maximized || self.is_fullscreen {
            0
        } else {
            self.corner_radius.unwrap_or(8).max(0)
        }
    }

    pub fn sync_platform_taskbar_style(this: &Rc<RefCell<Self>>) {
        let (mut fl_win, hwnd, frameless, skip_taskbar, eff_radius, scale, saved_iconized) = {
            let b = this.borrow();
            if b.lifecycle.is_closed() || b.fltk_window.was_deleted() || !b.fltk_window.shown() {
                return;
            }
            let sn = b.fltk_window.screen_num().max(0);
            let sc = f64::from(app::screen_scale(sn)).max(0.5);
            (
                b.fltk_window.clone(),
                b.fltk_window.raw_handle() as usize,
                b.frameless,
                b.skip_taskbar || b.is_modal,
                b.effective_corner_radius(),
                sc,
                b.is_iconized,
            )
        };
        let bdr = runtime::current_theme_unchecked().border;
        apply_win32_taskbar_style(
            hwnd,
            frameless,
            skip_taskbar,
            eff_radius,
            scale,
            bdr.r,
            bdr.g,
            bdr.b,
        );
        if !fl_win.was_deleted() && !saved_iconized {
            fl_win.redraw();
        }
        if let Ok(mut b) = this.try_borrow_mut() {
            b.is_iconized = saved_iconized;
        }
    }

    pub fn enable_frameless_with_custom_titlebar(this: &Rc<RefCell<Self>>) {
        let (mut fl_win, mut def_tb) = {
            let mut b = this.borrow_mut();
            b.frameless = true;
            b.has_custom_titlebar = true;
            (b.fltk_window.clone(), b.default_titlebar.clone())
        };
        if !def_tb.was_deleted() {
            def_tb.hide();
        }
        if !fl_win.was_deleted() {
            fl_win.set_border(false);
        }
        Self::sync_platform_taskbar_style(this);
    }

    pub fn set_maximized(this: &Rc<RefCell<Self>>, maximize: bool) {
        let (mut fl_win, cur_max, restore_opt, log_w, log_h) = {
            let b = this.borrow();
            if b.lifecycle.is_closed() || b.fltk_window.was_deleted() {
                return;
            }
            (
                b.fltk_window.clone(),
                b.is_maximized,
                b.restore_rect,
                b.logical_w,
                b.logical_h,
            )
        };
        if maximize == cur_max {
            return;
        }
        if maximize {
            let sn = fl_win.screen_num().max(0);
            let cur_rect = (fl_win.x(), fl_win.y(), log_w, log_h, sn);
            let (sx, sy, sw, sh) = app::screen_work_area(sn);
            let (tx, ty, tw, th) = if sw > 160 && sh > 120 {
                (sx, sy, sw, sh)
            } else {
                (0, 0, log_w.max(800), log_h.max(600))
            };
            {
                let mut b = this.borrow_mut();
                b.restore_rect = Some(cur_rect);
                b.is_maximized = true;
            }
            fl_win.set_screen_num(sn);
            fl_win.resize(tx, ty, tw, th);
            Self::sync_platform_taskbar_style(this);
            Self::relayout_with_size(this, tw, th);
        } else {
            let (rx, ry, rw, rh, saved_sn) = restore_opt.unwrap_or((100, 100, 800, 560, 0));
            {
                let mut b = this.borrow_mut();
                b.is_maximized = false;
                b.logical_w = rw;
                b.logical_h = rh;
            }
            let cur_sn = fl_win.screen_num().max(0);
            if cur_sn != saved_sn {
                let s_saved = f64::from(app::screen_scale(saved_sn)).max(0.25);
                let s_cur = f64::from(app::screen_scale(cur_sn)).max(0.25);
                let target_cx = (f64::from(rx) + 0.5 * f64::from(rw)) * s_saved;
                let target_cy = (f64::from(ry) + 0.5 * f64::from(rh)) * s_saved;
                let trig_x =
                    ((target_cx - 0.5 * f64::from(fl_win.w()) * s_cur) / s_cur).round() as i32;
                let trig_y =
                    ((target_cy - 0.5 * f64::from(fl_win.h()) * s_cur) / s_cur).round() as i32;
                fl_win.set_pos(trig_x, trig_y);
            }
            fl_win.resize(rx, ry, rw + 1, rh);
            fl_win.resize(rx, ry, rw, rh);
            Self::sync_platform_taskbar_style(this);
            Self::relayout_with_size(this, rw, rh);
        }
    }

    pub fn toggle_maximize(this: &Rc<RefCell<Self>>) {
        let cur = this.borrow().is_maximized;
        Self::set_maximized(this, !cur);
    }

    pub fn add_child(this: &Rc<RefCell<Self>>, child: ChildElement) -> MfltkResult<()> {
        let (mut fltk_win, grips, overlay_backdrop, toast_w, tooltip_w) = {
            let mut borrow = this.borrow_mut();
            if borrow.lifecycle.is_closed() || borrow.fltk_window.was_deleted() {
                return Err(MfltkError::Lifecycle(
                    "Cannot add child widget to a closed Window.".to_string(),
                ));
            }
            let win_clone = borrow.fltk_window.clone();
            let gr_clone = borrow.resize_grips.clone();
            let ov_clone = borrow.overlay_host.backdrop();
            let toast_clone = borrow.toast_widget.clone();
            let tip_clone = borrow.tooltip_widget.clone();
            borrow.children.push(child.clone());
            (win_clone, gr_clone, ov_clone, toast_clone, tip_clone)
        };

        let fltk_child = child.fltk_widget();
        fltk_win.add(&fltk_child);
        // Keep resize grips + top Z-order overlays (OverlayHost backdrop + Stacked Toasts + Tooltip) at the end of Fl_Group!
        fltk_win.add(&grips.left);
        fltk_win.add(&grips.right);
        fltk_win.add(&grips.top);
        fltk_win.add(&grips.bottom);
        fltk_win.add(&overlay_backdrop);
        fltk_win.add(&toast_w);
        fltk_win.add(&tooltip_w);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        Ok(())
    }

    pub fn save_persisted_geometry(this: &Rc<RefCell<Self>>) {
        let maybe_save = {
            let Ok(b) = this.try_borrow() else {
                return;
            };
            let Some((ref storage, ref key)) = b.persist_binding else {
                return;
            };
            if b.fltk_window.was_deleted() {
                return;
            }
            let is_max = b.is_maximized;
            let (x, y, w, h) = if is_max {
                if let Some((rx, ry, rw, rh, _)) = b.restore_rect {
                    (rx, ry, rw, rh)
                } else {
                    (b.fltk_window.x(), b.fltk_window.y(), b.logical_w, b.logical_h)
                }
            } else if let Some((hx, hy, _)) = b.saved_hidden_geom.filter(|_| !b.fltk_window.shown()) {
                (hx, hy, b.logical_w, b.logical_h)
            } else {
                (b.fltk_window.x(), b.fltk_window.y(), b.logical_w, b.logical_h)
            };
            Some((storage.clone(), key.clone(), x, y, w.max(120), h.max(90), is_max))
        };
        if let Some((storage, key, x, y, w, h, is_max)) = maybe_save {
            Python::with_gil(|py| {
                storage.save_window_geometry(py, &key, x, y, w, h, is_max);
            });
        }
    }

    pub fn hide_window(this: &Rc<RefCell<Self>>) {
        let overlay = { this.borrow().overlay_host.clone() };
        if overlay.is_open() {
            overlay.dismiss();
        }
        Self::save_persisted_geometry(this);
        let mut fl_win = {
            let mut b = this.borrow_mut();
            if b.lifecycle.is_closed() || b.fltk_window.was_deleted() {
                return;
            }
            b.in_titlebar_drag = false;
            b.is_iconized = false;
            if b.fltk_window.shown() {
                b.saved_hidden_geom = Some((
                    b.fltk_window.x(),
                    b.fltk_window.y(),
                    b.fltk_window.screen_num().max(0),
                ));
            }
            b.fltk_window.clone()
        };
        fl_win.hide();
        fltk::app::awake();
    }

    pub fn present_window(this: &Rc<RefCell<Self>>) {
        let (mut fl_win, saved_geom, is_max, log_w, log_h) = {
            let mut b = this.borrow_mut();
            if b.lifecycle.is_closed() || b.fltk_window.was_deleted() {
                return;
            }
            b.is_iconized = false;
            (
                b.fltk_window.clone(),
                b.saved_hidden_geom,
                b.is_maximized,
                b.logical_w.max(160),
                b.logical_h.max(120),
            )
        };

        if !fl_win.shown() {
            if let Some((hx, hy, hsn)) = saved_geom {
                fl_win.set_screen_num(hsn);
                if is_max {
                    let (sx, sy, sw, sh) = app::screen_work_area(hsn);
                    if sw > 160 && sh > 120 {
                        fl_win.resize(sx, sy, sw, sh);
                    }
                } else {
                    fl_win.resize(hx, hy, log_w, log_h);
                }
            }
            fl_win.show();
            Self::sync_platform_taskbar_style(this);
            fl_win.show();
        } else {
            Self::sync_platform_taskbar_style(this);
            fl_win.show();
        }
        let hwnd = fl_win.raw_handle() as usize;
        raise_win32_foreground(hwnd);
        if let Ok(mut b) = this.try_borrow_mut() {
            b.is_iconized = false;
        }
        Self::relayout(this);
        if !fl_win.was_deleted() {
            let _ = fl_win.take_focus();
            fl_win.redraw();
        }
        fltk::app::awake();
    }

    pub fn toggle_visible(this: &Rc<RefCell<Self>>) -> bool {
        let should_present = {
            let b = this.borrow();
            if b.lifecycle.is_closed() || b.fltk_window.was_deleted() {
                return false;
            }
            if !b.fltk_window.shown() || b.is_iconized {
                true
            } else if !runtime::is_simulating_event() {
                is_win32_obscured_or_hidden(b.fltk_window.raw_handle() as usize)
            } else {
                false
            }
        };
        if should_present {
            Self::present_window(this);
            true
        } else {
            Self::hide_window(this);
            false
        }
    }

    pub fn try_close(this: &Rc<RefCell<Self>>, force: bool) -> MfltkResult<bool> {
        let (window_id, is_modal, policy, maybe_on_close) = {
            let b = this.borrow();
            let cb_info = if force {
                None
            } else {
                Python::with_gil(|py| {
                    b.on_close
                        .as_ref()
                        .map(|cb| (cb.clone_ref(py), b.widget_id.clone()))
                })
            };
            (b.container_id, b.is_modal, b.close_policy, cb_info)
        };

        if force {
            Self::save_persisted_geometry(this);
            runtime::request_close_window(window_id)?;
            return Ok(true);
        }

        if let Some((cb, wid)) = maybe_on_close {
            let vetoed = Python::with_gil(|py| {
                let ev = Event::new(wid, "close", None, None);
                match Py::new(py, ev) {
                    Ok(py_ev) => match cb.bind(py).call1((py_ev,)) {
                        Ok(ret) => ret.extract::<bool>().ok() == Some(false),
                        Err(py_err) => {
                            py_err.print(py);
                            false
                        }
                    },
                    Err(py_err) => {
                        py_err.print(py);
                        false
                    }
                }
            });
            if vetoed {
                return Ok(false);
            }
        }

        if this.borrow().lifecycle.is_closed() {
            return Ok(true);
        }

        let effective = match policy {
            WindowClosePolicy::Auto => {
                if !is_modal
                    && crate::widgets::tray::has_active_trays()
                    && !runtime::is_quit_on_last_window_closed()
                {
                    WindowClosePolicy::Hide
                } else {
                    WindowClosePolicy::Destroy
                }
            }
            explicit => explicit,
        };

        match effective {
            WindowClosePolicy::Hide => {
                Self::hide_window(this);
            }
            WindowClosePolicy::Destroy | WindowClosePolicy::Auto => {
                Self::save_persisted_geometry(this);
                runtime::request_close_window(window_id)?;
            }
            WindowClosePolicy::Quit => {
                Self::save_persisted_geometry(this);
                runtime::close_all_windows()?;
            }
        }
        Ok(true)
    }

    pub fn relayout(this: &Rc<RefCell<Self>>) {
        let (w, h, closed) = {
            let borrow = this.borrow();
            (
                borrow.fltk_window.w(),
                borrow.fltk_window.h(),
                borrow.lifecycle.is_closed() || borrow.fltk_window.was_deleted(),
            )
        };
        if !closed {
            Self::relayout_with_size(this, w, h);
        }
    }

    pub fn position_toast_overlay(this: &Rc<RefCell<Self>>, win_w: i32, win_h: i32) {
        let (mut toast_w, count) = {
            let b = this.borrow();
            let cnt = b.toast_state.borrow().entries.len();
            (b.toast_widget.clone(), cnt)
        };
        if !toast_w.was_deleted() {
            if count > 0 && win_w > 40 && win_h > 60 {
                let tw = 312.min((win_w - 32).max(140));
                let th = (count as i32) * TOAST_ITEM_H + ((count - 1) as i32) * TOAST_GAP;
                toast_w.resize(
                    (win_w - tw - 20).max(8),
                    (win_h - th - 38).max(8),
                    tw,
                    th,
                );
                toast_w.show();
            } else {
                toast_w.hide();
            }
        }
    }

    pub fn hide_tooltip_overlay(this: &Rc<RefCell<Self>>) {
        let (mut tip_w, mut fl_win, was_vis) = {
            let Ok(b) = this.try_borrow() else {
                return;
            };
            let mut ts = b.tooltip_state.borrow_mut();
            let prev = ts.active;
            ts.active = false;
            ts.hovered_anchor = None;
            ts.hover_seq = ts.hover_seq.wrapping_add(1);
            (b.tooltip_widget.clone(), b.fltk_window.clone(), prev)
        };
        if !tip_w.was_deleted() {
            tip_w.hide();
        }
        if was_vis && !fl_win.was_deleted() {
            fl_win.redraw();
        }
    }

    pub fn show_tooltip_at_anchor(
        this: &Rc<RefCell<Self>>,
        anchor: (i32, i32, i32, i32),
        cursor: (i32, i32),
        text: &str,
    ) {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            Self::hide_tooltip_overlay(this);
            return;
        }
        let (mut tip_w, mut fl_win, win_w, win_h) = {
            let Ok(b) = this.try_borrow() else {
                return;
            };
            if b.lifecycle.is_closed() || b.fltk_window.was_deleted() {
                return;
            }
            (
                b.tooltip_widget.clone(),
                b.fltk_window.clone(),
                b.fltk_window.w(),
                b.fltk_window.h(),
            )
        };
        if win_w <= 48 || win_h <= 48 || tip_w.was_deleted() {
            return;
        }

        let max_text_w = 276.min((win_w - 36).max(60));
        let (lines, widest_w) = wrap_tooltip_lines(trimmed, max_text_w);
        let bw = (widest_w + 22).clamp(42, (win_w - 16).max(42));
        let bh = (lines.len() as i32) * 17 + 12;

        let (ax, ay, aw, ah) = anchor;
        let (mx, my) = cursor;
        let use_cursor_anchor = aw > 240 || ah > 120 || aw <= 2;
        let raw_x = if use_cursor_anchor {
            mx - bw / 4
        } else {
            ax + (aw - bw) / 2
        };
        let bx = raw_x.clamp(8, (win_w - bw - 8).max(8));

        let below_y = if use_cursor_anchor {
            my + 18
        } else {
            ay + ah + 6
        };
        let above_y = if use_cursor_anchor {
            my - bh - 10
        } else {
            ay - bh - 6
        };
        let by = if below_y + bh <= win_h - 8 {
            below_y.max(8)
        } else {
            above_y.clamp(8, (win_h - bh - 8).max(8))
        };

        {
            let b = this.borrow();
            let mut ts = b.tooltip_state.borrow_mut();
            ts.text = trimmed.to_string();
            ts.lines = lines;
            ts.active = true;
        }
        tip_w.resize(bx, by, bw, bh);
        tip_w.show();
        if !fl_win.was_deleted() {
            fl_win.redraw();
        }
    }

    pub fn update_hover_tooltip(this: &Rc<RefCell<Self>>, mx: i32, my: i32) {
        if !is_global_tooltip_enabled() {
            Self::hide_tooltip_overlay(this);
            return;
        }
        let (win, toast_w, popup_open) = {
            let Ok(b) = this.try_borrow() else {
                return;
            };
            if b.lifecycle.is_closed() || b.fltk_window.was_deleted() {
                return;
            }
            (
                b.fltk_window.clone(),
                b.toast_widget.clone(),
                b.overlay_host.is_popup_open(),
            )
        };
        if popup_open {
            Self::hide_tooltip_overlay(this);
            return;
        }
        let Some(grp) = fltk::group::Group::from_dyn_widget(&win) else {
            return;
        };
        let mut chain = Vec::new();
        collect_hit_chain_in_group(&grp, mx, my, &mut chain);

        let found = chain.into_iter().find_map(|cand| {
            if cand.is_same(&toast_w) {
                return None;
            }
            let tip = cand.tooltip()?;
            let clean = tip.trim().to_string();
            if clean.is_empty() {
                None
            } else {
                Some(((cand.x(), cand.y(), cand.w(), cand.h()), clean))
            }
        });

        let Some((anchor, tip_text)) = found else {
            Self::hide_tooltip_overlay(this);
            return;
        };

        let delay = global_tooltip_delay_ms();
        let (already_same, was_active, seq) = {
            let b = this.borrow();
            let mut ts = b.tooltip_state.borrow_mut();
            ts.last_cursor = (mx, my);
            if ts.hovered_anchor == Some(anchor) && ts.text == tip_text {
                (true, ts.active, ts.hover_seq)
            } else {
                ts.hovered_anchor = Some(anchor);
                ts.text = tip_text.clone();
                ts.hover_seq = ts.hover_seq.wrapping_add(1);
                (false, ts.active, ts.hover_seq)
            }
        };

        if already_same {
            return;
        }
        if delay == 0 || was_active {
            Self::show_tooltip_at_anchor(this, anchor, (mx, my), &tip_text);
            return;
        }

        let weak_win = Rc::downgrade(this);
        fltk::app::add_timeout3((delay as f64) / 1000.0, move |_h| {
            if let Some(strong) = weak_win.upgrade() {
                let pending = {
                    let Ok(b) = strong.try_borrow() else {
                        return;
                    };
                    let ts = b.tooltip_state.borrow();
                    if ts.hover_seq == seq {
                        ts.hovered_anchor.map(|anc| (anc, ts.last_cursor, ts.text.clone()))
                    } else {
                        None
                    }
                };
                if let Some((anc, cur, txt)) = pending {
                    Self::show_tooltip_at_anchor(&strong, anc, cur, &txt);
                }
            }
        });
    }

    pub fn relayout_with_size(this: &Rc<RefCell<Self>>, win_w: i32, win_h: i32) {
        let (
            children,
            mut fltk_win,
            mut def_tb,
            mut grips,
            frameless,
            resizable,
            is_max,
            has_custom_tb,
            is_closed,
        ) = {
            let borrow = this.borrow();
            (
                borrow.children.clone(),
                borrow.fltk_window.clone(),
                borrow.default_titlebar.clone(),
                borrow.resize_grips.clone(),
                borrow.frameless,
                borrow.resizable,
                borrow.is_maximized,
                borrow.has_custom_titlebar,
                borrow.lifecycle.is_closed() || borrow.fltk_window.was_deleted(),
            )
        };
        if is_closed || win_w <= 0 || win_h <= 0 {
            return;
        }

        let inset = if frameless && !is_max { 1 } else { 0 };
        let area_x = inset;
        let mut area_y = inset;
        let area_w = (win_w - inset * 2).max(1);
        let mut area_h = (win_h - inset * 2).max(1);

        if frameless && !has_custom_tb {
            let tbh = DEFAULT_TITLEBAR_H.min(area_h);
            def_tb.show();
            layout_default_frameless_titlebar(&mut def_tb, area_x, area_y, area_w, tbh);
            area_y += tbh;
            area_h = (area_h - tbh).max(1);
        } else if !def_tb.was_deleted() {
            def_tb.hide();
        }

        let mut visible: Vec<ChildElement> = Vec::with_capacity(children.len());
        for ch in &children {
            let is_vis = ch.constraints().borrow().visible;
            ch.set_native_visible(is_vis);
            if is_vis {
                visible.push(ch.clone());
            }
        }

        if visible.len() == 1 {
            let child = &visible[0];
            let (cw, ch, fill_main, has_ew, has_eh) = {
                let c = child.constraints().borrow();
                (
                    c.explicit_width.unwrap_or(area_w),
                    c.explicit_height.unwrap_or(area_h),
                    c.fill_main,
                    c.explicit_width.is_some(),
                    c.explicit_height.is_some(),
                )
            };
            let target_w = if fill_main && !has_ew {
                area_w
            } else {
                cw.min(area_w)
            };
            let target_h = if fill_main && !has_eh {
                area_h
            } else {
                ch.min(area_h)
            };
            child.apply_rect(area_x, area_y, target_w, target_h);
        } else if !visible.is_empty() {
            // Multiple direct children in Window (e.g. TitleBar + MenuBar + Flex + StatusBar):
            // Fixed-height children keep their explicit/intrinsic height while fill_main children share remaining height!
            let mut fixed_sum = 0i32;
            let mut flex_count = 0i32;
            for child in &visible {
                let c = child.constraints().borrow();
                if let Some(eh) = c.explicit_height {
                    fixed_sum += c.clamp_height(eh);
                } else if !c.fill_main {
                    fixed_sum += c.effective_height();
                } else {
                    flex_count += 1;
                }
            }
            let flex_each = if flex_count > 0 {
                ((area_h - fixed_sum).max(flex_count)) / flex_count
            } else {
                0
            };

            let mut cursor_y = area_y;
            for child in &visible {
                let (explicit_w, explicit_h, eff_h, fill_main) = {
                    let c = child.constraints().borrow();
                    (
                        c.explicit_width,
                        c.explicit_height,
                        c.effective_height(),
                        c.fill_main,
                    )
                };
                let target_w = explicit_w.unwrap_or(area_w).min(area_w);
                let target_h = if let Some(eh) = explicit_h {
                    eh
                } else if fill_main {
                    flex_each
                } else {
                    eff_h
                };
                child.apply_rect(area_x, cursor_y, target_w, target_h);
                cursor_y += target_h;
            }
        }

        // Position 8-way frameless resize grips along outer 5px perimeter
        if frameless && resizable && !is_max && win_w > 24 && win_h > 24 {
            let t = RESIZE_GRIP_THICKNESS;
            grips.left.resize(0, 0, t, win_h);
            grips.right.resize(win_w - t, 0, t, win_h);
            grips.top.resize(t, 0, (win_w - t * 2).max(1), t);
            grips.bottom.resize(t, win_h - t, (win_w - t * 2).max(1), t);
            grips.left.show();
            grips.right.show();
            grips.top.show();
            grips.bottom.show();
        } else {
            grips.left.hide();
            grips.right.hide();
            grips.top.hide();
            grips.bottom.hide();
        }

        let top_chrome_inset = if !frameless {
            0
        } else if !has_custom_tb {
            area_y
        } else {
            visible
                .first()
                .map(|ch| {
                    let w = ch.fltk_widget();
                    (w.y() + w.h()).max(inset)
                })
                .unwrap_or(inset)
        };

        let overlay_host = { this.borrow().overlay_host.clone() };
        overlay_host.set_chrome_insets(inset, top_chrome_inset);
        overlay_host.sync_window_size(win_w, win_h);
        Self::position_toast_overlay(this, win_w, win_h);

        if !fltk_win.was_deleted() {
            fltk_win.init_sizes();
            fltk_win.redraw();
        }
        let needs_rgn_sync = {
            let b = this.borrow();
            b.frameless && b.effective_corner_radius() > 10 && b.fltk_window.shown()
        };
        if needs_rgn_sync {
            Self::sync_platform_taskbar_style(this);
        }
    }
}

/// Top-level native desktop window managed as a Python context manager.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Window {
    pub(crate) node: Rc<RefCell<WindowNode>>,
}

impl Window {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn create_internal(
        title: &str,
        width: i32,
        height: i32,
        resizable: bool,
        frameless: bool,
        corner_radius: Option<i32>,
        modal: bool,
        skip_taskbar: bool,
        close_policy: WindowClosePolicy,
        id_prefix: &str,
    ) -> MfltkResult<Self> {
        runtime::ensure_gui_thread()?;
        if width <= 0 || height <= 0 {
            return Err(MfltkError::Layout(format!(
                "Window dimensions must be positive logical pixels, got width={width}, height={height}."
            )));
        }
        if let Some(cr) = corner_radius {
            if cr < 0 {
                return Err(MfltkError::Layout(format!(
                    "Window corner_radius must be >= 0, got {cr}."
                )));
            }
        }

        let (window_id, widget_id) = runtime::next_entity_id(id_prefix)?;
        let palette = runtime::current_theme()?;
        let lifecycle = WindowLifecycle::new(window_id);

        let mut fltk_window = fltk::window::Window::default().with_size(width, height);
        clamp_and_center_in_work_area(&mut fltk_window, width, height);
        let (init_w, init_h) = (fltk_window.w(), fltk_window.h());
        fltk_window.set_label(title);
        fltk_window.set_color(palette.background.to_fltk());
        if frameless {
            fltk_window.set_border(false);
        }
        // Disable C++ Fl_Group proportional child scaling so ModernFltk's layout engine has sole control,
        // while using size_range to enable/disable OS window border resizing & maximize button!
        fltk_window.make_resizable(false);
        if resizable {
            fltk_window.size_range(160, 120, 0, 0);
        } else {
            fltk_window.size_range(init_w, init_h, init_w, init_h);
        }
        if modal {
            fltk_window.make_modal(true);
        }
        fltk_window.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut shortcut_catcher = fltk::widget::Widget::new(0, 0, 0, 0, None);
        shortcut_catcher.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        fltk_window.add(&shortcut_catcher);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let overlay_host = WindowOverlayHost::new(init_w, init_h);
        let overlay_backdrop = overlay_host.backdrop();
        fltk_window.add(&overlay_backdrop);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut toast_widget = fltk::widget::Widget::new(0, 0, 1, 1, None);
        toast_widget.set_frame(FrameType::NoBox);
        toast_widget.hide();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        fltk_window.add(&toast_widget);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let toast_state = Rc::new(RefCell::new(ToastState {
            next_id: 1,
            max_visible: 4,
            entries: Vec::new(),
            hovered_close_id: None,
        }));

        let ts_for_draw = Rc::clone(&toast_state);
        toast_widget.draw(move |tw| {
            let palette = runtime::current_theme_unchecked();
            let (entries, hov_id) = {
                let st = ts_for_draw.borrow();
                (st.entries.clone(), st.hovered_close_id)
            };
            if entries.is_empty() {
                return;
            }
            let (tx, ty, tw_w) = (tw.x(), tw.y(), tw.w());
            for (idx, entry) in entries.iter().enumerate() {
                let iy = ty + (idx as i32) * (TOAST_ITEM_H + TOAST_GAP);
                let (accent, icon_name) = match entry.accent_kind {
                    1 => (palette.success, "check"),
                    2 => (palette.warning, "warning"),
                    3 => (palette.danger, "close"),
                    _ => (palette.primary, "info"),
                };
                primitives::set_ambient_surface(palette.background);
                primitives::draw_elevated_rounded_box(
                    tx,
                    iy,
                    tw_w,
                    TOAST_ITEM_H,
                    palette.radius_medium,
                    palette.card,
                    Some(palette.border),
                    palette.subtle_shadow,
                );
                primitives::set_ambient_surface(palette.card);
                primitives::draw_rounded_box(
                    tx + 7,
                    iy + 9,
                    4,
                    (TOAST_ITEM_H - 18).max(8),
                    2,
                    accent,
                    None,
                );
                crate::widgets::image::draw_tinted_icon(
                    icon_name,
                    tx + 17,
                    iy + (TOAST_ITEM_H - 15) / 2,
                    15,
                    accent,
                );
                primitives::draw_label_text(
                    &entry.message,
                    tx + 38,
                    iy,
                    (tw_w - 70).max(10),
                    TOAST_ITEM_H,
                    Font::HelveticaBold,
                    13,
                    palette.foreground,
                    Align::Left | Align::Inside | Align::Clip,
                );
                let cbx = tx + tw_w - 27;
                let cby = iy + (TOAST_ITEM_H - 20) / 2;
                let is_hov = hov_id == Some(entry.id);
                if is_hov {
                    primitives::draw_rounded_box(cbx, cby, 20, 20, 5, palette.secondary, None);
                }
                crate::widgets::image::draw_tinted_icon(
                    "close",
                    cbx + 4,
                    cby + 4,
                    12,
                    if is_hov {
                        palette.foreground
                    } else {
                        palette.muted_foreground
                    },
                );
            }
        });

        let mut tooltip_widget = fltk::widget::Widget::new(0, 0, 1, 1, None);
        tooltip_widget.set_frame(FrameType::NoBox);
        tooltip_widget.deactivate();
        tooltip_widget.hide();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        fltk_window.add(&tooltip_widget);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let tooltip_state = Rc::new(RefCell::new(WindowTooltipState {
            hover_seq: 0,
            hovered_anchor: None,
            last_cursor: (0, 0),
            text: String::new(),
            lines: Vec::new(),
            active: false,
        }));

        let tip_for_draw = Rc::clone(&tooltip_state);
        tooltip_widget.draw(move |tip_w| {
            let (lines, active) = {
                let st = tip_for_draw.borrow();
                (st.lines.clone(), st.active)
            };
            if !active || lines.is_empty() {
                return;
            }
            let pal = runtime::current_theme_unchecked();
            let (bx, by, bw, bh) = (tip_w.x(), tip_w.y(), tip_w.w(), tip_w.h());
            let tip_fill = pal.secondary.blend(pal.card, 38);
            primitives::set_ambient_surface(pal.background);
            primitives::draw_elevated_rounded_box(
                bx,
                by,
                bw,
                bh,
                6,
                tip_fill,
                Some(pal.border),
                pal.subtle_shadow,
            );
            primitives::set_ambient_surface(tip_fill);
            let mut ly = by + 6;
            for line in &lines {
                primitives::draw_label_text(
                    line,
                    bx + 11,
                    ly,
                    (bw - 22).max(4),
                    17,
                    Font::Helvetica,
                    12,
                    pal.foreground,
                    Align::Left | Align::Inside | Align::Clip,
                );
                ly += 17;
            }
        });

        let mut placeholder_tb = fltk::group::Group::new(0, 0, 1, 1, None);
        placeholder_tb.set_frame(FrameType::NoBox);
        placeholder_tb.hide();
        placeholder_tb.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let dummy_grip = || {
            let mut g = fltk::widget::Widget::new(0, 0, 1, 1, None);
            g.set_frame(FrameType::NoBox);
            g.hide();
            fltk::group::Group::set_current(None::<&fltk::group::Group>);
            g
        };
        let placeholder_grips = FramelessResizeGrips {
            left: dummy_grip(),
            right: dummy_grip(),
            top: dummy_grip(),
            bottom: dummy_grip(),
        };

        let node = Rc::new(RefCell::new(WindowNode {
            container_id: window_id,
            widget_id,
            title_text: title.to_string(),
            title_i18n_slot: Rc::new(RefCell::new(None)),
            title_i18n_hook: Cell::new(false),
            icon_source: None,
            frameless,
            corner_radius,
            is_fullscreen: false,
            resizable,
            is_modal: modal,
            skip_taskbar,
            close_policy,
            is_iconized: false,
            saved_hidden_geom: None,
            logical_w: init_w,
            logical_h: init_h,
            in_titlebar_drag: false,
            min_w: 160,
            min_h: 120,
            is_maximized: false,
            restore_rect: None,
            has_custom_titlebar: false,
            default_titlebar: placeholder_tb.clone(),
            resize_grips: placeholder_grips.clone(),
            fltk_window: fltk_window.clone(),
            overlay_host: overlay_host.clone(),
            toast_widget: toast_widget.clone(),
            toast_state: Rc::clone(&toast_state),
            tooltip_widget: tooltip_widget.clone(),
            tooltip_state,
            lifecycle: Rc::clone(&lifecycle),
            children: Vec::new(),
            entered: false,
            active_in_context: false,
            on_close: None,
            on_file_drop: None,
            shortcuts: Vec::new(),
            persist_binding: None,
            pending_maximize_on_show: false,
        }));

        fltk::group::Group::delete(placeholder_tb);
        fltk::widget::Widget::delete(placeholder_grips.left);
        fltk::widget::Widget::delete(placeholder_grips.right);
        fltk::widget::Widget::delete(placeholder_grips.top);
        fltk::widget::Widget::delete(placeholder_grips.bottom);

        let mut default_tb = build_default_frameless_titlebar(&node);
        if !frameless {
            default_tb.hide();
        }
        let real_grips = FramelessResizeGrips {
            left: build_single_resize_grip(0, Rc::downgrade(&node)),
            right: build_single_resize_grip(1, Rc::downgrade(&node)),
            top: build_single_resize_grip(2, Rc::downgrade(&node)),
            bottom: build_single_resize_grip(3, Rc::downgrade(&node)),
        };
        fltk_window.add(&default_tb);
        fltk_window.add(&real_grips.left);
        fltk_window.add(&real_grips.right);
        fltk_window.add(&real_grips.top);
        fltk_window.add(&real_grips.bottom);
        fltk_window.add(&overlay_backdrop);
        fltk_window.add(&toast_widget);
        fltk_window.add(&tooltip_widget);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        {
            let mut b = node.borrow_mut();
            b.default_titlebar = default_tb;
            b.resize_grips = real_grips;
        }

        let weak_for_toast = Rc::downgrade(&node);
        let ts_for_handle = Rc::clone(&toast_state);
        toast_widget.handle(move |tw, ev| {
            let mx = runtime::ev_x();
            let my = runtime::ev_y();
            let (tx, ty, tw_w) = (tw.x(), tw.y(), tw.w());
            let stride = TOAST_ITEM_H + TOAST_GAP;

            match ev {
                FltkEvent::Enter => true,
                FltkEvent::Leave => {
                    let changed = ts_for_handle.borrow_mut().hovered_close_id.take().is_some();
                    if let Some(mut win) = tw.window() {
                        win.set_cursor(Cursor::Default);
                        if changed {
                            win.redraw();
                        }
                    }
                    true
                }
                FltkEvent::Move => {
                    let mut next_hov = None;
                    {
                        let st = ts_for_handle.borrow();
                        for (idx, entry) in st.entries.iter().enumerate() {
                            let iy = ty + (idx as i32) * stride;
                            let cbx = tx + tw_w - 27;
                            let cby = iy + (TOAST_ITEM_H - 20) / 2;
                            if mx >= cbx && mx < cbx + 20 && my >= cby && my < cby + 20 {
                                next_hov = Some(entry.id);
                                break;
                            }
                        }
                    }
                    let changed = {
                        let mut st = ts_for_handle.borrow_mut();
                        let d = st.hovered_close_id != next_hov;
                        st.hovered_close_id = next_hov;
                        d
                    };
                    if let Some(mut win) = tw.window() {
                        win.set_cursor(if next_hov.is_some() {
                            Cursor::Hand
                        } else {
                            Cursor::Default
                        });
                        if changed {
                            win.redraw();
                        }
                    }
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => {
                    let mut removed = false;
                    {
                        let mut st = ts_for_handle.borrow_mut();
                        let mut hit_idx = None;
                        for (idx, _) in st.entries.iter().enumerate() {
                            let iy = ty + (idx as i32) * stride;
                            if mx >= tx && mx < tx + tw_w && my >= iy && my < iy + TOAST_ITEM_H {
                                hit_idx = Some(idx);
                                break;
                            }
                        }
                        if let Some(i) = hit_idx {
                            st.entries.remove(i);
                            st.hovered_close_id = None;
                            removed = true;
                        }
                    }
                    if removed {
                        if let Some(strong) = weak_for_toast.upgrade() {
                            let (ww, wh) = {
                                let b = strong.borrow();
                                (b.fltk_window.w(), b.fltk_window.h())
                            };
                            WindowNode::position_toast_overlay(&strong, ww, wh);
                            strong.borrow().fltk_window.clone().redraw();
                        }
                        return true;
                    }
                    false
                }
                FltkEvent::Released => true,
                _ => false,
            }
        });

        let weak_for_border_draw = Rc::downgrade(&node);
        fltk_window.draw(move |w| {
            if let Some(strong) = weak_for_border_draw.upgrade() {
                let (is_fl, is_max) = {
                    let b = strong.borrow();
                    (b.frameless, b.is_maximized)
                };
                if is_fl && !is_max && w.w() > 2 && w.h() > 2 {
                    let pal = runtime::current_theme_unchecked();
                    draw::set_draw_color(pal.border.to_fltk());
                    draw::set_line_style(draw::LineStyle::Solid, 1);
                    draw::draw_rect(0, 0, w.w(), w.h());
                    draw::set_line_style(draw::LineStyle::Solid, 0);
                }
            }
        });

        let weak_for_close = Rc::downgrade(&node);
        fltk_window.set_callback(move |_w| {
            if app::event() == FltkEvent::Shortcut && app::event_key() == Key::Escape {
                return;
            }
            if let Some(strong) = weak_for_close.upgrade() {
                let _ = WindowNode::try_close(&strong, false);
            }
        });

        let weak_for_resize = Rc::downgrade(&node);
        fltk_window.resize_callback(move |_w, _x, _y, w, h| {
            if let Some(strong) = weak_for_resize.upgrade() {
                let is_dragging = {
                    let mut b = strong.borrow_mut();
                    if !b.in_titlebar_drag && !b.is_maximized && w > 0 && h > 0 {
                        b.logical_w = w;
                        b.logical_h = h;
                    }
                    b.in_titlebar_drag
                };
                if !is_dragging {
                    WindowNode::relayout_with_size(&strong, w, h);
                }
            }
        });

        let weak_for_shortcuts = Rc::downgrade(&node);
        shortcut_catcher.handle(move |_w, ev| {
            if ev != FltkEvent::Shortcut {
                return false;
            }
            let Some(strong) = weak_for_shortcuts.upgrade() else {
                return false;
            };
            if strong.borrow().lifecycle.is_closed() {
                return false;
            }
            let matched_cb = Python::with_gil(|py| {
                let b = strong.borrow();
                for binding in &b.shortcuts {
                    if match_fltk_shortcut(binding.shortcut) {
                        return Some((
                            binding.callback.clone_ref(py),
                            b.widget_id.clone(),
                            binding.spec.clone(),
                        ));
                    }
                }
                None
            });
            if let Some((cb, wid, spec)) = matched_cb {
                let ev_obj = Event::new(wid, "shortcut", None, None).with_text(spec);
                runtime::dispatch_event(&cb, ev_obj);
                return true;
            }
            false
        });

        let weak_for_handle = Rc::downgrade(&node);
        let dnd_pending = Rc::new(Cell::new(false));
        fltk_window.handle(move |_w, ev| {
            let Some(strong) = weak_for_handle.upgrade() else {
                return false;
            };
            let is_closed = strong.borrow().lifecycle.is_closed();
            if is_closed {
                return false;
            }

            match ev {
                FltkEvent::Hide => {
                    WindowNode::hide_tooltip_overlay(&strong);
                    let still_shown = strong.borrow().fltk_window.shown();
                    if still_shown {
                        strong.borrow_mut().is_iconized = true;
                    }
                    false
                }
                FltkEvent::Leave | FltkEvent::Unfocus => {
                    WindowNode::hide_tooltip_overlay(&strong);
                    false
                }
                FltkEvent::Move => {
                    WindowNode::update_hover_tooltip(&strong, app::event_x(), app::event_y());
                    false
                }
                FltkEvent::MouseWheel | FltkEvent::KeyDown => {
                    WindowNode::hide_tooltip_overlay(&strong);
                    false
                }
                FltkEvent::Show | FltkEvent::Focus => {
                    strong.borrow_mut().is_iconized = false;
                    false
                }
                FltkEvent::Push => {
                    WindowNode::hide_tooltip_overlay(&strong);
                    if app::event_mouse_button() == MouseButton::Right {
                        if strong.borrow().overlay_host.is_open() {
                            return true;
                        }
                        let win_id = strong.borrow().container_id;
                        runtime::try_popup_window_context_menu(
                            win_id,
                            app::event_x(),
                            app::event_y(),
                        )
                    } else {
                        false
                    }
                }
                FltkEvent::DndEnter | FltkEvent::DndDrag | FltkEvent::DndLeave => {
                    strong.borrow().on_file_drop.is_some()
                }
                FltkEvent::DndRelease => {
                    let has_drop = strong.borrow().on_file_drop.is_some();
                    if has_drop {
                        dnd_pending.set(true);
                    }
                    has_drop
                }
                FltkEvent::Paste if dnd_pending.get() => {
                    dnd_pending.set(false);
                    let raw_text = app::event_text();
                    let paths = parse_dropped_paths(&raw_text);
                    let extracted = Python::with_gil(|py| {
                        let b = strong.borrow();
                        b.on_file_drop
                            .as_ref()
                            .map(|cb| (cb.clone_ref(py), b.widget_id.clone()))
                    });
                    if let Some((cb, wid)) = extracted {
                        let ev_obj = Event::new(wid, "file_drop", None, None).with_row(paths);
                        runtime::dispatch_event(&cb, ev_obj);
                        return true;
                    }
                    false
                }
                _ => false,
            }
        });

        let node_for_cleanup = Rc::clone(&node);
        let weak_for_theme_hook = Rc::downgrade(&node);
        let weak_for_relayout_hook = Rc::downgrade(&node);
        let weak_for_present_hook = Rc::downgrade(&node);
        runtime::register_window(
            window_id,
            ManagedWindowRecord {
                fltk_window,
                overlay_host,
                lifecycle,
                cleanup_hooks: vec![Box::new(move || {
                    if let Ok(mut n) = node_for_cleanup.try_borrow_mut() {
                        n.on_close = None;
                        n.on_file_drop = None;
                        n.shortcuts.clear();
                        n.persist_binding = None;
                    }
                })],
                refresh_hooks: vec![Rc::new(RefCell::new(
                    move |_tokens: &crate::theme::ThemeTokens| {
                        if let Some(strong) = weak_for_theme_hook.upgrade() {
                            WindowNode::sync_platform_taskbar_style(&strong);
                        }
                    },
                ))],
                locale_hooks: Vec::new(),
                relayout_hook: Some(Rc::new(move || {
                    if let Some(strong) = weak_for_relayout_hook.upgrade() {
                        WindowNode::relayout(&strong);
                    }
                })),
                present_hook: Some(Rc::new(move || {
                    if let Some(strong) = weak_for_present_hook.upgrade() {
                        let is_min = strong.borrow().is_iconized;
                        if !is_min {
                            WindowNode::present_window(&strong);
                        }
                    }
                })),
                context_menus: Vec::new(),
            },
        )?;

        Ok(Self { node })
    }

    pub(crate) fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        let borrow = self.node.borrow();
        if borrow.lifecycle.is_closed() || borrow.fltk_window.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Window '{}' has been closed and can no longer be accessed.",
                borrow.widget_id
            )));
        }
        Ok(())
    }

    pub(crate) fn show_toast_overlay(
        &self,
        message: &str,
        accent_kind: u8,
        duration_ms: u64,
    ) -> MfltkResult<()> {
        self.ensure_alive()?;
        let entry_id = {
            let b = self.node.borrow();
            let mut ts = b.toast_state.borrow_mut();
            let id = ts.next_id;
            ts.next_id = ts.next_id.wrapping_add(1);
            let max_vis = ts.max_visible.max(1);
            while ts.entries.len() >= max_vis {
                ts.entries.remove(0);
            }
            ts.entries.push(ToastEntry {
                id,
                message: message.to_string(),
                accent_kind,
            });
            id
        };
        let (w, h) = {
            let b = self.node.borrow();
            (b.fltk_window.w(), b.fltk_window.h())
        };
        WindowNode::position_toast_overlay(&self.node, w, h);
        self.node.borrow().fltk_window.clone().redraw();

        let weak_node = Rc::downgrade(&self.node);
        fltk::app::add_timeout3((duration_ms as f64) / 1000.0, move |_handle| {
            if let Some(strong) = weak_node.upgrade() {
                let changed = {
                    let b = strong.borrow();
                    if b.lifecycle.is_closed() || b.fltk_window.was_deleted() {
                        false
                    } else {
                        let mut ts = b.toast_state.borrow_mut();
                        let before = ts.entries.len();
                        ts.entries.retain(|e| e.id != entry_id);
                        ts.entries.len() != before
                    }
                };
                if changed {
                    let (ww, wh) = {
                        let b = strong.borrow();
                        (b.fltk_window.w(), b.fltk_window.h())
                    };
                    WindowNode::position_toast_overlay(&strong, ww, wh);
                    strong.borrow().fltk_window.clone().redraw();
                }
            }
        });
        Ok(())
    }

    pub(crate) fn clear_toasts(&self) -> MfltkResult<()> {
        self.ensure_alive()?;
        {
            let b = self.node.borrow();
            let mut ts = b.toast_state.borrow_mut();
            ts.entries.clear();
            ts.hovered_close_id = None;
        }
        let (w, h) = {
            let b = self.node.borrow();
            (b.fltk_window.w(), b.fltk_window.h())
        };
        WindowNode::position_toast_overlay(&self.node, w, h);
        self.node.borrow().fltk_window.clone().redraw();
        Ok(())
    }

    pub(crate) fn active_toast_count(&self) -> MfltkResult<usize> {
        self.ensure_alive()?;
        Ok(self.node.borrow().toast_state.borrow().entries.len())
    }

    pub(crate) fn set_toast_max_visible(&self, count: usize) -> MfltkResult<()> {
        self.ensure_alive()?;
        if count == 0 {
            return Err(MfltkError::Layout(
                "Toast.set_max_visible count must be >= 1.".to_string(),
            ));
        }
        {
            let b = self.node.borrow();
            let mut ts = b.toast_state.borrow_mut();
            ts.max_visible = count;
            while ts.entries.len() > count {
                ts.entries.remove(0);
            }
        }
        let (w, h) = {
            let b = self.node.borrow();
            (b.fltk_window.w(), b.fltk_window.h())
        };
        WindowNode::position_toast_overlay(&self.node, w, h);
        self.node.borrow().fltk_window.clone().redraw();
        Ok(())
    }

    pub(crate) fn show_tooltip_manual(&self, x: i32, y: i32, text: &str) -> MfltkResult<()> {
        self.ensure_alive()?;
        WindowNode::show_tooltip_at_anchor(&self.node, (x, y, 1, 1), (x, y), text);
        Ok(())
    }

    pub(crate) fn hide_tooltip_manual(&self) -> MfltkResult<()> {
        self.ensure_alive()?;
        WindowNode::hide_tooltip_overlay(&self.node);
        Ok(())
    }

    pub(crate) fn active_tooltip_text(&self) -> MfltkResult<Option<String>> {
        self.ensure_alive()?;
        let b = self.node.borrow();
        let ts = b.tooltip_state.borrow();
        if ts.active && !ts.text.is_empty() {
            Ok(Some(ts.text.clone()))
        } else {
            Ok(None)
        }
    }
}

#[pymethods]
impl Window {
    #[new]
    #[pyo3(signature = (title="ModernFltk", width=640, height=480, resizable=true, frameless=false, close_policy="auto", skip_taskbar=false, corner_radius=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        title: &str,
        width: i32,
        height: i32,
        resizable: bool,
        frameless: bool,
        close_policy: &str,
        skip_taskbar: bool,
        corner_radius: Option<i32>,
    ) -> PyResult<Self> {
        let parsed_policy = WindowClosePolicy::parse(close_policy)?;
        Ok(Self::create_internal(
            title,
            width,
            height,
            resizable,
            frameless,
            corner_radius,
            false,
            skip_taskbar,
            parsed_policy,
            "window",
        )?)
    }

    fn __enter__<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !runtime::container_stack_is_empty()? {
                return Err(MfltkError::Layout(
                    "Window context cannot be nested inside another Window or Flex context."
                        .to_string(),
                )
                .into());
            }
            let mut node = this.node.borrow_mut();
            if node.entered {
                return Err(MfltkError::Layout(
                    "Window context has already been entered and cannot be entered again."
                        .to_string(),
                )
                .into());
            }
            node.entered = true;
            node.active_in_context = true;
        }

        let node_rc = Rc::clone(&slf.borrow().node);
        runtime::push_container(ContainerFrame::Window(node_rc))?;
        Ok(slf)
    }

    #[pyo3(signature = (exc_type=None, _exc_value=None, _traceback=None))]
    fn __exit__(
        &self,
        exc_type: Option<&Bound<'_, PyAny>>,
        _exc_value: Option<&Bound<'_, PyAny>>,
        _traceback: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        let container_id = {
            let mut node = self.node.borrow_mut();
            node.active_in_context = false;
            node.container_id
        };
        let pop_res = runtime::pop_expected_container(container_id);

        if exc_type.is_some() {
            let _ = runtime::request_close_window(container_id);
            pop_res?;
            return Ok(false);
        }

        pop_res?;

        WindowNode::relayout(&self.node);
        let mut maybe_show = {
            let borrow = self.node.borrow();
            if !borrow.lifecycle.is_closed() && !borrow.fltk_window.was_deleted() {
                Some(borrow.fltk_window.clone())
            } else {
                None
            }
        };
        if let Some(ref mut win) = maybe_show {
            win.show();
            WindowNode::sync_platform_taskbar_style(&self.node);
            let want_max = {
                let mut b = self.node.borrow_mut();
                let m = b.pending_maximize_on_show;
                b.pending_maximize_on_show = false;
                m
            };
            if want_max {
                WindowNode::set_maximized(&self.node, true);
            }
            if runtime::is_app_running() {
                raise_win32_foreground(win.raw_handle() as usize);
            }
        }
        WindowNode::relayout(&self.node);
        Ok(false)
    }

    pub fn title<'py>(slf: Bound<'py, Self>, value: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut win = {
                let mut b = this.node.borrow_mut();
                *b.title_i18n_slot.borrow_mut() = None;
                b.title_text = value.to_string();
                b.fltk_window.clone()
            };
            win.set_label(value);
            win.redraw();
        }
        Ok(slf)
    }

    pub fn set_title<'py>(slf: Bound<'py, Self>, value: &str) -> PyResult<Bound<'py, Self>> {
        Self::title(slf, value)
    }

    #[pyo3(signature = (key, **kwargs))]
    pub fn i18n_title<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let binding = crate::i18n::I18nBinding::new(key, crate::i18n::extract_i18n_kwargs(kwargs));
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (win_id, slot, already_hooked) = {
                let b = this.node.borrow();
                (
                    b.container_id,
                    Rc::clone(&b.title_i18n_slot),
                    b.title_i18n_hook.replace(true),
                )
            };
            let weak_node = Rc::downgrade(&this.node);
            let initial = binding.resolve();
            *slot.borrow_mut() = Some(binding);
            {
                let mut win = {
                    let mut b = this.node.borrow_mut();
                    b.title_text = initial.clone();
                    b.fltk_window.clone()
                };
                win.set_label(&initial);
                win.redraw();
            }
            if !already_hooked {
                let slot_rc = Rc::clone(&slot);
                runtime::register_window_locale_hook(win_id, move |_loc| {
                    let Some(txt) = slot_rc.borrow().as_ref().map(crate::i18n::I18nBinding::resolve)
                    else {
                        return;
                    };
                    if let Some(strong) = weak_node.upgrade() {
                        let mut maybe_win = {
                            let Ok(mut b) = strong.try_borrow_mut() else {
                                return;
                            };
                            if b.lifecycle.is_closed() || b.fltk_window.was_deleted() {
                                None
                            } else {
                                b.title_text = txt.clone();
                                Some(b.fltk_window.clone())
                            }
                        };
                        if let Some(ref mut w) = maybe_win {
                            w.set_label(&txt);
                            w.redraw();
                        }
                    }
                })?;
            }
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(MfltkError::Layout(format!(
                "Window width must be > 0, got {width}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (mut win, h) = {
                let mut b = this.node.borrow_mut();
                b.logical_w = width;
                let cur_h = b.logical_h;
                (b.fltk_window.clone(), cur_h)
            };
            win.set_size(width, h);
            WindowNode::relayout_with_size(&this.node, width, h);
        }
        Ok(slf)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if height <= 0 {
            return Err(MfltkError::Layout(format!(
                "Window height must be > 0, got {height}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (mut win, w) = {
                let mut b = this.node.borrow_mut();
                b.logical_h = height;
                let cur_w = b.logical_w;
                (b.fltk_window.clone(), cur_w)
            };
            win.set_size(w, height);
            WindowNode::relayout_with_size(&this.node, w, height);
        }
        Ok(slf)
    }

    pub fn min_size<'py>(
        slf: Bound<'py, Self>,
        min_width: i32,
        min_height: i32,
    ) -> PyResult<Bound<'py, Self>> {
        if min_width <= 0 || min_height <= 0 {
            return Err(MfltkError::Layout(format!(
                "Window min_size must be positive, got ({min_width}, {min_height})."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut win = {
                let mut b = this.node.borrow_mut();
                b.min_w = min_width;
                b.min_h = min_height;
                b.fltk_window.clone()
            };
            win.size_range(min_width, min_height, 0, 0);
        }
        Ok(slf)
    }

    #[pyo3(signature = (skip=true))]
    pub fn skip_taskbar<'py>(slf: Bound<'py, Self>, skip: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.node.borrow_mut().skip_taskbar = skip;
            WindowNode::sync_platform_taskbar_style(&this.node);
        }
        Ok(slf)
    }

    pub fn close_policy<'py>(slf: Bound<'py, Self>, policy: &str) -> PyResult<Bound<'py, Self>> {
        let parsed = WindowClosePolicy::parse(policy)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.node.borrow_mut().close_policy = parsed;
        }
        Ok(slf)
    }

    #[pyo3(signature = (enabled=true))]
    pub fn close_to_tray<'py>(slf: Bound<'py, Self>, enabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.node.borrow_mut().close_policy = if enabled {
                WindowClosePolicy::Hide
            } else {
                WindowClosePolicy::Destroy
            };
        }
        Ok(slf)
    }

    pub fn show<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            WindowNode::present_window(&this.node);
        }
        Ok(slf)
    }

    pub fn present<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            WindowNode::present_window(&this.node);
        }
        Ok(slf)
    }

    pub fn toggle_visible(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(WindowNode::toggle_visible(&self.node))
    }

    pub fn hide<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            WindowNode::hide_window(&this.node);
        }
        Ok(slf)
    }

    pub fn minimize<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut win = {
                let mut b = this.node.borrow_mut();
                b.is_iconized = true;
                b.fltk_window.clone()
            };
            win.iconize();
        }
        Ok(slf)
    }

    pub fn maximize<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            WindowNode::set_maximized(&this.node, true);
        }
        Ok(slf)
    }

    pub fn restore<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            WindowNode::set_maximized(&this.node, false);
        }
        Ok(slf)
    }

    pub fn close(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(WindowNode::try_close(&self.node, false)?)
    }

    pub fn force_close(&self) -> PyResult<()> {
        self.ensure_alive()?;
        let _ = WindowNode::try_close(&self.node, true)?;
        Ok(())
    }

    /// Registers a close interception callback. Returning `False` cancels closing the window.
    pub fn on_close<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "Window.on_close expects a callable accepting an Event parameter.".to_string(),
                )
                .into());
            }
            this.node.borrow_mut().on_close = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    /// Registers a Drag & Drop callback receiving `event.value = list[str]` of dropped file paths.
    pub fn on_file_drop<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "Window.on_file_drop expects a callable accepting an Event parameter."
                        .to_string(),
                )
                .into());
            }
            this.node.borrow_mut().on_file_drop = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    /// Binds a window-wide keyboard shortcut (e.g. `'Ctrl+S'`, `'Ctrl+Shift+P'`, `'F5'`).
    pub fn shortcut<'py>(
        slf: Bound<'py, Self>,
        spec: &str,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "Window.shortcut expects a callable accepting an Event parameter.".to_string(),
                )
                .into());
            }
            let parsed = parse_shortcut_spec(spec)?;
            this.node.borrow_mut().shortcuts.push(WindowShortcutBinding {
                spec: spec.to_string(),
                shortcut: parsed,
                callback: callback.clone().unbind(),
            });
        }
        Ok(slf)
    }

    pub fn icon<'py>(slf: Bound<'py, Self>, source: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let palette = runtime::current_theme()?;
            let rgb = load_window_rgb_icon(source, palette.primary)?;
            let mut win = {
                let mut b = this.node.borrow_mut();
                b.icon_source = Some(source.trim().to_string());
                b.fltk_window.clone()
            };
            win.set_icon(Some(rgb));
            win.redraw();
        }
        Ok(slf)
    }

    #[pyo3(signature = (fullscreen=true))]
    pub fn fullscreen<'py>(slf: Bound<'py, Self>, fullscreen: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut win = {
                let mut b = this.node.borrow_mut();
                b.is_fullscreen = fullscreen;
                b.fltk_window.clone()
            };
            win.fullscreen(fullscreen);
            WindowNode::sync_platform_taskbar_style(&this.node);
        }
        Ok(slf)
    }

    pub fn corner_radius<'py>(
        slf: Bound<'py, Self>,
        radius: i32,
    ) -> PyResult<Bound<'py, Self>> {
        if radius < 0 {
            return Err(MfltkError::Layout(format!(
                "Window corner_radius must be >= 0, got {radius}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.node.borrow_mut().corner_radius = Some(radius);
            WindowNode::sync_platform_taskbar_style(&this.node);
        }
        Ok(slf)
    }

    #[getter]
    pub fn corner_radius_value(&self) -> PyResult<i32> {
        self.ensure_alive()?;
        Ok(self.node.borrow().effective_corner_radius())
    }

    /// Binds an `AppStorage` slot (`key="main_window"` by default) to restore saved `(x, y, width, height, maximized)`
    /// with unplugged-monitor off-screen clamping protection, and automatically saves geometry on hide/close.
    #[pyo3(signature = (storage, key="main_window"))]
    pub fn persist<'py>(
        slf: Bound<'py, Self>,
        py: Python<'py>,
        storage: &crate::storage::AppStorage,
        key: &str,
    ) -> PyResult<Bound<'py, Self>> {
        let trimmed = key.trim();
        if trimmed.is_empty() {
            return Err(
                MfltkError::General("Window.persist key cannot be empty.".to_string()).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let loaded = storage.load_window_geometry(py, trimmed);
            {
                let mut b = this.node.borrow_mut();
                b.persist_binding = Some((storage.clone(), trimmed.to_string()));
            }
            if let Some((sx, sy, sw, sh, was_max)) = loaded {
                let (min_w, min_h, resizable, is_shown, mut fl_win) = {
                    let b = this.node.borrow();
                    (
                        b.min_w,
                        b.min_h,
                        b.resizable,
                        b.fltk_window.shown(),
                        b.fltk_window.clone(),
                    )
                };
                let target_w = if resizable { sw.max(min_w) } else { fl_win.w() };
                let target_h = if resizable { sh.max(min_h) } else { fl_win.h() };

                if crate::storage::is_window_grab_area_on_screen(sx, sy, target_w) {
                    fl_win.resize(sx, sy, target_w, target_h);
                } else {
                    clamp_and_center_in_work_area(&mut fl_win, target_w, target_h);
                }
                let (final_w, final_h) = (fl_win.w(), fl_win.h());
                {
                    let mut b = this.node.borrow_mut();
                    b.logical_w = final_w;
                    b.logical_h = final_h;
                }
                if is_shown {
                    WindowNode::relayout_with_size(&this.node, final_w, final_h);
                    if was_max && resizable {
                        WindowNode::set_maximized(&this.node, true);
                    }
                } else if was_max && resizable {
                    this.node.borrow_mut().pending_maximize_on_show = true;
                }
            }
        }
        Ok(slf)
    }

    pub fn center<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut win = this.node.borrow().fltk_window.clone();
            let (w, h) = (win.w(), win.h());
            clamp_and_center_in_work_area(&mut win, w, h);
            let (nw, nh) = (win.w(), win.h());
            WindowNode::relayout_with_size(&this.node, nw, nh);
        }
        Ok(slf)
    }

    /// Captures the rendered client area of this `Window` synchronously via offscreen `ImageSurface`
    /// as `(width, height, rgb_bytes)`, completely independent of OS screen occlusion or WM_PAINT lag.
    pub fn capture_rgb<'py>(
        &self,
        py: Python<'py>,
    ) -> PyResult<(i32, i32, Bound<'py, pyo3::types::PyBytes>)> {
        struct SurfacePopGuard;
        impl Drop for SurfacePopGuard {
            fn drop(&mut self) {
                fltk::surface::ImageSurface::pop_current();
            }
        }

        self.ensure_alive()?;
        let win = self.node.borrow().fltk_window.clone();
        let w = win.w().max(1);
        let h = win.h().max(1);
        let surf = fltk::surface::ImageSurface::new(w, h, false);
        fltk::surface::ImageSurface::push_current(&surf);
        let _pop_guard = SurfacePopGuard;
        surf.draw(&win, 0, 0);
        drop(_pop_guard);

        let img = surf.image().ok_or_else(|| {
            MfltkError::General("Failed to capture offscreen ImageSurface.".to_string())
        })?;
        let iw = img.data_w();
        let ih = img.data_h();
        let data = img.to_rgb_data();
        Ok((iw, ih, pyo3::types::PyBytes::new(py, &data)))
    }

    /// Captures and encodes the rendered client area of this `Window` directly to a lossless PNG file
    /// on disk with zero third-party Python dependencies (`Pillow` not required).
    pub fn save_png<'py>(slf: Bound<'py, Self>, path: &str) -> PyResult<Bound<'py, Self>> {
        struct SurfacePopGuard;
        impl Drop for SurfacePopGuard {
            fn drop(&mut self) {
                fltk::surface::ImageSurface::pop_current();
            }
        }

        let trimmed = path.trim();
        if trimmed.is_empty() {
            return Err(MfltkError::General("Window.save_png path cannot be empty.".to_string()).into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let win = this.node.borrow().fltk_window.clone();
            let w = win.w().max(1);
            let h = win.h().max(1);
            let surf = fltk::surface::ImageSurface::new(w, h, false);
            fltk::surface::ImageSurface::push_current(&surf);
            let _pop_guard = SurfacePopGuard;
            surf.draw(&win, 0, 0);
            drop(_pop_guard);

            let img = surf.image().ok_or_else(|| {
                MfltkError::General("Failed to capture offscreen ImageSurface.".to_string())
            })?;
            let iw = img.data_w().max(1) as u32;
            let ih = img.data_h().max(1) as u32;
            let data = img.to_rgb_data();

            let out_path = std::path::Path::new(trimmed);
            if let Some(parent) = out_path.parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent).map_err(|e| {
                        MfltkError::General(format!(
                            "Window.save_png failed to create parent directory '{}': {e}",
                            parent.display()
                        ))
                    })?;
                }
            }
            let file = std::fs::File::create(out_path).map_err(|e| {
                MfltkError::General(format!("Window.save_png failed to create '{trimmed}': {e}"))
            })?;
            let writer = std::io::BufWriter::new(file);
            let mut encoder = png::Encoder::new(writer, iw, ih);
            encoder.set_color(png::ColorType::Rgb);
            encoder.set_depth(png::BitDepth::Eight);
            let mut png_writer = encoder.write_header().map_err(|e| {
                MfltkError::General(format!("Window.save_png header encoding error: {e}"))
            })?;
            png_writer.write_image_data(&data).map_err(|e| {
                MfltkError::General(format!("Window.save_png pixel encoding error: {e}"))
            })?;
        }
        Ok(slf)
    }

    pub fn context_menu<'py>(
        slf: Bound<'py, Self>,
        menu: &ContextMenu,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (win_id, wid) = {
                let b = this.node.borrow();
                (b.container_id, b.fltk_window.as_base_widget())
            };
            runtime::register_widget_context_menu(win_id, wid, menu.clone())?;
        }
        Ok(slf)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let win = &self.node.borrow().fltk_window;
        Ok((win.x(), win.y(), win.w(), win.h()))
    }

    #[getter]
    pub fn is_shown(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.node.borrow().fltk_window.shown())
    }

    #[getter]
    pub fn is_maximized(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.node.borrow().is_maximized)
    }

    #[getter]
    pub fn is_frameless(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.node.borrow().frameless)
    }

    #[getter]
    pub fn is_overlay_open(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.node.borrow().overlay_host.is_open())
    }

    #[getter]
    pub fn native_handle(&self) -> PyResult<usize> {
        self.ensure_alive()?;
        let raw = self.node.borrow().fltk_window.raw_handle();
        Ok(raw as usize)
    }

    /// Deterministically simulates a mouse move + hover at window-local `(x, y)` coordinates.
    pub fn simulate_move(&self, x: i32, y: i32) -> PyResult<bool> {
        self.ensure_alive()?;
        let mut win = self.node.borrow().fltk_window.clone();
        let Some(grp) = fltk::group::Group::from_dyn_widget(&win) else {
            return Ok(false);
        };
        let mut chain = Vec::new();
        collect_hit_chain_in_group(&grp, x, y, &mut chain);
        let sim = runtime::SimEventData {
            x,
            y,
            x_root: win.x() + x,
            y_root: win.y() + y,
            ..Default::default()
        };
        let handled = runtime::with_sim_event(sim, || {
            WindowNode::update_hover_tooltip(&self.node, x, y);
            let mut any = false;
            for mut target in chain {
                if !target.was_deleted() {
                    any |= target.handle_event(FltkEvent::Enter);
                    any |= target.handle_event(FltkEvent::Move);
                    if any {
                        break;
                    }
                }
            }
            any
        });
        if !win.was_deleted() {
            win.redraw();
        }
        app::flush();
        Ok(handled)
    }

    /// Deterministically simulates a single mouse click (`Enter` -> `Move` -> `Push` -> `Released`)
    /// at window-local `(x, y)` without moving the host OS cursor.
    #[pyo3(signature = (x, y, button="left"))]
    pub fn simulate_click(&self, x: i32, y: i32, button: &str) -> PyResult<bool> {
        self.ensure_alive()?;
        let btn = parse_mouse_button_name(button)?;
        WindowNode::hide_tooltip_overlay(&self.node);
        let (mut win, win_id, overlay_was_open) = {
            let b = self.node.borrow();
            (
                b.fltk_window.clone(),
                b.container_id,
                b.overlay_host.is_open(),
            )
        };
        let Some(grp) = fltk::group::Group::from_dyn_widget(&win) else {
            return Ok(false);
        };
        let mut chain = Vec::new();
        collect_hit_chain_in_group(&grp, x, y, &mut chain);

        let sim = runtime::SimEventData {
            x,
            y,
            x_root: win.x() + x,
            y_root: win.y() + y,
            button: btn,
            clicks: false,
            ..Default::default()
        };
        let handled = runtime::with_sim_event(sim, || {
            let mut pushed_widget: Option<fltk::widget::Widget> = None;
            for mut cand in chain {
                if cand.was_deleted() {
                    continue;
                }
                let _ = cand.handle_event(FltkEvent::Enter);
                let _ = cand.handle_event(FltkEvent::Move);
                if cand.handle_event(FltkEvent::Push) {
                    pushed_widget = Some(cand);
                    break;
                }
            }

            if let Some(mut pw) = pushed_widget {
                if !pw.was_deleted() {
                    let _ = pw.handle_event(FltkEvent::Released);
                }
                if btn == MouseButton::Right && !overlay_was_open {
                    let _ = runtime::try_popup_window_context_menu(win_id, x, y);
                }
                return true;
            }

            if btn == MouseButton::Right && !overlay_was_open {
                return runtime::try_popup_window_context_menu(win_id, x, y);
            }
            false
        });

        runtime::drain_deferred_cleanup();
        if !win.was_deleted() {
            win.redraw();
        }
        app::flush();
        Ok(handled)
    }

    /// Deterministically simulates a double-click at window-local `(x, y)`.
    pub fn simulate_double_click(&self, x: i32, y: i32) -> PyResult<bool> {
        let _ = self.simulate_click(x, y, "left")?;
        if self.is_closed()? {
            return Ok(true);
        }
        let mut win = self.node.borrow().fltk_window.clone();
        let Some(grp) = fltk::group::Group::from_dyn_widget(&win) else {
            return Ok(false);
        };
        let mut chain = Vec::new();
        collect_hit_chain_in_group(&grp, x, y, &mut chain);

        let sim = runtime::SimEventData {
            x,
            y,
            x_root: win.x() + x,
            y_root: win.y() + y,
            button: MouseButton::Left,
            clicks: true,
            ..Default::default()
        };
        let handled = runtime::with_sim_event(sim, || {
            for mut cand in chain {
                if cand.was_deleted() {
                    continue;
                }
                if cand.handle_event(FltkEvent::Push) {
                    if !cand.was_deleted() {
                        let _ = cand.handle_event(FltkEvent::Released);
                    }
                    return true;
                }
            }
            false
        });
        runtime::drain_deferred_cleanup();
        if !win.was_deleted() {
            win.redraw();
        }
        app::flush();
        Ok(handled)
    }

    /// Simulates pressing at `(x1, y1)`, dragging smoothly across `steps` to `(x2, y2)`, and releasing.
    #[pyo3(signature = (x1, y1, x2, y2, steps=5))]
    pub fn simulate_drag(
        &self,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        steps: usize,
    ) -> PyResult<bool> {
        self.ensure_alive()?;
        let num_steps = steps.clamp(1, 100);
        let mut win = self.node.borrow().fltk_window.clone();
        let Some(grp) = fltk::group::Group::from_dyn_widget(&win) else {
            return Ok(false);
        };
        let init_win_x = win.x();
        let init_win_y = win.y();
        let mut chain = Vec::new();
        collect_hit_chain_in_group(&grp, x1, y1, &mut chain);

        let start_sim = runtime::SimEventData {
            x: x1,
            y: y1,
            x_root: init_win_x + x1,
            y_root: init_win_y + y1,
            button: MouseButton::Left,
            ..Default::default()
        };
        let pushed = runtime::with_sim_event(start_sim, || {
            for mut cand in chain {
                if cand.was_deleted() {
                    continue;
                }
                let _ = cand.handle_event(FltkEvent::Enter);
                let _ = cand.handle_event(FltkEvent::Move);
                if cand.handle_event(FltkEvent::Push) {
                    return Some(cand);
                }
            }
            None
        });

        let Some(mut target) = pushed else {
            return Ok(false);
        };

        for s in 1..=num_steps {
            if target.was_deleted() {
                break;
            }
            let t = s as f64 / (num_steps as f64);
            let cx = x1 + (((x2 - x1) as f64) * t).round() as i32;
            let cy = y1 + (((y2 - y1) as f64) * t).round() as i32;
            let rx = init_win_x + cx;
            let ry = init_win_y + cy;
            let drag_sim = runtime::SimEventData {
                x: rx - win.x(),
                y: ry - win.y(),
                x_root: rx,
                y_root: ry,
                button: MouseButton::Left,
                ..Default::default()
            };
            runtime::with_sim_event(drag_sim, || {
                let _ = target.handle_event(FltkEvent::Drag);
            });
        }

        if !target.was_deleted() {
            let rx = init_win_x + x2;
            let ry = init_win_y + y2;
            let end_sim = runtime::SimEventData {
                x: rx - win.x(),
                y: ry - win.y(),
                x_root: rx,
                y_root: ry,
                button: MouseButton::Left,
                ..Default::default()
            };
            runtime::with_sim_event(end_sim, || {
                let _ = target.handle_event(FltkEvent::Released);
            });
        }

        if !win.was_deleted() {
            win.redraw();
        }
        app::flush();
        Ok(true)
    }

    /// Simulates `dy` vertical mouse-wheel steps at `(x, y)` (`dy > 0` scrolls down, `dy < 0` scrolls up).
    pub fn simulate_scroll(&self, x: i32, y: i32, dy: i32) -> PyResult<bool> {
        self.ensure_alive()?;
        if dy == 0 {
            return Ok(false);
        }
        let mut win = self.node.borrow().fltk_window.clone();
        let Some(grp) = fltk::group::Group::from_dyn_widget(&win) else {
            return Ok(false);
        };
        let mut chain = Vec::new();
        collect_hit_chain_in_group(&grp, x, y, &mut chain);

        let dir = if dy > 0 {
            app::MouseWheel::Down
        } else {
            app::MouseWheel::Up
        };
        let ticks = dy.unsigned_abs().min(50);
        let sim = runtime::SimEventData {
            x,
            y,
            wheel_dy: dir,
            ..Default::default()
        };

        let mut any_handled = false;
        runtime::with_sim_event(sim, || {
            for _ in 0..ticks {
                for cand in &chain {
                    let mut c = cand.clone();
                    if !c.was_deleted() && c.handle_event(FltkEvent::MouseWheel) {
                        any_handled = true;
                        break;
                    }
                }
            }
        });

        if !win.was_deleted() {
            win.redraw();
        }
        app::flush();
        Ok(any_handled)
    }

    /// Simulates pressing a keyboard key or shortcut (e.g. `'Escape'`, `'Enter'`, `'Down'`, `'Ctrl+S'`).
    pub fn simulate_key(&self, key: &str) -> PyResult<bool> {
        self.ensure_alive()?;
        let parsed = parse_shortcut_spec(key)?;
        let base_bits = parsed.bits() & 0x0000_FFFF;
        let mod_bits = parsed.bits() & !0x0000_FFFF;
        let fl_key = Key::from_i32(base_bits);
        let fl_mods = Shortcut::from_i32(mod_bits);

        let (mut win, overlay_open, overlay_backdrop) = {
            let b = self.node.borrow();
            (
                b.fltk_window.clone(),
                b.overlay_host.is_open(),
                b.overlay_host.backdrop(),
            )
        };

        let sim = runtime::SimEventData {
            key: fl_key,
            state: fl_mods,
            ..Default::default()
        };

        let handled = runtime::with_sim_event(sim, || {
            if overlay_open {
                let mut bd = overlay_backdrop;
                if !bd.was_deleted() && bd.handle_event(FltkEvent::KeyDown) {
                    return true;
                }
            }

            // Check window-level shortcuts first if modifiers or function keys are used.
            let matched_sc = Python::with_gil(|py| {
                let b = self.node.borrow();
                for binding in &b.shortcuts {
                    if match_fltk_shortcut(binding.shortcut) {
                        return Some((
                            binding.callback.clone_ref(py),
                            b.widget_id.clone(),
                            binding.spec.clone(),
                        ));
                    }
                }
                None
            });
            if let Some((cb, wid, spec)) = matched_sc {
                let ev_obj = Event::new(wid, "shortcut", None, None).with_text(spec);
                runtime::dispatch_event(&cb, ev_obj);
                return true;
            }

            // Otherwise dispatch KeyDown to current focused widget inside this window.
            if let Some(mut focused) = app::focus() {
                let belongs_to_win = !focused.was_deleted()
                    && (focused.as_widget_ptr() == win.as_widget_ptr()
                        || focused
                            .top_window()
                            .is_some_and(|tw| tw.as_widget_ptr() == win.as_widget_ptr()));
                if belongs_to_win && focused.handle_event(FltkEvent::KeyDown) {
                    return true;
                }
            }
            false
        });

        runtime::drain_deferred_cleanup();
        if !win.was_deleted() {
            win.redraw();
        }
        app::flush();
        Ok(handled)
    }

    #[getter]
    pub fn skips_taskbar(&self) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        Ok(self.node.borrow().skip_taskbar)
    }

    #[getter]
    pub fn close_policy_value(&self) -> PyResult<String> {
        runtime::ensure_gui_thread()?;
        Ok(self.node.borrow().close_policy.as_str().to_string())
    }

    #[getter]
    pub fn is_minimized(&self) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        Ok(self.node.borrow().is_iconized)
    }

    #[getter]
    pub fn is_closed(&self) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        let borrow = self.node.borrow();
        Ok(borrow.lifecycle.is_closed() || borrow.fltk_window.was_deleted())
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        runtime::ensure_gui_thread()?;
        Ok(self.node.borrow().widget_id.clone())
    }

    fn __repr__(&self) -> String {
        let borrow = self.node.borrow();
        let closed = borrow.lifecycle.is_closed() || borrow.fltk_window.was_deleted();
        format!("Window(id={:?}, closed={closed})", borrow.widget_id)
    }
}
