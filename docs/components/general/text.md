# Text 文本排版

支持随容器宽度自动折行测高（Height-for-Width）的排版组件，涵盖各级标题、正文、弱化说明与等宽代码字体。

---

## 何时使用

- 渲染大标题（`.size(20).weight('bold')`）、普通段落或灰色辅助说明（`.muted()`）。
- 展示终端命令、URL、键值或对齐数值时设置 `mono=True`。

---

## 运行效果预览

![Text 文本排版](../../assets/screenshots/components/text.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.text`
- **独立源码**：[`examples/components/text.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/text.py)

```python
from __future__ import annotations

from modernfltk import App, Card, Flex, Separator, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Text 文本排版组件", width=640, height=340) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Card(padding=18, gap=10, fill=True):
                Text("24px Bold 一级标题 (Heading)").size(24).weight("bold")
                Text("16px Medium 二级小节标题 (Subheading)").size(16).weight("medium")
                Separator()
                Text("14px 正文段落：当父容器宽度缩放时，Text 会自动测量并折行计算所需高度，避免传统桌面框架常见的文字截断。").size(14)
                Text("12px Muted 辅助说明文本（自动映射当前主题的 muted_foreground 色值）").size(12).muted()
                Text("mono=True 等宽字体：cargo build --release --features extension-module").size(12).mono().color("primary")
                with Flex.row(gap=16, fill=False):
                    Text("Success 成功态").size(13).weight("bold").color("success")
                    Text("Warning 警告态").size(13).weight("bold").color("warning")
                    Text("Danger 危险态").size(13).weight("bold").color("danger")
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
Text(content: str, mono: bool = False)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `content` | `str` | *必填* | 文本内容字符串 |
| `mono` | `bool` | `False` | 是否启用等宽代码字体渲染 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.text` | `.text(content: str)` | `Text` | 链式设置文本内容 |
| `.set_text` | `.set_text(content: str)` | `Text` | 动态更新显示的文本内容 |
| `.i18n` | `.i18n(key: str, **params)` | `Text` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.mono` | `.mono(enabled: bool = True)` | `Text` | 切换等宽代码字体模式 |
| `.size` | `.size(size: int)` | `Text` | 设置字号、图标尺寸或间距像素 |
| `.weight` | `.weight(weight: FontWeightValue)` | `Text` | 设置字体粗细（`'normal'` / `'medium'` / `'bold'`） |
| `.color` | `.color(color: SemanticColorName \| Color \| str)` | `Text` | 设置前景语义色名（如 `'primary'` / `'danger'`）或 `#RRGGBB` |
| `.muted` | `.muted()` | `Text` | 一键应用次要说明文字颜色（`muted_foreground`） |
| `.align` | `.align(align: TextAlignValue)` | `Text` | 设置水平或交叉轴对齐方式 |
| `.width` | `.width(width: int)` | `Text` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Text` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.min_width` | `.min_width(min_w: int)` | `Text` | 限制最小逻辑像素宽度 |
| `.max_width` | `.max_width(max_w: int)` | `Text` | 限制最大逻辑像素宽度 |
| `.visible` | `.visible(visible: bool = True)` | `Text` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Text` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `Text` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Text` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `Text` | 为当前组件绑定右键上下文弹出菜单 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `str` | 当前组件核心值 |
| `.is_visible` | `bool` | 当前是否处于可见状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

