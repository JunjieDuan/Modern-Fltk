"""Spinner 旋转加载指示器组件示例：展示多尺寸/自定义颜色旋转圆弧与可见性感知自动休眠。

运行方式：
  python -m examples.components.spinner
"""

from __future__ import annotations

from modernfltk import App, Card, Flex, SecondaryButton, Spacer, Spinner, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Spinner 加载旋转器", width=580, height=240) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Spinner 旋转加载指示器").size(18).weight("bold")
                Spacer()
                toggle_btn = SecondaryButton("暂停 / 恢复旋转").padding((10, 4)).height(28)

            with Card(padding=20, gap=14, justify="center", fill=True):
                with Flex.row(gap=24, align="center", fill=False):
                    sp_main = Spinner(size=24, label="正在拉取远端镜像层...").width(220)
                    Spinner(size=20, label="校验中", color="success").width(120)
                    Spinner(size=18, color="warning").width(40)
                Text("当所在标签页被切走或窗口最小化时自动停表休眠（后台 0% CPU 占用）。").size(12).muted()

    toggle_btn.on_click(lambda _e: sp_main.set_spinning(not sp_main.is_spinning))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
