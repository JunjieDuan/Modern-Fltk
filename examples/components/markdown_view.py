"""MarkdownView 流式 Markdown 视图组件示例：展示富文本块级排版与 .stream_chunk() 增量推流。

运行方式：
  python -m examples.components.markdown_view
"""

from __future__ import annotations

from modernfltk import App, Flex, MarkdownView, PrimaryButton, Spacer, Text, Window

DOC_MD = """## ModernFltk 原生 Markdown 渲染

无需引入浏览器内核，由 **Rust 2D 排版引擎** 直接绘制结构化技术文档与 AI 回复：

- 支持多级标题、**粗体文本** 与行内代码胶囊如 `app.spawn(worker)`
- 支持无序/有序列表自动缩进与左侧引用竖条
- 支持语法高亮围栏代码块：

```python
md.stream_chunk("增量追加 AI 回复片段...")
```

> 点击右上角按钮体验流式增量追加并自动平滑滚动到底部。
"""


def build_demo(app: App) -> Window:
    _ = app
    step = 0
    with Window(title="MarkdownView 文档视图", width=660, height=380) as win:
        with Flex.column(padding=18, gap=10, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("MarkdownView 流式富文本渲染").size(17).weight("bold")
                Spacer()
                stream_btn = PrimaryButton("追加流式片段", icon="plus").padding((10, 4)).height(28)

            md = MarkdownView(markdown=DOC_MD, scrollable=True).flex(1.0)

    def push_chunk() -> None:
        nonlocal step
        step += 1
        md.stream_chunk(f"\n- **流式块 #{step}**：已完成毫秒级增量测量与自动滚底。")
        md.scroll_to_bottom()

    stream_btn.on_click(lambda _e: push_chunk())
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
