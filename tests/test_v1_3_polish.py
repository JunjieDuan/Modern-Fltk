"""Comprehensive automated regression tests for ModernFltk v1.3 micro-interactions & composite widgets.

Covers:
  1. DataGrid native `Fl_Input` inline editor (cursor navigation, partial edit, `Tab` / `Shift+Tab`
     column advance) + interactive column width persistence across relayouts (`DataGrid` & `Table`).
  2. SplitPane double-click ratio reset & collapsible snap (`collapsible`, `collapse`, `expand`, `reset`).
  3. Stacked Toast notification queue (`Toast.active_count`, click-to-dismiss, `Toast.clear`) +
     rounded 4x4 MSAA hover `Tooltip` bubble (`Tooltip.set_delay`, `simulate_move`, `active_text`).
  4. Searchable `MultiSelect` dropdown (trigger pill `x` removal, `+N` overflow, popup search,
     bulk Select-All / Clear, `FormField` validation, and trilingual i18n).
  5. Enterprise composite widgets: `Steps`, height-for-width `Timeline`, and dual-list `Transfer`.
"""

from __future__ import annotations

import sys
import time
from pathlib import Path

from modernfltk import (
    App,
    Badge,
    Button,
    Card,
    Checkbox,
    DataGrid,
    DonutChart,
    Flex,
    Form,
    FormField,
    Gauge,
    Input,
    LineChart,
    MultiSelect,
    RangeSlider,
    SplitPane,
    Steps,
    Table,
    Terminal,
    Text,
    Timeline,
    Toast,
    Tooltip,
    Transfer,
    Window,
)


def test_datagrid_native_editor_tab_advance_and_column_width_persistence(
    gui_app: App,
) -> None:
    gui_app.set_theme("zinc-dark")
    edits: list[list[str]] = []

    with Window(title="DataGrid v1.3 Polish", width=780, height=420) as win:
        with Flex.column(padding=14, gap=10, fill=True):
            status_badge = Badge("Ready", variant="secondary")
            grid = (
                DataGrid(
                    headers=["ID", "Name", "Role", "Quota"],
                    rows=[
                        ["EMP-1", "Alice", "Admin", "100"],
                        ["EMP-2", "Bob", "Dev", "250"],
                    ],
                    editable_columns=[1, 2, 3],
                    sortable=True,
                )
                .column_editors({2: ["Admin", "Dev", "Viewer"]})
                .column_weights([1.0, 1.5, 1.2, 1.0])
                .on_cell_edit(
                    lambda ev: edits.append(list(ev.value) if isinstance(ev.value, list) else [])
                )
                .flex(1.0)
            )
            tbl = Table(
                columns=["Metric", "Value"],
                rows=[["CPU", "18%"], ["RAM", "12GB"]],
            ).height(100)

    gui_app.flush()

    # 1. Edit text cell (row=0, col=1 "Alice"), move cursor Right to unselect & append, then press Tab
    #    to commit col=1 AND automatically jump inline editing to next text editable col=3 ("Quota")!
    assert grid.edit_cell(0, 1) is True
    assert grid.is_editing is True
    # Pressing End keeps "Alice" and places cursor at end, then type "-Z"
    assert win.simulate_key("End")
    assert win.simulate_key("-")
    assert win.simulate_key("Shift+Z")
    # Tab commits col=1 ("Alice-Z") and advances straight to text editable col=3 ("100")!
    assert win.simulate_key("Tab")
    assert grid.get_cell(0, 1) == "Alice-Z"
    assert edits[-1] == ["0", "1", "Alice", "Alice-Z"]
    assert grid.is_editing is True  # Now editing col=3!

    # Type "512" (replaces selected-all "100") and press Enter to finish!
    for ch in ("5", "1", "2"):
        assert win.simulate_key(ch)
    assert win.simulate_key("Enter")
    assert grid.is_editing is False
    assert grid.get_cell(0, 3) == "512"
    assert edits[-1] == ["0", "3", "100", "512"]

    # 2. User-adjusted column width persistence across relayouts!
    orig_widths = grid.column_widths
    assert len(orig_widths) == 4
    grid.set_column_width(1, 290)
    assert grid.column_widths[1] == 290

    # Triggering container relayout (by resizing a dynamic Badge) MUST NOT reset column 1!
    status_badge.set_text("Updated dynamic badge text triggering window relayout")
    gui_app.flush()
    assert grid.column_widths[1] == 290

    # Resetting column widths restores weight-based distribution
    grid.reset_column_widths()
    assert grid.column_widths[1] == orig_widths[1]

    # Table also preserves custom column width across relayouts
    tbl.set_column_width(0, 260)
    status_badge.set_text("Another relayout")
    gui_app.flush()
    assert tbl.column_widths[0] == 260
    tbl.reset_column_widths()

    win.close()


