"""Button 按钮组件示例：展示五种语义变体、前置图标、圆角/内边距定制与禁用状态。

运行方式：
  python -m examples.components.button
"""

from __future__ import annotations

from modernfltk import (
    App,
    Badge,
    Button,
    Card,
    Flex,
    PrimaryButton,
    SecondaryButton,
    Spacer,
    Text,
    Window,
)


def build_demo(app: App) -> Window:
    _ = app
    clicks = 0

    with Window(title="Button 按钮组件", width=680, height=340) as win:
        with Flex.column(padding=20, gap=14, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Button 按钮").size(18).weight("bold")
                Spacer()
                log_badge = Badge("点击任意按钮查看反馈", variant="secondary")

            with Card(padding=16, gap=10):
                Text("标准语义变体 (Variants)").size(13).weight("bold")
                with Flex.row(gap=10, align="center", fill=False):
                    b1 = PrimaryButton("Primary", icon="check")
                    b2 = SecondaryButton("Secondary")
                    b3 = Button("Outline", variant="outline")
                    b4 = Button("Ghost", variant="ghost")
                    b5 = Button("Danger", variant="danger", icon="trash")
                    Button("Disabled", variant="primary").disabled(True)

            with Card(padding=16, gap=10):
                Text("图标按钮、胶囊圆角 (.radius) 与紧凑尺寸 (.padding)").size(13).weight("bold")
                with Flex.row(gap=10, align="center", fill=False):
                    pill = PrimaryButton("胶囊按钮", icon="zap").radius(18).padding((18, 8))
                    compact = Button("紧凑工具钮", variant="outline", icon="settings").padding((10, 4)).height(28)
                    Spacer()
                    counter_btn = SecondaryButton("点击计数: 0", icon="plus")

    b1.on_click(lambda _e: log_badge.set_text("已触发: Primary"))
    b2.on_click(lambda _e: log_badge.set_text("已触发: Secondary"))
    b3.on_click(lambda _e: log_badge.set_text("已触发: Outline"))
    b4.on_click(lambda _e: log_badge.set_text("已触发: Ghost"))
    b5.on_click(lambda _e: log_badge.set_text("已触发: Danger"))
    pill.on_click(lambda _e: log_badge.set_text("已触发: Pill"))
    compact.on_click(lambda _e: log_badge.set_text("已触发: Compact"))

    def on_count() -> None:
        nonlocal clicks
        clicks += 1
        counter_btn.set_text(f"点击计数: {clicks}")
        log_badge.set_text(f"累计点击 {clicks} 次")

    counter_btn.on_click(lambda _e: on_count())
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
