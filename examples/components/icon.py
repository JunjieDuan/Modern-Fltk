"""Icon 矢量图标组件示例：展示内置主题自适应矢量图标、尺寸缩放与语义着色。

运行方式：
  python -m examples.components.icon
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Grid, Icon, Spacer, Text, Window

INLINE_SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <polygon points="12,2 22,20 2,20" fill="#3B82F6"/>
</svg>"""


def build_demo(app: App) -> Window:
    _ = app
    icons = [
        ("search", "primary"), ("settings", "foreground"), ("check", "success"),
        ("warning", "warning"), ("trash", "danger"), ("folder", "primary"),
        ("file", "foreground"), ("database", "primary"), ("terminal", "success"),
        ("activity", "warning"), ("globe", "primary"), ("bell", "foreground"),
        ("layers", "primary"), ("cpu", "success"), ("server", "foreground"),
        ("zap", "warning"), ("lock", "danger"), ("calendar", "primary"),
    ]

    with Window(title="Icon 图标组件", width=660, height=360) as win:
        with Flex.column(padding=20, gap=14, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Icon 矢量图标").size(18).weight("bold")
                Spacer()
                Badge(f"内置 {len(Icon.available_icons())} 种矢量图标", variant="secondary")

            with Card(padding=16, gap=14, fill=True):
                with Grid(columns=6, gap=12):
                    for name, color in icons:
                        with Flex.column(align="center", gap=4, fill=False):
                            Icon(name, size=20, color=color).tooltip(name)
                            Text(name).size(11).muted().align("center")

                with Flex.row(align="center", gap=12, fill=False):
                    Text("多尺寸对比与内联 SVG：").size(12).muted()
                    Icon("zap", size=14, color="primary")
                    Icon("zap", size=20, color="primary")
                    Icon("zap", size=26, color="primary")
                    Icon(INLINE_SVG, size=22)

    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
