"""Text 文本排版组件示例：展示字号层级、字重、弱化色、等宽代码体、语义颜色与自动折行。

运行方式：
  python -m examples.components.text
"""

from __future__ import annotations

from modernfltk import App, Card, Flex, Separator, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Text 文本排版组件", width=640, height=340) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Card(padding=18, gap=10, fill=True):
                Text("24px Bold 一级标题 (Heading)").size(24).weight("bold")
                Text("16px Medium 二级小节标题 (Subheading)").size(16).weight("medium")
                Separator()
                Text("14px 正文段落：当父容器宽度缩放时，Text 会自动测量并折行计算所需高度，避免传统桌面框架常见的文字截断。").size(14)
                Text("12px Muted 辅助说明文本（自动映射当前主题的 muted_foreground 色值）").size(12).muted()
                Text("mono=True 等宽字体：cargo build --release --features extension-module").size(12).mono().color("primary")
                with Flex.row(gap=16, fill=False):
                    Text("Success 成功态").size(13).weight("bold").color("success")
                    Text("Warning 警告态").size(13).weight("bold").color("warning")
                    Text("Danger 危险态").size(13).weight("bold").color("danger")
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
