use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::theme::{RgbColor, ThemeTokens};
use crate::widgets::image::draw_tinted_icon;
use crate::widgets::{
    request_widget_redraw, set_constraints_col_span, set_constraints_flex, set_constraints_visible,
    set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::app::MouseButton;
use fltk::enums::{Align, Cursor, Event as FltkEvent, Font, FrameType, Key, Shortcut};
use fltk::prelude::*;
use fltk::terminal::{RedrawStyle, ScrollbarStyle, Terminal as FltkTerminal};
use pyo3::prelude::*;
use pyo3::types::PyMapping;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;

const HDR_H: i32 = 32;
const PROMPT_BAR_H: i32 = 34;
const MAX_CMD_HISTORY: usize = 200;
const MAX_RAW_STREAM_BYTES: usize = 262_144;

#[derive(Clone, Copy, PartialEq, Eq)]
enum HeaderHitZone {
    None,
    Stop,
    Clear,
    Copy,
}

struct ActiveProcessSlot {
    run_id: u64,
    command_desc: String,
    child: Arc<Mutex<Option<Child>>>,
    stdin_tx: mpsc::Sender<Vec<u8>>,
    cancelled: Arc<AtomicBool>,
}

struct TerminalState {
    widget_id: String,
    title: Option<String>,
    prompt: String,
    interactive: bool,
    show_header: bool,
    ansi: bool,
    font_size: i32,
    disabled: bool,
    copied_flash_gen: u64,
    copied_active: bool,
    cmd_history: Vec<String>,
    history_cursor: Option<usize>,
    draft_before_history: String,
    raw_bytes: Vec<u8>,
    last_tty_w: i32,
    next_run_id: u64,
    active_proc: Option<ActiveProcessSlot>,
    last_exit_code: Option<i32>,
    on_command: Option<Py<PyAny>>,
    on_output: Option<Py<PyAny>>,
    on_exit: Option<Py<PyAny>>,
}

fn terminal_surface_bg(pal: &ThemeTokens) -> RgbColor {
    let lum = u32::from(pal.background.r) + u32::from(pal.background.g) + u32::from(pal.background.b);
    if lum < 380 {
        // Rich deep obsidian console surface in dark themes
        pal.background.blend(RgbColor::new(6, 6, 9), 140)
    } else {
        pal.input_bg.blend(pal.card, 90)
    }
}

fn append_stream_bytes(st: &mut TerminalState, data: &[u8]) {
    if data.is_empty() {
        return;
    }
    st.raw_bytes.extend_from_slice(data);
    if st.raw_bytes.len() > MAX_RAW_STREAM_BYTES {
        let drop_min = st.raw_bytes.len() - MAX_RAW_STREAM_BYTES;
        let cut = st.raw_bytes[drop_min..]
            .iter()
            .position(|&b| b == b'\n')
            .map_or(drop_min, |pos| drop_min + pos + 1);
        st.raw_bytes.drain(..cut);
    }
}

fn replay_raw_stream(tty: &mut FltkTerminal, raw_bytes: &[u8]) {
    tty.clear_screen_home(false);
    tty.clear_history();
    if !raw_bytes.is_empty() {
        tty.append_utf8_u8(raw_bytes);
    }
}

fn apply_terminal_theme(
    tty: &mut FltkTerminal,
    cmd_input: &mut fltk::input::Input,
    pal: &ThemeTokens,
    font_size: i32,
) {
    let term_bg = terminal_surface_bg(pal);
    tty.set_frame(FrameType::FlatBox);
    tty.set_color(term_bg.to_fltk());
    tty.set_text_bg_color_default(term_bg.to_fltk());
    tty.set_text_bg_color(term_bg.to_fltk());
    tty.set_text_fg_color_default(pal.foreground.to_fltk());
    tty.set_text_fg_color(pal.foreground.to_fltk());
    tty.set_cursor_bg_color(pal.primary.blend(term_bg, 145).to_fltk());
    tty.set_cursor_fg_color(pal.foreground.to_fltk());
    tty.set_selection_bg_color(pal.text_selection_bg().to_fltk());
    tty.set_selection_fg_color(pal.foreground.to_fltk());
    tty.set_text_font(Font::Courier);
    tty.set_text_size(font_size);
    tty.set_scrollbar_size(10);
    tty.set_hscrollbar_style(ScrollbarStyle::AUTO);

    cmd_input.set_frame(FrameType::FlatBox);
    cmd_input.set_color(term_bg.to_fltk());
    cmd_input.set_text_color(pal.foreground.to_fltk());
    cmd_input.set_cursor_color(pal.primary.to_fltk());
    cmd_input.set_selection_color(pal.text_selection_bg().to_fltk());
    cmd_input.set_text_font(Font::Courier);
    cmd_input.set_text_size(font_size);
}

#[allow(clippy::too_many_arguments)]
fn layout_terminal_children(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    show_header: bool,
    interactive: bool,
    prompt_str: &str,
    font_size: i32,
    header_bar: &mut fltk::widget::Widget,
    tty: &mut FltkTerminal,
    prompt_bar: &mut fltk::group::Group,
    cmd_input: &mut fltk::input::Input,
) {
    let hdr_h = if show_header && h > 56 { HDR_H } else { 0 };
    if hdr_h > 0 {
        header_bar.resize(x + 1, y + 1, (w - 2).max(1), hdr_h);
        header_bar.show();
    } else {
        header_bar.hide();
    }

    let p_h = if interactive && h > hdr_h + 52 {
        PROMPT_BAR_H
    } else {
        0
    };

    let body_y = y + 1 + hdr_h;
    let body_h = (h - 2 - hdr_h - p_h).max(12);
    tty.resize(x + 4, body_y + 2, (w - 8).max(16), (body_h - 4).max(8));

    if p_h > 0 {
        let py = y + h - 1 - p_h;
        prompt_bar.resize(x + 1, py, (w - 2).max(16), p_h);
        fltk::draw::set_font(Font::CourierBold, font_size);
        let (pw_meas, _) = fltk::draw::measure(prompt_str, false);
        let prompt_w = (pw_meas.max(14) + 16).min((w / 2).max(28));
        let inp_x = x + 1 + prompt_w;
        let inp_w = (w - 2 - prompt_w - 8).max(24);
        cmd_input.resize(inp_x, py + 5, inp_w, (p_h - 10).max(16));
        prompt_bar.show();
        cmd_input.show();
    } else {
        prompt_bar.hide();
        cmd_input.hide();
    }
}

type PillRect = (i32, i32, i32, i32);

fn header_button_rects(
    hx: i32,
    hy: i32,
    hw: i32,
    hh: i32,
    is_running: bool,
    copied_now: bool,
) -> (Option<PillRect>, PillRect, PillRect) {
    let copy_txt = if copied_now {
        crate::i18n::translate_key("@mfltk.codeblock.copied")
    } else {
        crate::i18n::translate_key("@mfltk.codeblock.copy")
    };
    let clear_txt = crate::i18n::translate_key("@mfltk.terminal.clear");
    let stop_txt = crate::i18n::translate_key("@mfltk.terminal.stop");

    fltk::draw::set_font(Font::Helvetica, 11);
    let measure_pill = |txt: &str| -> i32 {
        let (tw, _) = fltk::draw::measure(txt, false);
        (tw.max(20) + 28).clamp(56, 128)
    };

    let bh = 22;
    let by = hy + (hh - bh) / 2;
    let copy_w = measure_pill(&copy_txt);
    let copy_x = hx + hw - copy_w - 8;

    let clear_w = measure_pill(&clear_txt);
    let clear_x = copy_x - clear_w - 6;

    let stop_rect = if is_running {
        let stop_w = measure_pill(&stop_txt);
        Some((clear_x - stop_w - 6, by, stop_w, bh))
    } else {
        None
    };

    (stop_rect, (clear_x, by, clear_w, bh), (copy_x, by, copy_w, bh))
}

fn kill_child_tree(mut ch: Child) {
    let pid = ch.id();
    thread::spawn(move || {
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let _ = Command::new("taskkill")
                .args(["/F", "/T", "/PID", &pid.to_string()])
                .creation_flags(CREATE_NO_WINDOW)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = Command::new("pkill")
                .args(["-KILL", "-P", &pid.to_string()])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        let _ = ch.kill();
        let _ = ch.wait();
    });
}

fn kill_active_process(st: &mut TerminalState) -> Option<(u64, String)> {
    let slot = st.active_proc.take()?;
    slot.cancelled.store(true, Ordering::SeqCst);
    drop(slot.stdin_tx);
    let mut guard = match slot.child.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    if let Some(ch) = guard.take() {
        kill_child_tree(ch);
    }
    st.last_exit_code = Some(-1);
    Some((slot.run_id, slot.command_desc))
}

fn terminate_and_notify(state: &Rc<RefCell<TerminalState>>, notify_cb: bool) -> bool {
    let killed_info = {
        let mut st = state.borrow_mut();
        let Some((run_id, cmd_desc)) = kill_active_process(&mut st) else {
            return false;
        };
        TERMINAL_PUMPS.with(|cell| {
            cell.borrow_mut().remove(&run_id);
        });
        let cb = if notify_cb {
            Python::with_gil(|py| st.on_exit.as_ref().map(|c| c.clone_ref(py)))
        } else {
            None
        };
        Some((st.widget_id.clone(), cmd_desc, cb))
    };

    if let Some((wid, cmd_desc, Some(cb))) = killed_info {
        let ev = Event::new(wid, "exit", None, None)
            .with_int(-1)
            .with_row_context(vec![cmd_desc]);
        runtime::dispatch_event(&cb, ev);
    }
    true
}

fn build_shell_command(script: &str) -> Command {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new("cmd.exe");
        c.raw_arg(format!("/D /S /C \"{script}\""));
        c
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut c = Command::new("sh");
        c.args(["-c", script]);
        c
    }
}

