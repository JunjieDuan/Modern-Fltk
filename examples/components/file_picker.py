"""FilePicker 文件选择器组件示例：展示打开/保存文件模式、扩展名过滤、长路径中间省略与一键清空。

运行方式：
  python -m examples.components.file_picker
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, FilePicker, Flex, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="FilePicker 文件选择器", width=620, height=280) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("FilePicker 文件路径选择器").size(18).weight("bold")
                Spacer()
                state_badge = Badge("支持 open / save 模式", variant="secondary")

            with Card(padding=18, gap=12, fill=True):
                Text("1. 打开模型权重文件（mode='open', filter='*.gguf'）：").size(12).muted()
                open_fp = FilePicker(
                    value="D:/workspace/models/deepseek-r1-distill-qwen-32b-q4_k_m.gguf",
                    mode="open",
                    filter="*.gguf\t*.safetensors",
                )

                Text("2. 选择导出报表保存位置（mode='save', filter='*.xlsx'）：").size(12).muted()
                save_fp = FilePicker(
                    value="",
                    placeholder="点击右侧浏览选择导出路径...",
                    mode="save",
                    filter="*.xlsx\t*.csv",
                )

    open_fp.on_change(lambda ev: state_badge.set_text(f"已选: {ev.value or '已清空'}"))
    save_fp.on_change(lambda ev: state_badge.set_text(f"导出至: {ev.value or '未指定'}"))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
