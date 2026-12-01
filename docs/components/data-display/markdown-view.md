# MarkdownView Markdown 视图

零 WebView 依赖的纯 Rust 富文本 Markdown 渲染器，原生支持 `.stream_chunk` AI 增量推流。

---

## 何时使用

- 渲染内置帮助文档、发行说明或大模型流式对话回答。

---

## 运行效果预览

![MarkdownView Markdown 视图](../../assets/screenshots/components/markdown_view.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.markdown_view`
- **独立源码**：[`examples/components/markdown_view.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/markdown_view.py)

```python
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
```

---

## API 参考

### 构造函数

```python
MarkdownView(markdown: str = '', scrollable: bool = True)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `markdown` | `str` | `''` | 初始 Markdown 源码字符串 |
| `scrollable` | `bool` | `True` | 是否内置垂直滚动容器 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_markdown` | `.set_markdown(markdown: str)` | `MarkdownView` | 替换完整 Markdown 文档并重新排版 |
| `.append_markdown` | `.append_markdown(chunk: str)` | `MarkdownView` | 在末尾追加一段完整 Markdown 内容 |
| `.stream_chunk` | `.stream_chunk(chunk: str)` | `MarkdownView` | 增量推入流式 Token 文本片段（专为大模型流式输出优化） |
| `.scroll_to_top` | `.scroll_to_top()` | `MarkdownView` | 滚动至内容最顶部 |
| `.scroll_to_bottom` | `.scroll_to_bottom()` | `MarkdownView` | 滚动至内容最底部 |
| `.width` | `.width(width: int)` | `MarkdownView` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `MarkdownView` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float = 1.0)` | `MarkdownView` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `MarkdownView` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `MarkdownView` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `MarkdownView` | 绑定鼠标悬停圆角气泡提示文案 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `MarkdownView` | 为当前组件绑定右键上下文弹出菜单 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.markdown` | `str` | 当前 Markdown 原始文本字符串 |
| `.block_count` | `int` | 解析生成的富文本排版块数量 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

