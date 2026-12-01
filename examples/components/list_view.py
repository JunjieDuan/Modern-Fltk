"""ListView 列表视图组件示例：展示单选列表、动态追加条目与无箭头胶囊滚动条。

运行方式：
  python -m examples.components.list_view
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, ListView, SecondaryButton, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="ListView 列表视图", width=560, height=300) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("ListView 单选列表视图").size(18).weight("bold")
                Spacer()
                picked = Badge("选中: 实时性能遥测队列", variant="default")
                add_btn = SecondaryButton("+ 追加条目").padding((10, 4)).height(28)

            with Card(padding=10, fill=True):
                lv = ListView(
                    items=[
                        "实时性能遥测队列 (Active)",
                        "集群慢查询分析快照",
                        "TLS 证书轮换计划任务",
                        "对象存储冷备归档记录",
                        "跨可用区容灾演练日志",
                    ],
                    selected=0,
                ).flex(1.0)

    lv.on_select(lambda _e: picked.set_text(f"选中: {lv.selected_value}"))
    add_btn.on_click(lambda _e: lv.append(f"新任务队列 #{len(lv.items) + 1}"))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