fn configure_platform_command(cmd: &mut Command, cwd: Option<&str>, env: Option<&HashMap<String, String>>) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd.env("PYTHONIOENCODING", "utf-8")
        .env("PYTHONUTF8", "1")
        .env("TERM", "xterm-256color")
        .env("FORCE_COLOR", "1")
        .env("CLICOLOR_FORCE", "1");
    if let Some(dir) = cwd {
        if !dir.trim().is_empty() {
            cmd.current_dir(dir);
        }
    }
    if let Some(map) = env {
        for (k, v) in map {
            cmd.env(k, v);
        }
    }
}

fn spawn_piped_process(
    mut cmd: Command,
    cmd_desc: String,
    state: &Rc<RefCell<TerminalState>>,
    tty: &FltkTerminal,
    outer_w: &fltk::widget::Widget,
    header_bar: &fltk::widget::Widget,
    lifecycle: &Rc<WindowLifecycle>,
) -> MfltkResult<()> {
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|e| {
        MfltkError::General(format!("Terminal failed to spawn '{cmd_desc}': {e}"))
    })?;

    let child_stdin = child.stdin.take();
    let child_stdout = child.stdout.take();
    let child_stderr = child.stderr.take();

    let (stdin_tx, stdin_rx) = mpsc::channel::<Vec<u8>>();
    if let Some(mut sin) = child_stdin {
        thread::spawn(move || {
            while let Ok(bytes) = stdin_rx.recv() {
                if sin.write_all(&bytes).is_err() || sin.flush().is_err() {
                    break;
                }
            }
        });
    }

    let cancelled = Arc::new(AtomicBool::new(false));
    let child_arc = Arc::new(Mutex::new(Some(child)));
    let _ = terminate_and_notify(state, true);
    let run_id = {
        let mut st = state.borrow_mut();
        st.next_run_id = st.next_run_id.wrapping_add(1);
        let rid = st.next_run_id;
        st.active_proc = Some(ActiveProcessSlot {
            run_id: rid,
            command_desc: cmd_desc.clone(),
            child: Arc::clone(&child_arc),
            stdin_tx,
            cancelled: Arc::clone(&cancelled),
        });
        rid
    };
    request_widget_redraw(header_bar);

    let (chunk_tx, chunk_rx) = mpsc::channel::<Option<Vec<u8>>>();

    if let Some(mut sout) = child_stdout {
        let tx_out = chunk_tx.clone();
        let cancel_out = Arc::clone(&cancelled);
        thread::spawn(move || {
            let mut buf = [0u8; 2048];
            while !cancel_out.load(Ordering::Relaxed) {
                match sout.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if tx_out.send(Some(buf[..n].to_vec())).is_err() {
                            break;
                        }
                    }
                }
            }
        });
    }

    if let Some(mut serr) = child_stderr {
        let tx_err = chunk_tx.clone();
        let cancel_err = Arc::clone(&cancelled);
        thread::spawn(move || {
            let mut buf = [0u8; 2048];
            while !cancel_err.load(Ordering::Relaxed) {
                match serr.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if tx_err.send(Some(buf[..n].to_vec())).is_err() {
                            break;
                        }
                    }
                }
            }
        });
    }
    drop(chunk_tx);

    // Coordinator background thread forwards output chunks & final exit status to GUI thread safely
    let st_weak = Rc::downgrade(state);
    let lc_weak = Rc::downgrade(lifecycle);
    // Widget clones carry FLTK's safe WidgetTracker IDs (Send not needed if captured on main thread!
    // Wait: fltk Widgets are !Send, so never move fltk Widgets into thread::spawn! Instead, keep a
    // main-thread channel or use a thread-safe MPSC receiver drained inside `post_from_any_thread`?
    // Even cleaner: `st_weak` / `tty` stay on the GUI main thread inside a thread_local registry!)
    let _ = (st_weak, lc_weak);
    register_terminal_pump_target(
        run_id,
        Rc::clone(state),
        tty.clone(),
        outer_w.clone(),
        header_bar.clone(),
        Rc::clone(lifecycle),
    );

    let child_wait_arc = Arc::clone(&child_arc);
    let cancel_wait = Arc::clone(&cancelled);
    thread::spawn(move || {
        while let Ok(Some(bytes)) = chunk_rx.recv() {
            if cancel_wait.load(Ordering::Relaxed) {
                break;
            }
            runtime::post_rust_callback(move || {
                deliver_terminal_chunk(run_id, &bytes);
            });
        }

        let code = {
            let mut guard = match child_wait_arc.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            if let Some(mut ch) = guard.take() {
                ch.wait().ok().and_then(|s| s.code()).unwrap_or(-1)
            } else {
                -1
            }
        };

        runtime::post_rust_callback(move || {
            deliver_terminal_exit(run_id, code);
        });
    });

    Ok(())
}

struct MainThreadPumpEntry {
    state: Rc<RefCell<TerminalState>>,
    tty: FltkTerminal,
    outer_w: fltk::widget::Widget,
    header_bar: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
}

thread_local! {
    static TERMINAL_PUMPS: RefCell<HashMap<u64, MainThreadPumpEntry>> = RefCell::new(HashMap::new());
}

fn register_terminal_pump_target(
    run_id: u64,
    state: Rc<RefCell<TerminalState>>,
    tty: FltkTerminal,
    outer_w: fltk::widget::Widget,
    header_bar: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
) {
    TERMINAL_PUMPS.with(|cell| {
        cell.borrow_mut().insert(
            run_id,
            MainThreadPumpEntry {
                state,
                tty,
                outer_w,
                header_bar,
                lifecycle,
            },
        );
    });
}

