"""Steps 步骤条向导组件示例：展示水平流程向导、节点点击跳转与正常/完成/异常状态切换。

运行方式：
  python -m examples.components.steps
"""

from __future__ import annotations

from modernfltk import App, Button, Card, Flex, PrimaryButton, SegmentedControl, Spacer, Steps, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Steps 步骤条组件", width=740, height=280) as win:
        with Flex.column(padding=20, gap=14, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Steps 流程向导步骤条").size(18).weight("bold")
                Spacer()
                status_seg = SegmentedControl(["process", "finish", "error"], value="process")

            with Card(padding=18, gap=16, fill=True):
                wizard = Steps(
                    items=[
                        ("配置数据源", "填写数据库连接串"),
                        ("字段映射", "校验主键与类型约束"),
                        ("灰度同步", "正在同步增量分片"),
                        ("正式切流", "全量读写切换上线"),
                    ],
                    current=2,
                    clickable=True,
                )

                with Flex.row(align="center", gap=8, fill=False):
                    step_txt = Text("当前所处阶段：第 3 步（支持直接点击上方圆圈跳步）").size(12).muted()
                    Spacer()
                    prev_btn = Button("上一步", variant="outline")
                    next_btn = PrimaryButton("下一步")

    wizard.on_change(lambda ev: step_txt.set_text(f"当前所处阶段：第 {(ev.index or 0) + 1} 步"))
    prev_btn.on_click(lambda _e: (wizard.prev(), step_txt.set_text(f"当前所处阶段：第 {wizard.current + 1} 步")))
    next_btn.on_click(lambda _e: (wizard.next(), step_txt.set_text(f"当前所处阶段：第 {wizard.current + 1} 步")))
    status_seg.on_change(lambda _e: wizard.set_status(status_seg.value))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
