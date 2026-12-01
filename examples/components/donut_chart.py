"""DonutChart 环形占比图组件示例：展示中心汇总标题、右侧百分比图例与极坐标扇区悬停。

运行方式：
  python -m examples.components.donut_chart
"""

from __future__ import annotations

from modernfltk import App, DonutChart, Flex, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="DonutChart 环形占比图", width=560, height=320) as win:
        with Flex.column(padding=18, gap=10, fill=True):
            Text("DonutChart 环形占比图").size(18).weight("bold")
            DonutChart(
                slices=[
                    ("大模型推理", 46.0, "#3B82F6"),
                    ("向量检索库", 28.0, "#10B981"),
                    ("网关鉴权", 16.0, "#F59E0B"),
                    ("冷备归档", 10.0, "#8B5CF6"),
                ],
                title="集群算力分配占比（鼠标悬停扇区自动高亮放大）",
                center_text="100%",
                center_subtext="4 类核心负载",
                thickness_ratio=0.38,
            ).flex(1.0)
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