fn deliver_terminal_chunk(run_id: u64, bytes: &[u8]) {
    let maybe_cb = TERMINAL_PUMPS.with(|cell| {
        let mut map = cell.borrow_mut();
        let entry = map.get_mut(&run_id)?;
        if entry.lifecycle.is_closed() || entry.tty.was_deleted() {
            map.remove(&run_id);
            return None;
        }
        let still_active = entry
            .state
            .borrow()
            .active_proc
            .as_ref()
            .is_some_and(|p| p.run_id == run_id);
        if !still_active {
            return None;
        }
        entry.tty.append_utf8_u8(bytes);
        append_stream_bytes(&mut entry.state.borrow_mut(), bytes);
        request_widget_redraw(&entry.outer_w);
        Python::with_gil(|py| {
            let st = entry.state.borrow();
            st.on_output.as_ref().map(|cb| {
                (
                    cb.clone_ref(py),
                    st.widget_id.clone(),
                    String::from_utf8_lossy(bytes).into_owned(),
                )
            })
        })
    });

    if let Some((cb, wid, text)) = maybe_cb {
        let ev = Event::new(wid, "output", None, None).with_text(text);
        runtime::dispatch_event(&cb, ev);
    }
}

fn deliver_terminal_exit(run_id: u64, exit_code: i32) {
    let maybe_exit = TERMINAL_PUMPS.with(|cell| {
        let mut map = cell.borrow_mut();
        let entry = map.remove(&run_id)?;
        if entry.lifecycle.is_closed() || entry.tty.was_deleted() {
            return None;
        }
        let desc_and_cb = Python::with_gil(|py| {
            let mut st = entry.state.borrow_mut();
            st.last_exit_code = Some(exit_code);
            let matched = st
                .active_proc
                .as_ref()
                .is_some_and(|p| p.run_id == run_id);
            let cmd_desc = if matched {
                st.active_proc
                    .take()
                    .map(|p| p.command_desc)
                    .unwrap_or_default()
            } else {
                return None;
            };
            Some((
                st.widget_id.clone(),
                cmd_desc,
                st.on_exit.as_ref().map(|cb| cb.clone_ref(py)),
            ))
        });
        request_widget_redraw(&entry.header_bar);
        request_widget_redraw(&entry.outer_w);
        desc_and_cb
    });

    if let Some((wid, cmd_desc, Some(cb))) = maybe_exit {
        let ev = Event::new(wid, "exit", None, None)
            .with_int(i64::from(exit_code))
            .with_index(usize::try_from(exit_code).ok())
            .with_row_context(vec![cmd_desc]);
        runtime::dispatch_event(&cb, ev);
    }
}

fn execute_submitted_line(
    raw_cmd: String,
    state: &Rc<RefCell<TerminalState>>,
    tty: &mut FltkTerminal,
    outer_w: &fltk::widget::Widget,
) {
    let (wid, prompt_str, stdin_sender, cmd_cb) = Python::with_gil(|py| {
        let mut st = state.borrow_mut();
        if !raw_cmd.trim().is_empty() {
            let push_hist = st.cmd_history.last().map(String::as_str) != Some(raw_cmd.as_str());
            if push_hist {
                st.cmd_history.push(raw_cmd.clone());
                if st.cmd_history.len() > MAX_CMD_HISTORY {
                    st.cmd_history.remove(0);
                }
            }
        }
        st.history_cursor = None;
        st.draft_before_history.clear();
        (
            st.widget_id.clone(),
            st.prompt.clone(),
            st.active_proc.as_ref().map(|p| p.stdin_tx.clone()),
            st.on_command.as_ref().map(|cb| cb.clone_ref(py)),
        )
    });

    if raw_cmd.trim() == "clear" || raw_cmd.trim() == "cls" {
        state.borrow_mut().raw_bytes.clear();
        tty.clear_screen_home(false);
        tty.clear_history();
        request_widget_redraw(outer_w);
        if let Some(cb) = cmd_cb {
            let ev = Event::new(wid, "command", None, None).with_text(raw_cmd);
            runtime::dispatch_event(&cb, ev);
        }
        return;
    }

    // Echo stylized ANSI prompt + command to the terminal display
    let echoed = if tty.ansi() {
        format!("\x1b[1;36m{prompt_str}\x1b[0m{raw_cmd}\n")
    } else {
        format!("{prompt_str}{raw_cmd}\n")
    };
    append_stream_bytes(&mut state.borrow_mut(), echoed.as_bytes());
    tty.append_utf8(&echoed);
    request_widget_redraw(outer_w);

    if let Some(tx) = stdin_sender {
        let mut payload = raw_cmd.clone();
        payload.push('\n');
        let _ = tx.send(payload.into_bytes());
    }

    if let Some(cb) = cmd_cb {
        let ev = Event::new(wid, "command", None, None).with_text(raw_cmd);
        runtime::dispatch_event(&cb, ev);
    }
}

/// Native ANSI/VT100/24-bit color terminal emulator & interactive shell runner built on `Fl_Terminal`.
///
/// Supports streaming ANSI escape sequences, scrollback history, mouse text selection, optional
/// header bar (`Stop` / `Clear` / `Copy`), an IME-capable interactive command prompt with `Up`/`Down`
/// command history, and non-blocking background subprocess / persistent OS shell execution (`CREATE_NO_WINDOW`).
#[pyclass(module = "modernfltk", unsendable)]
pub struct Terminal {
    outer_group: fltk::group::Group,
    outer_w: fltk::widget::Widget,
    header_bar: fltk::widget::Widget,
    tty: FltkTerminal,
    prompt_bar: fltk::group::Group,
    cmd_input: fltk::input::Input,
    state: Rc<RefCell<TerminalState>>,
    constraints: Rc<RefCell<LayoutConstraints>>,
    parent: ContainerFrame,
    lifecycle: Rc<WindowLifecycle>,
    i18n_title_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_hook: Cell<bool>,
}

impl Terminal {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        self.lifecycle.ensure_open(&self.state.borrow().widget_id)?;
        if self.outer_group.was_deleted() || self.tty.was_deleted() {
            return Err(MfltkError::Lifecycle(
                "Underlying Terminal widget was already deleted.".to_string(),
            ));
        }
        Ok(())
    }

    fn relayout_internal(&self) {
        let (x, y, w, h) = (
            self.outer_group.x(),
            self.outer_group.y(),
            self.outer_group.w(),
            self.outer_group.h(),
        );
        let (show_hdr, inter, prompt_s, fsz) = {
            let st = self.state.borrow();
            (st.show_header, st.interactive, st.prompt.clone(), st.font_size)
        };
        let mut hdr = self.header_bar.clone();
        let mut tty = self.tty.clone();
        let mut pbar = self.prompt_bar.clone();
        let mut cinp = self.cmd_input.clone();
        layout_terminal_children(
            x, y, w, h, show_hdr, inter, &prompt_s, fsz, &mut hdr, &mut tty, &mut pbar, &mut cinp,
        );
        request_widget_redraw(&self.outer_w);
    }
}

