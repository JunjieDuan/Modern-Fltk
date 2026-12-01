"""Badge 状态徽标组件示例：展示 6 种语义色彩变体、动态文案更新与自定义圆角。

运行方式：
  python -m examples.components.badge
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Badge 徽标胶囊组件", width=620, height=250) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("Badge 状态徽标胶囊").size(18).weight("bold")
            with Card(padding=18, gap=14, fill=True):
                Text("6 种内置语义变体（4×4 超采样全圆角胶囊）：").size(12).muted()
                with Flex.row(gap=10, align="center", fill=False):
                    Badge("Default", variant="default")
                    Badge("Secondary", variant="secondary")
                    Badge("Outline", variant="outline")
                    Badge("Success 正常", variant="success")
                    Badge("Warning 预警", variant="warning")
                    Badge("Danger 故障", variant="danger")

                Text("自定义小圆角方形徽标（.radius(4)）：").size(12).muted()
                with Flex.row(gap=10, align="center", fill=False):
                    Badge("v1.3.0-RC", variant="outline").radius(4)
                    Badge("PRODUCTION", variant="default").radius(4)
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
