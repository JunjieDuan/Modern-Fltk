"""Sparkline 迷你趋势图组件示例：展示无坐标轴紧凑折线面积模式（line）与柱状模式（bar）。

运行方式：
  python -m examples.components.sparkline
"""

from __future__ import annotations

from modernfltk import App, Card, Flex, Grid, Sparkline, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Sparkline 迷你趋势图", width=640, height=240) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("Sparkline 紧凑迷你趋势图").size(18).weight("bold")
            with Grid(columns=2, gap=14, fill=True):
                with Card(padding=14, gap=8):
                    Text("1. 折线面积模式 (variant='line')").size(13).weight("bold")
                    Sparkline(
                        values=[14, 18, 16, 24, 22, 30, 28, 35, 39],
                        variant="line",
                        color="#3B82F6",
                    ).flex(1.0)

                with Card(padding=14, gap=8):
                    Text("2. 紧凑柱状模式 (variant='bar')").size(13).weight("bold")
                    Sparkline(
                        values=[12, 19, 15, 25, 29, 21, 32, 28, 36, 33],
                        variant="bar",
                        color="#8B5CF6",
                    ).flex(1.0)
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
