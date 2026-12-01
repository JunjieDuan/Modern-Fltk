# CodeBlock 代码高亮框

纯 Rust 多语言词法着色代码与日志视图，内置行号槽、一键复制与 `.append_line` 流式追加。

---

## 何时使用

- 展示配置源码、SQL/Python/Rust 代码片段或实时滚动彩色日志流。

---

## 运行效果预览

![CodeBlock 代码高亮框](../../assets/screenshots/components/code_block.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.code_block`
- **独立源码**：[`examples/components/code_block.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/code_block.py)

```python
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
```

---

## API 参考

### 构造函数

```python
CodeBlock(code: str = '', language: CodeLanguageValue | str = 'text', line_numbers: bool = True, copyable: bool = True, wrap: bool = False, font_size: int = 13)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `code` | `str` | `''` | 初始代码或日志文本 |
| `language` | `CodeLanguageValue \| str` | `'text'` | 语法高亮语言（`'python'` / `'rust'` / `'json'` / `'toml'` / `'sql'` / `'bash'` / `'log'`） |
| `line_numbers` | `bool` | `True` | 是否显示左侧行号槽 |
| `copyable` | `bool` | `True` | 是否在右上角显示一键复制按钮 |
| `wrap` | `bool` | `False` | 超长单行是否自动折行显示 |
| `font_size` | `int` | `13` | 代码字体逻辑像素字号 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_code` | `.set_code(code: str, language: CodeLanguageValue \| str \| None = None)` | `CodeBlock` | 替换代码块内容并可选切换语法高亮语言 |
| `.set_language` | `.set_language(language: CodeLanguageValue \| str)` | `CodeBlock` | 切换代码块词法高亮语言 |
| `.append_line` | `.append_line(line: str, auto_scroll: bool = True)` | `CodeBlock` | 在代码/日志框末尾追加一行并可选自动滚底 |
| `.clear` | `.clear()` | `CodeBlock` | 清空全部子元素、列表项、标签或通知 |
| `.copy_to_clipboard` | `.copy_to_clipboard()` | `None` | 将当前完整代码复制到系统剪贴板 |
| `.width` | `.width(width: int)` | `CodeBlock` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `CodeBlock` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float = 1.0)` | `CodeBlock` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `CodeBlock` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `CodeBlock` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `CodeBlock` | 绑定鼠标悬停圆角气泡提示文案 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `CodeBlock` | 为当前组件绑定右键上下文弹出菜单 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.code` | `str` | 代码块当前完整文本字符串 |
| `.language` | `str` | 代码块当前语法高亮语言标识 |
| `.line_count` | `int` | 代码块总行数 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

