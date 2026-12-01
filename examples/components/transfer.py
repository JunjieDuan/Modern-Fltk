"""Transfer 双列表穿梭框组件示例：展示左右双向穿梭、独立搜索过滤与已选数量统计。

运行方式：
  python -m examples.components.transfer
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Spacer, Text, Transfer, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Transfer 穿梭框组件", width=680, height=420) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Transfer 可搜索双列表穿梭框").size(18).weight("bold")
                Spacer()
                count_badge = Badge("已授权: 3 项", variant="default")

            with Card(padding=14, gap=8, fill=True):
                shuttle = Transfer(
                    options=[
                        "nodes:view",
                        "nodes:drain",
                        "pods:exec",
                        "pods:logs",
                        "secrets:rotate",
                        "ingress:publish",
                        "metrics:export",
                        "audit:download",
                    ],
                    selected=["nodes:view", "pods:logs", "metrics:export"],
                    titles=("可选策略池", "已授权策略"),
                    searchable=True,
                ).flex(1.0)

    shuttle.on_change(lambda _e: count_badge.set_text(f"已授权: {len(shuttle.selected)} 项"))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
