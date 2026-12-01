"""Switch 胶囊拨动开关组件示例：展示设置列表行开关布局与禁用状态。

运行方式：
  python -m examples.components.switch
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Separator, Spacer, Switch, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Switch 开关组件", width=560, height=280) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Switch 胶囊拨动开关").size(18).weight("bold")
                Spacer()
                state_badge = Badge("自动守护: 开启", variant="success")

            with Card(padding=18, gap=12, fill=True):
                s1 = Switch("进程异常退出后自动守护拉起", checked=True)
                Separator()
                s2 = Switch("空闲时段自动执行增量快照压缩", checked=False)
                Separator()
                Switch("内核级内存安全隔离（强制开启，不可关闭）", checked=True).disabled(True)

    s1.on_change(
        lambda ev: state_badge.variant("success" if ev.checked else "secondary").set_text(
            f"自动守护: {'开启' if ev.checked else '关闭'}"
        )
    )
    s2.on_change(lambda ev: state_badge.set_text(f"增量压缩: {'开启' if ev.checked else '关闭'}"))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
