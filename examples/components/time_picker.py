"""TimePicker 时间选择器组件示例：展示时分秒多列滚动选时浮层与本地化操作按钮。

运行方式：
  python -m examples.components.time_picker
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Spacer, Text, TimePicker, Window

_LAST_TP: TimePicker | None = None


def build_demo(app: App) -> Window:
    global _LAST_TP
    _ = app

    with Window(title="TimePicker 时间选择器", width=560, height=390) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("TimePicker 时间选择器").size(18).weight("bold")
                Spacer()
                time_badge = Badge("14:30:00", variant="default")

            with Card(padding=18, gap=10, fill=True):
                Text("设置每日定时备份窗口（支持 HH:MM 与 seconds=True）：").size(13)
                tp = TimePicker(value="14:30:00", seconds=True).width(220)
                Spacer()

    tp.on_change(lambda ev: time_badge.set_text(str(ev.value)))
    _LAST_TP = tp
    return win


def prepare_screenshot(app: App, win: Window) -> None:
    if _LAST_TP is not None:
        tx, ty, tw, th = _LAST_TP.bounds
        win.simulate_click(tx + tw // 2, ty + th // 2)
        app.flush()


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
