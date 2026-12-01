"""Popover 锚定式气泡卡片组件示例：展示贴合目标控件边缘弹出的圆角交互卡片。

运行方式：
  python -m examples.components.popover
"""

from __future__ import annotations

from modernfltk import App, Card, Flex, Input, Popover, PrimaryButton, SecondaryButton, Spacer, Text, Window

_LAST_POP: tuple[Popover, PrimaryButton] | None = None


def build_demo(app: App) -> Window:
    global _LAST_POP
    _ = app

    with Window(title="Popover 气泡卡片组件", width=600, height=340) as win:
        with Popover(width=260, padding=14, gap=10) as pop:
            Text("设置画布缩放百分比").size(13).weight("bold")
            Input(value="125%")
            with Flex.row(gap=8, justify="end", fill=False):
                SecondaryButton("关闭").on_click(lambda _e: pop.close())

        with Flex.column(padding=20, gap=12, fill=True):
            Text("Popover 锚定气泡卡片").size(18).weight("bold")
            with Card(padding=18, gap=10, fill=True):
                with Flex.row(align="center", gap=10, fill=False):
                    anchor_btn = PrimaryButton("点击弹出缩放设置 Popover", icon="settings")
                    Spacer()
                Spacer()

    anchor_btn.on_click(lambda _e: pop.toggle_at(anchor_btn))
    _LAST_POP = (pop, anchor_btn)
    return win


def prepare_screenshot(app: App, _win: Window) -> None:
    if _LAST_POP is not None:
        pop, anchor = _LAST_POP
        pop.open_at(anchor)
        app.flush()


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
