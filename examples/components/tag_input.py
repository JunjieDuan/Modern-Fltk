"""TagInput 多标签胶囊输入框示例：展示流式折行胶囊、回车/逗号追加与点击 × 删除。

运行方式：
  python -m examples.components.tag_input
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, SecondaryButton, Spacer, TagInput, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="TagInput 标签输入框", width=600, height=270) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("TagInput 多标签胶囊输入").size(18).weight("bold")
                Spacer()
                count_badge = Badge("已录入 5 个标签", variant="secondary")
                add_btn = SecondaryButton("+ 追加标签").padding((10, 4)).height(28)

            with Card(padding=16, gap=10, fill=True):
                Text("输入文本后按 Enter 或逗号生成圆角胶囊，按 Backspace 或点击 × 删除：").size(12).muted()
                tags = TagInput(
                    tags=["Rust", "PyO3", "FLTK", "Cross-Platform", "4x4-MSAA"],
                    placeholder="输入新标签按回车...",
                    max_tags=12,
                )

    tags.on_change(lambda _e: count_badge.set_text(f"已录入 {len(tags.tags)} 个标签"))
    add_btn.on_click(
        lambda _e: (
            tags.add_tag(f"Tag-{len(tags.tags) + 1}"),
            count_badge.set_text(f"已录入 {len(tags.tags)} 个标签"),
        )
    )
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
