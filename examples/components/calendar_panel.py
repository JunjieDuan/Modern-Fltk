"""Calendar 内联日历面板组件示例：展示公历月视图、前后翻月与选中日期同步。

运行方式：
  python -m examples.components.calendar_panel
"""

from __future__ import annotations

from modernfltk import App, Badge, Calendar, Card, Flex, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Calendar 日历面板组件", width=520, height=380) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Calendar 内联日历面板").size(18).weight("bold")
                Spacer()
                picked = Badge("选中: 2026-12-01", variant="default")

            with Card(padding=16, align="center", justify="center", fill=True):
                cal = Calendar(
                    value="2026-12-01",
                    min_date="2026-01-01",
                    max_date="2027-12-31",
                )

    cal.on_change(lambda ev: picked.set_text(f"选中: {ev.value}"))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
