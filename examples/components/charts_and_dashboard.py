"""组件专题 12：Dashboard 数据可视化与实时监控大屏套件
（StatCard / Sparkline / LineChart / BarChart / DonutChart / Gauge）

涵盖组件：
  - `StatCard`：核心 KPI 指标卡，集成右上角着色图标、大号主数值、`up`/`down`/`neutral` 涨跌胶囊与底部迷你趋势线。
  - `Sparkline`：紧凑无坐标轴迷你折线/柱状趋势图（`variant="line" | "bar"`），支持 `.push(val)` 流式追加。
  - `LineChart`：多序列面积折线图，内置自适应网格刻度、右上角图例、鼠标悬停十字准星与多序列数值浮窗，以及 `.push_point(...)` 流式推点。
  - `BarChart`：支持纵向对比柱状图（`vertical`）与横向排行榜（`horizontal`）。
  - `DonutChart`：支持中心汇总大字标题、厚度可调与极坐标扇区悬停高亮的环形占比图。
  - `Gauge`：`240°` 马蹄形仪表盘，支持 `thresholds=(warn, danger)` 三段阈值自动变色。

运行方式：
  python -m examples.components.charts_and_dashboard
"""

from __future__ import annotations

import math

from examples.components._runner import run_component_demo
from modernfltk import (
    App,
    Badge,
    BarChart,
    Card,
    DonutChart,
    Flex,
    Gauge,
    Grid,
    Icon,
    LineChart,
    PrimaryButton,
    Spacer,
    Sparkline,
    StatCard,
    Text,
    Window,
)


def build_demo(app: App) -> Window:
    """构建 Dashboard 6 大原生数据可视化组件教学窗口。"""
    _ = app
    tick = 12

    with Window(title="ModernFltk · Dashboard 图表与大屏监控组件教学", width=1120, height=660) as win:
        with Flex.column(padding=16, gap=12, fill=True):
            with Flex.row(align="center", gap=10, fill=False):
                Icon("activity", size=18, color="primary")
                Text("Dashboard 原生自绘可视化大屏（鼠标悬停查看十字准星详情）").size(18).weight("bold")
                Spacer()
                tick_badge = Badge("采样帧 #12", variant="success")
                push_btn = PrimaryButton("推入实时遥测数据", icon="refresh")

            # 第一排：3 张 KPI StatCard + 1 张独立柱状 Sparkline 卡片
            with Grid(columns=4, gap=12, fill=False):
                kpi_qps = StatCard(
                    title="全网实时吞吐 (QPS)",
                    value="28,450",
                    delta="+14.2% 环比",
                    trend="up",
                    subtitle="上海 + 北京双活集群",
                    icon="zap",
                    sparkline=[18, 21, 19, 23, 25, 24, 27, 28.4],
                ).height(126)

                kpi_lat = StatCard(
                    title="P99 端到端延迟",
                    value="1.82 ms",
                    delta="-0.34 ms 优化",
                    trend="up",
                    subtitle="零拷贝 IPC 通道已开启",
                    icon="activity",
                    sparkline=[2.6, 2.4, 2.3, 2.1, 2.0, 1.9, 1.85, 1.82],
                ).height(126)

                kpi_gpu = StatCard(
                    title="推理显存池占用",
                    value="76.4%",
                    delta="+5.1% 峰值",
                    trend="down",
                    subtitle="8 × H100 在线服务中",
                    icon="layers",
                    sparkline=[62, 65, 68, 70, 72, 74, 75, 76.4],
                ).height(126)

                with Card(padding=12, gap=6).height(126):
                    Text("Sparkline 迷你柱状流").size(12).muted()
                    Text("每分钟批处理作业数").size(15).weight("bold")
                    bar_spark = Sparkline(
                        values=[12, 18, 15, 24, 29, 22, 31, 27, 35, 33],
                        variant="bar",
                        color="#8B5CF6",
                    ).flex(1.0)

            # 第二排：左侧多序列 LineChart（跨 2 列），右侧 DonutChart + Gauge + 横向 BarChart
            with Grid(columns=3, gap=12, fill=True):
                line_chart = (
                    LineChart(
                        labels=["10:01", "10:02", "10:03", "10:04", "10:05", "10:06", "10:07", "10:08"],
                        series=[
                            ("入站流量 (Gbps)", [32.0, 36.5, 34.2, 41.0, 45.8, 43.2, 49.5, 52.1], "#3B82F6"),
                            ("出站回包 (Gbps)", [24.0, 27.1, 26.8, 30.5, 33.4, 32.0, 36.8, 39.4], "#10B981"),
                        ],
                        title="LineChart 双序列面积折线图（悬停显示垂直十字准星）",
                        area=True,
                    )
                    .col_span(2)
                )

                with Flex.column(gap=12, fill=True):
                    DonutChart(
                        slices=[
                            ("大模型推理", 46.0, "#3B82F6"),
                            ("向量检索库", 28.0, "#10B981"),
                            ("网关鉴权", 16.0, "#F59E0B"),
                            ("冷备归档", 10.0, "#8B5CF6"),
                        ],
                        title="算力负载分布",
                        center_text="100%",
                        center_subtext="4 类核心负载",
                    ).flex(1.1)

                    with Grid(columns=2, gap=10, fill=True):
                        cpu_gauge = Gauge(
                            value=76.4,
                            min=0.0,
                            max=100.0,
                            unit="%",
                            label="集群水位",
                            thresholds=(70.0, 88.0),
                        )
                        BarChart(
                            categories=["SH", "BJ", "TY", "FR"],
                            values=[92.0, 84.0, 68.0, 55.0],
                            title="区域健康度",
                            orientation="horizontal",
                            color="#06B6D4",
                        )

    def push_telemetry() -> None:
        nonlocal tick
        tick += 1
        in_val = round(44.0 + 10.0 * math.sin(tick * 0.6), 1)
        out_val = round(32.0 + 7.5 * math.cos(tick * 0.5), 1)
        gpu_val = round(72.0 + 14.0 * math.sin(tick * 0.45), 1)
        line_chart.push_point(f"10:{tick:02d}", [in_val, out_val], max_points=10)
        kpi_qps.set_value(f"{int(in_val * 560):,}").push_sparkline(in_val)
        kpi_gpu.set_value(f"{gpu_val:.1f}%").push_sparkline(gpu_val)
        bar_spark.push(round(20.0 + 12.0 * abs(math.sin(tick)), 1), max_points=12)
        cpu_gauge.set_value(gpu_val)
        tick_badge.set_text(f"采样帧 #{tick}")

    push_btn.on_click(lambda _e: push_telemetry())
    return win


def main() -> None:
    app = App(theme="zinc-dark", locale="zh-CN")
    win = build_demo(app)
    run_component_demo(app, win)


if __name__ == "__main__":
    main()
