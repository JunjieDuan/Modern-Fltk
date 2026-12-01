"""SplitPane 可拖拽分割面板示例：展示左右/上下分栏、双击复位与边缘吸附折叠（collapsible）。

运行方式：
  python -m examples.components.split_pane
"""

from __future__ import annotations

from modernfltk import App, Badge, Button, Card, Flex, SecondaryButton, Spacer, SplitPane, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="SplitPane 分割面板组件", width=680, height=340) as win:
        with Flex.column(padding=18, gap=10, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("SplitPane 可拖拽分栏").size(16).weight("bold")
                Spacer()
                ratio_badge = Badge("比例: 36%", variant="secondary")
                toggle_btn = SecondaryButton("折叠/展开左栏").padding((10, 4)).height(28)
                reset_btn = Button("复位比例", variant="outline").padding((10, 4)).height(28)

            with SplitPane(direction="horizontal", ratio=0.36, min_pane_size=120, collapsible=True, fill=True) as split:
                with Card(padding=14, gap=8, fill=True):
                    Badge("左侧导航面板", variant="default")
                    Text("拖拽右侧把手调整宽度，或双击把手一键恢复 36% 初始比例。").size(12).muted()

                with SplitPane(direction="vertical", ratio=0.58, min_pane_size=70, fill=True):
                    with Card(padding=14, gap=6, fill=True):
                        Text("右上方主编辑工作区（嵌套垂直 SplitPane）").size(14).weight("bold")
                        Text("支持水平与垂直无限组合构建 IDE 级多栏界面。").size(12).muted()
                    with Card(padding=12, gap=4, fill=True):
                        Text("右下方终端输出面板").size(12).mono().color("primary")

    split.on_change(
        lambda _e: ratio_badge.set_text(
            "已折叠" if split.is_collapsed else f"比例: {round(split.ratio * 100)}%"
        )
    )
    toggle_btn.on_click(
        lambda _e: (
            split.expand() if split.is_collapsed else split.collapse("first"),
            ratio_badge.set_text("已折叠" if split.is_collapsed else f"比例: {round(split.ratio * 100)}%"),
        )
    )
    reset_btn.on_click(lambda _e: (split.reset(), ratio_badge.set_text(f"比例: {round(split.ratio * 100)}%")))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
