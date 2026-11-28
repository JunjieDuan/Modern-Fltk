"""ModernFltk Real-Time Operations & Telemetry Dashboard Example.

Showcases Phase I Dashboard visualization components:
- SegmentedControl: instant time-window switching (1H / 6H / 24H / 7D)
- StatCard + embedded Sparkline: executive KPI metric cards with semantic trend deltas
- LineChart: multi-series CPU & Memory telemetry with area shading, hover crosshair & live push_point
- DonutChart: cluster health distribution with center summary & percentage legend
- BarChart: horizontal Top-5 microservice P99 latency leaderboard
- Gauge: 240-degree horseshoe radial dials with threshold-driven warning/danger coloring
"""

from __future__ import annotations

import math

from modernfltk import (
    App,
    Badge,
    BarChart,
    DonutChart,
    Event,
    Flex,
    Gauge,
    Grid,
    Icon,
    LineChart,
    Scroll,
    SegmentedControl,
    Select,
    Spacer,
    Spacing,
    StatCard,
    StatusBar,
    Switch,
    SystemTray,
    Text,
    Theme,
    TitleBar,
    Toast,
    Window,
)

app = App(theme="zinc-dark")

TIME_PRESETS: dict[str, tuple[list[str], list[float], list[float]]] = {
    "1H": (
        ["19:00", "19:10", "19:20", "19:30", "19:40", "19:50", "20:00"],
        [44.0, 52.0, 49.0, 63.0, 58.0, 68.0, 64.0],
        [61.0, 62.0, 64.0, 67.0, 66.0, 69.0, 71.0],
    ),
    "6H": (
        ["14:00", "15:00", "16:00", "17:00", "18:00", "19:00", "20:00"],
        [38.0, 46.0, 55.0, 71.0, 62.0, 59.0, 64.0],
        [54.0, 57.0, 60.0, 65.0, 68.0, 70.0, 71.0],
    ),
    "24H": (
        ["00:00", "04:00", "08:00", "12:00", "16:00", "20:00", "24:00"],
        [29.0, 24.0, 48.0, 76.0, 69.0, 64.0, 58.0],
        [49.0, 48.0, 55.0, 66.0, 72.0, 71.0, 68.0],
    ),
    "7D": (
        ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"],
        [52.0, 58.0, 64.0, 72.0, 69.0, 41.0, 39.0],
        [59.0, 61.0, 65.0, 69.0, 71.0, 62.0, 60.0],
    ),
}

tick_counter = 0
live_enabled = True

