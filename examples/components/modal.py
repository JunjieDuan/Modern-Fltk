"""Modal 自定义模态窗口组件示例：展示带任意声明式表单布局的模态子对话框。

运行方式：
  python -m examples.components.modal
"""

from __future__ import annotations

from modernfltk import (
    App,
    Badge,
    Card,
    Flex,
    FormField,
    Input,
    Modal,
    PrimaryButton,
    SecondaryButton,
    Spacer,
    Text,
    Window,
)


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Modal 模态对话框组件", width=580, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Modal 自定义模态子窗口").size(18).weight("bold")
                Spacer()
                res_badge = Badge("点击下方按钮弹出模态框", variant="secondary")

            with Card(padding=18, gap=12, fill=True):
                Text("与系统固定样式对话框不同，Modal 允许在模态窗口中自由编排任意复杂表单、图表或分栏容器：").size(12).muted()
                open_btn = PrimaryButton("打开新建分支 Modal", icon="plus").width(180)

    def show_modal() -> None:
        with Modal(title="新建发布分支", width=380, height=230, corner_radius=8) as dlg:
            with Flex.column(padding=18, gap=12, fill=True):
                with FormField(label="分支名称", required=True):
                    branch_in = Input(value="release/v1.3.0")
                Spacer()
                with Flex.row(gap=8, justify="end", fill=False):
                    SecondaryButton("取消").on_click(lambda _e: dlg.close())
                    PrimaryButton("确认创建", icon="check").on_click(
                        lambda _e: (
                            res_badge.variant("success").set_text(f"已创建: {branch_in.value}"),
                            dlg.close(),
                        )
                    )

    open_btn.on_click(lambda _e: show_modal())
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
