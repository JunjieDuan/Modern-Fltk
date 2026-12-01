"""Dialog 系统原生对话框组件示例：展示消息提示、二次确认与系统文件/目录选取对话框。

运行方式：
  python -m examples.components.dialog
"""

from __future__ import annotations

from modernfltk import App, Badge, Button, Card, Dialog, Flex, PrimaryButton, SecondaryButton, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Dialog 原生系统对话框", width=620, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Dialog 原生模态对话框").size(18).weight("bold")
                Spacer()
                result = Badge("等待调用", variant="secondary")

            with Card(padding=18, gap=12, fill=True):
                Text("直接调用操作系统原生消息框与文件选取器（阻塞等待用户响应并返回强类型结果）：").size(12).muted()
                with Flex.row(gap=10, align="center", fill=False):
                    b_info = PrimaryButton("Dialog.info", icon="info")
                    b_conf = SecondaryButton("Dialog.confirm", icon="check")
                    b_file = Button("Dialog.open_file", variant="outline", icon="folder")

    b_info.on_click(lambda _e: Dialog.info("配置校验全部通过！", title="系统提示"))
    b_conf.on_click(
        lambda _e: result.set_text(
            "确认结果: True" if Dialog.confirm("是否立即重启网关服务？", title="二次确认") else "确认结果: False"
        )
    )
    b_file.on_click(
        lambda _e: result.set_text(f"选中文件: {Dialog.open_file(filter='*.py') or '已取消'}")
    )
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
