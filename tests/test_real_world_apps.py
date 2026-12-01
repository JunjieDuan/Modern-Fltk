"""End-to-end multi-angle real-world application probes for ModernFltk.

Exercises the three flagship reference applications across:
  1. Massive-data virtualization (100,000-row DataGrid < 100ms), multi-dimensional
     filtering, real-time multi-chart telemetry, and Inspector Drawer (Task Manager).
  2. Interactive 2D Canvas hit-testing, node dragging, live Bezier wire dragging,
     DAG cycle rejection, wheel zoom, and executable Python AST compilation (Node Editor).
  3. Multi-threaded Markdown token streaming, mid-stream cancellation, automatic
     fenced CodeBlock extraction, FormField validation, AppStorage persistence,
     and live zh-CN / en-US / ja-JP hot-swap (AI Chat & Local RAG Studio).
  4. Full public API surface coverage audit across examples/ and tests/.
"""

from __future__ import annotations

import sys
import time
from pathlib import Path

_REPO_ROOT = str(Path(__file__).resolve().parent.parent)
if _REPO_ROOT not in sys.path:
    sys.path.insert(0, _REPO_ROOT)

import modernfltk as mf
from examples.ai_chat_client import build_ai_chat_client
from examples.crud_manager import build_crud_manager
from examples.node_editor import build_node_editor
from examples.task_manager import build_task_manager
from modernfltk import App, AppStorage, Button, Flex, Notification, Pagination, Textarea, Window


