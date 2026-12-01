"""ComboBox 可搜索下拉框组件示例：展示实时关键字过滤、子串高亮与 allow_custom 自定义输入。

运行方式：
  python -m examples.components.combo_box
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, ComboBox, Flex, Spacer, Text, Window

_LAST_COMBO: ComboBox | None = None


def build_demo(app: App) -> Window:
    global _LAST_COMBO
    _ = app

    with Window(title="ComboBox 可搜索下拉框", width=600, height=380) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("ComboBox 可搜索自动补全").size(18).weight("bold")
                Spacer()
                model_badge = Badge("deepseek-r1-32b", variant="default")

            with Card(padding=18, gap=10, fill=True):
                Text("选择预设推理模型或输入自定义名称（allow_custom=True）：").size(13)
                combo = ComboBox(
                    options=[
                        "deepseek-r1-32b",
                        "deepseek-v3-0324",
                        "qwen-2.5-coder-32b",
                        "claude-4-sonnet",
                        "gpt-5-mini",
                        "llama-3.3-70b-instruct",
                    ],
                    value="deepseek-r1-32b",
                    allow_custom=True,
                )
                Spacer()

    combo.on_change(lambda ev: model_badge.set_text(str(ev.value or "未选择")))
    _LAST_COMBO = combo
    return win


def prepare_screenshot(app: App, _win: Window) -> None:
    if _LAST_COMBO is not None:
        _LAST_COMBO.open()
        app.flush()


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
