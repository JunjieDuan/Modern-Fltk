"""Sidebar 可折叠侧边导航栏示例：展示分组标题、图标+徽章条目、底部固定项与紧凑图标轨切换。

运行方式：
  python -m examples.components.sidebar
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, SecondaryButton, Sidebar, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Sidebar 侧边导航栏", width=680, height=360) as win:
        with Flex.row(padding=0, gap=0, fill=True):
            nav = (
                Sidebar(width=204, collapsed_width=56, collapsible=True)
                .section("工作台")
                .item("overview", "集群概览", icon="home")
                .item("nodes", "计算节点", icon="server", badge="12")
                .item("alerts", "实时告警", icon="bell", badge="3")
                .section("治理")
                .item("settings", "系统设置", icon="settings")
                .footer_item("toggle_rail", "折叠为图标轨", icon="panel-left")
            )

            with Flex.column(padding=20, gap=12, fill=True).flex(1.0):
                with Flex.row(align="center", gap=8, fill=False):
                    active_txt = Text("当前导航页：集群概览").size(16).weight("bold")
                    Spacer()
                    rail_btn = SecondaryButton("切换展开 / 56px 图标轨").padding((10, 4)).height(28)

                with Card(padding=16, gap=8, fill=True):
                    Badge("展开态 204px <-> 折叠态 56px", variant="secondary")
                    Text("折叠为紧凑图标轨后，文字胶囊徽章会自动变为右上角状态圆点，鼠标悬停自动显示圆角 Tooltip。").size(12).muted()

    nav.on_change(
        lambda ev: nav.toggle()
        if ev.value == "toggle_rail"
        else active_txt.set_text(f"当前导航页：{ev.value}")
    )
    rail_btn.on_click(lambda _e: nav.toggle())
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
