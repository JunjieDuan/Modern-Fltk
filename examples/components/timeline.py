"""Timeline 纵向时间轴组件示例：展示带语义颜色节点、时间戳与自动折行测高的事件流。

运行方式：
  python -m examples.components.timeline
"""

from __future__ import annotations

from modernfltk import App, Card, Flex, PrimaryButton, Spacer, Text, Timeline, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Timeline 时间轴组件", width=600, height=340) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Timeline 纵向事件时间轴").size(18).weight("bold")
                Spacer()
                add_btn = PrimaryButton("+ 追加新节点").padding((10, 4)).height(28)

            with Card(padding=18, fill=True):
                tl = Timeline(
                    items=[
                        ("创建生产发布单 #2048", "申请人：张伟 · 关联版本 v1.3.0", "09:15", "default"),
                        ("静态安全与类型检查通过", "Clippy 零警告 + mypy --strict 全绿", "09:24", "success"),
                        ("灰度金丝雀流量观察", "10% 生产节点已切流，P99 延迟 1.4ms", "09:40", "warning"),
                    ]
                ).flex(1.0)

    add_btn.on_click(
        lambda _e: tl.add(
            f"全量发布阶段 #{tl.count + 1}",
            "全球边缘集群同步完成。",
            time="10:00",
            variant="success",
        )
    )
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
