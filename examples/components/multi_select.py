"""MultiSelect 多选下拉框组件示例：展示触发器胶囊芯片、+N 溢出徽章、搜索过滤与全选/清空。

运行方式：
  python -m examples.components.multi_select
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, MultiSelect, Spacer, Text, Window

_LAST_MS: MultiSelect | None = None


def build_demo(app: App) -> Window:
    global _LAST_MS
    _ = app

    with Window(title="MultiSelect 多选下拉框", width=620, height=400) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("MultiSelect 可搜索多选下拉").size(18).weight("bold")
                Spacer()
                count_badge = Badge("已选 4 项", variant="default")

            with Card(padding=18, gap=10, fill=True):
                Text("分配细粒度 API 访问权限（超出 max_tags_shown=3 自动显示 +N 徽章）：").size(13)
                ms = MultiSelect(
                    options=[
                        "cluster:read",
                        "cluster:deploy",
                        "metrics:export",
                        "audit:viewer",
                        "billing:admin",
                        "secret:rotate",
                    ],
                    values=["cluster:read", "cluster:deploy", "metrics:export", "audit:viewer"],
                    max_tags_shown=3,
                )
                Spacer()

    ms.on_change(lambda _e: count_badge.set_text(f"已选 {len(ms.values)} 项"))
    _LAST_MS = ms
    return win


def prepare_screenshot(app: App, _win: Window) -> None:
    if _LAST_MS is not None:
        _LAST_MS.open()
        app.flush()


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
