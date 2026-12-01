"""BarChart 柱状图与横向条形排行榜组件示例：展示 vertical 纵向对比与 horizontal 横向排行。

运行方式：
  python -m examples.components.bar_chart
"""

from __future__ import annotations

from modernfltk import App, BarChart, Flex, Grid, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="BarChart 柱状与条形图", width=720, height=340) as win:
        with Flex.column(padding=18, gap=10, fill=True):
            Text("BarChart 纵向柱状图 & 横向排行榜").size(18).weight("bold")
            with Grid(columns=2, gap=14, fill=True):
                BarChart(
                    categories=["Q1", "Q2", "Q3", "Q4"],
                    values=[420.0, 580.0, 690.0, 840.0],
                    title="季度交付吞吐量 (vertical)",
                    orientation="vertical",
                    color="#3B82F6",
                )
                BarChart(
                    categories=["上海", "北京", "东京", "法兰克福"],
                    values=[96.0, 91.0, 82.0, 74.0],
                    title="节点健康度评分 (horizontal)",
                    orientation="horizontal",
                    color="#10B981",
                )
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
