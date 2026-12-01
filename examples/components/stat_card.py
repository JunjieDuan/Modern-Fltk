"""StatCard 统计指标卡组件示例：展示大号主指标、语义涨跌胶囊、着色图标与内嵌迷你趋势线。

运行方式：
  python -m examples.components.stat_card
"""

from __future__ import annotations

from modernfltk import App, Flex, Grid, StatCard, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="StatCard 统计指标卡", width=740, height=240) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("StatCard 核心 KPI 指标卡片").size(18).weight("bold")
            with Grid(columns=3, gap=12, fill=True):
                StatCard(
                    title="实时网关吞吐",
                    value="28,450",
                    delta="+14.2% 环比",
                    trend="up",
                    subtitle="双活集群健康",
                    icon="zap",
                    sparkline=[18, 21, 19, 23, 25, 27, 28.4],
                )
                StatCard(
                    title="P99 响应延迟",
                    value="1.82 ms",
                    delta="-0.34 ms",
                    trend="up",
                    subtitle="零拷贝通道已开启",
                    icon="activity",
                    sparkline=[2.6, 2.4, 2.2, 2.0, 1.9, 1.85, 1.82],
                )
                StatCard(
                    title="错误重试队列",
                    value="23",
                    delta="+5 峰值波动",
                    trend="down",
                    subtitle="正在自动重放",
                    icon="warning",
                    sparkline=[8, 9, 12, 11, 16, 19, 23],
                )
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
