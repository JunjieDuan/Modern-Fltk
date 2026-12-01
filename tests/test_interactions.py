"""End-to-end OS/Window interaction simulation & pixel regression test suite (Phases E-H)."""

from __future__ import annotations

import os
import subprocess
import sys
import pytest

from modernfltk import (
    Accordion,
    App,
    Button,
    Calendar,
    Canvas,
    Card,
    Checkbox,
    Collapsible,
    ColorPicker,
    ContextMenu,
    DatePicker,
    DrawContext,
    Event,
    Flex,
    Input,
    ModernFltkError,
    ModernFltkLifecycleError,
    Popover,
    PrimaryButton,
    Scroll,
    Select,
    SplitPane,
    Tab,
    Table,
    Tabs,
    Text,
    Textarea,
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


def _center_of(bounds: tuple[int, int, int, int]) -> tuple[int, int]:
    x, y, w, h = bounds
    return x + w // 2, y + h // 2


def _pixel_at(rgb: bytes, img_w: int, x: int, y: int) -> tuple[int, int, int]:
    idx = (y * img_w + x) * 3
    return rgb[idx], rgb[idx + 1], rgb[idx + 2]


def _slice_rect_bytes(
    rgb: bytes, img_w: int, rx: int, ry: int, rw: int, rh: int
) -> bytes:
    rows: list[bytes] = []
    for y in range(ry, ry + rh):
        start = (y * img_w + rx) * 3
        end = start + rw * 3
        rows.append(rgb[start:end])
    return b"".join(rows)


# ---------------------------------------------------------------------------
# Phase E: Typography, CJK + Monospace & Invalid Font Rollback
# ---------------------------------------------------------------------------


@pytest.mark.gui
def test_invalid_font_on_app_init_rolls_back_cleanly() -> None:
    code = """
import sys
from modernfltk import App, ModernFltkError
try:
    App(theme="zinc-dark", font="__NoSuchFontFamily_999__")
except ModernFltkError:
    app = App(theme="zinc-dark")
    assert app.theme_name == "zinc-dark"
    sys.exit(0)
sys.exit(1)
"""
    proc = subprocess.run(
        [sys.executable, "-c", code], capture_output=True, text=True, check=False, timeout=30
    )
    assert proc.returncode == 0, f"stderr: {proc.stderr}"


@pytest.mark.gui
@gui_test
def test_typography_cjk_monospace_and_font_apis(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    fonts = App.available_fonts()
    assert isinstance(fonts, list)
    assert len(fonts) > 0
    assert isinstance(gui_app.font_family, str) and len(gui_app.font_family) > 0
    assert isinstance(gui_app.mono_font_family, str) and len(gui_app.mono_font_family) > 0

    with pytest.raises(ModernFltkError, match="not available"):
        gui_app.set_font(family="__NonExistentFontXYZ__")

    with pytest.raises(ModernFltkError, match="does not exist"):
        App.load_font("__missing_font_file__.ttf")

    with Window(title="Typography Test", width=480, height=300) as win:
        with Flex.column(padding=16, gap=10):
            cjk = Text("现代桌面框架 ModernFltk 中英文混排测试").size(18).weight("bold")
            mono_txt = Text("0xDEADBEEF | cargo test --release", mono=True).size(13)
            inp = Input(value="fn main() {}", mono=True)
            area = Textarea(value="SELECT * FROM nodes;\n-- UTF-8 中文注释", mono=True)

    assert cjk.value == "现代桌面框架 ModernFltk 中英文混排测试"
    assert mono_txt.mono(False) is mono_txt
    assert mono_txt.mono(True) is mono_txt
    assert inp.mono(True) is inp
    assert area.mono(True) is area
    cw, ch, data = win.capture_rgb()
    assert (cw, ch) == (480, 300)
    assert len(data) == 480 * 300 * 3
    win.force_close()


# ---------------------------------------------------------------------------
# Phase F: Custom Rounded Select / ContextMenu Overlays & Click-Outside Guard
# ---------------------------------------------------------------------------


@pytest.mark.gui
@gui_test
def test_select_overlay_click_keyboard_and_click_outside_guard(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    select_events: list[str] = []
    bg_clicks: list[int] = []

    with Window(title="Overlay Select Test", width=480, height=320) as win:
        with Flex.row(padding=20, gap=24, align="start"):
            sel = (
                Select(["Alpha", "Beta", "Gamma", "Delta"], value="Alpha")
                .width(200)
                .on_change(lambda ev: select_events.append(str(ev.value)))
            )
            bg_btn = PrimaryButton("Background Action").width(180).on_click(
                lambda _ev: bg_clicks.append(1)
            )

    _, _, closed_rgb = win.capture_rgb()
    assert not win.is_overlay_open

    # 1. Click Select trigger -> custom rounded overlay opens and changes rendered frame.
    sx, sy = _center_of(sel.bounds)
    assert win.simulate_click(sx, sy)
    assert win.is_overlay_open
    _, _, open_rgb = win.capture_rgb()
    assert open_rgb != closed_rgb

    # 2. Click second item ("Beta") inside dropdown (y = sel_bottom + 4 + 5 + 32 + 16).
    sel_x, sel_y, sel_w, sel_h = sel.bounds
    beta_x = sel_x + sel_w // 2
    beta_y = sel_y + sel_h + 4 + 5 + 32 + 16
    assert win.simulate_click(beta_x, beta_y)
    assert not win.is_overlay_open
    assert sel.value == "Beta"
    assert select_events == ["Beta"]

    # 3. Re-open Select and click directly on Background Button outside popup:
    #    must dismiss overlay WITHOUT firing bg_btn!
    assert win.simulate_click(sx, sy)
    assert win.is_overlay_open
    bx, by = _center_of(bg_btn.bounds)
    assert win.simulate_click(bx, by)
    assert not win.is_overlay_open
    assert bg_clicks == []

    # 4. Re-open Select and navigate with Down + Enter keys, then Escape dismissal.
    assert win.simulate_click(sx, sy)
    assert win.is_overlay_open
    assert win.simulate_key("Down")
    assert win.simulate_key("Enter")
    assert not win.is_overlay_open
    assert sel.value == "Gamma"
    assert select_events == ["Beta", "Gamma"]

    assert win.simulate_click(sx, sy)
    assert win.is_overlay_open
    assert win.simulate_key("Escape")
    assert not win.is_overlay_open

    win.force_close()


@pytest.mark.gui
@gui_test
def test_context_menu_icons_disabled_items_and_right_click(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    triggered: list[str] = []

    ctx = (
        ContextMenu()
        .add("Copy Path", lambda ev: triggered.append(str(ev.value)), shortcut="Ctrl+C", icon="copy")
        .add("Locked Action", lambda ev: triggered.append(str(ev.value)), icon="lock", disabled=True)
        .add_separator()
        .add("Delete", lambda ev: triggered.append(str(ev.value)), icon="trash")
    )

    with Window(title="ContextMenu Test", width=420, height=280) as win:
        with Flex.column(padding=24, gap=12):
            target = Button("Right-Click Me", variant="secondary").width(180).context_menu(ctx)

    tx, ty = _center_of(target.bounds)
    assert win.simulate_click(tx, ty, button="right")
    assert win.is_overlay_open

    # Click disabled 2nd item ("Locked Action"): menu stays open and callback does NOT fire!
    disabled_y = ty + 5 + 32 + 16
    assert win.simulate_click(tx + 40, disabled_y)
    assert win.is_overlay_open
    assert triggered == []

    # Click enabled 1st item ("Copy Path"): fires callback and closes menu!
    copy_y = ty + 5 + 16
    assert win.simulate_click(tx + 40, copy_y)
    assert not win.is_overlay_open
    assert triggered == ["Copy Path"]

    win.force_close()


# ---------------------------------------------------------------------------
# Phase F + H: Scroll Viewport Clipping & Multi-Step Resize Zero-Drift
# ---------------------------------------------------------------------------


@pytest.mark.gui
@gui_test
def test_scroll_wheel_never_pollutes_tabs_header_pixels(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")

    with Window(title="Scroll Clipping Test", width=520, height=340) as win:
        with Flex.column(padding=16, gap=10):
            tabs = Tabs(active=0)
            with tabs:
                with Tab("Overview", gap=8):
                    sc = Scroll(padding=8, gap=10)
                    with sc:
                        cards = []
                        for i in range(12):
                            with Card(gap=6) as c:
                                Text(f"Section Card #{i}").weight("bold")
                                Text("Scrollable card body text line.").muted()
                            cards.append(c)
                with Tab("Metrics"):
                    Text("Metrics page")

    tx, ty, tw, _ = tabs.bounds
    w0, _, rgb_before = win.capture_rgb()
    header_before = _slice_rect_bytes(rgb_before, w0, tx, ty, tw, 38)
    first_card_y0 = cards[0].bounds[1]

    sc_cx, sc_cy = _center_of(sc.bounds)
    assert win.simulate_scroll(sc_cx, sc_cy, dy=4)
    assert cards[0].bounds[1] < first_card_y0

    w1, _, rgb_after = win.capture_rgb()
    header_after = _slice_rect_bytes(rgb_after, w1, tx, ty, tw, 38)
    assert header_before == header_after

    win.force_close()


@pytest.mark.gui
@gui_test
def test_split_pane_drag_and_table_header_click_sort(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    ratios: list[float] = []
    double_clicked: list[int] = []

    with Window(title="Split & Table Interaction", width=680, height=400) as win:
        with SplitPane(direction="horizontal", ratio=0.35) as split:
            split.on_change(lambda ev: ratios.append(float(ev.value)))  # type: ignore[arg-type]
            with Card(fill=True) as left_pane:
                Text("Left Explorer")
            with Card(fill=True) as right_pane:
                tbl = (
                    Table(
                        columns=["Service", "Latency"],
                        rows=[["worker", "42"], ["api", "9"], ["auth", "18"]],
                        sortable=True,
                    )
                    .on_double_click(lambda ev: double_clicked.append(ev.index or -1))
                )

    left_w0 = left_pane.bounds[2]
    dx, dy, dw, dh = split.divider_bounds
    div_cx, div_cy = dx + dw // 2, dy + dh // 2
    assert win.simulate_drag(div_cx, div_cy, div_cx + 100, div_cy, steps=6)
    assert left_pane.bounds[2] > left_w0 + 60
    assert right_pane.bounds[2] > 100
    assert len(ratios) >= 1 and ratios[-1] > 0.42

    # Click Latency column header (column #1) -> ascending ("9", "18", "42"), click again -> descending ("42", ...)
    tx, ty, tw, _ = tbl.bounds
    col1_x = tx + (tw * 3) // 4
    hdr_y = ty + 18
    assert win.simulate_click(col1_x, hdr_y)
    tbl.select_row(0)
    assert tbl.selected_data == ["api", "9"]

    assert win.simulate_click(col1_x, hdr_y)
    tbl.select_row(0)
    assert tbl.selected_data == ["worker", "42"]

    # Double-click row #1 -> fires on_double_click with index 1
    row1_y = ty + 36 + 34 + 16
    assert win.simulate_double_click(tx + 40, row1_y)
    assert double_clicked == [1]

    win.force_close()


# ---------------------------------------------------------------------------
# Phase G: Accordion/Collapsible, Popover, DatePicker, ColorPicker & Canvas
# ---------------------------------------------------------------------------


@pytest.mark.gui
@gui_test
def test_accordion_and_collapsible_mutual_exclusion_and_relayout(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    toggled: list[bool] = []

    with Window(title="Accordion Test", width=500, height=400) as win:
        with Flex.column(padding=16, gap=12):
            with Accordion(multiple=False, gap=8):
                with Collapsible("Section A", open=True, icon="globe") as sec_a:
                    Input(value="Alpha setting")
                with Collapsible("Section B", open=False, icon="lock") as sec_b:
                    sec_b.on_change(lambda ev: toggled.append(bool(ev.checked)))
                    Input(value="Beta setting")
                    Checkbox("Strict mode", checked=True)
            footer = PrimaryButton("Save")

    assert sec_a.is_open is True
    assert sec_b.is_open is False
    footer_y0 = footer.bounds[1]

    # Click Section B header (top 40px of sec_b) -> opens B, auto-collapses A!
    bx, by, bw, _ = sec_b.bounds
    assert win.simulate_click(bx + bw // 2, by + 20)
    assert sec_b.is_open is True
    assert sec_a.is_open is False
    assert toggled == [True]
    # Because Section B has 2 child controls vs Section A's 1, footer moves downward dynamically!
    assert footer.bounds[1] > footer_y0

    win.force_close()


@pytest.mark.gui
@gui_test
def test_popover_open_inner_widget_click_and_outside_dismiss(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")

    with Window(title="Popover Test", width=480, height=340) as win:
        with Popover(width=240, padding=14, gap=8) as pop:
            Text("Filter Popover").weight("bold")
            chk = Checkbox("Only Critical", checked=False)
            done_btn = PrimaryButton("Done").on_click(lambda _e: pop.close())

        with Flex.column(padding=20, gap=12):
            open_btn = Button("Open Filters", variant="outline", icon="filter")
            open_btn.on_click(lambda _e: pop.toggle_at(open_btn))

    assert not pop.is_open
    ox, oy = _center_of(open_btn.bounds)
    assert win.simulate_click(ox, oy)
    assert pop.is_open and win.is_overlay_open

    # Click Checkbox inside Popover -> toggles checked while keeping Popover open!
    cx, cy = _center_of(chk.bounds)
    assert win.simulate_click(cx, cy)
    assert chk.checked is True
    assert pop.is_open

    # Click Done button inside Popover -> closes Popover!
    dx, dy = _center_of(done_btn.bounds)
    assert win.simulate_click(dx, dy)
    assert not pop.is_open and not win.is_overlay_open

    win.force_close()


@pytest.mark.gui
@gui_test
def test_calendar_datepicker_and_colorpicker_interactions(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    picked_dates: list[str] = []
    picked_colors: list[str] = []

    with Window(title="Pickers Test", width=560, height=420) as win:
        with Flex.column(padding=20, gap=14):
            # Leap-year validation check
            with pytest.raises(ModernFltkError, match="Invalid day"):
                Calendar(value="2025-02-29")
            leap_cal = Calendar(value="2024-02-29")
            assert leap_cal.value == "2024-02-29"
            leap_cal.visible(False)

            dp = DatePicker(
                value="2026-11-27", min_date="2026-01-01", max_date="2026-12-31"
            ).on_change(lambda ev: picked_dates.append(str(ev.value)))

            cp = ColorPicker(value="#3B82F6").on_change(
                lambda ev: picked_colors.append(str(ev.value))
            )

    # 1. Open DatePicker and click a day cell in November 2026 (2026-11-01 is Sunday = col 6, row 0;
    #    row 1 col 2 = Wednesday 2026-11-04).
    dpx, dpy, dpw, dph = dp.bounds
    assert win.simulate_click(dpx + dpw // 2, dpy + dph // 2)
    assert win.is_overlay_open

    cal_px = max(6, dpx)
    cal_py = dpy + dph + 4
    grid_x = cal_px + 10
    grid_y = cal_py + 10 + 34 + 24
    cell_w = (258 - 20) // 7
    cell_h = (256 - 20 - 34 - 24) // 6
    assert win.simulate_click(grid_x + 2 * cell_w + cell_w // 2, grid_y + 1 * cell_h + cell_h // 2)
    assert not win.is_overlay_open
    assert dp.value == "2026-11-04"
    assert picked_dates == ["2026-11-04"]

    # 2. Open ColorPicker and click first preset swatch (#EF4444)
    cpx, cpy, cpw, cph = cp.bounds
    assert win.simulate_click(cpx + cpw // 2, cpy + cph // 2)
    assert win.is_overlay_open
    pop_x = max(6, cpx)
    pop_y = cpy + cph + 4
    swatch0_x = pop_x + 12 + 10
    swatch0_y = pop_y + 12 + 34 + 10
    assert win.simulate_click(swatch0_x, swatch0_y)
    assert cp.value == "#EF4444"
    assert picked_colors == ["#EF4444"]

    # Dismiss ColorPicker with Escape
    assert win.simulate_key("Escape")
    assert not win.is_overlay_open
    win.force_close()


@pytest.mark.gui
@gui_test
def test_canvas_2d_drawing_pixel_sampling_and_draw_context_safety(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    leaked_contexts: list[DrawContext] = []
    canvas_clicks: list[tuple[int | None, int | None]] = []

    def paint_scene(ctx: DrawContext) -> None:
        leaked_contexts.append(ctx)
        ctx.clear("#18181B")
        ctx.push_clip(10, 10, 120, 80)
        ctx.rect(0, 0, 200, 200, fill="#EF4444")
        ctx.pop_clip()
        ctx.circle(180, 50, 20, fill="#10B981")

    with Window(title="Canvas Pixel Test", width=360, height=240) as win:
        with Flex.column(padding=20, gap=8):
            cv = (
                Canvas(width=260, height=120, border=False)
                .on_draw(paint_scene)
                .on_click(lambda ev: canvas_clicks.append((ev.mouse_x, ev.mouse_y)))
            )

    img_w, _, rgb = win.capture_rgb()
    cx, cy, _, _ = cv.bounds

    # Inside clipped red rect (cx + 40, cy + 40) -> exact #EF4444 = (239, 68, 68)
    assert _pixel_at(rgb, img_w, cx + 40, cy + 40) == (239, 68, 68)
    # Outside clip at (cx + 5, cy + 5) -> background #18181B = (24, 24, 27)
    assert _pixel_at(rgb, img_w, cx + 5, cy + 5) == (24, 24, 27)
    # Inside green circle center (cx + 180, cy + 50) -> exact #10B981 = (16, 185, 129)
    assert _pixel_at(rgb, img_w, cx + 180, cy + 50) == (16, 185, 129)

    # Using leaked DrawContext outside on_draw MUST raise ModernFltkLifecycleError!
    assert len(leaked_contexts) >= 1
    with pytest.raises(ModernFltkLifecycleError, match="only valid during an active"):
        leaked_contexts[-1].clear("#000000")

    # Clicking inside Canvas reports Canvas-local mouse coordinates!
    assert win.simulate_click(cx + 35, cy + 45)
    assert canvas_clicks == [(35, 45)]

    # Multi-step asymmetric resize zero-drift pixel check on Canvas window
    w_init, h_init, baseline = win.capture_rgb()
    for tw, th in [(440, 300), (310, 210), (520, 380), (w_init, h_init)]:
        win.width(tw).height(th)
    _, _, restored = win.capture_rgb()
    assert restored == baseline

    win.force_close()


@pytest.mark.gui
@gui_test
def test_partial_damage_drag_selection_preserves_siblings_and_unselected_rows(
    gui_app: App,
) -> None:
    """Verifies real OS partial FL_DAMAGE_CHILD drag-selection inside Card + Table + ListView + Input
    never wipes out sibling labels, table headers, unselected rows, or unselected text."""
    from modernfltk import Card, Input, ListView

    gui_app.set_theme("zinc-dark")
    with Window(title="Partial Damage Drag Guard", width=640, height=480) as win:
        with Card(padding=16, gap=10):
            hdr_lbl = Text("Sibling Header Must Remain Visible").size(15).weight("bold")
            inp = Input(value="UnselectedPrefix DragSelectedMiddle Suffix")
            tbl = Table(
                ["Col A", "Col B"],
                [["Row0_A", "Row0_B"], ["Row1_A", "Row1_B"], ["Row2_A", "Row2_B"]],
                multi_select=True,
            ).height(140)
            lv = ListView(["Alpha", "Beta", "Gamma"]).height(110)

    if sys.platform == "win32":
        import ctypes
        from ctypes import wintypes

        u32 = ctypes.windll.user32
        gdi = ctypes.windll.gdi32
        hwnd = win.native_handle
        cr = wintypes.RECT()
        u32.GetClientRect(hwnd, ctypes.byref(cr))
        pw, ph = int(cr.right), int(cr.bottom)
        sc = pw / 640.0

        def _make_lp(lx: int, ly: int) -> int:
            px, py = int(lx * sc), int(ly * sc)
            return ((py & 0xFFFF) << 16) | (px & 0xFFFF)

        def _bright_pixels_in(lx: int, ly: int, lw: int, lh: int) -> int:
            hdc_scr = u32.GetDC(0)
            hdc_mem = gdi.CreateCompatibleDC(hdc_scr)
            hbmp = gdi.CreateCompatibleBitmap(hdc_scr, pw, ph)
            gdi.SelectObject(hdc_mem, hbmp)
            u32.PrintWindow(hwnd, hdc_mem, 2)
            cnt = 0
            for yy in range(int((ly + 3) * sc), int((ly + lh - 3) * sc), 2):
                for xx in range(int((lx + 4) * sc), int((lx + min(lw - 4, 180)) * sc), 2):
                    px = gdi.GetPixel(hdc_mem, xx, yy)
                    if max(px & 0xFF, (px >> 8) & 0xFF, (px >> 16) & 0xFF) > 110:
                        cnt += 1
            gdi.DeleteObject(hbmp)
            gdi.DeleteDC(hdc_mem)
            u32.ReleaseDC(0, hdc_scr)
            return cnt

        done = False

        def _verify_live_drag() -> None:
            nonlocal done
            hx, hy, hw, hh = hdr_lbl.bounds
            tx, ty, tw, _ = tbl.bounds
            ix, iy, _, ih = inp.bounds
            lx, ly, _, _ = lv.bounds

            base_hdr = _bright_pixels_in(hx, hy, hw, hh)
            base_row2 = _bright_pixels_in(tx, ty + 36 + 68, tw, 34)
            base_inp_left = _bright_pixels_in(ix + 4, iy + 4, 70, ih - 8)
            assert base_hdr > 50 and base_row2 > 20 and base_inp_left > 15

            # Drag across Table Row 0 -> Row 1 (triggers partial FL_DAMAGE_CHILD!)
            u32.SendMessageW(hwnd, 0x0201, 1, _make_lp(tx + 50, ty + 48))
            u32.SendMessageW(hwnd, 0x0200, 1, _make_lp(tx + 50, ty + 84))
            gui_app.flush()
            u32.UpdateWindow(hwnd)
            assert _bright_pixels_in(hx, hy, hw, hh) == base_hdr
            assert _bright_pixels_in(tx, ty + 36 + 68, tw, 34) >= base_row2
            u32.SendMessageW(hwnd, 0x0202, 0, _make_lp(tx + 50, ty + 84))

            # Drag across ListView Item 0 -> Item 1
            u32.SendMessageW(hwnd, 0x0201, 1, _make_lp(lx + 40, ly + 16))
            u32.SendMessageW(hwnd, 0x0200, 1, _make_lp(lx + 40, ly + 50))
            gui_app.flush()
            u32.UpdateWindow(hwnd)
            assert _bright_pixels_in(hx, hy, hw, hh) == base_hdr
            u32.SendMessageW(hwnd, 0x0202, 0, _make_lp(lx + 40, ly + 50))

            # Drag across middle of Input text -> unselected prefix must remain 100% intact!
            u32.SendMessageW(hwnd, 0x0201, 1, _make_lp(ix + 140, iy + ih // 2))
            u32.SendMessageW(hwnd, 0x0200, 1, _make_lp(ix + 230, iy + ih // 2))
            gui_app.flush()
            u32.UpdateWindow(hwnd)
            assert _bright_pixels_in(ix + 4, iy + 4, 70, ih - 8) == base_inp_left
            u32.SendMessageW(hwnd, 0x0202, 0, _make_lp(ix + 230, iy + ih // 2))

            done = True
            win.force_close()

        gui_app.after(40, _verify_live_drag)
        gui_app.run(allow_restart=True)
        assert done is True
    else:
        win.force_close()


def test_tabs_and_splitpane_inside_scrolled_viewport_never_desync_coordinates(
    gui_app: App,
) -> None:
    """Regression test: scrolling a parent `Scroll` natively shifts child `Group`s via
    `Fl_Scroll::scroll_to` without invoking `layout_in_rect`. Clicking a `Tab` or dragging
    a `SplitPane` divider after scrolling down or back up must always anchor to live
    `outer_group` coordinates (zero empty gap and zero header overlap).
    """
    with Window(title="Scroll + Tabs Sync", width=860, height=500) as win:
        with Scroll(padding=20, gap=16, fill=True) as sc:
            Text("Top Spacer").height(320)
            tabs = Tabs(fill=False, height=260)
            with tabs:
                with Tab("Services"):
                    tbl = Table(["Service", "Status"], [["auth", "Healthy"], ["ledger", "Healthy"]]).height(190)
                with Tab("Split"):
                    with SplitPane(direction="horizontal", ratio=0.4, fill=False, height=180) as sp:
                        left_txt = Text("Left Pane")
                        right_txt = Text("Right Pane")

    gui_app.flush()
    expected_dy = tbl.bounds[1] - tabs.bounds[1]
    assert expected_dy == 58  # 36px DEFAULT_TAB_BAR_HEIGHT + 10px DEFAULT_TAB_BAR_GAP + 12px Tab padding

    # 1. Scroll down via simulated wheel AND click Tab 0 -> Tab 1 -> Tab 0
    win.simulate_scroll(400, 250, 3)
    gui_app.flush()
    _, ty, _, _ = tabs.bounds
    assert ty < 356  # Confirm Scroll actually shifted Tabs upward!

    t0x, t0y, t0w, t0h = tabs.tab_bounds(0)
    t1x, t1y, t1w, t1h = tabs.tab_bounds(1)
    win.simulate_click(t0x + t0w // 2, t0y + t0h // 2)  # Click already-active Tab 0
    assert tbl.bounds[1] - tabs.bounds[1] == expected_dy

    win.simulate_click(t1x + t1w // 2, t1y + t1h // 2)  # Switch to Tab 1 ("Split")
    assert sp.bounds[1] - tabs.bounds[1] == expected_dy
    dx, dy, dw, dh = sp.divider_bounds
    win.simulate_drag(dx + dw // 2, dy + dh // 2, dx + 80, dy + dh // 2, steps=4)
    assert left_txt.bounds[1] == sp.bounds[1]
    assert right_txt.bounds[1] == sp.bounds[1]

    win.simulate_click(t0x + t0w // 2, t0y + t0h // 2)  # Back to Tab 0
    assert tbl.bounds[1] - tabs.bounds[1] == expected_dy

    # 2. Trigger full relayout while scrolled down, then scroll back UP to 0 and click Tab 0!
    gui_app.set_theme("zinc-light")
    gui_app.set_theme("zinc-dark")
    sc.scroll_to(0, 0)
    gui_app.flush()

    t0x_top, t0y_top, t0w_top, t0h_top = tabs.tab_bounds(0)
    win.simulate_click(t0x_top + t0w_top // 2, t0y_top + t0h_top // 2)
    assert tbl.bounds[1] - tabs.bounds[1] == expected_dy

    win.force_close()


def test_smooth_capsules_padding_window_corner_radius_and_file_folder_pickers(
    gui_app: App,
) -> None:
    from modernfltk import (
        FilePicker,
        FolderPicker,
        ProgressBar,
        SecondaryButton,
        SegmentedControl,
        Switch,
    )

    gui_app.set_theme("zinc-light")
    gui_app.set_locale("zh-CN")

    file_events: list[str] = []
    folder_events: list[str] = []

    with Window(title="Geometry & Pickers", width=760, height=480, frameless=True) as win:
        with Flex.column(padding=16, gap=12, fill=True):
            with Flex.row(gap=10, align="center", fill=False):
                compact_btn = PrimaryButton("保存").padding((4, 8)).radius(14)
                wide_btn = SecondaryButton("保存").padding((10, 28)).radius(4)
                seg = SegmentedControl(["日", "周", "月"], value="日").padding(8).radius(10)

            sw = Switch("启用自动备份", checked=True)
            pb = ProgressBar(value=45.0).width(220).height(12)

            fp = (
                FilePicker(
                    value="C:/projects/modernfltk/config/production-settings.toml",
                    filter="*.toml",
                )
                .radius(8)
                .on_change(lambda ev: file_events.append(str(ev.value or "")))
            )
            dp = (
                FolderPicker(value="D:/workspace/logs")
                .on_change(lambda ev: folder_events.append(str(ev.value or "")))
            )

            tabs = Tabs(fill=False, height=130).tab_padding(10).tab_height(32).gap(6).radius(8)
            with tabs:
                with Tab("短标签").padding(8).gap(6):
                    Text("Compact Tab Content")
                with Tab("另一个标签"):
                    Text("Second Tab")

    gui_app.flush()

    # 1. Frameless window default corner_radius == 8, 0 when maximized, customizable via .corner_radius()
    assert win.corner_radius_value == 8
    win.corner_radius(12)
    assert win.corner_radius_value == 12
    win.maximize()
    assert win.corner_radius_value == 0
    win.restore()
    assert win.corner_radius_value == 12

    # 2. Button padding & Compact Tabs auto-sizing verification
    assert wide_btn.bounds[2] > compact_btn.bounds[2] + 30
    assert wide_btn.bounds[3] > compact_btn.bounds[3] + 8
    t0_bounds = tabs.tab_bounds(0)
    t1_bounds = tabs.tab_bounds(1)
    assert t0_bounds[2] + t1_bounds[2] < tabs.bounds[2] // 2  # Compact <TabsList> instead of 100% stretch!
    tabs.full_width(True)
    assert tabs.tab_bounds(0)[2] + tabs.tab_bounds(1)[2] >= tabs.bounds[2] - 12

    # 3. FilePicker & FolderPicker clear button click + BackSpace clear + i18n hot-swap
    assert fp.value.endswith("production-settings.toml")
    fpx, fpy, fpw, fph = fp.bounds
    # Click the 'x' clear icon just left of the integrated "浏览..." button
    # Browse button for "浏览..." is ~56px wide at right; clear icon is 20px wide 6px left of Browse
    for probe_dx in range(62, 110, 8):
        win.simulate_click(fpx + fpw - probe_dx, fpy + fph // 2)
        if fp.value == "":
            break
    assert fp.value == ""
    assert file_events == [""]

    # Keyboard BackSpace clears FolderPicker when focused
    dpx, dpy, _, dph = dp.bounds
    win.simulate_click(dpx + 20, dpy + dph // 2)
    win.simulate_key("BackSpace")
    assert dp.value == ""
    assert folder_events == [""]

    # Live locale switch updates default FilePicker/FolderPicker placeholders & Browse button
    _, _, rgb_zh = win.capture_rgb()
    gui_app.set_locale("ja-JP")
    gui_app.flush()
    _, _, rgb_ja = win.capture_rgb()
    assert rgb_zh != rgb_ja

    # Verify Switch & ProgressBar render with 0 errors
    sw.radius(6)
    pb.radius(3)
    gui_app.set_locale("en-US")
    gui_app.set_theme("zinc-dark")
    win.force_close()



