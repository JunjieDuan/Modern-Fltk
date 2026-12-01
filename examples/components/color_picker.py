"""ColorPicker 颜色选择器组件示例：展示 16 色预设面板、RGB 滑块调节与实时色值预览。

运行方式：
  python -m examples.components.color_picker
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, ColorPicker, Flex, Spacer, Text, Window

_LAST_CP: ColorPicker | None = None


def build_demo(app: App) -> Window:
    global _LAST_CP
    _ = app

    with Window(title="ColorPicker 颜色选择器", width=560, height=400) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("ColorPicker 颜色选择器").size(18).weight("bold")
                Spacer()
                hex_badge = Badge("#3B82F6", variant="default")

            with Card(padding=18, gap=10, fill=True):
                Text("自定义图表序列与品牌强调色：").size(13)
                with Flex.row(align="center", gap=12, fill=False):
                    cp = ColorPicker(value="#3B82F6").width(180)
                    sample = Text("色彩实时联动预览文字").size(14).weight("bold").color("#3B82F6")
                Spacer()

    cp.on_change(
        lambda ev: (
            hex_badge.set_text(str(ev.value)),
            sample.color(str(ev.value)),
        )
    )
    _LAST_CP = cp
    return win


def prepare_screenshot(app: App, win: Window) -> None:
    if _LAST_CP is not None:
        cx, cy, cw, ch = _LAST_CP.bounds
        win.simulate_click(cx + cw // 2, cy + ch // 2)
        app.flush()


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
