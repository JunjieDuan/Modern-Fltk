"""Spacer 弹性与定长空白占位组件示例：展示自适应弹簧推开对齐与固定像素间距。

运行方式：
  python -m examples.components.spacer
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, PrimaryButton, SecondaryButton, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Spacer 空白弹簧组件", width=620, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Card(padding=16, gap=10):
                Text("1. 弹性弹簧 Spacer()：自动撑满中间剩余空间实现左右两端对齐").size(13).weight("bold")
                with Flex.row(align="center", fill=False):
                    Badge("左端贴边", variant="default")
                    Spacer()
                    PrimaryButton("右端贴边")

            with Card(padding=16, gap=10):
                Text("2. 定长间距 Spacer(size=32)：插入精确的 32px 固定间隔").size(13).weight("bold")
                with Flex.row(align="center", fill=False):
                    SecondaryButton("按钮 A")
                    Spacer(size=32)
                    SecondaryButton("相距 32px 的按钮 B")
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
