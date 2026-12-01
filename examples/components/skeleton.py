"""Skeleton 呼吸占位骨架屏组件示例：展示首屏异步加载期间的卡片结构占位骨架。

运行方式：
  python -m examples.components.skeleton
"""

from __future__ import annotations

from modernfltk import App, Card, Flex, SecondaryButton, Skeleton, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Skeleton 骨架屏组件", width=580, height=270) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Skeleton 呼吸加载骨架屏").size(18).weight("bold")
                Spacer()
                anim_btn = SecondaryButton("切换呼吸动画").padding((10, 4)).height(28)

            with Card(padding=18, gap=12, fill=True):
                with Flex.row(align="center", gap=12, fill=False):
                    s_avatar = Skeleton(width=44, height=44, radius=22)
                    with Flex.column(gap=8, fill=False).flex(1.0):
                        Skeleton(width=180, height=16, radius=6)
                        Skeleton(width=280, height=14, radius=6)
                Skeleton(height=16, radius=6)
                Skeleton(height=48, radius=8)

    anim_btn.on_click(lambda _e: s_avatar.set_animated(not s_avatar.is_animated))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
