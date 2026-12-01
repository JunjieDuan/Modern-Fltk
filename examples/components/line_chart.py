"""LineChart 多序列折线/面积图组件示例：展示双序列填充、悬停十字准星与流式推点。

运行方式：
  python -m examples.components.line_chart
"""

from __future__ import annotations

import math

from modernfltk import App, Flex, LineChart, PrimaryButton, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    tick = 8
    with Window(title="LineChart 折线面积图", width=700, height=380) as win:
        with Flex.column(padding=18, gap=10, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("LineChart 多序列面积折线图").size(18).weight("bold")
                Spacer()
                push_btn = PrimaryButton("+ 推入新采样点", icon="refresh").padding((10, 4)).height(28)

            chart = LineChart(
                labels=["10:01", "10:02", "10:03", "10:04", "10:05", "10:06", "10:07", "10:08"],
                series=[
                    ("入站流量 (Gbps)", [32.0, 36.5, 34.2, 41.0, 45.8, 43.2, 49.5, 52.1], "#3B82F6"),
                    ("出站回包 (Gbps)", [24.0, 27.1, 26.8, 30.5, 33.4, 32.0, 36.8, 39.4], "#10B981"),
                ],
                title="核心网关实时吞吐（鼠标悬停可查看垂直十字准星数值卡片）",
                area=True,
            ).flex(1.0)

    def add_point() -> None:
        nonlocal tick
        tick += 1
        chart.push_point(
            f"10:{tick:02d}",
            [round(45 + 9 * math.sin(tick * 0.7), 1), round(33 + 6 * math.cos(tick * 0.6), 1)],
            max_points=10,
        )

    push_btn.on_click(lambda _e: add_point())
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
