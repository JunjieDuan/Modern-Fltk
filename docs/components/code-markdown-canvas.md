# 13. 语法高亮代码框、流式 Markdown 与 2D 矢量画布

本专题介绍开发者工具、AI 客户端与工业仿真软件最常使用的三大专业控件：`CodeBlock`、`MarkdownView` 与 `Canvas`（`DrawContext`）。

![代码高亮、Markdown 与 2D 画布运行截图](../assets/screenshots/13_code_markdown_canvas.png)

- **交互示例运行**：`python -m examples.components.code_markdown_canvas`
- **完整源码**：[`examples/components/code_markdown_canvas.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/code_markdown_canvas.py)

---

## `CodeBlock` — 多语言语法高亮代码与实时日志视图

纯 Rust 词法着色引擎（严格按 UTF-8 字符边界对齐，中日韩注释绝不错位！），内置行号栏与右上角一键 `复制` 按钮：

- **支持语言（`language`）**：`"python"`、`"rust"`、`"json"`、`"toml"`、`"sql"`、`"bash"`、`"log"`（自动高亮 `INFO` / `WARN` / `ERROR` 日志等级！）、`"text"`。
- **实时流式日志追加**：调用 `.append_line(line, auto_scroll=True)` 可作为高性能实时构建/训练日志控制台。

```python
viewer = CodeBlock(
    code='def greet(name: str) -> str:\n    return f"Hello, {name}!"',
    language="python",
    line_numbers=True,
    copyable=True,
    wrap=False,
    font_size=13,
)

# 作为实时日志终端追加一行
viewer.set_language("log").clear()
viewer.append_line("[2026-12-01 12:00:01] INFO  Server listening on 0.0.0.0:8080")
viewer.append_line("[2026-12-01 12:00:05] WARN  High connection latency: 48ms")
```

---

## `MarkdownView` — 纯 Rust 流式 Markdown 渲染器

无需挂载上百 MB 的浏览器内核，直接由原生绘图原语渲染标题（`H1`～`H3`）、**粗体**、`行内代码胶囊`、引用竖条（`>`）、有序/无序列表、水平分割线以及带语法高亮的围栏代码块（` ```python ... ``` `）！

### AI 对话流式输出首选：`.stream_chunk(delta)`

```python
md = MarkdownView(markdown="## 智能助手回答\n\n", scrollable=True)

# 在 App.spawn 的 on_progress 或 App.post 中逐 Token 增量推入并平滑滚底：
md.stream_chunk("正在为您生成 **Rust + PyO3** 示例代码：\n```python\napp.run()\n```")
md.scroll_to_bottom()
```

---

## `Canvas` & `DrawContext` — 自定义 2D 矢量绘图画布

当标准组件无法满足诸如**可视化节点拓扑图、CAD 示意图、实时示波器或音轨时间线**等定制图形需求时，使用 `Canvas`：

!!! tip "栈帧安全设计"
    `DrawContext` 仅在 `on_draw(ctx)` 回调执行期间有效，从架构源头彻底杜绝了用户在渲染帧外部误调绘图指令导致的底层状态机错乱。

### `DrawContext` 完整绘图原语表

| 方法签名 | 功能说明 |
| :--- | :--- |
| `ctx.width` / `ctx.height` | 当前画布像素宽高 |
| `ctx.clear(color=None)` | 使用语义色或 `#RRGGBB` 清空画布底色 |
| `ctx.line(x1, y1, x2, y2, color=..., width=1)` | 绘制抗锯齿直线段 |
| `ctx.polyline([(x, y), ...], color=..., width=2, closed=False)` | 绘制连续折线、贝塞尔采样曲线或闭合多边形 |
| `ctx.rect(x, y, w, h, fill=..., border=..., border_width=1)` | 绘制填充/描边矩形 |
| `ctx.rounded_rect(x, y, w, h, radius=6, fill=..., border=...)` | 绘制 4×4 MSAA 超采样圆角矩形（非常适合绘制节点卡片！） |
| `ctx.circle(cx, cy, radius, fill=..., border=..., border_width=1)` | 绘制抗锯齿实心圆或描边圆环（端口锚点/探针） |
| `ctx.arc(...)` / `ctx.pie(...)` | 绘制圆弧或扇形 |
| `ctx.text(content, x, y, w=None, h=None, size=13, color=..., weight=..., mono=..., align=...)` | 绘制对齐文本 |
| `ctx.push_clip(x, y, w, h)` / `ctx.pop_clip()` | 压入/弹出局部裁剪矩形栈 |

### 鼠标与滚轮交互事件

`Canvas` 提供局部坐标级鼠标事件：`.on_click`、`.on_mouse_down`、`.on_mouse_move`、`.on_mouse_up`、`.on_wheel`，修改数据模型后调用 `canvas.redraw()` 即可触发下一帧重绘。完整工程实践可参考 [`examples/node_editor.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/node_editor.py)。
