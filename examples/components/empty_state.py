"""EmptyState 空状态占位组件示例：展示图标底衬、说明文案与主引导动作按钮。

运行方式：
  python -m examples.components.empty_state
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, EmptyState, Flex, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="EmptyState 空状态组件", width=580, height=340) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("EmptyState 空数据引导占位").size(18).weight("bold")
                Spacer()
                status = Badge("等待创建首条数据", variant="secondary")

            with Card(padding=12, fill=True):
                empty = EmptyState(
                    title="当前工作区暂无部署流水线",
                    description="连接您的 Git 仓库并创建第一条自动化构建与发布任务。",
                    icon="inbox",
                    action_label="立即创建流水线",
                ).flex(1.0)

    empty.on_action(lambda _e: status.variant("success").set_text("已触发主引导动作"))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
