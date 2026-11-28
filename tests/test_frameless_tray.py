"""End-to-end tests for Phase J: Frameless Window, composable TitleBar, 8-way resize grips, and SystemTray."""

from __future__ import annotations

import os
import sys
import pytest

from modernfltk import (
    App,
    Flex,
    Icon,
    ModernFltkError,
    ModernFltkLayoutError,
    ModernFltkLifecycleError,
    PrimaryButton,
    SegmentedControl,
    Spacer,
    SystemTray,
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
def test_frameless_default_titlebar_drag_maximize_and_close_veto(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    close_attempts: list[int] = []

    def veto_close(_ev: object) -> bool:
        close_attempts.append(1)
        return False

    with Window(
        title="Frameless Default Demo",
        width=520,
        height=340,
        resizable=True,
        frameless=True,
    ) as win:
        win.icon("activity")
        win.on_close(veto_close)
        with Flex.column(padding=20, gap=12):
            body_lbl = Text("Frameless Window Body")

    assert win.is_frameless is True
    assert win.is_shown is True
    assert win.is_maximized is False
    # Body content sits below the 38px default title bar + 1px top border
    assert body_lbl.bounds[1] >= 39

    x0, y0, w0, h0 = win.bounds

    # 1. Drag built-in frameless title bar by (+90, +45)
    assert win.simulate_drag(140, 18, 230, 63, steps=5)
    x1, y1, w1, h1 = win.bounds
    assert (x1, y1) == (x0 + 90, y0 + 45)
    assert (w1, h1) == (w0, h0)

    # 2. Click Maximize button on right cluster (slot #1 at w - 66) -> maximizes, click again -> restores!
    assert win.simulate_click(w1 - 66, 18)
    assert win.is_maximized is True
    mx_w = win.bounds[2]
    assert win.simulate_click(mx_w - 66, 18)
    assert win.is_maximized is False
    assert win.bounds == (x1, y1, w1, h1)

    # 3. Double-click title bar toggles maximize / restore
    assert win.simulate_double_click(160, 18)
    assert win.is_maximized is True
    win.restore()
    assert win.is_maximized is False

    # 4. Click Close button (slot #2 at w - 22) -> invokes on_close veto without destroying window!
    assert win.simulate_click(w1 - 22, 18)
    assert close_attempts == [1]
    assert not win.is_closed

    win.force_close()


@pytest.mark.gui
@gui_test
def test_composable_titlebar_embedded_widgets_and_8way_resize_grips(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    switched: list[str] = []

    with Window(title="Studio Shell", width=640, height=400, resizable=True) as win:
        win.min_size(420, 260)
        with TitleBar(height=42, gap=8) as tb:
            Icon("activity", size=18, color="primary")
            Text("Studio").weight("bold")
            Spacer()
            seg = SegmentedControl(["Code", "Graph", "Logs"], value="Code").on_change(
                lambda ev: switched.append(str(ev.value))
            )
            Spacer()
        with Flex.column(padding=16, gap=8):
            # Creating TitleBar inside a nested Flex must fail cleanly
            with pytest.raises(ModernFltkLayoutError, match="directly inside"):
                TitleBar(height=36)
            PrimaryButton("Action")

    # Adding a TitleBar automatically promoted the Window to frameless!
    assert win.is_frameless is True
    assert tb.bounds == (1, 1, 638, 42)

    # 1. Clicking embedded SegmentedControl inside TitleBar switches segment WITHOUT moving window!
    wx0, wy0, ww0, wh0 = win.bounds
    sx, sy, sw, sh = seg.bounds
    assert win.simulate_click(sx + (sw * 5) // 6, sy + sh // 2)
    assert seg.value == "Logs"
    assert switched == ["Logs"]
    assert win.bounds == (wx0, wy0, ww0, wh0)

    # 2. Dragging right-edge 5px resize grip (x = ww0 - 2, y = 200) by +80px widens window!
    assert win.simulate_drag(ww0 - 2, 200, ww0 + 78, 200, steps=4)
    assert win.bounds[2] == ww0 + 80
    assert win.bounds[0] == wx0

    # 3. Dragging left-edge 5px resize grip inward past min_size (420) clamps cleanly and anchors right edge!
    cur_x, _, cur_w, _ = win.bounds
    right_edge_before = cur_x + cur_w
    assert win.simulate_drag(2, 200, 600, 200, steps=5)
    nx, _, nw, _ = win.bounds
    assert nw == 420
    assert nx + nw == right_edge_before

    win.force_close()


@pytest.mark.gui
@gui_test
def test_system_tray_lifecycle_menu_callbacks_and_background_loop(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    events_seen: list[tuple[str, str | None, bool | None]] = []

    with Window(title="Tray Host", width=360, height=220, frameless=True) as win:
        with Flex.column(padding=16):
            Text("Background Tray Agent")

    def handle_tray_click(ev: object) -> None:
        from modernfltk import Event as Ev

        assert isinstance(ev, Ev)
        events_seen.append((ev.event_type, None, None))
        win.show()

    tray = (
        SystemTray(icon="activity", tooltip="ModernFltk Agent")
        .on_click(handle_tray_click)
        .add("Open Dashboard", lambda ev: events_seen.append((ev.event_type, str(ev.value), None)))
        .add_check(
            "Live Stream",
            True,
            lambda ev: events_seen.append((ev.event_type, str(ev.value), ev.checked)),
        )
        .add_separator()
        .add("Quit", lambda _ev: gui_app.quit())
    )

    # Hide window to tray -> window is hidden, tray stays alive!
    win.hide()
    assert win.is_shown is False
    assert tray.is_destroyed is False

    # Simulate clicking tray icon -> restores window visibility!
    assert tray.simulate_click()
    assert win.is_shown is True
    assert events_seen[-1] == ("click", None, None)

    # Simulate clicking action & check menu items
    assert tray.simulate_menu("Open Dashboard")
    assert events_seen[-1] == ("menu", "Open Dashboard", None)

    assert tray.simulate_menu("Live Stream")
    assert events_seen[-1] == ("menu", "Live Stream", False)

    tray.set_tooltip("Updated Agent Tooltip").set_icon("zap")

    # Verify background resident loop stays alive when window is hidden and exits cleanly on destroy/quit!
    win.hide()
    ran_background_timer = False

    def finish_background() -> None:
        nonlocal ran_background_timer
        ran_background_timer = True
        tray.destroy()

    gui_app.after(35, finish_background)
    gui_app.run(allow_restart=True)
    assert ran_background_timer is True
    assert tray.is_destroyed is True

    with pytest.raises(ModernFltkLifecycleError, match="destroyed"):
        tray.set_tooltip("After destroy")

    win.force_close()


@pytest.mark.gui
@gui_test
def test_frameless_maximized_tearoff_and_multimonitor_dpi_drag(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    unique_title = "ModernFltk_MultiMonitor_DPI_Probe_9481"

    with Window(
        title=unique_title,
        width=520,
        height=340,
        resizable=True,
        frameless=True,
    ) as win:
        with TitleBar(height=40, gap=8):
            Icon("activity", size=18, color="primary")
            Text("Multi-Monitor DPI Probe").weight("bold")
            Spacer()
        with Flex.column(padding=16, gap=8):
            Text("Verifies mixed-DPI cross-monitor drag stability.")

    _, _, orig_w, orig_h = win.bounds
    assert (orig_w, orig_h) == (520, 340)

    # 1. Maximize, then drag TitleBar >= 6px -> smoothly tears off back to (520, 340)!
    win.maximize()
    assert win.is_maximized is True
    assert win.simulate_drag(260, 18, 300, 58, steps=6)
    assert win.is_maximized is False
    assert win.bounds[2:] == (520, 340)

    # 2. On Windows, sweep real OS WM_LBUTTONDOWN / WM_MOUSEMOVE / WM_LBUTTONUP back and forth
    #    across all connected physical monitors (including mixed 100% / 125% / 150% DPI & negative X)
    #    without moving the user's real cursor!
    if sys.platform == "win32":
        import ctypes
        from ctypes import wintypes

        user32 = ctypes.windll.user32
        shcore = ctypes.windll.shcore

        hwnd: int = int(user32.FindWindowW(None, unique_title))
        assert hwnd != 0

        monitors: list[tuple[int, int, int, int, float]] = []
        MonitorEnumProc = ctypes.WINFUNCTYPE(
            wintypes.BOOL,
            wintypes.HMONITOR,
            wintypes.HDC,
            ctypes.POINTER(wintypes.RECT),
            wintypes.LPARAM,
        )

        def _enum_cb(
            hmon: int,
            _hdc: int,
            lprect: ctypes.c_void_p,
            _lparam: int,
        ) -> int:
            rect_ptr = ctypes.cast(lprect, ctypes.POINTER(wintypes.RECT))
            r = rect_ptr.contents
            dpi_x = wintypes.UINT(96)
            dpi_y = wintypes.UINT(96)
            shcore.GetDpiForMonitor(hmon, 0, ctypes.byref(dpi_x), ctypes.byref(dpi_y))
            monitors.append(
                (int(r.left), int(r.top), int(r.right), int(r.bottom), float(dpi_x.value) / 96.0)
            )
            return 1

        user32.EnumDisplayMonitors(None, None, MonitorEnumProc(_enum_cb), 0)
        monitors.sort(key=lambda m: m[0])

        def _make_lparam(cx: int, cy: int) -> int:
            return ((cy & 0xFFFF) << 16) | (cx & 0xFFFF)

        def _screen_to_client(sx: int, sy: int) -> tuple[int, int]:
            pt = wintypes.POINT(sx, sy)
            user32.ScreenToClient(hwnd, ctypes.byref(pt))
            return int(pt.x), int(pt.y)

        def _window_phys_rect() -> tuple[int, int, int, int]:
            rc = wintypes.RECT()
            user32.GetClientRect(hwnd, ctypes.byref(rc))
            tl = wintypes.POINT(0, 0)
            user32.ClientToScreen(hwnd, ctypes.byref(tl))
            return int(tl.x), int(tl.y), int(rc.right), int(rc.bottom)

        WM_LBUTTONDOWN = 0x0201
        WM_LBUTTONUP = 0x0202
        WM_MOUSEMOVE = 0x0200
        MK_LBUTTON = 0x0001

        if len(monitors) >= 1:
            # Test both right-heavy (0.62, clear of right-side buttons) and left-heavy (0.16)
            # off-center titlebar grabs across all monitors!
            for grab_frac in (0.62, 0.16):
                wx, wy, ww, _ = _window_phys_rect()
                start_sx = wx + int(ww * grab_frac)
                start_sy = wy + 18
                cx0, cy0 = _screen_to_client(start_sx, start_sy)
                user32.SendMessageW(hwnd, WM_LBUTTONDOWN, MK_LBUTTON, _make_lparam(cx0, cy0))

                # Build back-and-forth sweep waypoints across every monitor center & seam!
                waypoints: list[tuple[int, int]] = []
                for ml, mt, mr, mb, _sc in monitors:
                    waypoints.append(((ml + mr) // 2, mt + min(260, max(80, (mb - mt) // 3))))
                for ml, mt, mr, mb, _sc in reversed(monitors):
                    waypoints.append(((ml + mr) // 2, mt + min(260, max(80, (mb - mt) // 3))))

                cur_sx, cur_sy = start_sx, start_sy
                for target_sx, target_sy in waypoints:
                    steps = 24
                    prev_center_x: float | None = None
                    dir_sign = 1 if target_sx >= cur_sx else -1
                    for step in range(1, steps + 1):
                        sx = cur_sx + ((target_sx - cur_sx) * step) // steps
                        sy = cur_sy + ((target_sy - cur_sy) * step) // steps
                        mcx, mcy = _screen_to_client(sx, sy)
                        user32.SendMessageW(hwnd, WM_MOUSEMOVE, MK_LBUTTON, _make_lparam(mcx, mcy))

                        # Logical size MUST remain rock-solid at (520, 340) on every single step!
                        assert win.bounds[2:] == (520, 340)

                        # Window must stay attached to cursor and NEVER violently ping-pong backward!
                        pwx, _, pww, _ = _window_phys_rect()
                        assert pwx - 16 <= sx <= pwx + pww + 16
                        center_x = pwx + 0.5 * pww
                        if prev_center_x is not None and abs(target_sx - cur_sx) > 40:
                            if dir_sign > 0:
                                assert center_x >= prev_center_x - 4.0
                            else:
                                assert center_x <= prev_center_x + 4.0
                        prev_center_x = center_x
                    cur_sx, cur_sy = target_sx, target_sy

                    # Verify physical HWND client width matches target monitor DPI scale!
                    _, _, final_pw, final_ph = _window_phys_rect()
                    for ml, mt, mr, mb, sc in monitors:
                        pwx, pwy, pww, pwh = _window_phys_rect()
                        pcx = pwx + pww // 2
                        pcy = pwy + pwh // 2
                        if ml <= pcx < mr and mt <= pcy < mb:
                            assert abs(final_pw - round(520 * sc)) <= 2
                            assert abs(final_ph - round(340 * sc)) <= 2
                            break

                ucx, ucy = _screen_to_client(cur_sx, cur_sy)
                user32.SendMessageW(hwnd, WM_LBUTTONUP, 0, _make_lparam(ucx, ucy))
                assert win.bounds[2:] == (520, 340)

    win.force_close()


@pytest.mark.gui
@gui_test
def test_window_close_policies_tray_reopen_and_quit_coordination(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark").quit_on_last_window_closed(False)
    assert gui_app.quits_on_last_window_closed is False

    with pytest.raises(ModernFltkError, match="close_policy"):
        Window(title="Bad Policy", close_policy="invalid")

    with Window(
        title="Resident Main Window",
        width=500,
        height=320,
        frameless=True,
    ) as main_win:
        with TitleBar(height=38):
            Text("Resident App")
            Spacer()
        with Flex.column(padding=16, gap=8):
            status_lbl = Text("Alive in background")

    assert main_win.close_policy_value == "auto"
    assert main_win.skips_taskbar is False

    if sys.platform == "win32":
        import ctypes
        from ctypes import wintypes

        u32 = ctypes.windll.user32
        hwnd = main_win.native_handle
        ex_style = u32.GetWindowLongW(hwnd, -20) & 0xFFFFFFFF
        win_style = u32.GetWindowLongW(hwnd, -16) & 0xFFFFFFFF
        # Frameless top-level Window must clear WS_EX_TOOLWINDOW (0x80) and set WS_EX_APPWINDOW (0x40000)
        # + WS_MINIMIZEBOX | WS_SYSMENU so it appears in Windows Taskbar & Alt+Tab with 0px border inflation!
        assert (ex_style & 0x00000080) == 0
        assert (ex_style & 0x00040000) != 0
        assert (win_style & 0x00020000) != 0
        wr, cr = wintypes.RECT(), wintypes.RECT()
        u32.GetWindowRect(hwnd, ctypes.byref(wr))
        u32.GetClientRect(hwnd, ctypes.byref(cr))
        assert (wr.right - wr.left, wr.bottom - wr.top) == (cr.right, cr.bottom)

        # Toggling skip_taskbar(True) switches to WS_EX_TOOLWINDOW, and skip_taskbar(False) restores WS_EX_APPWINDOW!
        main_win.skip_taskbar(True)
        assert main_win.skips_taskbar is True
        ex_skip = u32.GetWindowLongW(hwnd, -20) & 0xFFFFFFFF
        assert (ex_skip & 0x00000080) != 0
        assert (ex_skip & 0x00040000) == 0
        main_win.skip_taskbar(False)
        assert main_win.skips_taskbar is False
        ex_restored = u32.GetWindowLongW(hwnd, -20) & 0xFFFFFFFF
        assert (ex_restored & 0x00000080) == 0
        assert (ex_restored & 0x00040000) != 0

    tray = (
        SystemTray(icon="activity", tooltip="Resident Tray")
        .bind_window(main_win, toggle_on_click=True)
        .add("Show", lambda _ev: main_win.present())
        .add("Hide", lambda _ev: main_win.hide())
        .add("Quit", lambda _ev: gui_app.quit())
    )
    assert gui_app.has_active_trays is True
    assert gui_app.open_window_count >= 1

    saved_bounds = main_win.bounds

    # 1. User clicks TitleBar 'X' close button while SystemTray is active:
    #    Under default close_policy="auto", window hides to tray instead of being destroyed!
    assert main_win.simulate_click(saved_bounds[2] - 22, 18)
    assert main_win.is_shown is False
    assert main_win.is_closed is False
    # Background updates to widgets inside hidden window remain completely valid!
    status_lbl.set_text("Updated while hidden in tray")

    # 2. Clicking "Show" in tray menu restores window at exact pre-hide geometry without error!
    assert tray.simulate_menu("Show")
    assert main_win.is_shown is True
    assert main_win.is_closed is False
    assert main_win.bounds == saved_bounds
    if sys.platform == "win32":
        import ctypes
        from ctypes import wintypes

        u32 = ctypes.windll.user32
        u32.GetWindow.argtypes = [wintypes.HWND, wintypes.UINT]
        u32.GetWindow.restype = wintypes.HWND
        u32.IsWindowVisible.argtypes = [wintypes.HWND]
        u32.IsWindowVisible.restype = wintypes.BOOL
        u32.GetWindowLongW.argtypes = [wintypes.HWND, ctypes.c_int]
        u32.GetWindowLongW.restype = ctypes.c_long
        u32.GetWindowRect.argtypes = [wintypes.HWND, ctypes.POINTER(wintypes.RECT)]
        u32.GetWindowRect.restype = wintypes.BOOL

        reopened_hwnd = main_win.native_handle
        reopened_ex = u32.GetWindowLongW(reopened_hwnd, -20) & 0xFFFFFFFF
        assert (reopened_ex & 0x00000080) == 0
        assert (reopened_ex & 0x00040000) != 0
        assert (reopened_ex & 0x00000008) == 0  # Not stuck TOPMOST

        # Verify present() actually raised main_win above all overlapping non-topmost normal windows!
        r0 = wintypes.RECT()
        u32.GetWindowRect(reopened_hwnd, ctypes.byref(r0))
        cur_h = u32.GetWindow(reopened_hwnd, 3)  # GW_HWNDPREV
        covering = 0
        while cur_h:
            if u32.IsWindowVisible(cur_h):
                cex = u32.GetWindowLongW(cur_h, -20) & 0xFFFFFFFF
                if (cex & 0x00000008) == 0 and (cex & 0x00000080) == 0:
                    rc = wintypes.RECT()
                    if u32.GetWindowRect(cur_h, ctypes.byref(rc)):
                        ix = min(r0.right, rc.right) - max(r0.left, rc.left)
                        iy = min(r0.bottom, rc.bottom) - max(r0.top, rc.top)
                        if ix > 24 and iy > 24:
                            covering += 1
            cur_h = u32.GetWindow(cur_h, 3)
        assert covering == 0

    # 3. Clicking bound tray icon toggles visibility cleanly (visible -> hidden -> visible)!
    assert tray.simulate_click() is True
    assert main_win.is_shown is False
    assert tray.simulate_click() is True
    assert main_win.is_shown is True

    # 4. Secondary window with explicit close_policy="destroy" truly destroys itself on 'X' even when tray exists
    with Window(
        title="Transient Settings",
        width=360,
        height=220,
        frameless=True,
        close_policy="destroy",
    ) as sub_win:
        with Flex.column(padding=12):
            Text("Settings")

    assert sub_win.close_policy_value == "destroy"
    assert sub_win.close() is True
    assert sub_win.is_closed is True
    assert main_win.is_closed is False

    # 5. With quit_on_last_window_closed(True), closing last window destroys it AND auto-cleans trays on loop exit!
    gui_app.quit_on_last_window_closed(True)
    assert gui_app.quits_on_last_window_closed is True
    gui_app.after(20, lambda: main_win.close())
    gui_app.run(allow_restart=True)

    assert main_win.is_closed is True
    assert tray.is_destroyed is True
    assert gui_app.has_active_trays is False
    gui_app.quit_on_last_window_closed(False)


