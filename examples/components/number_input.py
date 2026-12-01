"""NumberInput 数字步进输入框示例：展示整数范围钳制、小数精度控制与右侧 -/+ 步进按钮。

运行方式：
  python -m examples.components.number_input
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, NumberInput, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="NumberInput 数字输入框", width=560, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("NumberInput 数字输入框").size(18).weight("bold")
                Spacer()
                val_badge = Badge("线程: 8 | 温度: 0.70", variant="default")

            with Card(padding=16, gap=14, fill=True):
                with Flex.row(align="center", gap=12, fill=False):
                    Text("并发工作线程数（整数 1～64，步长 1）：").size(13)
                    Spacer()
                    workers = NumberInput(value=8, min=1, max=64, step=1, precision=0).width(140)

                with Flex.row(align="center", gap=12, fill=False):
                    Text("采样温度系数（2 位小数 0.00～2.00）：").size(13)
                    Spacer()
                    temp = NumberInput(value=0.70, min=0.0, max=2.0, step=0.05, precision=2).width(140)

    def sync() -> None:
        val_badge.set_text(f"线程: {int(workers.value)} | 温度: {temp.value:.2f}")

    workers.on_change(lambda _e: sync())
    temp.on_change(lambda _e: sync())
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
