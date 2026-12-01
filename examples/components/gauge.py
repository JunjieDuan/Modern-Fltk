"""Gauge 仪表盘组件示例：展示 240° 圆弧进度与 warn/danger 三段阈值自动变色。

运行方式：
  python -m examples.components.gauge
"""

from __future__ import annotations

from modernfltk import App, Flex, Gauge, Grid, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Gauge 仪表盘组件", width=680, height=280) as win:
        with Flex.column(padding=18, gap=10, fill=True):
            Text("Gauge 240° 阈值变色仪表盘").size(18).weight("bold")
            with Grid(columns=3, gap=12, fill=True):
                Gauge(value=42.0, min=0.0, max=100.0, unit="%", label="正常水位 (<70%)", thresholds=(70.0, 88.0))
                Gauge(value=78.5, min=0.0, max=100.0, unit="%", label="预警水位 (70%~88%)", thresholds=(70.0, 88.0))
                Gauge(value=93.2, min=0.0, max=100.0, unit="%", label="危险水位 (>88%)", thresholds=(70.0, 88.0))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
