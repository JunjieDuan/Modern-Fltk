"""Grid 二维网格布局组件示例：展示多列等宽/不等宽权重（column_weights）与跨列（.col_span）。

运行方式：
  python -m examples.components.grid
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Grid, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Grid 网格布局组件", width=660, height=340) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("Grid 3 列网格（column_weights=[1.0, 1.0, 1.5] + .col_span）").size(16).weight("bold")
            with Grid(columns=3, gap=12, column_weights=[1.0, 1.0, 1.5], fill=True):
                with Card(padding=14, gap=6).col_span(2):
                    Badge(".col_span(2)", variant="default")
                    Text("横跨第 1～2 列的主概览面板").size(14).weight("bold")
                with Card(padding=14, gap=6):
                    Badge("权重 1.5x", variant="success")
                    Text("第 3 列宽侧栏").size(14).weight("bold")

                for col in range(1, 4):
                    with Card(padding=14, gap=4):
                        Text(f"网格单元 (2, {col})").size(13).weight("medium")
                        Text("自动等高对齐").size(12).muted()
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
