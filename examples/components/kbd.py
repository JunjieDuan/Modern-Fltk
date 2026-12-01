"""Kbd 键盘快捷键徽章组件示例：展示单键与多键组合键帽渲染。

运行方式：
  python -m examples.components.kbd
"""

from __future__ import annotations

from modernfltk import App, Card, Flex, Kbd, Separator, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    shortcuts = [
        ("打开全局命令面板", "Ctrl+K"),
        ("格式化当前代码文档", "Shift+Alt+F"),
        ("保存所有工作区更改", "Ctrl+S"),
        ("关闭当前模态浮层", "Esc"),
    ]

    with Window(title="Kbd 键盘按键组件", width=540, height=300) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("Kbd 快捷键键帽").size(18).weight("bold")
            with Card(padding=16, gap=10, fill=True):
                for idx, (desc, keys) in enumerate(shortcuts):
                    if idx > 0:
                        Separator()
                    with Flex.row(align="center", gap=10, fill=False):
                        Text(desc).size(13)
                        Spacer()
                        Kbd(keys)
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
