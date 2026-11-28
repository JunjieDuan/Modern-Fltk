"""Comprehensive automated test suite for ModernFltk v1.2 (Phases Q-V)."""

from __future__ import annotations

import time
from pathlib import Path

from modernfltk import (
    App,
    AppStorage,
    Avatar,
    ComboBox,
    CommandPalette,
    EmptyState,
    Flex,
    FormField,
    Input,
    Kbd,
    Notification,
    NumberInput,
    RangeSlider,
    TaskContext,
    Text,
    TimePicker,
    Window,
)


def test_phase_q_and_r_combobox_and_form_field_validation(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    gui_app.set_locale("zh-CN")
    picked: list[str] = []

    with Window(title="ComboBox & FormField", width=680, height=440) as win:
        with Flex.column(padding=16, gap=12, fill=True):
            with FormField(
                label="推理模型",
                description="支持前缀与子串过滤",
                required=True,
            ) as model_field:
                cb = ComboBox(
                    [
                        "gpt-4o",
                        "claude-3.7-sonnet",
                        "deepseek-r1",
                        "qwen-2.5-coder",
                    ],
                    value="gpt-4o",
                    allow_custom=True,
                ).on_change(lambda ev: picked.append(str(ev.value or "")))

            with FormField(label="端口号", required=True) as port_field:
                inp = Input(value="80")
                num = NumberInput(value=10, min=0, max=100)

    gui_app.flush()
    assert cb.value == "gpt-4o"
    assert cb.selected_index == 0
    assert cb.is_invalid is False
    assert inp.is_invalid is False

    # 1. FormField.set_error automatically marks child inputs invalid & increases field height!
    h_before = port_field.bounds[3]
    port_field.set_error("端口号不能小于 1024")
    assert port_field.has_error is True
    assert port_field.error == "端口号不能小于 1024"
    assert inp.is_invalid is True
    assert num.is_invalid is True
    assert port_field.bounds[3] > h_before

    port_field.clear_error()
    assert port_field.has_error is False
    assert inp.is_invalid is False
    assert num.is_invalid is False
    assert model_field.has_error is False

    # 2. Open ComboBox popup, type "qwen", press Enter -> selects "qwen-2.5-coder"
    cb.open()
    assert cb.is_open is True
    for ch in "qwen":
        win.simulate_key(ch)
    win.simulate_key("Enter")
    assert cb.is_open is False
    assert cb.value == "qwen-2.5-coder"
    assert picked[-1] == "qwen-2.5-coder"

    # 3. allow_custom=True commits non-catalog value when Enter pressed
    cb.open()
    for ch in "custom-local-7b":
        win.simulate_key(ch)
    win.simulate_key("Enter")
    assert cb.value == "custom-local-7b"
    assert cb.selected_index is None

    # 4. Click clear 'x' button on ComboBox trigger
    cx, cy, cw, ch_h = cb.bounds
    win.simulate_click(cx + cw - 39, cy + ch_h // 2)
    assert cb.value is None

    # Render across zh-CN / en-US / ja-JP while popup open
    cb.open()
    for loc in ("zh-CN", "en-US", "ja-JP"):
        gui_app.set_locale(loc)
        _ = win.capture_rgb()
    cb.close()
    win.force_close()


def test_phase_s_app_spawn_progress_cancel_and_closed_window_guard(gui_app: App) -> None:
    progress_log: list[tuple[float, str]] = []
    done_log: list[object] = []
    err_log: list[str] = []

    with Window(title="Task Runner", width=480, height=280) as win:
        Text("Background Worker Test")

    # 1. Context-aware worker reporting progress and returning value
    def worker_with_ctx(ctx: TaskContext, n: int) -> int:
        for i in range(n):
            if ctx.is_cancelled:
                return -1
            ctx.report((i + 1) * 25.0, f"step-{i + 1}")
        return n * 10

    h1 = gui_app.spawn(
        worker_with_ctx,
        4,
        window=win,
        on_progress=lambda pct, msg: progress_log.append((pct, msg)),
        on_done=lambda res: done_log.append(res),
    )

    deadline = time.monotonic() + 3.0
    while len(done_log) < 1 and time.monotonic() < deadline:
        gui_app.flush()
        time.sleep(0.01)
    gui_app.flush()

    assert h1.is_running is False
    assert done_log == [40]
    assert len(progress_log) == 4
    assert progress_log[-1] == (100.0, "step-4")

    # 2. Plain worker without TaskContext + exception delivery to on_error
    h2 = gui_app.spawn(lambda a, b: a + b, 17, 25, on_done=lambda r: done_log.append(r))
    h3 = gui_app.spawn(
        lambda: (_ for _ in ()).throw(ValueError("boom-error")),
        on_error=lambda msg: err_log.append(msg),
    )
    deadline = time.monotonic() + 3.0
    while (len(done_log) < 2 or len(err_log) < 1) and time.monotonic() < deadline:
        gui_app.flush()
        time.sleep(0.01)
    gui_app.flush()
    assert not h2.is_running and not h3.is_running
    assert done_log == [40, 42]
    assert "boom-error" in err_log[0]

    # 3. Cooperative cancellation suppresses on_done
    def slow_cancelable(ctx: TaskContext) -> str:
        for _ in range(40):
            if ctx.is_cancelled:
                return "stopped"
            time.sleep(0.01)
        return "finished"

    h_cancel = gui_app.spawn(slow_cancelable, on_done=lambda r: done_log.append(r))
    h_cancel.cancel()
    assert h_cancel.is_cancelled is True
    time.sleep(0.05)
    gui_app.flush()
    assert done_log == [40, 42]

    # 4. Closed-window guard: closing target window before drain skips stale UI callback cleanly
    stale_called: list[bool] = []
    with Window(title="Ephemeral", width=300, height=200) as temp_win:
        Text("Temp")
    temp_win.force_close()

    with Window(title="Ephemeral2", width=300, height=200) as temp_win2:
        Text("Temp2")
    def _late_worker() -> str:
        time.sleep(0.04)
        return "late"

    _ = gui_app.spawn(
        _late_worker,
        window=temp_win2,
        on_done=lambda _r: stale_called.append(True),
    )
    temp_win2.force_close()
    time.sleep(0.08)
    gui_app.flush()
    assert stale_called == []

    win.force_close()


def test_phase_t_and_u_command_palette_storage_persist_and_notification(
    gui_app: App, tmp_path: Path
) -> None:
    executed: list[str] = []
    state_file = tmp_path / "app_state.json"

    # Corrupt JSON file recovery check
    state_file.write_text("{broken json!!!", encoding="utf-8")
    storage = AppStorage("com.test.v12", custom_path=str(state_file))
    assert (tmp_path / "app_state.json.bak").is_file()

    storage.set("recent", ["a.toml", "b.toml"])
    assert storage.get("recent") == ["a.toml", "b.toml"]
    assert storage.has("recent") is True
    assert "recent" in storage.keys()

    # Window.persist saves geometry on close and clamps off-screen unplugged-monitor coords!
    storage.set(
        "offscreen_win",
        {"x": -95000, "y": -95000, "width": 620, "height": 410, "maximized": False},
    )
    with Window(title="Clamped Win", width=500, height=340).persist(
        storage, "offscreen_win"
    ) as w_clamp:
        Text("Clamped back onto screen")
    cx, cy, cw, ch = w_clamp.bounds
    assert cx > -10000 and cy > -10000
    assert cw == 620 and ch == 410
    w_clamp.width(660).height(430)
    w_clamp.close()

    # Re-load in a fresh AppStorage instance from disk -> saved (660, 430)!
    storage2 = AppStorage("com.test.v12", custom_path=str(state_file))
    saved_geom = storage2.get("offscreen_win")
    assert saved_geom["width"] == 660 and saved_geom["height"] == 430

    # CommandPalette Ctrl+K shortcut, fuzzy search, and Enter execution
    with Window(title="Palette Host", width=760, height=500) as win:
        Text("Press Ctrl+K")

    pal = (
        CommandPalette()
        .add(
            "deploy.prod",
            "Deploy Cluster to Production",
            lambda ev: executed.append(str(ev.value)),
            group="Deployment",
            icon="zap",
            shortcut="Ctrl+D",
            keywords="ship release",
        )
        .add(
            "logs.clear",
            "Clear Audit Logs",
            lambda ev: executed.append(str(ev.value)),
            group="Maintenance",
            icon="trash",
        )
        .bind_shortcut(win, "Ctrl+K")
    )
    assert pal.command_count == 2
    assert pal.is_open is False

    win.simulate_key("Ctrl+k")
    assert pal.is_open is True
    _ = win.capture_rgb()

    for ch in "clear":
        win.simulate_key(ch)
    win.simulate_key("Enter")
    assert pal.is_open is False
    assert executed == ["logs.clear"]

    # Notification non-blocking send & last_sent inspection
    assert Notification.send("Build Done", "All 45 suites green", level="info", dispatch_os=False)
    assert Notification.last_sent() == ("Build Done", "All 45 suites green", "info")

    win.force_close()


def test_phase_v_timepicker_rangeslider_emptystate_avatar_and_kbd(gui_app: App) -> None:
    times: list[str] = []
    ranges: list[tuple[float, float]] = []
    actions: list[int] = []

    with Window(title="Phase V Extras", width=760, height=520) as win:
        with Flex.column(padding=16, gap=12, fill=True):
            with Flex.row(gap=12, align="center", fill=False):
                av1 = Avatar(text="Alice Chen", size=40, status="online", color="primary")
                av2 = Avatar(text="张伟", size=36, shape="square", status="busy")
                kbd = Kbd("Ctrl+Shift+P")

            tp = TimePicker(value="09:30", step_minutes=15).on_change(
                lambda ev: times.append(str(ev.value))
            )
            rs = RangeSlider(min=0.0, max=100.0, value=(20.0, 80.0), step=5.0).on_change(
                lambda ev: ranges.append(ev.value)  # type: ignore[arg-type]
            )
            es = (
                EmptyState(
                    title="No Datasets",
                    description="Create your first dataset to begin.",
                    icon="inbox",
                    action_label="Create Dataset",
                )
                .height(210)
                .on_action(lambda _e: actions.append(1))
            )

    gui_app.flush()

    # 1. TimePicker keyboard Up steps by 15 minutes ("09:30" -> "09:45") + popup render
    tx, ty, _, th = tp.bounds
    win.simulate_click(tx + 20, ty + th // 2)
    assert win.is_overlay_open is True
    _ = win.capture_rgb()
    win.simulate_key("Escape")
    assert win.is_overlay_open is False

    win.simulate_key("Up")
    assert tp.value == "09:45"
    assert times[-1] == "09:45"

    # 2. RangeSlider drag & non-crossing invariant
    rx, ry, rw, rh = rs.bounds
    win.simulate_drag(rx + 20, ry + rh // 2, rx + rw // 2, ry + rh // 2, steps=5)
    lo, hi = rs.value
    assert 0.0 <= lo <= hi <= 100.0
    assert len(ranges) >= 1

    # 3. EmptyState action button click
    ex, ey, ew, eh = es.bounds
    for probe_y in range(ey + eh - 60, ey + eh - 12, 8):
        win.simulate_click(ex + ew // 2, probe_y)
        if actions:
            break
    assert actions == [1]

    # 4. Avatar & Kbd dynamic updates
    av1.set_status("away").set_text("Bob Li")
    av2.set_status(None)
    w_before = kbd.bounds[2]
    kbd.set_keys("Ctrl+Alt+Shift+Enter")
    gui_app.flush()
    assert kbd.bounds[2] > w_before + 30

    _ = win.capture_rgb()
    win.force_close()