#[pymethods]
impl Terminal {
    #[new]
    #[pyo3(signature = (text="", title="Terminal", prompt="$ ", interactive=true, header=true, ansi=true, history_rows=2000, font_size=13))]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        text: &str,
        title: Option<&str>,
        prompt: &str,
        interactive: bool,
        header: bool,
        ansi: bool,
        history_rows: i32,
        font_size: i32,
    ) -> PyResult<Self> {
        let parent = runtime::require_active_container("Terminal")?;
        if !(9..=32).contains(&font_size) {
            return Err(MfltkError::General(format!(
                "Terminal font_size must be between 9 and 32, got {font_size}."
            ))
            .into());
        }
        if !(0..=100_000).contains(&history_rows) {
            return Err(MfltkError::General(format!(
                "Terminal history_rows must be between 0 and 100000, got {history_rows}."
            ))
            .into());
        }

        let (_id, widget_id) = runtime::next_entity_id("terminal")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();
        let palette = runtime::current_theme()?;

        let iw = 520;
        let ih = 260;
        let mut outer_group = fltk::group::Group::new(0, 0, iw, ih, None);
        outer_group.set_frame(FrameType::NoBox);
        outer_group.super_draw(false);
        outer_group.make_resizable(false);
        outer_group.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut header_bar = fltk::widget::Widget::new(1, 1, iw - 2, HDR_H, None);
        header_bar.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut tty = FltkTerminal::new(4, HDR_H + 3, iw - 8, ih - HDR_H - PROMPT_BAR_H - 6, None);
        tty.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        tty.set_ansi(ansi);
        tty.set_history_rows(history_rows);
        tty.set_redraw_style(RedrawStyle::PerWrite);
        tty.set_margin_left(8);
        tty.set_margin_right(6);
        tty.set_margin_top(6);
        tty.set_margin_bottom(6);

        let mut prompt_bar = fltk::group::Group::new(1, ih - PROMPT_BAR_H - 1, iw - 2, PROMPT_BAR_H, None);
        prompt_bar.set_frame(FrameType::NoBox);
        prompt_bar.super_draw(false);
        prompt_bar.make_resizable(false);
        prompt_bar.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let mut cmd_input = fltk::input::Input::new(36, ih - PROMPT_BAR_H + 4, iw - 48, PROMPT_BAR_H - 10, None);
        cmd_input.super_handle_first(false);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        prompt_bar.add(&cmd_input);

        apply_terminal_theme(&mut tty, &mut cmd_input, &palette, font_size);
        if !text.is_empty() {
            tty.append_utf8(text);
        }

        outer_group.add(&header_bar);
        outer_group.add(&tty);
        outer_group.add(&prompt_bar);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(TerminalState {
            widget_id,
            title: title.map(str::to_string),
            prompt: prompt.to_string(),
            interactive,
            show_header: header,
            ansi,
            font_size,
            disabled: false,
            copied_flash_gen: 0,
            copied_active: false,
            cmd_history: Vec::new(),
            history_cursor: None,
            draft_before_history: String::new(),
            raw_bytes: text.as_bytes().to_vec(),
            last_tty_w: iw - 8,
            next_run_id: 0,
            active_proc: None,
            last_exit_code: None,
            on_command: None,
            on_output: None,
            on_exit: None,
        }));

        layout_terminal_children(
            0,
            0,
            iw,
            ih,
            header,
            interactive,
            prompt,
            font_size,
            &mut header_bar,
            &mut tty,
            &mut prompt_bar,
            &mut cmd_input,
        );

        let tty_for_outer = tty.clone();
        outer_group.draw(move |grp| {
            let pal = runtime::current_theme_unchecked();
            let outer_surface = if parent_is_card { pal.card } else { pal.background };
            let term_bg = terminal_surface_bg(&pal);

            if grp.damage_type() != fltk::enums::Damage::Child {
                primitives::clear_surface(grp.x(), grp.y(), grp.w(), grp.h(), outer_surface);
                primitives::draw_rounded_box(
                    grp.x(),
                    grp.y(),
                    grp.w(),
                    grp.h(),
                    pal.radius_medium,
                    term_bg,
                    Some(pal.border),
                );
            }
            primitives::set_ambient_surface(term_bg);
            grp.draw_children();

            // Paint sleek arrowless capsule scrollbars over Fl_Terminal's native scrollbars (Rule #7)
            let thumb = pal.muted_foreground.blend(term_bg, 95);
            let thumb_act = pal.muted_foreground.blend(pal.foreground, 128);
            primitives::paint_capsule_scrollbar_pair(
                &tty_for_outer.scrollbar(),
                &tty_for_outer.hscrollbar(),
                term_bg,
                thumb,
                thumb_act,
            );
            primitives::stroke_smooth_rounded_rect(
                grp.x(),
                grp.y(),
                grp.w(),
                grp.h(),
                pal.radius_medium,
                1,
                pal.border,
            );
            primitives::set_ambient_surface(outer_surface);
        });

        // Header bar draw + interactive Stop / Clear / Copy buttons
        let hdr_hover = Rc::new(Cell::new(HeaderHitZone::None));
        let st_hdr_draw = Rc::clone(&state);
        let hh_draw = Rc::clone(&hdr_hover);
        header_bar.draw(move |hw| {
            let pal = runtime::current_theme_unchecked();
            let (title_opt, is_run, copied_now) = {
                let st = st_hdr_draw.borrow();
                (st.title.clone(), st.active_proc.is_some(), st.copied_active)
            };
            let (hx, hy, hw_w, hh) = (hw.x(), hw.y(), hw.w(), hw.h());
            if hw_w <= 16 || hh <= 4 {
                return;
            }
            let term_bg = terminal_surface_bg(&pal);
            let bar_bg = pal.muted.blend(term_bg, 110);
            primitives::set_ambient_surface(term_bg);
            primitives::draw_rounded_box(hx, hy, hw_w, hh, (pal.radius_medium - 1).max(2), bar_bg, None);
            fltk::draw::draw_rect_fill(hx, hy + hh - 6, hw_w, 6, bar_bg.to_fltk());
            fltk::draw::draw_rect_fill(hx, hy + hh - 1, hw_w, 1, pal.border.to_fltk());
            primitives::set_ambient_surface(bar_bg);

            draw_tinted_icon("terminal", hx + 10, hy + (hh - 14) / 2, 14, pal.primary);
            let hdr_label = title_opt.unwrap_or_else(|| "Terminal".to_string());
            fltk::draw::set_font(Font::HelveticaBold, 12);
            let (title_w, _) = fltk::draw::measure(&hdr_label, false);
            let clamped_tw = title_w.clamp(24, (hw_w / 2).max(40));
            primitives::draw_label_text(
                &hdr_label,
                hx + 30,
                hy,
                clamped_tw + 6,
                hh,
                Font::HelveticaBold,
                12,
                pal.foreground,
                Align::Left | Align::Inside | Align::Clip,
            );

            if is_run && hw_w > 260 {
                let run_lbl = crate::i18n::translate_key("@mfltk.terminal.running");
                let badge_x = hx + 38 + clamped_tw;
                let dot_y = hy + (hh - 7) / 2;
                primitives::draw_circle_disc(badge_x, dot_y, 7, pal.success, None);
                primitives::draw_label_text(
                    &run_lbl,
                    badge_x + 11,
                    hy,
                    72,
                    hh,
                    Font::Helvetica,
                    11,
                    pal.success,
                    Align::Left | Align::Inside | Align::Clip,
                );
            }

            if hw_w > 180 {
                let (stop_rect, (clx, cly, clw, clh), (cpx, cpy, cpw, cph)) =
                    header_button_rects(hx, hy, hw_w, hh, is_run, copied_now);
                let hov = hh_draw.get();

                let draw_hdr_btn = |rect: (i32, i32, i32, i32),
                                    icon: &str,
                                    txt: &str,
                                    active_hov: bool,
                                    tint: RgbColor| {
                    let (bx, by, bw, bh) = rect;
                    if active_hov {
                        primitives::draw_rounded_box(
                            bx,
                            by,
                            bw,
                            bh,
                            pal.radius_small.min(5),
                            pal.secondary,
                            Some(pal.border),
                        );
                    }
                    draw_tinted_icon(icon, bx + 7, by + (bh - 12) / 2, 12, tint);
                    primitives::draw_label_text(
                        txt,
                        bx + 22,
                        by,
                        (bw - 25).max(8),
                        bh,
                        Font::Helvetica,
                        11,
                        tint,
                        Align::Left | Align::Inside | Align::Clip,
                    );
                };

                if let Some(sr) = stop_rect {
                    let stop_txt = crate::i18n::translate_key("@mfltk.terminal.stop");
                    draw_hdr_btn(sr, "close", &stop_txt, hov == HeaderHitZone::Stop, pal.danger);
                }

                let clear_txt = crate::i18n::translate_key("@mfltk.terminal.clear");
                let cl_tint = if hov == HeaderHitZone::Clear {
                    pal.foreground
                } else {
                    pal.muted_foreground
                };
                draw_hdr_btn(
                    (clx, cly, clw, clh),
                    "trash",
                    &clear_txt,
                    hov == HeaderHitZone::Clear,
                    cl_tint,
                );

                let copy_txt = if copied_now {
                    crate::i18n::translate_key("@mfltk.codeblock.copied")
                } else {
                    crate::i18n::translate_key("@mfltk.codeblock.copy")
                };
                let cp_tint = if copied_now {
                    pal.success
                } else if hov == HeaderHitZone::Copy {
                    pal.foreground
                } else {
                    pal.muted_foreground
                };
                draw_hdr_btn(
                    (cpx, cpy, cpw, cph),
                    if copied_now { "check" } else { "copy" },
                    &copy_txt,
                    hov == HeaderHitZone::Copy || copied_now,
                    cp_tint,
                );
            }
        });

        let Some(outer_w) = fltk::widget::Widget::from_dyn_widget(&outer_group) else {
            return Err(MfltkError::General(
                "Failed to upcast Terminal Group to Widget.".to_string(),
            )
            .into());
        };

        let st_hdr_ev = Rc::clone(&state);
        let hh_ev = Rc::clone(&hdr_hover);
        let mut tty_hdr = tty.clone();
        let ow_hdr = outer_w.clone();
        let lc_hdr = Rc::clone(&lifecycle);
        header_bar.handle(move |hw, ev| {
            let (is_run, copied_now, disabled) = {
                let st = st_hdr_ev.borrow();
                (st.active_proc.is_some(), st.copied_active, st.disabled)
            };
            if disabled || hw.w() <= 180 {
                return false;
            }
            let (stop_r, clear_r, copy_r) =
                header_button_rects(hw.x(), hw.y(), hw.w(), hw.h(), is_run, copied_now);
            let mx = runtime::ev_x();
            let my = runtime::ev_y();
            let in_rect = |(rx, ry, rw, rh): (i32, i32, i32, i32)| {
                mx >= rx && mx < rx + rw && my >= ry && my < ry + rh
            };
            let zone = if stop_r.is_some_and(in_rect) {
                HeaderHitZone::Stop
            } else if in_rect(clear_r) {
                HeaderHitZone::Clear
            } else if in_rect(copy_r) {
                HeaderHitZone::Copy
            } else {
                HeaderHitZone::None
            };

            match ev {
                FltkEvent::Enter => true,
                FltkEvent::Leave => {
                    if hh_ev.replace(HeaderHitZone::None) != HeaderHitZone::None {
                        request_widget_redraw(hw);
                        if let Some(mut win) = hw.window() {
                            win.set_cursor(Cursor::Default);
                        }
                    }
                    true
                }
                FltkEvent::Move => {
                    if hh_ev.replace(zone) != zone {
                        request_widget_redraw(hw);
                        if let Some(mut win) = hw.window() {
                            win.set_cursor(if zone != HeaderHitZone::None {
                                Cursor::Hand
                            } else {
                                Cursor::Default
                            });
                        }
                    }
                    true
                }
                FltkEvent::Push if runtime::ev_mouse_button() == MouseButton::Left => match zone {
                    HeaderHitZone::Stop => {
                        let killed = terminate_and_notify(&st_hdr_ev, true);
                        if killed {
                            let msg = "\n\x1b[33m^C [terminated]\x1b[0m\n";
                            append_stream_bytes(&mut st_hdr_ev.borrow_mut(), msg.as_bytes());
                            tty_hdr.append_utf8(msg);
                        }
                        request_widget_redraw(hw);
                        request_widget_redraw(&ow_hdr);
                        true
                    }
                    HeaderHitZone::Clear => {
                        st_hdr_ev.borrow_mut().raw_bytes.clear();
                        tty_hdr.clear_screen_home(false);
                        tty_hdr.clear_history();
                        request_widget_redraw(&ow_hdr);
                        true
                    }
                    HeaderHitZone::Copy => {
                        let txt = if tty_hdr.is_selection() {
                            tty_hdr.selection_text()
                        } else {
                            tty_hdr.text(false)
                        };
                        let _ = runtime::clipboard_set_text(&txt);
                        let gen_id = {
                            let mut st = st_hdr_ev.borrow_mut();
                            st.copied_flash_gen = st.copied_flash_gen.wrapping_add(1);
                            st.copied_active = true;
                            st.copied_flash_gen
                        };
                        request_widget_redraw(hw);
                        let st_t = Rc::clone(&st_hdr_ev);
                        let hw_t = hw.clone();
                        let lc_t = Rc::clone(&lc_hdr);
                        fltk::app::add_timeout3(1.2, move |_| {
                            if lc_t.is_closed() || hw_t.was_deleted() {
                                return;
                            }
                            if let Ok(mut st) = st_t.try_borrow_mut() {
                                if st.copied_flash_gen == gen_id {
                                    st.copied_active = false;
                                    request_widget_redraw(&hw_t);
                                }
                            }
                        });
                        true
                    }
                    HeaderHitZone::None => false,
                },
                _ => false,
            }
        });

        // Prompt bar custom draw (top 1px border + stylized bold prompt + subtle placeholder)
        let st_pbar_draw = Rc::clone(&state);
        let cinp_for_pbar = cmd_input.clone();
        prompt_bar.draw(move |pg| {
            let pal = runtime::current_theme_unchecked();
            let term_bg = terminal_surface_bg(&pal);
            let (prompt_s, fsz) = {
                let st = st_pbar_draw.borrow();
                (st.prompt.clone(), st.font_size)
            };
            let (px, py, pw, ph) = (pg.x(), pg.y(), pg.w(), pg.h());
            fltk::draw::draw_rect_fill(px + 2, py, (pw - 4).max(1), ph - 2, term_bg.to_fltk());
            fltk::draw::draw_rect_fill(px, py, pw, 1, pal.border.to_fltk());
            primitives::draw_label_text(
                &prompt_s,
                px + 10,
                py + 1,
                (cinp_for_pbar.x() - px - 12).max(12),
                ph - 2,
                Font::CourierBold,
                fsz,
                pal.primary,
                Align::Left | Align::Inside | Align::Clip,
            );
            let mut cinp = cinp_for_pbar.clone();
            pg.draw_child(&mut cinp);
            if cinp_for_pbar.value().is_empty() && !cinp_for_pbar.has_focus() {
                let ph_txt = crate::i18n::translate_key("@mfltk.terminal.placeholder");
                primitives::draw_label_text(
                    &ph_txt,
                    cinp_for_pbar.x() + 4,
                    cinp_for_pbar.y(),
                    (cinp_for_pbar.w() - 8).max(16),
                    cinp_for_pbar.h(),
                    Font::Helvetica,
                    (fsz - 1).clamp(11, 13),
                    pal.muted_foreground,
                    Align::Left | Align::Inside | Align::Clip,
                );
            }
        });

        // Clicking anywhere on the prompt bar (including the prompt prefix) focuses cmd_input
        let mut cinp_for_pbar_ev = cmd_input.clone();
        let st_pbar_ev = Rc::clone(&state);
        prompt_bar.handle(move |_pg, ev| {
            if ev == FltkEvent::Push
                && runtime::ev_mouse_button() == MouseButton::Left
                && !st_pbar_ev.borrow().disabled
                && !cinp_for_pbar_ev.was_deleted()
            {
                let _ = cinp_for_pbar_ev.take_focus();
                if runtime::is_simulating_event() {
                    return true;
                }
            }
            false
        });

        // Interactive prompt keyboard handler (Enter submit, Up/Down history, Ctrl+L clear, Ctrl+C interrupt, safe synthetic keys)
        let st_inp_ev = Rc::clone(&state);
        let mut tty_inp_ev = tty.clone();
        let ow_inp_ev = outer_w.clone();
        let hdr_inp_ev = header_bar.clone();
        let pbar_inp_ev = prompt_bar.clone();
        cmd_input.handle(move |inp, ev| match ev {
            FltkEvent::Push if runtime::is_simulating_event() => {
                if runtime::ev_mouse_button() == MouseButton::Left && !st_inp_ev.borrow().disabled {
                    let _ = inp.take_focus();
                    request_widget_redraw(&pbar_inp_ev.as_base_widget());
                    return true;
                }
                false
            }
            FltkEvent::Focus | FltkEvent::Unfocus => {
                request_widget_redraw(&pbar_inp_ev.as_base_widget());
                if runtime::is_simulating_event() {
                    return true;
                }
                false
            }
            FltkEvent::KeyDown => {
                if st_inp_ev.borrow().disabled {
                    return true;
                }
                let key = runtime::ev_key();
                let mods = runtime::ev_state();
                let ctrl = (mods.bits() & (Shortcut::Ctrl.bits() | Shortcut::Command.bits())) != 0;
                let shift = (mods.bits() & Shortcut::Shift.bits()) != 0;

                if key == Key::Enter || key == Key::KPEnter {
                    let cmd_text = inp.value();
                    inp.set_value("");
                    request_widget_redraw(&pbar_inp_ev.as_base_widget());
                    execute_submitted_line(cmd_text, &st_inp_ev, &mut tty_inp_ev, &ow_inp_ev);
                    return true;
                }

                if key == Key::Up {
                    let next_val = {
                        let mut st = st_inp_ev.borrow_mut();
                        if st.cmd_history.is_empty() {
                            None
                        } else {
                            let next_idx = match st.history_cursor {
                                None => {
                                    st.draft_before_history = inp.value();
                                    st.cmd_history.len() - 1
                                }
                                Some(0) => 0,
                                Some(c) => c - 1,
                            };
                            st.history_cursor = Some(next_idx);
                            Some(st.cmd_history[next_idx].clone())
                        }
                    };
                    if let Some(v) = next_val {
                        inp.set_value(&v);
                        let _ = inp.set_position(v.len() as i32);
                        request_widget_redraw(&pbar_inp_ev.as_base_widget());
                    }
                    return true;
                }

                if key == Key::Down {
                    let next_val = {
                        let mut st = st_inp_ev.borrow_mut();
                        match st.history_cursor {
                            None => None,
                            Some(c) if c + 1 < st.cmd_history.len() => {
                                st.history_cursor = Some(c + 1);
                                Some(st.cmd_history[c + 1].clone())
                            }
                            Some(_) => {
                                st.history_cursor = None;
                                Some(st.draft_before_history.clone())
                            }
                        }
                    };
                    if let Some(v) = next_val {
                        inp.set_value(&v);
                        let _ = inp.set_position(v.len() as i32);
                        request_widget_redraw(&pbar_inp_ev.as_base_widget());
                    }
                    return true;
                }

                if ctrl && (key.bits() == i32::from(b'l') || key.bits() == i32::from(b'L')) {
                    st_inp_ev.borrow_mut().raw_bytes.clear();
                    tty_inp_ev.clear_screen_home(false);
                    request_widget_redraw(&ow_inp_ev);
                    return true;
                }

                // Ctrl+C when input has no selection and a background process is running -> interrupt process!
                if ctrl
                    && (key.bits() == i32::from(b'c') || key.bits() == i32::from(b'C'))
                    && inp.position() == inp.mark()
                {
                    let killed = terminate_and_notify(&st_inp_ev, true);
                    if killed {
                        let msg = "\n\x1b[33m^C [terminated]\x1b[0m\n";
                        append_stream_bytes(&mut st_inp_ev.borrow_mut(), msg.as_bytes());
                        tty_inp_ev.append_utf8(msg);
                        request_widget_redraw(&hdr_inp_ev);
                        request_widget_redraw(&ow_inp_ev);
                        return true;
                    }
                }

                // In live OS event loop, delegate character entry, CJK IME, clipboard, and cursor nav to C++ Fl_Input!
                if !runtime::is_simulating_event() {
                    return false;
                }

                // Safe synthetic key handling for headless `Window.simulate_key(...)` tests (Rule #15)
                let mut cur = inp.value();
                if key == Key::BackSpace {
                    cur.pop();
                    inp.set_value(&cur);
                    let _ = inp.set_position(cur.len() as i32);
                } else {
                    let raw_bits = key.bits();
                    if !ctrl && (0x20..=0x7E).contains(&raw_bits) {
                        let mut ch = char::from(raw_bits as u8);
                        if shift && ch.is_ascii_lowercase() {
                            ch = ch.to_ascii_uppercase();
                        }
                        cur.push(ch);
                        inp.set_value(&cur);
                        let _ = inp.set_position(cur.len() as i32);
                    }
                }
                request_widget_redraw(&pbar_inp_ev.as_base_widget());
                true
            }
            _ => false,
        });

        // Clicking inside the terminal output body copies selection on Ctrl+C, or focuses the prompt bar on typing
        let mut cinp_focus = cmd_input.clone();
        let st_tty_ev = Rc::clone(&state);
        tty.handle(move |t, ev| {
            if ev == FltkEvent::KeyDown || ev == FltkEvent::Shortcut {
                let mods = runtime::ev_state();
                let ctrl = (mods.bits() & (Shortcut::Ctrl.bits() | Shortcut::Command.bits())) != 0;
                let key = runtime::ev_key();
                if ctrl && (key.bits() == i32::from(b'c') || key.bits() == i32::from(b'C')) && t.is_selection() {
                    let sel = t.selection_text();
                    if !sel.is_empty() {
                        let _ = runtime::clipboard_set_text(&sel);
                        return true;
                    }
                }
                if !ctrl && st_tty_ev.borrow().interactive && !cinp_focus.was_deleted() {
                    let _ = cinp_focus.take_focus();
                }
            }
            false
        });

        let constraints = Rc::new(RefCell::new(LayoutConstraints::new(iw, ih, true, true)));

        let st_layout = Rc::clone(&state);
        let hdr_layout = header_bar.clone();
        let tty_layout = tty.clone();
        let pbar_layout = prompt_bar.clone();
        let cinp_layout = cmd_input.clone();
        parent.add_child(ChildElement::leaf_with_hook(
            outer_w.clone(),
            Rc::clone(&constraints),
            move |x, y, w, h| {
                if !hdr_layout.was_deleted() && !tty_layout.was_deleted() {
                    let (show_hdr, inter, prompt_s, fsz) = {
                        let st = st_layout.borrow();
                        (st.show_header, st.interactive, st.prompt.clone(), st.font_size)
                    };
                    let mut hdr = hdr_layout.clone();
                    let mut t = tty_layout.clone();
                    let mut pb = pbar_layout.clone();
                    let mut ci = cinp_layout.clone();
                    layout_terminal_children(
                        x, y, w, h, show_hdr, inter, &prompt_s, fsz, &mut hdr, &mut t, &mut pb, &mut ci,
                    );
                    let new_tty_w = t.w();
                    let maybe_reflow = {
                        let mut st = st_layout.borrow_mut();
                        if st.last_tty_w != new_tty_w {
                            st.last_tty_w = new_tty_w;
                            if st.raw_bytes.is_empty() {
                                None
                            } else {
                                Some(st.raw_bytes.clone())
                            }
                        } else {
                            None
                        }
                    };
                    if let Some(raw) = maybe_reflow {
                        replay_raw_stream(&mut t, &raw);
                    }
                }
            },
        ))?;

        let win_id = lifecycle.window_id;
        let mut tty_theme = tty.clone();
        let mut cinp_theme = cmd_input.clone();
        let st_theme = Rc::clone(&state);
        let ow_theme = outer_w.clone();
        runtime::register_window_refresh_hook(win_id, move |tokens| {
            if !tty_theme.was_deleted() && !cinp_theme.was_deleted() {
                let (fsz, raw) = {
                    let st = st_theme.borrow();
                    (st.font_size, st.raw_bytes.clone())
                };
                apply_terminal_theme(&mut tty_theme, &mut cinp_theme, tokens, fsz);
                if !raw.is_empty() {
                    replay_raw_stream(&mut tty_theme, &raw);
                }
                request_widget_redraw(&ow_theme);
            }
        })?;

        // Re-render localized header buttons & prompt placeholder on locale hot-swap
        let ow_loc = outer_w.clone();
        runtime::register_window_locale_hook(win_id, move |_loc| {
            if !ow_loc.was_deleted() {
                request_widget_redraw(&ow_loc);
            }
        })?;

        // Ensure running child process & callbacks are cleaned up when window closes (zero zombie processes!)
        let st_cleanup = Rc::clone(&state);
        runtime::register_window_cleanup_hook(win_id, move || {
            if let Ok(mut st) = st_cleanup.try_borrow_mut() {
                let _ = kill_active_process(&mut st);
                st.on_command = None;
                st.on_output = None;
                st.on_exit = None;
            }
        })?;

        Ok(Self {
            outer_group,
            outer_w,
            header_bar,
            tty,
            prompt_bar,
            cmd_input,
            state,
            constraints,
            parent,
            lifecycle,
            i18n_title_slot: Rc::new(RefCell::new(None)),
            i18n_hook: Cell::new(false),
        })
    }

    /// Appends raw text (including ANSI/VT100 escape codes when `ansi=True`) without adding a trailing newline.
    pub fn write<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let mut this = slf.borrow_mut();
            this.ensure_alive()?;
            append_stream_bytes(&mut this.state.borrow_mut(), text.as_bytes());
            this.tty.append_utf8(text);
            request_widget_redraw(&this.outer_w);
        }
        Ok(slf)
    }

    /// Appends a line of text (including ANSI escape codes) followed by `\n`.
    #[pyo3(signature = (line=""))]
    pub fn writeln<'py>(slf: Bound<'py, Self>, line: &str) -> PyResult<Bound<'py, Self>> {
        {
            let mut this = slf.borrow_mut();
            this.ensure_alive()?;
            let mut buf = String::with_capacity(line.len() + 1);
            buf.push_str(line);
            buf.push('\n');
            append_stream_bytes(&mut this.state.borrow_mut(), buf.as_bytes());
            this.tty.append_utf8(&buf);
            request_widget_redraw(&this.outer_w);
        }
        Ok(slf)
    }

    /// Streams raw UTF-8/ANSI bytes into the terminal (safely reassembling multi-byte characters across chunks).
    pub fn write_bytes<'py>(slf: Bound<'py, Self>, data: &[u8]) -> PyResult<Bound<'py, Self>> {
        {
            let mut this = slf.borrow_mut();
            this.ensure_alive()?;
            append_stream_bytes(&mut this.state.borrow_mut(), data);
            this.tty.append_utf8_u8(data);
            request_widget_redraw(&this.outer_w);
        }
        Ok(slf)
    }

    /// Clears the visible terminal screen and homes the cursor (optionally clearing scrollback & command history as well).
    #[pyo3(signature = (clear_history=false))]
    pub fn clear<'py>(slf: Bound<'py, Self>, clear_history: bool) -> PyResult<Bound<'py, Self>> {
        {
            let mut this = slf.borrow_mut();
            this.ensure_alive()?;
            this.state.borrow_mut().raw_bytes.clear();
            this.tty.clear_screen_home(false);
            if clear_history {
                this.tty.clear_history();
                let mut st = this.state.borrow_mut();
                st.cmd_history.clear();
                st.history_cursor = None;
                st.draft_before_history.clear();
            }
            request_widget_redraw(&this.outer_w);
        }
        Ok(slf)
    }

    /// Resets terminal attributes, cursor, screen, scrollback, and command history to defaults.
    pub fn reset<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let mut this = slf.borrow_mut();
            this.ensure_alive()?;
            this.tty.reset_terminal();
            {
                let mut st = this.state.borrow_mut();
                st.raw_bytes.clear();
                st.cmd_history.clear();
                st.history_cursor = None;
                st.draft_before_history.clear();
            }
            let pal = runtime::current_theme_unchecked();
            let fsz = this.state.borrow().font_size;
            let mut cinp = this.cmd_input.clone();
            apply_terminal_theme(&mut this.tty, &mut cinp, &pal, fsz);
            request_widget_redraw(&this.outer_w);
        }
        Ok(slf)
    }

    #[pyo3(signature = (enabled=true))]
    pub fn set_ansi<'py>(slf: Bound<'py, Self>, enabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let mut this = slf.borrow_mut();
            this.ensure_alive()?;
            this.state.borrow_mut().ansi = enabled;
            this.tty.set_ansi(enabled);
        }
        Ok(slf)
    }

    #[pyo3(signature = (title=None))]
    pub fn set_title<'py>(
        slf: Bound<'py, Self>,
        title: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_title_slot.borrow_mut() = None;
            this.state.borrow_mut().title = title.map(str::to_string);
            request_widget_redraw(&this.header_bar);
        }
        Ok(slf)
    }

    #[pyo3(signature = (key, **kwargs))]
    pub fn i18n_title<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let params = crate::i18n::extract_i18n_kwargs(kwargs);
        let binding = crate::i18n::I18nBinding::new(key, params);
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let st_rc = Rc::clone(&this.state);
            let hdr_w = this.header_bar.clone();
            crate::i18n::bind_widget_i18n(
                this.lifecycle.window_id,
                &this.i18n_title_slot,
                &this.i18n_hook,
                binding,
                move |resolved| {
                    st_rc.borrow_mut().title = Some(resolved);
                    request_widget_redraw(&hdr_w);
                },
            )?;
        }
        Ok(slf)
    }

    pub fn set_prompt<'py>(slf: Bound<'py, Self>, prompt: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().prompt = prompt.to_string();
            this.relayout_internal();
        }
        Ok(slf)
    }

    #[pyo3(signature = (enabled=true))]
    pub fn set_interactive<'py>(
        slf: Bound<'py, Self>,
        enabled: bool,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().interactive = enabled;
            this.relayout_internal();
        }
        Ok(slf)
    }

    /// Programmatically submits a command line as if typed into the interactive prompt and pressed Enter.
    pub fn submit_command<'py>(
        slf: Bound<'py, Self>,
        command: &str,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let mut this = slf.borrow_mut();
            this.ensure_alive()?;
            let st_rc = Rc::clone(&this.state);
            let ow = this.outer_w.clone();
            execute_submitted_line(command.to_string(), &st_rc, &mut this.tty, &ow);
        }
        Ok(slf)
    }

    /// Spawns a non-blocking background OS command (`CREATE_NO_WINDOW` on Windows), streaming live
    /// UTF-8/ANSI `stdout` & `stderr` into the terminal and firing `on_exit` upon completion.
    #[pyo3(signature = (command, cwd=None, env=None, echo=true))]
    pub fn run_command<'py>(
        slf: Bound<'py, Self>,
        command: &str,
        cwd: Option<&str>,
        env: Option<&Bound<'py, PyAny>>,
        echo: bool,
    ) -> PyResult<Bound<'py, Self>> {
        let trimmed = command.trim();
        if trimmed.is_empty() {
            return Err(MfltkError::General(
                "Terminal.run_command 'command' cannot be empty.".to_string(),
            )
            .into());
        }
        let env_map = parse_optional_env_map(env)?;
        {
            let mut this = slf.borrow_mut();
            this.ensure_alive()?;
            if echo {
                let prompt_s = this.state.borrow().prompt.clone();
                let echoed = if this.tty.ansi() {
                    format!("\x1b[1;36m{prompt_s}\x1b[0m{trimmed}\n")
                } else {
                    format!("{prompt_s}{trimmed}\n")
                };
                append_stream_bytes(&mut this.state.borrow_mut(), echoed.as_bytes());
                this.tty.append_utf8(&echoed);
            }

            let mut cmd = build_shell_command(trimmed);
            configure_platform_command(&mut cmd, cwd, env_map.as_ref());
            spawn_piped_process(
                cmd,
                trimmed.to_string(),
                &this.state,
                &this.tty,
                &this.outer_w,
                &this.header_bar,
                &this.lifecycle,
            )?;
        }
        Ok(slf)
    }

    /// Starts a persistent background interactive shell (or custom REPL such as `"python -i -u"`),
    /// connecting the interactive prompt bar directly to the process `stdin`.
    #[pyo3(signature = (shell=None, cwd=None, env=None))]
    pub fn start_shell<'py>(
        slf: Bound<'py, Self>,
        shell: Option<&str>,
        cwd: Option<&str>,
        env: Option<&Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, Self>> {
        let env_map = parse_optional_env_map(env)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;

            let (cmd, desc) = if let Some(custom) = shell.map(str::trim).filter(|s| !s.is_empty())
            {
                (build_shell_command(custom), custom.to_string())
            } else {
                #[cfg(target_os = "windows")]
                {
                    let mut c = Command::new("cmd.exe");
                    c.args(["/Q", "/K", "chcp 65001 >nul"]);
                    (c, "cmd.exe".to_string())
                }
                #[cfg(not(target_os = "windows"))]
                {
                    let sh = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string());
                    let c = Command::new(&sh);
                    (c, sh)
                }
            };

            let mut cmd = cmd;
            configure_platform_command(&mut cmd, cwd, env_map.as_ref());
            spawn_piped_process(
                cmd,
                desc,
                &this.state,
                &this.tty,
                &this.outer_w,
                &this.header_bar,
                &this.lifecycle,
            )?;
        }
        Ok(slf)
    }

    /// Sends raw text directly to the active child process `stdin` (returns `False` if no process is running).
    pub fn send_input(&self, data: &str) -> PyResult<bool> {
        self.ensure_alive()?;
        let sender = self
            .state
            .borrow()
            .active_proc
            .as_ref()
            .map(|p| p.stdin_tx.clone());
        if let Some(tx) = sender {
            Ok(tx.send(data.as_bytes().to_vec()).is_ok())
        } else {
            Ok(false)
        }
    }

    /// Terminates any currently running child command or shell session.
    pub fn terminate(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        let killed = terminate_and_notify(&self.state, true);
        if killed {
            request_widget_redraw(&self.header_bar);
            request_widget_redraw(&self.outer_w);
        }
        Ok(killed)
    }

    /// Copies the active mouse selection (or full terminal text if nothing is selected) to the clipboard.
    pub fn copy_selection(&self) -> PyResult<String> {
        self.ensure_alive()?;
        let txt = if self.tty.is_selection() {
            self.tty.selection_text()
        } else {
            self.tty.text(false)
        };
        if !txt.is_empty() {
            runtime::clipboard_set_text(&txt)?;
        }
        Ok(txt)
    }

    pub fn on_command<'py>(
        slf: Bound<'py, Self>,
        callback: Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "Terminal.on_command argument must be callable.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().on_command = Some(callback.unbind());
        }
        Ok(slf)
    }

    pub fn on_output<'py>(
        slf: Bound<'py, Self>,
        callback: Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "Terminal.on_output argument must be callable.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().on_output = Some(callback.unbind());
        }
        Ok(slf)
    }

    pub fn on_exit<'py>(
        slf: Bound<'py, Self>,
        callback: Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "Terminal.on_exit argument must be callable.".to_string(),
            )
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().on_exit = Some(callback.unbind());
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("Terminal width must be > 0, got {width}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.constraints.borrow_mut().explicit_width = Some(width);
            this.parent.request_relayout();
        }
        Ok(slf)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if height <= 0 {
            return Err(
                MfltkError::Layout(format!("Terminal height must be > 0, got {height}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.constraints.borrow_mut().explicit_height = Some(height);
            this.parent.request_relayout();
        }
        Ok(slf)
    }

    #[pyo3(signature = (weight=1.0))]
    pub fn flex<'py>(slf: Bound<'py, Self>, weight: f32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_flex(&this.constraints, &this.parent, weight)?;
        }
        Ok(slf)
    }

    pub fn col_span<'py>(slf: Bound<'py, Self>, span: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_col_span(&this.constraints, &this.parent, span)?;
        }
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_visible(&this.constraints, &this.outer_w, &this.parent, visible);
        }
        Ok(slf)
    }

    #[pyo3(signature = (disabled=true))]
    pub fn disabled<'py>(slf: Bound<'py, Self>, disabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let mut this = slf.borrow_mut();
            this.ensure_alive()?;
            this.state.borrow_mut().disabled = disabled;
            if disabled {
                this.cmd_input.deactivate();
            } else {
                this.cmd_input.activate();
            }
            request_widget_redraw(&this.outer_w);
        }
        Ok(slf)
    }

    pub fn tooltip<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_widget_tooltip(&this.outer_w, text);
        }
        Ok(slf)
    }

    pub fn context_menu<'py>(
        slf: Bound<'py, Self>,
        menu: &crate::widgets::menu::ContextMenu,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            runtime::register_widget_context_menu(
                this.lifecycle.window_id,
                this.outer_w.clone(),
                menu.clone(),
            )?;
        }
        Ok(slf)
    }

    #[getter]
    pub fn text(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.tty.text(false))
    }

    #[getter]
    pub fn selection_text(&self) -> PyResult<String> {
        self.ensure_alive()?;
        if self.tty.is_selection() {
            Ok(self.tty.selection_text())
        } else {
            Ok(String::new())
        }
    }

    #[getter]
    pub fn is_running(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.state.borrow().active_proc.is_some())
    }

    #[getter]
    pub fn last_exit_code(&self) -> PyResult<Option<i32>> {
        self.ensure_alive()?;
        Ok(self.state.borrow().last_exit_code)
    }

    #[getter]
    pub fn command_history(&self) -> PyResult<Vec<String>> {
        self.ensure_alive()?;
        Ok(self.state.borrow().cmd_history.clone())
    }

    #[getter]
    pub fn cursor_pos(&self) -> PyResult<(i32, i32)> {
        self.ensure_alive()?;
        Ok((self.tty.cursor_row(), self.tty.cursor_col()))
    }

    #[getter]
    pub fn display_size(&self) -> PyResult<(i32, i32)> {
        self.ensure_alive()?;
        Ok((self.tty.display_rows(), self.tty.display_columns()))
    }

    #[getter]
    pub fn is_disabled(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.state.borrow().disabled)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        Ok((
            self.outer_group.x(),
            self.outer_group.y(),
            self.outer_group.w(),
            self.outer_group.h(),
        ))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.state.borrow().widget_id.clone())
    }
}

fn parse_optional_env_map(
    env: Option<&Bound<'_, PyAny>>,
) -> PyResult<Option<HashMap<String, String>>> {
    let Some(raw) = env else {
        return Ok(None);
    };
    if raw.is_none() {
        return Ok(None);
    }
    let mapping = raw.downcast::<PyMapping>().map_err(|_| {
        MfltkError::General("Terminal 'env' must be a dict[str, str] mapping.".to_string())
    })?;
    let items = mapping
        .items()
        .map_err(|e| MfltkError::General(format!("Invalid Terminal 'env' mapping: {e}")))?;
    let mut map = HashMap::with_capacity(items.len());
    for pair in items.iter() {
        let (k, v) = pair.extract::<(String, String)>().map_err(|_| {
            MfltkError::General("Terminal 'env' keys and values must be strings.".to_string())
        })?;
        map.insert(k, v);
    }
    Ok(Some(map))
}
