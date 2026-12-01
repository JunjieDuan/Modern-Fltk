"""Window 顶层窗口组件示例：展示最小尺寸限制、窗口居中、快捷键绑定与关闭拦截。

运行方式：
  python -m examples.components.window
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Kbd, PrimaryButton, SecondaryButton, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Window 应用窗口示例", width=620, height=300, resizable=True) as win:
        win.min_size(480, 240).icon("layers")

        with Flex.column(padding=20, gap=14, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Window 顶层双缓冲窗口").size(18).weight("bold")
                Spacer()
                info_badge = Badge(f"尺寸: {win.bounds[2]}×{win.bounds[3]}", variant="secondary")

            with Card(padding=16, gap=10, fill=True):
                Text("支持特性：最小尺寸约束 min_size(480, 240)、窗口级快捷键、文件拖入与位置记忆。").size(13).muted()
                with Flex.row(align="center", gap=10, fill=False):
                    center_btn = PrimaryButton("窗口屏幕居中")
                    title_btn = SecondaryButton("更新窗口标题")
                    Spacer()
                    Kbd("Ctrl+J")

    center_btn.on_click(lambda _e: (win.center(), info_badge.set_text("已居中")))
    title_btn.on_click(lambda _e: (win.set_title("Window · 标题已动态更新"), info_badge.set_text("标题已更新")))
    win.shortcut("Ctrl+J", lambda _e: info_badge.set_text("捕获快捷键 Ctrl+J"))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
