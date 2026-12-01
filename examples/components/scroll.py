"""Scroll 滚动视图容器示例：展示纵向滚动视口、胶囊细滚动条与编程式滚顶/滚底。

运行方式：
  python -m examples.components.scroll
"""

from __future__ import annotations

from modernfltk import App, Badge, Button, Card, Flex, Scroll, SecondaryButton, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Scroll 滚动视图组件", width=620, height=340) as win:
        with Flex.column(padding=18, gap=10, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Scroll 滚动视口").size(16).weight("bold")
                Spacer()
                top_btn = Button("滚回顶部", variant="outline").padding((10, 4)).height(28)
                bot_btn = SecondaryButton("滚到底部").padding((10, 4)).height(28)

            with Scroll(direction="vertical", padding=4, gap=8, fill=True) as scroller:
                for i in range(1, 9):
                    with Card(padding=12, gap=4):
                        with Flex.row(align="center", gap=8, fill=False):
                            Badge(f"#{i:02d}", variant="outline")
                            Text(f"可滚动日志卡片条目 {i}").size(13).weight("bold")
                            Spacer()
                            Text("胶囊无箭头滚动条").size(11).muted()

    top_btn.on_click(lambda _e: scroller.scroll_to_top())
    bot_btn.on_click(lambda _e: scroller.scroll_to_bottom())
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
