"""Slider 单值滑块组件示例：展示连续数值滑块、离散步长滑块与方向键微调。

运行方式：
  python -m examples.components.slider
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Slider, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Slider 滑块组件", width=560, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("Slider 数值滑块").size(18).weight("bold")
            with Card(padding=18, gap=12, fill=True):
                with Flex.row(align="center", fill=False):
                    Text("主输出音量（步长 1%）：").size(13)
                    Spacer()
                    vol_badge = Badge("68%", variant="default")
                vol = Slider(min=0.0, max=100.0, value=68.0, step=1.0)

                with Flex.row(align="center", fill=False):
                    Text("推理并发批次大小（步长 8）：").size(13)
                    Spacer()
                    batch_badge = Badge("32", variant="secondary")
                batch = Slider(min=8.0, max=64.0, value=32.0, step=8.0)

    vol.on_change(lambda _e: vol_badge.set_text(f"{int(vol.value)}%"))
    batch.on_change(lambda _e: batch_badge.set_text(f"{int(batch.value)}"))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