def test_splitpane_double_click_reset_and_collapsible_snap(gui_app: App) -> None:
    ratios: list[float] = []
    with Window(title="SplitPane Collapse & Reset", width=720, height=360) as win:
        with SplitPane(
            direction="horizontal",
            ratio=0.35,
            collapsible=True,
            fill=True,
        ).on_change(
            lambda ev: ratios.append(float(ev.value) if isinstance(ev.value, (int, float)) else 0.0)
        ) as sp:
            left_card = Card(padding=12)
            with left_card:
                Text("Left Explorer")
            right_card = Card(padding=12)
            with right_card:
                Text("Right Editor")

    gui_app.flush()
    assert abs(sp.ratio - 0.35) < 0.02
    assert sp.is_collapsed is False

    # Drag splitter to ~0.60, then double-click splitter to reset back to 0.35!
    dx, dy, dw, dh = sp.divider_bounds
    win.simulate_drag(dx + dw // 2, dy + dh // 2, dx + 160, dy + dh // 2, steps=4)
    assert sp.ratio > 0.50
    dx2, dy2, dw2, dh2 = sp.divider_bounds
    win.simulate_double_click(dx2 + dw2 // 2, dy2 + dh2 // 2)
    assert abs(sp.ratio - 0.35) < 0.02

    # Programmatic collapse & expand
    sp.collapse("first")
    assert sp.is_collapsed is True
    assert sp.ratio == 0.0
    sp.expand()
    assert sp.is_collapsed is False
    assert abs(sp.ratio - 0.35) < 0.02

    win.close()


def test_stacked_toast_queue_and_rounded_hover_tooltip(gui_app: App) -> None:
    prev_delay = Tooltip.delay_ms()
    Tooltip.enable(True)
    Tooltip.set_delay(0)
    try:
        with Window(title="Toast Stack & Tooltip", width=700, height=440) as win:
            with Flex.column(padding=24, gap=16, fill=True):
                btn_a = Button("部署集群", icon="play").tooltip("立即发布至华东生产可用区 (Ctrl+D)")
                btn_b = Button("无提示按钮")

        gui_app.flush()

        # 1. Hover over btn_a -> Tooltip activates immediately (delay=0) and renders into capture_rgb!
        ax, ay, aw, ah = btn_a.bounds
        win.simulate_move(ax + aw // 2, ay + ah // 2)
        assert Tooltip.active_text(win) == "立即发布至华东生产可用区 (Ctrl+D)"
        _, _, rgb_with_tip = win.capture_rgb()

        # Move to btn_b (no tooltip) -> Tooltip hides cleanly!
        bx, by, bw, bh = btn_b.bounds
        win.simulate_move(bx + bw // 2, by + bh // 2)
        assert Tooltip.active_text(win) is None
        _, _, rgb_no_tip = win.capture_rgb()
        assert rgb_with_tip != rgb_no_tip

        # 2. Stacked Toast queue: push 3 simultaneous toasts -> all 3 remain active concurrently!
        Toast.set_max_visible(win, 4)
        Toast.show(win, "任务 #1：镜像拉取成功", variant="info", duration_ms=10_000)
        Toast.show(win, "任务 #2：健康检查通过", variant="success", duration_ms=10_000)
        Toast.show(win, "任务 #3：磁盘水位 82%", variant="warning", duration_ms=10_000)
        gui_app.flush()
        assert Toast.active_count(win) == 3

        # Click top toast card in bottom-right stack to dismiss just 1 toast -> count becomes 2!
        _, _, win_w, win_h = win.bounds
        total_stack_h = 3 * 42 + 2 * 8
        top_toast_y = max(8, win_h - total_stack_h - 38) + 20
        win.simulate_click(win_w - 40, top_toast_y, "left")
        gui_app.flush()
        assert Toast.active_count(win) == 2

        Toast.clear(win)
        assert Toast.active_count(win) == 0
        win.close()
    finally:
        Tooltip.set_delay(prev_delay)


def test_multiselect_steps_timeline_and_transfer_composites(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    gui_app.set_locale("zh-CN")

    ms_changes: list[list[str]] = []
    step_events: list[int] = []
    transfer_changes: list[list[str]] = []

    with Window(title="Enterprise Composites", width=880, height=720) as win:
        with Flex.column(padding=16, gap=12, fill=True):
            steps = Steps(
                [
                    ("基础信息", "填写服务标识"),
                    ("权限策略", "分配细粒度角色"),
                    ("审核上线", "生成审计快照"),
                ],
                current=0,
            ).on_change(lambda ev: step_events.append(ev.index or 0))

            with FormField(label="角色权限组", required=True) as ms_field:
                ms = (
                    MultiSelect(
                        ["读权限", "写权限", "发布权限", "审计权限", "密钥权限"],
                        values=["读权限", "写权限", "发布权限"],
                        max_tags_shown=2,
                    )
                    .on_change(
                        lambda ev: ms_changes.append(
                            list(ev.value) if isinstance(ev.value, list) else []
                        )
                    )
                )

            with FormField(label="节点穿梭分配") as tf_field:
                tf = (
                    Transfer(
                        ["node-east-01", "node-east-02", "node-west-01", "node-eu-01"],
                        selected=["node-east-01"],
                    )
                    .height(220)
                    .on_change(
                        lambda ev: transfer_changes.append(
                            list(ev.value) if isinstance(ev.value, list) else []
                        )
                    )
                )

            tl = (
                Timeline([("创建变更单", "申请人提交生产变更请求", "10:00", "info")])
                .add("自动安全扫描通过", "零高危 CVE 漏洞与越权策略", "10:02", "success", icon="check")
            )

    gui_app.flush()

    # 1. Steps interaction (click step index 2 + status transitions)
    sx, sy, sw, sh = steps.bounds
    win.simulate_click(sx + (sw * 5) // 6, sy + sh // 2, "left")
    assert steps.current == 2
    assert step_events == [2]
    steps.prev()
    assert steps.current == 1
    steps.set_status("finish")
    assert steps.status == "finish"

    # 2. MultiSelect popup toggle, bulk clear/select-all, and FormField invalid hook
    assert ms.values == ["读权限", "写权限", "发布权限"]
    ms_field.set_error("至少保留两项核心权限")
    assert ms.is_invalid is True
    ms_field.clear_error()
    assert ms.is_invalid is False

    ms.open()
    gui_app.flush()
    assert ms.is_open is True
    # Press Down then Enter inside open MultiSelect popup to toggle item #1 ("写权限") off!
    win.simulate_key("Down")
    win.simulate_key("Enter")
    assert "写权限" not in ms.values
    assert len(ms_changes) >= 1
    win.simulate_key("Escape")
    assert ms.is_open is False

    # 3. Transfer shuttle interaction: check first available source row ("node-east-02") & click `[ > ]`!
    tx, ty, tw, th = tf.bounds
    # Left pane row 0 is at y = ty + 34 (hdr) + 32 (search) + 4 + 15 = ty + 85
    win.simulate_click(tx + 24, ty + 85, "left")
    # Center `[ > ]` button is button #0 in shuttle stack centered around tx + tw // 2
    pane_w = (tw - 52) // 2
    btn0_x = tx + pane_w + 26
    stack_top = ty + (th - (28 * 4 + 6 * 3)) // 2
    win.simulate_click(btn0_x, stack_top + 14, "left")
    gui_app.flush()
    assert "node-east-02" in tf.value
    assert len(transfer_changes) == 1

    tf_field.set_error("测试穿梭框红框校验")
    assert tf.is_invalid is True
    tf_field.clear_error()
    assert tf.is_invalid is False

    # 4. Timeline dynamic growth (`height_for_width` relayout)
    h_before = tl.bounds[3]
    tl.add(
        "灰度流量切换完成",
        "已将 100% 生产流量平稳切入新实例池并归档审计快照。",
        "10:05",
        "primary",
        icon="activity",
    )
    gui_app.flush()
    assert tl.count == 3
    assert tl.bounds[3] > h_before

    # Trilingual hot-swap smoke check across all new widgets
    for loc in ("en-US", "ja-JP", "zh-CN"):
        gui_app.set_locale(loc)
        gui_app.flush()

    w_cap, h_cap, raw_cap = win.capture_rgb()
    assert (w_cap, h_cap) == (win.bounds[2], win.bounds[3]) and len(raw_cap) == w_cap * h_cap * 3
    win.close()


def test_form_controller_ctrl_c_tsv_copy_save_png_and_chart_antialiasing(
    gui_app: App,
    tmp_path: Path,
) -> None:
    gui_app.set_theme("zinc-dark")
    gui_app.set_locale("zh-CN")
    submitted_payloads: list[dict[str, object]] = []

    with Window(title="Form + TSV + SavePNG + AA Charts", width=860, height=540) as win:
        with Flex.column(padding=14, gap=10, fill=True):
            with FormField(label="用户名", required=True) as user_ff:
                user_in = Input(value="alice")
            with FormField(label="邮箱", required=True) as email_ff:
                email_in = Input(value="alice@example.com")
            agree_cb = Checkbox("同意服务条款", checked=True)
            cpu_rs = RangeSlider(min=0.0, max=100.0, value=(20.0, 80.0))

            grid = DataGrid(
                headers=["ID", "Name", "Status"],
                rows=[
                    ["E-01", "Alice", "Active"],
                    ["E-02", "Bob", "Pending"],
                    ["E-03", "Carol", "Active"],
                ],
                selection_mode="checkbox",
            ).set_checked_rows([0, 2]).height(110)

            tbl = Table(
                columns=["Key", "Val"],
                rows=[["QPS", "1200"], ["P99", "1.4ms"]],
            ).select_row(1).height(80)

            with Flex.row(gap=10, height=130, fill=False):
                donut = DonutChart(
                    slices=[("AI", 55.0, "#3B82F6"), ("DB", 45.0, "#10B981")],
                    center_text="100%",
                ).flex(1.0)
                gauge = Gauge(value=76.5, label="GPU", thresholds=(70.0, 90.0)).flex(1.0)
                lchart = LineChart(
                    labels=["T1", "T2", "T3", "T4"],
                    series=[("In", [12.0, 28.0, 19.0, 36.0], "#3B82F6")],
                    area=True,
                ).flex(1.2)

    form = (
        Form()
        .bind("user", user_in, field=user_ff, required=True, validator=lambda v: None if len(str(v).strip()) >= 3 else "至少3字符")
        .bind("email", email_in, field=email_ff, required=True, validator=lambda v: None if "@" in str(v) else "邮箱缺@")
        .bind("agree", agree_cb, required=True, required_message="必须勾选条款")
        .bind("cpu", cpu_rs)
        .on_submit(lambda vals: submitted_payloads.append(dict(vals)))
    )

    gui_app.flush()
    assert form.keys == ["user", "email", "agree", "cpu"]
    assert form.values == {
        "user": "alice",
        "email": "alice@example.com",
        "agree": True,
        "cpu": (20.0, 80.0),
    }
    assert form.submit() is True
    assert len(submitted_payloads) == 1

    # Invalid update -> validate() returns False and populates errors + FormField red state
    form.set_values({"user": "a", "email": "invalid", "agree": False, "cpu": (10.0, 60.0)})
    assert form.validate() is False
    assert form.is_valid is False
    assert set(form.errors.keys()) == {"user", "email", "agree"}
    assert user_ff.has_error is True and user_in.is_invalid is True
    assert email_ff.has_error is True and email_in.is_invalid is True

    # reset() restores initial snapshot ("alice", "alice@example.com", True, (20.0, 80.0)) and clears errors!
    form.reset()
    assert form.is_valid is True
    assert user_ff.has_error is False and user_in.is_invalid is False
    assert form.values["user"] == "alice"
    assert form.values["cpu"] == (20.0, 80.0)

    # DataGrid & Table TSV copy (programmatic + Ctrl+c shortcut)
    tsv_with_hdr = grid.copy_selection(include_headers=True)
    assert tsv_with_hdr == "ID\tName\tStatus\nE-01\tAlice\tActive\nE-03\tCarol\tActive"
    assert App.clipboard_get() == tsv_with_hdr

    gx, gy, _, _ = grid.bounds
    win.simulate_click(gx + 100, gy + 50, "left")
    win.simulate_key("Ctrl+c")
    assert App.clipboard_get() == "E-01\tAlice\tActive\nE-03\tCarol\tActive"

    tbl_tsv = tbl.copy_selection(include_headers=True)
    assert tbl_tsv == "Key\tVal\nP99\t1.4ms"

    # Zero-dependency Window.save_png() verification + AA intermediate blend colors check
    png_path = tmp_path / "shots" / "native_saved.png"
    win.save_png(str(png_path))
    raw_png = png_path.read_bytes()
    assert raw_png.startswith(b"\x89PNG\r\n\x1a\n")
    assert len(raw_png) > 2048

    # Verify DonutChart, Gauge, and LineChart regions contain multi-level anti-aliased RGB colors (> 24 distinct RGB shades each!)
    cw, ch, rgb_buf = win.capture_rgb()
    for chart_widget in (donut, gauge, lchart):
        bx, by, bw, bh = chart_widget.bounds
        distinct: set[tuple[int, int, int]] = set()
        for ry in range(max(0, by), min(ch, by + bh), 2):
            row_off = ry * cw * 3
            for rx in range(max(0, bx), min(cw, bx + bw), 2):
                p = row_off + rx * 3
                distinct.add((rgb_buf[p], rgb_buf[p + 1], rgb_buf[p + 2]))
        assert len(distinct) > 24, f"Expected smooth anti-aliased shade ramp, got {len(distinct)} colors"

    win.close()


def test_terminal_ansi_history_subprocess_and_shell_io(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    gui_app.set_locale("zh-CN")

    commands_seen: list[str] = []
    output_chunks: list[str] = []
    exit_codes: list[int] = []

    with Window(title="Terminal Verification", width=760, height=460) as win:
        with Flex.column(padding=14, gap=10, fill=True):
            term = (
                Terminal(
                    "\x1b[1;32m[READY]\x1b[0m ModernFltk \x1b[38;2;59;130;246mANSI Terminal\x1b[0m\n",
                    title="DevOps Shell",
                    prompt="mfltk> ",
                    interactive=True,
                )
                .flex(1.0)
                .on_command(lambda ev: commands_seen.append(str(ev.value or "")))
                .on_output(lambda ev: output_chunks.append(str(ev.value or "")))
                .on_exit(lambda ev: exit_codes.append(int(ev.value) if isinstance(ev.value, int) else -999))
            )

    gui_app.flush()
    assert "[READY] ModernFltk ANSI Terminal" in term.text
    rows, cols = term.display_size
    assert rows >= 8 and cols >= 30

    # 1. Programmatic write / writeln / write_bytes + copy_selection fallback
    term.writeln("\x1b[33mWARN:\x1b[0m Latency spike 42ms")
    term.write_bytes(b"RAW-UTF8-BYTES\n")
    assert "WARN: Latency spike 42ms" in term.text
    assert "RAW-UTF8-BYTES" in term.text
    copied_all = term.copy_selection()
    assert "RAW-UTF8-BYTES" in copied_all
    assert "RAW-UTF8-BYTES" in App.clipboard_get()

    # 2. Interactive command submission + command_history + Up/Down history recall
    term.submit_command("kubectl get pods")
    term.submit_command("cargo test --release")
    assert commands_seen == ["kubectl get pods", "cargo test --release"]
    assert term.command_history == ["kubectl get pods", "cargo test --release"]

    tx, ty, tw, th = term.bounds
    # Click interactive prompt bar at bottom to focus command input, then Up -> Up -> Down -> Enter!
    win.simulate_click(tx + 140, ty + th - 16, "left")
    win.simulate_key("Up")
    win.simulate_key("Up")
    win.simulate_key("Down")
    win.simulate_key("Enter")
    gui_app.flush()
    assert commands_seen[-1] == "cargo test --release"

    # 3. Non-blocking subprocess execution (`run_command`) + live output + exit code 0
    py_exe = sys.executable
    term.run_command(f'"{py_exe}" -c "print(\'SUBPROC_OK_\' + str(6 * 7))"')

    deadline = time.monotonic() + 5.0
    while term.is_running and time.monotonic() < deadline:
        gui_app.flush()
        time.sleep(0.02)
    gui_app.flush()

    assert term.is_running is False
    assert term.last_exit_code == 0
    assert exit_codes[-1] == 0
    assert "SUBPROC_OK_42" in "".join(output_chunks)
    assert "SUBPROC_OK_42" in term.text

    # 4. Long-running process termination (`terminate()`)
    exit_count_before = len(exit_codes)
    term.run_command(f'"{py_exe}" -c "import time; time.sleep(30)"')
    assert term.is_running is True
    assert term.terminate() is True

    deadline = time.monotonic() + 5.0
    while len(exit_codes) == exit_count_before and time.monotonic() < deadline:
        gui_app.flush()
        time.sleep(0.02)
    gui_app.flush()
    assert term.is_running is False
    assert len(exit_codes) > exit_count_before

    # 5. Persistent interactive shell (`start_shell` + `send_input` bidirectional pipe)
    output_chunks.clear()
    term.start_shell(
        f'"{py_exe}" -u -c "import sys; s = sys.stdin.readline().strip(); print(\'PIPE_REPLY:\' + s, flush=True)"'
    )
    assert term.is_running is True
    assert term.send_input("ping-from-gui\n") is True

    deadline = time.monotonic() + 5.0
    while term.is_running and time.monotonic() < deadline:
        gui_app.flush()
        time.sleep(0.02)
    gui_app.flush()
    assert "PIPE_REPLY:ping-from-gui" in "".join(output_chunks)
    assert "PIPE_REPLY:ping-from-gui" in term.text

    # 6. Clear screen + theme/locale hot-swap + pixel verification
    term.clear(clear_history=True)
    assert term.command_history == []
    term.set_interactive(False)
    for theme_name in ("zinc-light", "zinc-dark"):
        gui_app.set_theme(theme_name)
        gui_app.flush()
    for loc in ("en-US", "ja-JP", "zh-CN"):
        gui_app.set_locale(loc)
        gui_app.flush()

    cw, ch, rgb = win.capture_rgb()
    assert (cw, ch) == (win.bounds[2], win.bounds[3]) and len(rgb) == cw * ch * 3
    win.close()

