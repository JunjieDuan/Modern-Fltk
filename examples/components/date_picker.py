"""DatePicker 弹出式日期选择器组件示例：展示 ISO 日期选择、范围约束与弹出月历浮层。

运行方式：
  python -m examples.components.date_picker
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, DatePicker, Flex, Spacer, Text, Window

_LAST_DP: DatePicker | None = None


def build_demo(app: App) -> Window:
    global _LAST_DP
    _ = app

    with Window(title="DatePicker 日期选择器", width=560, height=400) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("DatePicker 弹出式日期选择器").size(18).weight("bold")
                Spacer()
                date_badge = Badge("2026-12-01", variant="default")

            with Card(padding=18, gap=10, fill=True):
                Text("计划投产上线日期（支持 min_date / max_date 约束）：").size(13)
                dp = DatePicker(
                    value="2026-12-01",
                    min_date="2026-01-01",
                    max_date="2027-12-31",
                ).width(240)
                Spacer()

    dp.on_change(lambda ev: date_badge.set_text(str(ev.value)))
    _LAST_DP = dp
    return win


def prepare_screenshot(app: App, win: Window) -> None:
    if _LAST_DP is not None:
        dx, dy, dw, dh = _LAST_DP.bounds
        win.simulate_click(dx + dw // 2, dy + dh // 2)
        app.flush()


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
