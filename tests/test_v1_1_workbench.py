"""End-to-end GUI tests for v1.1 Phases K-O: Sidebar, Drawer, Breadcrumb, Pagination, TagInput,
Spinner, Skeleton, virtualized/editable DataGrid, CodeBlock, MarkdownView, and GlobalHotkey."""

from __future__ import annotations

import os
import sys
import pytest

from modernfltk import (
    App,
    Breadcrumb,
    CodeBlock,
    DataGrid,
    Drawer,
    Event,
    Flex,
    GlobalHotkey,
    MarkdownView,
    ModernFltkError,
    ModernFltkLayoutError,
    ModernFltkLifecycleError,
    Pagination,
    PrimaryButton,
    Select,
    Sidebar,
    Skeleton,
    Spacer,
    Spinner,
    TagInput,
    Text,
    TitleBar,
    Window,
)

HAS_DISPLAY = (
    sys.platform in ("win32", "darwin")
    or bool(os.environ.get("DISPLAY"))
    or bool(os.environ.get("WAYLAND_DISPLAY"))
)

gui_test = pytest.mark.skipif(
    not HAS_DISPLAY,
    reason="GUI display server unavailable; on headless Linux run with `xvfb-run -a pytest`.",
)


@pytest.mark.gui
@gui_test
def test_sidebar_collapse_rail_relayout_and_drawer_dual_layer_overlay(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    nav_events: list[str] = []
    toggle_events: list[bool] = []
    drawer_events: list[str] = []

    with Window(title="Workbench Shell Test", width=860, height=540, frameless=True) as win:
        with TitleBar(height=40):
            Text("Workbench")
            Spacer()

        with Drawer(
            title="Node Config",
            subtitle="prod-01",
            side="right",
            size=340,
            gap=10,
        ) as drawer:
            drawer.on_open(lambda _ev: drawer_events.append("open"))
            drawer.on_close(lambda _ev: drawer_events.append("close"))
            env_sel = Select(["dev", "staging", "prod"], value="dev")
            Spacer()
            save_btn = PrimaryButton("Save")

        with Flex.row(gap=0).flex(1):
            sb = (
                Sidebar(width=220, collapsed_width=56, collapsed=False, collapsible=True)
                .section("Core")
                .item("overview", "Overview", icon="activity", badge="Live")
                .item("servers", "Servers", icon="server", badge="12")
                .footer_item("settings", "Settings", icon="settings")
                .on_change(lambda ev: nav_events.append(str(ev.value)))
                .on_toggle(lambda ev: toggle_events.append(bool(ev.checked)))
            )
            with Flex.column(padding=16, gap=8).flex(1) as main_pane:
                Text("Main Workspace")

    assert sb.value == "overview"
    assert sb.item_count == 3
    assert sb.is_collapsed is False
    assert sb.bounds[2] == 220
    main_x_expanded = main_pane.bounds[0]
    main_w_expanded = main_pane.bounds[2]

    # 1. Click second nav item ("servers") inside Sidebar -> updates value & fires on_change!
    sx, sy, _, _ = sb.bounds
    assert win.simulate_click(sx + 80, sy + 42 + 6 + 26 + 36 + 3 + 18)
    assert sb.value == "servers"
    assert nav_events == ["servers"]

    # 2. Click Sidebar collapse button at top-right -> shrinks to 56px Icon Rail & widens main_pane by +164px!
    assert win.simulate_click(sx + 220 - 20, sy + 20)
    assert sb.is_collapsed is True
    assert toggle_events == [True]
    assert sb.bounds[2] == 56
    assert main_pane.bounds[0] == main_x_expanded - 164
    assert main_pane.bounds[2] == main_w_expanded + 164

    # 3. Open right Drawer -> docks below frameless TitleBar (y >= 41) & pushes save_btn via Spacer!
    drawer.open()
    assert drawer.is_open is True
    assert drawer_events == ["open"]
    dx, dy, dw, dh = drawer.bounds
    assert dw == 340
    assert dy >= 41
    assert save_btn.bounds[1] > dy + dh // 2

    # 4. CRITICAL DUAL-LAYER TEST: Click Select inside open Drawer -> opens dropdown popup,
    #    pick "prod" -> Select updates AND Drawer MUST REMAIN OPEN!
    sel_x, sel_y, sel_w, sel_h = env_sel.bounds
    assert win.simulate_click(sel_x + sel_w // 2, sel_y + sel_h // 2)
    assert win.is_overlay_open is True
    assert drawer.is_open is True
    # Click 3rd option ("prod") in the dropdown menu below env_sel
    assert win.simulate_click(sel_x + 40, sel_y + sel_h + 4 + 5 + 32 * 2 + 16)
    assert env_sel.value == "prod"
    assert drawer.is_open is True  # Drawer was NOT accidentally dismissed!

    # 5. Resize window width -> open Drawer stays docked flush to the new right edge!
    win.width(940)
    assert drawer.is_open is True
    assert drawer.bounds[0] + drawer.bounds[2] >= 939

    # 6. Click outside Drawer on left main canvas -> dismisses Drawer & fires on_close!
    assert win.simulate_click(80, 260)
    assert drawer.is_open is False
    assert drawer_events == ["open", "close"]

    win.force_close()


@pytest.mark.gui
@gui_test
def test_breadcrumb_pagination_taginput_spinner_and_skeleton(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    crumb_clicks: list[tuple[int | None, str]] = []
    page_changes: list[int] = []
    tag_changes: list[list[str]] = []

    with Window(title="Phase L Widgets", width=760, height=480) as win:
        with Flex.column(padding=16, gap=12):
            bc = Breadcrumb(["Console", "Cluster-East", "Node-07"]).on_click(
                lambda ev: crumb_clicks.append((ev.index, str(ev.value)))
            )
            pager = Pagination(total=1000, page_size=20, page=1).on_change(
                lambda ev: page_changes.append(int(ev.index or 0))
            )
            tags = TagInput(tags=["rust", "fltk"], placeholder="Add tag...", max_tags=5).on_change(
                lambda ev: tag_changes.append(list(ev.value) if isinstance(ev.value, list) else [])
            )
            spin = Spinner(size=24, label="Syncing...")
            skel = Skeleton(height=20, radius=6, animated=True)

    # 1. Breadcrumb: clicking first segment ("Console") fires index=0; clicking active leaf ("Node-07") does NOT fire!
    bx, by, _, bh = bc.bounds
    assert win.simulate_click(bx + 24, by + bh // 2)
    assert crumb_clicks == [(0, "Console")]
    win.simulate_click(bx + 210, by + bh // 2)
    assert crumb_clicks == [(0, "Console")]

    # 2. Pagination: 1000 / 20 = 50 pages! Verify keyboard Right & End navigation across ellipsis!
    assert pager.page_count == 50
    assert pager.page == 1
    px, py, _, ph = pager.bounds
    # Click slot #2 (page 2 button: after 32px Prev + 4px gap + 32px Page1 + 4px gap = +80px)
    assert win.simulate_click(px + 86, py + ph // 2)
    assert pager.page == 2
    assert page_changes[-1] == 2
    assert win.simulate_key("Right")
    assert pager.page == 3
    assert win.simulate_key("End")
    assert pager.page == 50

    # 3. TagInput: click to focus, type "py,ui" + Enter -> adds "py" and "ui", BackSpace pops "ui"!
    tx, ty, tw, th = tags.bounds
    assert win.simulate_click(tx + tw - 20, ty + th // 2)
    for ch in ("p", "y", ",", "u", "i"):
        assert win.simulate_key(ch)
    assert win.simulate_key("Enter")
    assert tags.tags == ["rust", "fltk", "py", "ui"]
    assert tag_changes[-1] == ["rust", "fltk", "py", "ui"]

    assert win.simulate_key("BackSpace")
    assert tags.tags == ["rust", "fltk", "py"]

    # 4. Spinner & Skeleton offscreen render + state toggle + hide suspension safety
    assert spin.is_spinning is True
    assert skel.is_animated is True
    w_cap, h_cap, rgb = win.capture_rgb()
    assert len(rgb) == w_cap * h_cap * 3
    spin.set_spinning(False)
    skel.set_animated(False)
    assert spin.is_spinning is False
    assert skel.is_animated is False

    win.force_close()


@pytest.mark.gui
@gui_test
def test_datagrid_100k_virtual_rows_and_inline_cell_editing(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    edits: list[list[str]] = []

    with Window(title="DataGrid Test", width=720, height=420) as win:
        with Flex.column(padding=12, gap=8):
            grid = (
                DataGrid(
                    headers=["Key", "Value", "Env"],
                    rows=[
                        ["timeout_ms", "3000", "prod"],
                        ["workers", "8", "dev"],
                        ["batch_size", "64", "staging"],
                    ],
                    editable_columns=[1, 2],
                    sortable=True,
                )
                .column_editors({2: ["dev", "staging", "prod"]})
                .on_cell_edit(
                    lambda ev: edits.append(list(ev.value) if isinstance(ev.value, list) else [])
                )
                .flex(1)
            )

    assert grid.row_count == 3

    # 1. Double-click editable text cell (row=0, col=1) -> opens single floating editor, type "5000" + Enter!
    gx, gy, gw, _ = grid.bounds
    col_w = (gw - 14) // 3
    # Header is 36px, row 0 center is gy + 36 + 17 = gy + 53, col 1 center is gx + col_w + col_w // 2
    assert win.simulate_double_click(gx + col_w + col_w // 2, gy + 53)
    assert grid.is_editing is True
    for k in ("5", "0", "0", "0"):
        assert win.simulate_key(k)
    assert win.simulate_key("Enter")
    assert grid.is_editing is False
    assert grid.get_cell(0, 1) == "5000"
    assert edits[-1] == ["0", "1", "3000", "5000"]

    # 2. Programmatic edit_cell + scroll wheel MUST auto-commit & hide floating editor (anti-drift guard)!
    assert grid.edit_cell(1, 1) is True
    assert grid.is_editing is True
    assert win.simulate_key("1")
    assert win.simulate_key("6")
    win.simulate_scroll(gx + 100, gy + 100, 3)
    assert grid.is_editing is False
    assert grid.get_cell(1, 1) == "16"

    # 3. 100,000-row virtual data source: verify only visible viewport cells invoke provider!
    provider_calls = 0

    def virtual_provider(r: int, c: int) -> str:
        nonlocal provider_calls
        provider_calls += 1
        return f"R{r}_C{c}"

    grid.set_virtual_source(100_000, virtual_provider)
    assert grid.row_count == 100_000
    _, _, _ = win.capture_rgb()
    # Rendering one 420px-tall frame of 100,000 rows only touches visible ~10-12 rows (< 120 cell calls)!
    assert 0 < provider_calls < 200
    assert grid.get_cell(99_999, 2) == "R99999_C2"

    win.force_close()


@pytest.mark.gui
@gui_test
def test_codeblock_syntax_cjk_copy_markdownview_and_global_hotkey(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")

    sample_py = "# 中文注释 UTF-8 对齐校验\ndef calc(x: int) -> int:\n    return x * 42\n"
    sample_md = (
        "# Release v1.1\n\n"
        "Supports **Sidebar**, `Drawer`, and `DataGrid`.\n\n"
        "- Zero `unsafe` code\n"
        "- Multi-monitor DPI safe\n\n"
        "> Quoted architecture note\n\n"
        "```json\n{\"ok\": true, \"count\": 77}\n```\n"
    )

    with Window(title="Code & Markdown Test", width=720, height=520) as win:
        with Flex.column(padding=12, gap=10):
            cb = CodeBlock(code=sample_py, language="python", line_numbers=True).height(180)
            md = MarkdownView(markdown=sample_md, scrollable=True).flex(1)

    assert cb.language == "python"
    assert cb.line_count == 3
    cb.append_line("print(calc(2))")
    assert cb.line_count == 4

    # Click CodeBlock top-right "Copy" button -> copies code to clipboard!
    cx, cy, cw, _ = cb.bounds
    assert win.simulate_click(cx + cw - 40, cy + 15)
    assert "def calc(x: int)" in App.clipboard_get()

    # MarkdownView parsed all 6 blocks (H1, Paragraph, 2 ListItems, Quote, CodeFence) & renders cleanly
    assert md.block_count == 6
    md.append_markdown("## Appendix\n1. Step one")
    assert md.block_count == 8
    w_cap, h_cap, rgb = win.capture_rgb()
    assert len(rgb) == w_cap * h_cap * 3

    # Theme switch to light updates CodeBlock StyleTableEntry & MarkdownView without error
    gui_app.set_theme("zinc-light")
    _, _, rgb_light = win.capture_rgb()
    assert rgb_light != rgb
    gui_app.set_theme("zinc-dark")

    # GlobalHotkey validation & trigger lifecycle
    with pytest.raises(ModernFltkError):
        GlobalHotkey("NotAValidKeyCombo+++", lambda _ev: None)

    triggered: list[str] = []
    try:
        hk = GlobalHotkey("Ctrl+Alt+Shift+F11", lambda ev: triggered.append(str(ev.value)))
    except ModernFltkError:
        hk = None

    if hk is not None:
        assert hk.is_registered is True
        assert hk.simulate_trigger() is True
        assert triggered == ["Ctrl+Alt+Shift+F11"]
        hk.unregister()
        assert hk.is_registered is False
        with pytest.raises(ModernFltkLifecycleError):
            hk.simulate_trigger()

    with pytest.raises(ModernFltkLayoutError):
        Drawer(side="diagonal")

    win.force_close()
