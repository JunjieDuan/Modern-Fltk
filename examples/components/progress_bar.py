"""ProgressBar 胶囊进度条组件示例：展示多尺寸高度、圆角进度轨道与动态数值更新。

运行方式：
  python -m examples.components.progress_bar
"""

from __future__ import annotations

from modernfltk import App, Badge, Button, Card, Flex, PrimaryButton, ProgressBar, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="ProgressBar 进度条组件", width=580, height=270) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("ProgressBar 圆角进度条").size(18).weight("bold")
                Spacer()
                pct_badge = Badge("当前进度: 68%", variant="default")

            with Card(padding=18, gap=12, fill=True):
                Text("主分片上传进度（height=12）：").size(12).muted()
                bar = ProgressBar(value=68.0, max=100.0).height(12)

                Text("紧凑顶部细进度条（height=6）：").size(12).muted()
                thin = ProgressBar(value=68.0, max=100.0).height(6)

                with Flex.row(gap=8, fill=False):
                    PrimaryButton("+15% 推进").on_click(
                        lambda _e: (
                            bar.set_value(min(100.0, bar.value + 15.0)),
                            thin.set_value(bar.value),
                            pct_badge.set_text(f"当前进度: {int(bar.value)}%"),
                        )
                    )
                    Button("重置归零", variant="outline").on_click(
                        lambda _e: (bar.set_value(0.0), thin.set_value(0.0), pct_badge.set_text("当前进度: 0%"))
                    )
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
