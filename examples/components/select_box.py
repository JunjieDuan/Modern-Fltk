"""Select 下拉选择框组件示例：展示圆角弹出菜单选择与动态替换选项数组。

运行方式：
  python -m examples.components.select_box
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Select, Spacer, Text, Window

_LAST_SELECT: Select | None = None


def build_demo(app: App) -> Window:
    global _LAST_SELECT
    _ = app

    with Window(title="Select 下拉选择框", width=580, height=340) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Select 标准圆角下拉框").size(18).weight("bold")
                Spacer()
                val_badge = Badge("上海一区", variant="secondary")

            with Card(padding=18, gap=12, fill=True):
                Text("部署目标可用区：").size(13)
                region_sel = Select(
                    options=[
                        "cn-east-shanghai (上海一区)",
                        "cn-north-beijing (北京二区)",
                        "ap-northeast-tokyo (东京边缘)",
                        "eu-central-frankfurt (法兰克福)",
                    ],
                    value="cn-east-shanghai (上海一区)",
                )
                Spacer()
                Text("基于窗口顶层浮层渲染，弹出列表自动突破父卡片裁剪边界。").size(12).muted()

    region_sel.on_change(lambda ev: val_badge.set_text(str(ev.value)))
    _LAST_SELECT = region_sel
    return win


def prepare_screenshot(app: App, win: Window) -> None:
    if _LAST_SELECT is not None:
        sx, sy, sw, sh = _LAST_SELECT.bounds
        win.simulate_click(sx + sw // 2, sy + sh // 2)
        app.flush()


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
