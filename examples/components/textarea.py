"""Textarea 多行文本域组件示例：展示多行自动折行编辑、无箭头胶囊滚动条与字数统计。

运行方式：
  python -m examples.components.textarea
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, SecondaryButton, Spacer, Text, Textarea, Window


def build_demo(app: App) -> Window:
    _ = app
    initial = (
        "ModernFltk 多行文本编辑域（Textarea）：\n"
        "1. 原生支持中文/日文输入法光标候选窗跟随与系统剪贴板快捷键；\n"
        "2. 内容超出可视高度时自动浮现无箭头现代胶囊细滚动条；\n"
        "3. 支持 mono=True 等宽模式、readonly 只读模式与表单 .invalid() 校验红框。"
    )

    with Window(title="Textarea 多行文本域", width=600, height=320) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Textarea 多行文本域").size(18).weight("bold")
                Spacer()
                counter = Badge(f"共 {len(initial)} 字符", variant="secondary")
                clear_btn = SecondaryButton("清空").padding((10, 4)).height(28)

            with Card(padding=12, fill=True):
                area = Textarea(value=initial, placeholder="请输入备注说明...").flex(1.0)

    area.on_change(lambda _e: counter.set_text(f"共 {len(area.value)} 字符"))
    clear_btn.on_click(lambda _e: (area.set_value(""), counter.set_text("共 0 字符")))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
