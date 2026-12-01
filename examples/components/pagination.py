"""Pagination 智能省略分页器示例：展示 7 槽位防溢出省略号、页码跳转与每页条数联动。

运行方式：
  python -m examples.components.pagination
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Pagination, Select, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Pagination 分页器组件", width=660, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Pagination 7 槽位智能省略分页器").size(18).weight("bold")
                Spacer()
                info_badge = Badge("第 6 / 50 页 · 共 1,000 条", variant="default")

            with Card(padding=18, gap=14, fill=True):
                Text("无论总页数为 5 页还是 5,000 页，始终保持固定 7 个按钮槽位，绝不横向溢出抖动：").size(12).muted()
                with Flex.row(align="center", gap=10, fill=False):
                    Text("每页条数:").size(12).muted()
                    size_sel = Select(["10", "20", "50"], value="20").width(86)
                    Spacer()
                    pager = Pagination(total=1000, page_size=20, page=6)

    def sync_info() -> None:
        info_badge.set_text(f"第 {pager.page} / {pager.page_count} 页 · 共 {pager.total:,} 条")

    def on_size_change() -> None:
        pager.set_page_size(int(size_sel.value or "20"))
        sync_info()

    pager.on_change(lambda _e: sync_info())
    size_sel.on_change(lambda _e: on_size_change())
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
