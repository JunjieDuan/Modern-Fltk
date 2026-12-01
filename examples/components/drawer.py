"""Drawer 贴边滑出抽屉组件示例：展示右侧滑出详情编辑面板与双层浮层共存。

运行方式：
  python -m examples.components.drawer
"""

from __future__ import annotations

from modernfltk import (
    App,
    Card,
    Drawer,
    Flex,
    FormField,
    Input,
    PrimaryButton,
    SecondaryButton,
    Select,
    Spacer,
    Text,
    Window,
)

_LAST_DRAWER: Drawer | None = None


def build_demo(app: App) -> Window:
    global _LAST_DRAWER
    _ = app

    with Window(title="Drawer 抽屉面板组件", width=700, height=400) as win:
        with Drawer(
            title="编辑节点配置",
            subtitle="修改后点击保存立即热更新",
            side="right",
            size=330,
            padding=16,
            gap=12,
        ) as panel:
            with FormField(label="节点名称", required=True):
                Input(value="edge-shanghai-01")
            with FormField(label="调度优先级"):
                Select(["高优先级 High", "标准 Normal", "低优后台 Low"], value="高优先级 High")
            Spacer()
            with Flex.row(gap=8, justify="end", fill=False):
                SecondaryButton("取消").on_click(lambda _e: panel.close())
                PrimaryButton("保存", icon="check").on_click(lambda _e: panel.close())

        with Flex.column(padding=20, gap=12, fill=True):
            Text("Drawer 四向贴边抽屉").size(18).weight("bold")
            with Card(padding=18, gap=10, width=310):
                Text("支持 right / left / top / bottom 四个方向滑出，抽屉内展开下拉框绝不误关抽屉。").size(12).muted()
                PrimaryButton("打开右侧配置抽屉", icon="panel-left").on_click(lambda _e: panel.open())

    _LAST_DRAWER = panel
    return win


def prepare_screenshot(app: App, _win: Window) -> None:
    if _LAST_DRAWER is not None:
        _LAST_DRAWER.open()
        app.flush()


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
