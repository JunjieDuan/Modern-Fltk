"""CodeBlock 语法高亮代码框组件示例：展示多语言词法着色、行号栏、一键复制与日志追加。

运行方式：
  python -m examples.components.code_block
"""

from __future__ import annotations

from modernfltk import App, CodeBlock, Flex, SegmentedControl, Spacer, Text, Window

PY_CODE = '''from modernfltk import App, Window, PrimaryButton

app = App(theme="zinc-dark")
with Window("Demo", width=400, height=200) as win:
    PrimaryButton("Launch", icon="zap").on_click(
        lambda ev: print("Clicked:", ev.widget_id)
    )
app.run()'''

LOG_TEXT = """[12:00:01] INFO  Starting ModernFltk worker pool (threads=8)
[12:00:02] WARN  Cache miss on shard-03, fetching from primary
[12:00:03] ERROR Upstream timeout on 10.0.4.12:5432, retrying...
[12:00:04] INFO  Failover completed in 14.2ms"""


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="CodeBlock 语法高亮代码框", width=680, height=320) as win:
        with Flex.column(padding=18, gap=10, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("CodeBlock 多语言代码与日志高亮").size(17).weight("bold")
                Spacer()
                lang_seg = SegmentedControl(["Python", "Log 日志"], value="Python")

            viewer = CodeBlock(
                code=PY_CODE,
                language="python",
                line_numbers=True,
                copyable=True,
                font_size=13,
            ).flex(1.0)

    lang_seg.on_change(
        lambda _e: viewer.set_code(
            PY_CODE if lang_seg.value == "Python" else LOG_TEXT,
            language="python" if lang_seg.value == "Python" else "log",
        )
    )
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
