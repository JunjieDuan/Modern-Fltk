"""Flex 弹性布局容器示例：展示水平/垂直排布、间距 gap 与 .flex(weight) 比例伸缩。

运行方式：
  python -m examples.components.flex
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, PrimaryButton, SecondaryButton, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Flex 弹性布局组件", width=660, height=340) as win:
        with Flex.column(padding=20, gap=14, fill=True):
            with Card(padding=14, gap=10):
                Text("1. Flex.row 两端对齐（配合 Spacer 弹簧）").size(13).weight("bold")
                with Flex.row(align="center", gap=8, fill=False):
                    Badge("左侧标题区", variant="default")
                    Spacer()
                    SecondaryButton("取消")
                    PrimaryButton("确认提交", icon="check")

            with Card(padding=14, gap=10, fill=True):
                Text("2. 子项按 .flex(1) : .flex(2) : .flex(1) 比例分配剩余宽度").size(13).weight("bold")
                with Flex.row(gap=10, fill=True):
                    with Card(padding=12, align="center", justify="center").flex(1.0):
                        Text(".flex(1.0)").size(13).weight("bold")
                    with Card(padding=12, align="center", justify="center").flex(2.0):
                        Text(".flex(2.0) 双倍弹性宽度").size(13).weight("bold").color("primary")
                    with Card(padding=12, align="center", justify="center").flex(1.0):
                        Text(".flex(1.0)").size(13).weight("bold")
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
