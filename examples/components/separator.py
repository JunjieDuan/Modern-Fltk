"""Separator 分割线组件示例：展示水平分割线与工具栏内联垂直分割线。

运行方式：
  python -m examples.components.separator
"""

from __future__ import annotations

from modernfltk import App, Badge, Button, Card, Flex, Separator, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Separator 分割线组件", width=580, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Card(padding=18, gap=12, fill=True):
                Text("ModernFltk 渲染引擎").size(16).weight("bold")
                Text("基于 Rust 安全封装与 4×4 超采样抗锯齿自绘管线。").size(13).muted()

                # 水平 1px 分割线
                Separator.horizontal()

                # 行内垂直 1px 分割线
                with Flex.row(align="center", gap=12, height=28, fill=False):
                    Badge("Rust 1.80+", variant="secondary")
                    Separator.vertical()
                    Badge("Python 3.10+", variant="secondary")
                    Separator.vertical()
                    Button("查看文档", variant="ghost").padding((8, 3)).height(26)
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
