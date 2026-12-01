"""Avatar 头像组件示例：展示圆形/方形首字头像、自定义底色与四种在线状态圆点。

运行方式：
  python -m examples.components.avatar
"""

from __future__ import annotations

from modernfltk import App, Avatar, Card, Flex, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    users = [
        ("张伟", "circle", "online", "#3B82F6", "在线 Online"),
        ("Alice", "circle", "busy", "#EF4444", "忙碌 Busy"),
        ("佐藤", "square", "away", "#F59E0B", "离开 Away"),
        ("Bot", "square", "offline", "#64748B", "离线 Offline"),
    ]

    with Window(title="Avatar 头像组件", width=580, height=250) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("Avatar 用户与智能体头像").size(18).weight("bold")
            with Card(padding=20, justify="center", fill=True):
                with Flex.row(gap=28, align="center", justify="center", fill=False):
                    for name, shape, status, color, label in users:
                        with Flex.column(align="center", gap=6, fill=False):
                            Avatar(text=name, size=46, shape=shape, status=status, color=color)
                            Text(label).size(12).muted()
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
