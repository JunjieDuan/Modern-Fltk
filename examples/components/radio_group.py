"""RadioGroup 单选框组组件示例：展示水平（row）与垂直（column）互斥单选排列。

运行方式：
  python -m examples.components.radio_group
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, RadioGroup, Separator, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="RadioGroup 单选框组", width=580, height=310) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("RadioGroup 互斥单选按钮组").size(18).weight("bold")
                Spacer()
                sel_badge = Badge("Prod · 每小时增量", variant="default")

            with Card(padding=18, gap=12, fill=True):
                Text("1. 水平单选组（direction='row'）：").size(12).muted()
                env_rg = RadioGroup(
                    options=["开发环境 Dev", "预发布 Staging", "生产环境 Prod"],
                    value="生产环境 Prod",
                    direction="row",
                    gap=18,
                )
                Separator()
                Text("2. 垂直单选组（direction='column'）：").size(12).muted()
                plan_rg = RadioGroup(
                    options=["每小时增量快照（推荐）", "每日凌晨冷备归档", "仅手动触发快照"],
                    value="每小时增量快照（推荐）",
                    direction="column",
                    gap=8,
                )

    def sync() -> None:
        sel_badge.set_text(f"{env_rg.value} · {(plan_rg.value or '')[:5]}")

    env_rg.on_change(lambda _e: sync())
    plan_rg.on_change(lambda _e: sync())
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