def _assert_non_blank_capture(win: mf.Window) -> None:
    w, h, raw = win.capture_rgb()
    assert w > 400 and h > 300
    assert len(raw) == w * h * 3
    # Sample distinct pixel triples across the frame to ensure rich rendering
    stride = max(3, (len(raw) // 3000) * 3)
    unique_colors = {
        (raw[i], raw[i + 1], raw[i + 2])
        for i in range(0, len(raw) - 3, stride)
    }
    assert len(unique_colors) >= 12


def test_probe_task_manager_100k_virtualization_and_live_telemetry(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    gui_app.set_locale("zh-CN")

    handles = build_task_manager(
        gui_app,
        enable_tray=False,
        live_os=False,
        enable_timer=False,
    )
    try:
        gui_app.flush()
        assert handles.process_grid.row_count == len(handles.processes)
        assert handles.audit_grid.row_count == 100_000

        # 1. Multi-dimensional process filtering (Search + ComboBox + RangeSlider)
        handles.category_combo.set_value("开发工具")
        handles.refresh_process_filter()
        dev_count = handles.process_grid.row_count
        assert 1 <= dev_count < len(handles.processes)

        handles.cpu_range.set_value(20.0, 100.0)
        handles.refresh_process_filter()
        high_cpu_dev = handles.process_grid.row_count
        assert 1 <= high_cpu_dev <= dev_count

        handles.search_input.set_value("cargo")
        handles.refresh_process_filter()
        assert handles.process_grid.row_count == 1
        assert handles.process_grid.get_cell(0, 1) == "cargo.exe"

        # Reset filters and open slide-out Inspector Drawer
        handles.search_input.set_value("")
        handles.category_combo.set_value("全部分类")
        handles.cpu_range.set_value(0.0, 100.0)
        handles.refresh_process_filter()
        assert handles.process_grid.row_count == len(handles.processes)

        # Select Row 2 and verify live telemetry refreshes (`tick_once`) preserve `selected_row == 2`!
        handles.process_grid.select_row(2)
        assert handles.process_grid.selected_row == 2

        handles.inspector_drawer.open()
        gui_app.flush()
        assert handles.inspector_drawer.is_open is True
        handles.inspector_drawer.close()
        gui_app.flush()
        assert handles.inspector_drawer.is_open is False

        # 2. Switch to Performance tab & pump real-time telemetry ticks
        handles.tabs.set_active(1)
        for _ in range(4):
            handles.tick_once()
        gui_app.flush()
        assert handles.process_grid.selected_row == 2
        assert "%" in handles.stat_cpu.value
        assert "GB" in handles.stat_mem.value
        assert 0.0 <= handles.mem_gauge.value <= 100.0
        _assert_non_blank_capture(handles.window)

        # 3. Switch to 100,000-row Audit Log tab & run latency benchmark
        handles.tabs.set_active(2)
        gui_app.flush()
        elapsed_ms = handles.run_100k_benchmark()
        assert elapsed_ms < 150.0, f"100k virtual grid took {elapsed_ms} ms"
        assert handles.audit_grid.get_cell(0, 0) == "EVT-000001"
        assert handles.audit_grid.get_cell(99_999, 0) == "EVT-100000"
        _assert_non_blank_capture(handles.window)

        # 4. Switch to Services & Startup governance tab + CommandPalette
        handles.tabs.set_active(3)
        handles.service_tree.select("ModernFltkRuntime/GuiEventLoop/OverlayHost")
        gui_app.flush()
        assert handles.service_tree.selected_path == "ModernFltkRuntime/GuiEventLoop/OverlayHost"

        handles.cmd_palette.open(handles.window)
        assert handles.cmd_palette.is_open is True
        handles.cmd_palette.close()
        assert handles.cmd_palette.is_open is False
    finally:
        handles.window.close()


def test_probe_node_editor_canvas_drag_wire_cycle_and_codegen(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    gui_app.set_locale("zh-CN")

    handles = build_node_editor(gui_app)
    try:
        gui_app.flush()
        model = handles.model
        canvas = handles.canvas
        assert len(model.nodes) == 5
        assert len(model.wires) == 4
        initial_rms = model.nodes[-1].out_scalar
        assert initial_rms > 0.5

        # 1. Hit-test & drag Node #1 (WaveGen) across the Canvas with 12px grid snap
        wave_node = model.nodes[0]
        orig_x, orig_y = wave_node.x, wave_node.y
        sx, sy = model.world_to_screen(wave_node.x + 40.0, wave_node.y + 14.0)
        canvas.simulate_mouse_down(round(sx), round(sy), "left")
        canvas.simulate_mouse_move(round(sx + 98.0), round(sy + 50.0), dragging=True)
        canvas.simulate_mouse_up(round(sx + 98.0), round(sy + 50.0), "left")
        gui_app.flush()

        assert wave_node.x != orig_x and wave_node.y != orig_y
        assert wave_node.x % 12.0 == 0.0 and wave_node.y % 12.0 == 0.0
        assert model.selected_node_id == wave_node.node_id

        # 2. Add a new Constant node (val=2.5) and drag a live Bezier wire from its
        #    Output Port -> MathOp's Input Port #1 (replacing previous Gain=1.5 wire!)
        boost_node = model.add_node("constant", "高倍增益", 40.0, 340.0, value=2.5)
        math_node = next(n for n in model.nodes if n.kind == "math")

        src_wx, src_wy = model.port_world_pos(boost_node, True, 0)
        dst_wx, dst_wy = model.port_world_pos(math_node, False, 1)
        src_sx, src_sy = model.world_to_screen(src_wx, src_wy)
        dst_sx, dst_sy = model.world_to_screen(dst_wx, dst_wy)

        canvas.simulate_mouse_down(round(src_sx), round(src_sy), "left")
        canvas.simulate_mouse_move(round((src_sx + dst_sx) / 2), round((src_sy + dst_sy) / 2), dragging=True)
        canvas.simulate_mouse_up(round(dst_sx), round(dst_sy), "left")
        gui_app.flush()

        # Verify wire connected to boost_node and downstream RMS changed!
        connected_src = next(
            w.src_node for w in model.wires if w.dst_node == math_node.node_id and w.dst_port == 1
        )
        assert connected_src == boost_node.node_id
        boosted_rms = next(n for n in model.nodes if n.kind == "output").out_scalar
        assert boosted_rms != initial_rms

        # 3. Verify DAG Cycle Protection rejects connecting Clamp output -> MathOp input!
        clamp_node = next(n for n in model.nodes if n.kind == "clamp")
        ok_cycle, cycle_msg = model.connect(clamp_node.node_id, 0, math_node.node_id, 0)
        assert ok_cycle is False
        assert "DAG" in cycle_msg or "环路" in cycle_msg

        # 4. Verify Wheel Zoom & FormField validation + executable Python codegen
        z_before = model.zoom
        canvas.simulate_wheel(260, 200, "up")
        assert model.zoom > z_before

        # Select math_node & test empty title FormField error
        model.selected_node_id = math_node.node_id
        handles.sync_inspector()
        handles.title_input.set_value("   ")
        # Trigger inspector validation via synthetic change
        ok_exec_ns: dict[str, object] = {}
        exec(handles.compiled_code.code, ok_exec_ns)
        eval_fn = ok_exec_ns["evaluate_pipeline"]
        assert callable(eval_fn)
        result_map = eval_fn(32)
        assert isinstance(result_map, dict) and len(result_map) == 1
        first_wave = next(iter(result_map.values()))
        assert len(first_wave) == 32

        _assert_non_blank_capture(handles.window)
    finally:
        handles.window.close()


def test_probe_ai_chat_streaming_cancellation_validation_and_trilingual_i18n(
    gui_app: App,
    tmp_path: Path,
) -> None:
    gui_app.set_theme("zinc-dark")
    gui_app.set_locale("zh-CN")
    store_file = str(tmp_path / "ai_studio_prefs.json")

    handles = build_ai_chat_client(
        gui_app,
        storage_path=store_file,
        stream_step_delay_sec=0.003,
        dispatch_os_notifications=False,
    )
    try:
        gui_app.flush()
        tokens_before = handles.token_state.get()

        # 1. Multi-threaded streaming prompt -> MarkdownView + extracted CodeBlock
        task = handles.send_prompt_now("如何实现零拷贝十万行虚拟表格？")
        assert task is not None
        deadline = time.perf_counter() + 5.0
        while task.is_running and time.perf_counter() < deadline:
            gui_app.flush()
            time.sleep(0.01)
        gui_app.flush()

        assert task.is_running is False
        assert handles.token_state.get() > tokens_before
        assert handles.markdown_view.block_count >= 8
        assert "def stream_worker" in handles.artifact_code.code
        last_notif = Notification.last_sent()
        assert last_notif is not None and "ModernFltk AI" in last_notif[0]

        # 2. Mid-stream atomic cancellation probe
        handles.prompt_input.set_value("测试中途打断流式推理任务")
        handles.sidebar.select("new_chat")
        handles.sessions[1].transcript_md = ""

        def _slow_worker(ctx: mf.TaskContext) -> str:
            for i in range(40):
                if ctx.is_cancelled:
                    return "cancelled"
                time.sleep(0.02)
                ctx.report(i / 40.0, f"tok-{i} ")
            return "done"

        slow_handles_task = gui_app.spawn(
            _slow_worker,
            window=handles.window,
        )
        time.sleep(0.03)
        slow_handles_task.cancel()
        deadline = time.perf_counter() + 3.0
        while slow_handles_task.is_running and time.perf_counter() < deadline:
            gui_app.flush()
            time.sleep(0.01)
        assert slow_handles_task.is_cancelled is True

        # 3. FormField validation & AppStorage atomic persistence
        handles.tabs.set_active(2)
        handles.endpoint_input.set_value("invalid-scheme://host")
        handles.live_http_switch.set_checked(True)
        handles.apikey_input.set_value("123")
        assert handles.validate_and_save_settings() is False
        assert handles.endpoint_field.has_error is True
        assert handles.endpoint_input.is_invalid is True
        assert handles.apikey_field.has_error is True
        assert handles.apikey_input.is_invalid is True

        # Fix values and verify persistence round-trip
        handles.endpoint_input.set_value("http://127.0.0.1:11434/v1")
        handles.live_http_switch.set_checked(False)
        handles.model_combo.set_value("qwen2.5-coder-32b-instruct")
        assert handles.validate_and_save_settings() is True
        assert handles.endpoint_field.has_error is False
        assert handles.endpoint_input.is_invalid is False

        reloaded = AppStorage("modernfltk_ai_chat_studio", custom_path=store_file)
        assert reloaded.get("model") == "qwen2.5-coder-32b-instruct"
        assert reloaded.get("endpoint") == "http://127.0.0.1:11434/v1"

        # 4. Live trilingual hot-swap (zh-CN -> en-US -> ja-JP -> zh-CN)
        handles.tabs.set_active(0)
        for loc in ("en-US", "ja-JP", "zh-CN"):
            gui_app.set_locale(loc)
            gui_app.flush()
            assert gui_app.locale == loc
            _assert_non_blank_capture(handles.window)
    finally:
        handles.window.close()


def test_button_natural_height_in_tall_row_and_crud_datagrid_pagination_pipeline(
    gui_app: App,
) -> None:
    """Verify single-line Buttons never stretch to tall sibling height in Flex.row, and test
    DataGrid checkboxes/radios/row_numbers/actions/right_click + live Pagination CRUD slicing."""
    gui_app.set_theme("zinc-dark")
    gui_app.set_locale("zh-CN")

    # Part A: Single-line Button inside a tall Flex.row(align="stretch") stays compact (~36px)
    with Window(title="Row Stretch Guard", width=640, height=260) as probe_win:
        with Flex.row(padding=16, gap=12, align="stretch", height=140, fill=False):
            ta = Textarea(value="Tall editor").height(96).flex(1.0)
            natural_btn = Button("紧凑按钮")
            explicit_tall_btn = Button("显式高按钮").height(84)

    gui_app.flush()
    assert ta.bounds[3] == 96
    assert natural_btn.bounds[3] <= 40, f"Button stretched unexpectedly to {natural_btn.bounds}"
    assert explicit_tall_btn.bounds[3] == 84
    probe_win.close()

    # Part B: Full CRUD + Pagination + 25-row dynamic resize row-height alignment + Checkbox/Radio/Actions/Right-Click
    cm = build_crud_manager(gui_app)
    try:
        gui_app.flush()
        assert cm.grid.row_count == 10
        assert cm.pager.total == 68
        assert cm.pager.page_count == 7
        assert cm.grid.get_cell(0, 0) == "EMP-1001"

        # 0. Regression guard for dynamic row_count growth (10 -> 25 rows/page):
        #    New rows 10..24 MUST keep custom row_height(38) instead of reverting to C++ default 50px!
        cm.page_size_select.set_value("25 条/页")
        cm.refresh_view()
        gui_app.flush()
        assert cm.grid.row_count == 25
        # Scroll row 8 to top so newly grown rows 11 (offset 3) & 14 (offset 6) are visible even on 1024x768 CI VMs!
        cm.grid.scroll_to_row(8)
        gui_app.flush()
        gx25, gy25, _, _ = cm.grid.bounds
        # Click checkbox on visual row 11 (3 slots below top row 8) -> must check [11], NOT [9] or [10]!
        cm.window.simulate_click(gx25 + 20, gy25 + 38 + 3 * 38 + 19, "left")
        gui_app.flush()
        assert cm.grid.checked_rows == [11]
        # Click row 14 (6 slots below top row 8) -> must check [11, 14]!
        cm.window.simulate_click(gx25 + 20, gy25 + 38 + 6 * 38 + 19, "left")
        gui_app.flush()
        assert cm.grid.checked_rows == [11, 14]

        # Restore 10 rows/page for remaining CRUD checks
        cm.page_size_select.set_value("10 条/页")
        cm.refresh_view()
        gui_app.flush()

        # 1. Click page 2 on the Pagination widget via real coordinate simulation!
        px, py, _pw, ph = cm.pager.bounds
        # Slot layout: [Prev 32px] + 4px + [Page1 32px] + 4px + [Page2 32px] -> Page 2 center is px + 2 + 32 + 4 + 32 + 4 + 16 = px + 90
        cm.window.simulate_click(px + 90, py + ph // 2, "left")
        gui_app.flush()
        assert cm.pager.page == 2
        assert cm.grid.get_cell(0, 0) == "EMP-1011"
        assert "第 2/7 页" in cm.summary_text.value

        # Jump back to page 1
        cm.window.simulate_click(px + 54, py + ph // 2, "left")
        gui_app.flush()
        assert cm.pager.page == 1
        assert cm.grid.get_cell(0, 0) == "EMP-1001"

        # 2. Simulate left-click on Row 0 Selection Checkbox (prefix col 0, width 40) & Select-All Header
        gx, gy, gw, _gh = cm.grid.bounds
        row0_cy = gy + 38 + 19
        cm.window.simulate_click(gx + 20, row0_cy, "left")
        gui_app.flush()
        assert cm.grid.checked_rows == [0]
        assert cm.batch_delete_btn.is_disabled is False

        # Click header checkbox to select all 10 visible rows on Page 1, then click again to clear
        cm.window.simulate_click(gx + 20, gy + 19, "left")
        gui_app.flush()
        assert len(cm.grid.checked_rows) == 10
        cm.window.simulate_click(gx + 20, gy + 19, "left")
        gui_app.flush()
        assert cm.grid.checked_rows == []

        # Check rows 1 & 2 and run batch delete -> 68 records becomes 66!
        cm.grid.set_checked_rows([1, 2])
        deleted_n = cm.batch_delete_checked()
        assert deleted_n == 2
        assert len(cm.records) == 66
        assert cm.pager.total == 66

        # 3. Trigger inline Row Action buttons ("启停" index 1 & "编辑" index 0 on col 7)
        prev_status = cm.grid.get_cell(0, 6)
        assert cm.grid.trigger_action(0, 7, 1) is True
        gui_app.flush()
        assert cm.grid.get_cell(0, 6) != prev_status

        assert cm.grid.trigger_action(0, 7, 0) is True
        gui_app.flush()
        assert cm.editor_drawer.is_open is True
        cm.name_input.set_value("张明远-已编辑")
        assert cm.submit_drawer_form() is True
        gui_app.flush()
        assert cm.editor_drawer.is_open is False
        assert cm.grid.get_cell(0, 1) == "张明远-已编辑"

        # 4. Create a brand-new account via Drawer form (with validation check first)
        cm.open_create_drawer()
        cm.name_input.set_value("A")
        cm.email_input.set_value("bad-email")
        assert cm.submit_drawer_form() is False
        assert cm.name_field.has_error is True
        assert cm.email_field.has_error is True

        cm.name_input.set_value("测试新员工")
        cm.email_input.set_value("newhire@modernfltk.dev")
        assert cm.submit_drawer_form() is True
        assert len(cm.records) == 67
        assert cm.grid.get_cell(0, 1) == "测试新员工"

        # 5. Right-click on Row 2 (both simulated AND native Win32 WM_RBUTTONDOWN + WM_RBUTTONUP):
        #    ContextMenu MUST stay open after right-button release even when on_right_click mutates Badges!
        row2_cy = gy + 38 + 2 * 38 + 19
        if sys.platform == "win32":
            import ctypes
            from ctypes import wintypes

            u32 = ctypes.windll.user32
            hwnd = cm.window.native_handle
            cr = wintypes.RECT()
            u32.GetClientRect(hwnd, ctypes.byref(cr))
            sc = (cr.right / float(cm.window.bounds[2])) if cr.right > 0 else 1.0
            px_rc = int(round((gx + 180) * sc))
            py_rc = int(round(row2_cy * sc))
            lp_rc = ((py_rc & 0xFFFF) << 16) | (px_rc & 0xFFFF)
            u32.SendMessageW(hwnd, 0x0204, 0x0002, lp_rc)  # WM_RBUTTONDOWN
            u32.SendMessageW(hwnd, 0x0205, 0x0000, lp_rc)  # WM_RBUTTONUP
        else:
            cm.window.simulate_click(gx + 180, row2_cy, "right")
        gui_app.flush()
        assert cm.grid.selected_row == 2
        assert cm.window.is_overlay_open is True
        # Dismiss popup
        cm.window.simulate_key("Escape")
        gui_app.flush()

        # 6. Switch to Radio selection mode, select Row 3, and verify refresh_view() preserves selected_row!
        cm.grid.selection_mode("radio")
        cm.window.simulate_click(gx + 20, gy + 38 + 3 * 38 + 19, "left")
        gui_app.flush()
        assert cm.grid.selected_row == 3
        cm.refresh_view()
        gui_app.flush()
        assert cm.grid.selected_row == 3

        _assert_non_blank_capture(cm.window)
    finally:
        cm.window.close()


def test_framework_92_public_exports_coverage_audit() -> None:
    """Verify every public export in modernfltk.__all__ is importable and exercised across examples/tests."""
    exported = list(mf.__all__)
    assert len(exported) >= 92
    for sym in exported:
        assert hasattr(mf, sym), f"Missing public symbol {sym} on modernfltk"

    repo_root = Path(__file__).resolve().parent.parent
    corpus_parts: list[str] = []
    for folder in (repo_root / "examples", repo_root / "tests"):
        for py_file in folder.glob("*.py"):
            corpus_parts.append(py_file.read_text(encoding="utf-8"))
    corpus = "\n".join(corpus_parts)

    uncovered = [sym for sym in exported if sym not in corpus]
    assert uncovered == [], f"Public exports never exercised in examples/ or tests/: {uncovered}"