with Window(
    title="ModernFltk Cloud Telemetry Dashboard",
    width=1080,
    height=740,
    resizable=True,
    frameless=True,
) as window:
    window.min_size(840, 580).icon("activity")

    # Composable custom frameless TitleBar with embedded controls + drag/maximize/close trio
    with TitleBar(height=44, gap=10):
        Icon("activity", size=20, color="primary")
        Text("Cloud Telemetry 实时监控看板").size(16).weight("bold")
        Badge("Production", variant="success")
        Spacer()

        live_switch = Switch("实时推流", checked=True)

        def on_toggle_live(ev: Event) -> None:
            global live_enabled
            live_enabled = bool(ev.checked)

        live_switch.on_change(on_toggle_live)

        range_ctrl = SegmentedControl(["1H", "6H", "24H", "7D"], value="24H")
        Select(Theme.available_themes(), value="zinc-dark").width(142).on_change(
            lambda ev: app.set_theme(str(ev.value))
        )

    with Flex.column(padding=Spacing.LG, gap=Spacing.MD):
        with Scroll(padding=4, gap=Spacing.MD):
            # Row 1: 4 Executive KPI StatCards with embedded Sparklines
            with Grid(columns=4, gap=Spacing.MD):
                kpi_nodes = StatCard(
                    title="在线节点 (Active Nodes)",
                    value="1,284",
                    delta="+4.2%",
                    trend="up",
                    subtitle="99.98% SLA Uptime",
                    icon="server",
                    sparkline=[1210, 1225, 1240, 1238, 1260, 1272, 1284],
                )
                kpi_qps = StatCard(
                    title="吞吐率 (Throughput)",
                    value="48.6k/s",
                    delta="+12.8%",
                    trend="up",
                    subtitle="Peak 54.2k req/s",
                    icon="zap",
                    sparkline=[34, 39, 41, 38, 45, 47, 48.6],
                )
                kpi_lat = StatCard(
                    title="P99 延迟 (Latency)",
                    value="18.4ms",
                    delta="-2.3ms",
                    trend="up",
                    subtitle="Target < 25.0ms",
                    icon="activity",
                    sparkline=[24, 22, 21, 20.5, 19.8, 19.1, 18.4],
                )
                kpi_err = StatCard(
                    title="异常率 (Error Rate)",
                    value="0.04%",
                    delta="+0.01%",
                    trend="down",
                    subtitle="3 transient timeouts",
                    icon="warning",
                    sparkline=[0.02, 0.02, 0.03, 0.02, 0.05, 0.04, 0.04],
                )

            # Row 2: Multi-Series Streaming LineChart (2/3 width) + DonutChart (1/3 width)
            init_labels, init_cpu, init_mem = TIME_PRESETS["24H"]
            with Grid(columns=3, gap=Spacing.MD):
                telemetry_chart = (
                    LineChart(
                        labels=list(init_labels),
                        series=[
                            ("CPU Load %", list(init_cpu), "primary"),
                            ("Memory %", list(init_mem), "success"),
                        ],
                        title="集群资源趋势 (CPU vs Memory %)",
                        y_min=0.0,
                        y_max=100.0,
                        area=True,
                    )
                    .height(248)
                    .col_span(2)
                )

                health_donut = DonutChart(
                    slices=[
                        ("Healthy", 1196, "success"),
                        ("Warning", 68, "warning"),
                        ("Critical", 20, "danger"),
                    ],
                    title="节点健康占比 (Node Health)",
                    center_text="93.1%",
                    center_subtext="Healthy",
                ).height(248)

            # Row 3: Horizontal Leaderboard BarChart + 2 Radial Threshold Gauges
            with Grid(columns=3, gap=Spacing.MD):
                latency_bars = BarChart(
                    categories=["auth-gw", "order-svc", "vector-db", "edge-cdn", "audit-log"],
                    values=[14.2, 28.6, 41.5, 8.9, 19.4],
                    title="微服务 P99 耗时排行 (ms)",
                    orientation="horizontal",
                ).height(206)

                gpu_gauge = Gauge(
                    value=68.0,
                    min=0.0,
                    max=100.0,
                    unit="%",
                    label="GPU Tensor Load",
                    thresholds=(70.0, 90.0),
                ).height(206)

                nvme_gauge = Gauge(
                    value=91.5,
                    min=0.0,
                    max=100.0,
                    unit="%",
                    label="NVMe IOPS Saturation",
                    thresholds=(70.0, 90.0),
                ).height(206)

    status = StatusBar(
        text="Hover over charts to inspect live crosshair tooltips",
        right_text="Window: 24H  |  Streaming: ON",
    )

    def on_range_switched(ev: Event) -> None:
        key = str(ev.value)
        if key in TIME_PRESETS:
            lbls, cpu_s, mem_s = TIME_PRESETS[key]
            telemetry_chart.set_data(
                list(lbls),
                [
                    ("CPU Load %", list(cpu_s), "primary"),
                    ("Memory %", list(mem_s), "success"),
                ],
            )
            status.set_right_text(f"Window: {key}  |  Streaming: {'ON' if live_enabled else 'OFF'}")
            Toast.show(window, f"Switched dashboard window to {key}", variant="info")

    range_ctrl.on_change(on_range_switched)

    def stream_tick() -> None:
        global tick_counter
        if not live_enabled or window.is_closed:
            return
        tick_counter += 1
        phase = tick_counter * 0.45
        cpu_now = round(58.0 + 18.0 * math.sin(phase), 1)
        mem_now = round(67.0 + 6.0 * math.cos(phase * 0.7), 1)
        qps_now = round(46.0 + 5.5 * math.sin(phase * 0.9), 1)
        gpu_now = round(72.0 + 20.0 * math.sin(phase * 0.6), 1)

        telemetry_chart.push_point(f"T+{tick_counter}s", [cpu_now, mem_now], max_points=16)
        kpi_qps.set_value(f"{qps_now:.1f}k/s").push_sparkline(qps_now, max_points=16)
        gpu_gauge.set_value(gpu_now)

    app.every(900, stream_tick)

tray = (
    SystemTray(icon="activity", tooltip="ModernFltk Cloud Telemetry")
    .bind_window(window, toggle_on_click=True)
    .add("显示监控看板 (Show)", lambda _ev: window.present())
    .add("最小化到托盘 (Hide)", lambda _ev: window.hide())
    .add_separator()
    .add("退出程序 (Quit)", lambda _ev: app.quit())
)

app.run()
