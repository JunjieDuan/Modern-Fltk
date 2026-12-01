"""Input 单行输入框组件示例：展示常规文本、密码掩码、等宽只读模式与实时回车提交回调。

运行方式：
  python -m examples.components.input
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Input, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Input 单行输入框", width=580, height=330) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Input 单行输入框").size(18).weight("bold")
                Spacer()
                echo = Badge("实时监听中", variant="secondary")

            with Card(padding=16, gap=10, fill=True):
                Text("1. 标准输入（支持 placeholder 与回车 on_submit）：").size(12).muted()
                user_in = Input(value="junjie.duan", placeholder="请输入用户名...")

                Text("2. 密码掩码模式（password=True）：").size(12).muted()
                pwd_in = Input(value="mfltk-2026", password=True, placeholder="请输入访问密码...")

                Text("3. 等宽只读模式（mono=True, readonly=True）：").size(12).muted()
                Input(value="https://api.modernfltk.dev/v1/health", readonly=True, mono=True)

    user_in.on_change(lambda ev: echo.set_text(f"输入中: {ev.value}"))
    user_in.on_submit(lambda ev: echo.variant("success").set_text(f"回车提交: {ev.value}"))
    pwd_in.on_change(lambda ev: echo.set_text(f"密码长度: {len(str(ev.value or ''))} 位"))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
