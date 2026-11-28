"""Comprehensive unit, edge-case, hover-crosshair, and pixel tests for Phase I Dashboard widgets."""

from __future__ import annotations

import math
import os
import sys
import pytest

from modernfltk import (
    App,
    BarChart,
    DonutChart,
    Flex,
    Gauge,
    Grid,
    LineChart,
    ModernFltkError,
    ModernFltkLayoutError,
    SegmentedControl,
    Sparkline,
    StatCard,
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
def test_segmented_control_click_keyboard_and_validation(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    selected_log: list[tuple[int | None, str]] = []

    with Window(title="Segmented Test", width=460, height=200) as win:
        with Flex.column(padding=20, gap=12):
            with pytest.raises(ModernFltkLayoutError, match="at least one option"):
                SegmentedControl([])
            with pytest.raises(ModernFltkError, match="not present"):
                SegmentedControl(["1H", "24H"], value="99D")

            seg = SegmentedControl(["1H", "6H", "24H", "7D"], value="6H").on_change(
                lambda ev: selected_log.append((ev.index, str(ev.value)))
            )

    assert seg.value == "6H"
    assert seg.selected_index == 1

    # Click 4th segment ("7D")
    sx, sy, sw, sh = seg.bounds
    seg3_x = sx + (sw * 7) // 8
    assert win.simulate_click(seg3_x, sy + sh // 2)
    assert seg.value == "7D"
    assert seg.selected_index == 3
    assert selected_log == [(3, "7D")]

    # Keyboard Right wraps around to index 0 ("1H")
    assert win.simulate_key("Right")
    assert seg.value == "1H"
    assert selected_log[-1] == (0, "1H")

    win.force_close()


@pytest.mark.gui
@gui_test
def test_statcard_and_sparkline_streaming_and_edge_cases(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    card_clicks: list[str] = []

    with Window(title="StatCard & Sparkline Test", width=640, height=320) as win:
        with Grid(columns=2, gap=12, padding=16):
            # Edge cases: empty sparkline, 1-point sparkline, flat constant sparkline
            sp_empty = Sparkline([], variant="line")
            sp_flat = Sparkline([42.0, 42.0, 42.0], variant="bar", color="success")

            kpi = StatCard(
                title="Throughput",
                value="12.4k/s",
                delta="+8.1%",
                trend="up",
                subtitle="Cluster East",
                icon="zap",
                sparkline=[10.0],
            ).on_click(lambda ev: card_clicks.append(str(ev.value)))

            with pytest.raises(ModernFltkError, match="finite"):
                Sparkline([1.0, math.nan])

    assert sp_empty.values == []
    sp_empty.push(10.0, max_points=3).push(20.0, max_points=3).push(30.0, max_points=3).push(
        40.0, max_points=3
    )
    assert sp_empty.values == [20.0, 30.0, 40.0]
    assert sp_flat.variant("line") is sp_flat

    kpi.set_value("15.0k/s").set_delta("-1.2%", trend="down").push_sparkline(15.0, max_points=8)
    assert kpi.value == "15.0k/s"

    kx, ky, kw, kh = kpi.bounds
    assert win.simulate_click(kx + kw // 2, ky + kh // 2)
    assert card_clicks == ["15.0k/s"]

    w_px, h_px, rgb = win.capture_rgb()
    assert len(rgb) == w_px * h_px * 3
    win.force_close()


@pytest.mark.gui
@gui_test
def test_line_bar_donut_and_gauge_charts_hover_streaming_and_thresholds(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")

    with Window(title="Dashboard Charts Test", width=820, height=560) as win:
        with Grid(columns=2, gap=12, padding=16):
            lc = LineChart(
                labels=["T1", "T2", "T3", "T4"],
                series=[
                    ("CPU", [30.0, 55.0, 45.0, 80.0], "primary"),
                    ("MEM", [60.0, 62.0, 63.0, 65.0], "success"),
                ],
                title="CPU & Memory",
                y_min=0.0,
                y_max=100.0,
            ).height(220)

            bc = BarChart(
                categories=["api", "db", "cache"],
                values=[12.0, 45.0, 5.0],
                title="Latency",
                orientation="horizontal",
            ).height(220)

            # Test both 100% single-slice 360-deg safety AND multi-slice DonutChart
            dc = DonutChart(
                slices=[("Full", 100.0, "success")],
                title="Availability",
                center_text="100%",
            ).height(220)

            gg = Gauge(
                value=45.0,
                min=0.0,
                max=100.0,
                unit="%",
                label="GPU Load",
                thresholds=(70.0, 90.0),
            ).height(220)

            with pytest.raises(ModernFltkError, match="must match values length"):
                BarChart(["a", "b"], [1.0])

    # 1. LineChart hover crosshair renders tooltip onto offscreen surface
    _, _, lc_idle_rgb = win.capture_rgb()
    lx, ly, lw, lh = lc.bounds
    assert win.simulate_move(lx + lw // 2, ly + lh // 2)
    _, _, lc_hover_rgb = win.capture_rgb()
    assert lc_hover_rgb != lc_idle_rgb

    # 2. LineChart streaming push_point enforces rolling window without error
    for step in range(10):
        lc.push_point(f"T{step + 5}", [50.0 + step, 65.0], max_points=6)

    # 3. DonutChart multi-slice update + zero-total safety + polar hover
    dc.set_slices([("Healthy", 0.0), ("Down", 0.0)])
    _, _, zero_donut_rgb = win.capture_rgb()
    assert len(zero_donut_rgb) > 0

    dc.set_slices([("Healthy", 80.0, "success"), ("Warn", 20.0, "warning")]).set_center_text(
        "80%", "Healthy"
    )
    dx, dy, dw, dh = dc.bounds
    assert win.simulate_move(dx + 40, dy + dh // 2)

    # 4. Gauge threshold semantic transition (45% primary -> 94% danger changes rendered pixels!)
    _, _, gauge_normal_rgb = win.capture_rgb()
    gg.set_value(94.0)
    assert gg.value == 94.0
    _, _, gauge_danger_rgb = win.capture_rgb()
    assert gauge_danger_rgb != gauge_normal_rgb

    # 5. BarChart update & light theme switch stability
    bc.set_data(["auth", "payments"], [18.5, 31.0])
    gui_app.set_theme("zinc-light")
    w_light, h_light, light_rgb = win.capture_rgb()
    assert len(light_rgb) == w_light * h_light * 3

    win.force_close()
