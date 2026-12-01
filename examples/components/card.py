"""Card 卡片容器组件示例：展示表面层级、圆角定制、内边距与操作页脚结构。

运行方式：
  python -m examples.components.card
"""

from __future__ import annotations

from modernfltk import (
    App,
    Badge,
    Card,
    Flex,
    Grid,
    Icon,
    PrimaryButton,
    SecondaryButton,
    Separator,
    Spacer,
    Text,
    Window,
)


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Card 卡片容器组件", width=660, height=320) as win:
        with Flex.column(padding=20, gap=14, fill=True):
            with Grid(columns=2, gap=14, fill=True):
                with Card(padding=18, gap=10):
                    with Flex.row(align="center", gap=8, fill=False):
                        Icon("server", size=18, color="primary")
                        Text("生产数据库实例").size(15).weight("bold")
                        Spacer()
                        Badge("运行中", variant="success")
                    Text("规格：16 vCPU · 64 GB RAM · NVMe SSD").size(12).muted()
                    Separator()
                    Spacer()
                    with Flex.row(gap=8, justify="end", fill=False):
                        SecondaryButton("监控详情")
                        PrimaryButton("连接终端")

                with Card(padding=18, gap=10) as custom_card:
                    custom_card.radius(16)
                    Badge("自定义大圆角 .radius(16)", variant="outline")
                    Text("支持任意嵌套子卡片或表单控件").size(15).weight("bold")
                    Text("Card 自动映射当前明暗主题的 card 表面色与 1px 细描边。").size(12).muted()
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
