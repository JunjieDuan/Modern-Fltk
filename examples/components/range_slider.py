"""RangeSlider 区间双滑块组件示例：展示上下限双滑块拖拽与防交叉钳制。

运行方式：
  python -m examples.components.range_slider
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, RangeSlider, SecondaryButton, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="RangeSlider 区间双滑块", width=580, height=250) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("RangeSlider 区间双滑块").size(18).weight("bold")
                Spacer()
                reset_btn = SecondaryButton("重置为 20% ~ 80%").padding((10, 4)).height(28)

            with Card(padding=18, gap=12, fill=True):
                with Flex.row(align="center", fill=False):
                    Text("CPU 自动扩缩容触发阈值区间：").size(13)
                    Spacer()
                    lbl = Badge("25% ~ 85%", variant="default")
                rs = RangeSlider(min=0.0, max=100.0, value=(25.0, 85.0), step=5.0)
                Text("拖拽左右任一圆滑块实时返回 (low, high) 元组，上下限自动防越界交叉。").size(12).muted()

    def sync() -> None:
        lo, hi = rs.value
        lbl.set_text(f"{int(lo)}% ~ {int(hi)}%")

    def reset_range() -> None:
        rs.set_value(20.0, 80.0)
        sync()

    rs.on_change(lambda _e: sync())
    reset_btn.on_click(lambda _e: reset_range())
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
