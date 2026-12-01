"""SegmentedControl 分段胶囊控制器示例：展示多维度紧凑视图/时间窗切换。

运行方式：
  python -m examples.components.segmented_control
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, SegmentedControl, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="SegmentedControl 分段控制器", width=620, height=270) as win:
        with Flex.column(padding=20, gap=14, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("SegmentedControl 分段胶囊切换器").size(18).weight("bold")
                Spacer()
                summary = Badge("1H · 折线图", variant="default")

            with Card(padding=16, gap=12, fill=True):
                with Flex.row(align="center", gap=12, fill=False):
                    Text("时间跨度：").size(13).width(80)
                    span_seg = SegmentedControl(["15M", "1H", "24H", "7D", "30D"], value="1H")

                with Flex.row(align="center", gap=12, fill=False):
                    Text("图表类型：").size(13).width(80)
                    kind_seg = SegmentedControl(["折线图", "柱状图", "面积图"], value="折线图")

    def sync() -> None:
        summary.set_text(f"{span_seg.value} · {kind_seg.value}")

    span_seg.on_change(lambda _e: sync())
    kind_seg.on_change(lambda _e: sync())
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
