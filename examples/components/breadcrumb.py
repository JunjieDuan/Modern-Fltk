"""Breadcrumb 面包屑路径导航示例：展示层级路径展示、前序节点点击回退与自定义分隔符。

运行方式：
  python -m examples.components.breadcrumb
"""

from __future__ import annotations

from modernfltk import App, Badge, Breadcrumb, Card, Flex, Separator, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    full_path = ["云控制台", "容器服务 K8s", "上海生产集群", "Pod 详情"]

    with Window(title="Breadcrumb 面包屑组件", width=640, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Breadcrumb 层级面包屑").size(18).weight("bold")
                Spacer()
                hint_badge = Badge("点击前序层级可回退路径", variant="secondary")

            with Card(padding=16, gap=12, fill=True):
                crumb1 = Breadcrumb(full_path)
                Separator()
                Text("自定义分隔符（separator='>'）：").size(12).muted()
                Breadcrumb(["Workspace", "src", "widgets", "navigation.rs"], separator=">")

    def on_jump(idx: int | None) -> None:
        if idx is not None:
            sliced = full_path[: idx + 1]
            crumb1.set_items(sliced)
            hint_badge.set_text(f"已跳转至: {sliced[-1]}")

    crumb1.on_click(lambda ev: on_jump(ev.index))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
