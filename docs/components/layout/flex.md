# Flex 弹性布局

一维水平（`Flex.row`）与垂直（`Flex.column`）声明式线性容器。

---

## 何时使用

- 构建工具栏、按钮组、表单纵向流或整体窗口骨架。
- 配合子组件 `.flex(weight)` 按权重分配剩余主轴空间。

---

## 运行效果预览

![Flex 弹性布局](../../assets/screenshots/components/flex.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.flex`
- **独立源码**：[`examples/components/flex.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/flex.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, PrimaryButton, SecondaryButton, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Flex 弹性布局组件", width=660, height=340) as win:
        with Flex.column(padding=20, gap=14, fill=True):
            with Card(padding=14, gap=10):
                Text("1. Flex.row 两端对齐（配合 Spacer 弹簧）").size(13).weight("bold")
                with Flex.row(align="center", gap=8, fill=False):
                    Badge("左侧标题区", variant="default")
                    Spacer()
                    SecondaryButton("取消")
                    PrimaryButton("确认提交", icon="check")

            with Card(padding=14, gap=10, fill=True):
                Text("2. 子项按 .flex(1) : .flex(2) : .flex(1) 比例分配剩余宽度").size(13).weight("bold")
                with Flex.row(gap=10, fill=True):
                    with Card(padding=12, align="center", justify="center").flex(1.0):
                        Text(".flex(1.0)").size(13).weight("bold")
                    with Card(padding=12, align="center", justify="center").flex(2.0):
                        Text(".flex(2.0) 双倍弹性宽度").size(13).weight("bold").color("primary")
                    with Card(padding=12, align="center", justify="center").flex(1.0):
                        Text(".flex(1.0)").size(13).weight("bold")
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
```

---

## API 参考

!!! tip "支持 `with` 上下文管理器"
    `Flex` 是容器组件，可使用 `with Flex(...):` 自动挂载内部声明的所有子组件。

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `Flex.row` | `Flex.row(padding: PaddingValue \| None = None, gap: int = 0, align: FlexAlignValue = 'stretch', justify: FlexJustifyValue = 'start', fill: bool = True, width: int \| None = None, height: int \| None = None, card: bool = False)` | `Flex` | 调用 `row` 方法 |
| `Flex.column` | `Flex.column(padding: PaddingValue \| None = None, gap: int = 0, align: FlexAlignValue = 'stretch', justify: FlexJustifyValue = 'start', fill: bool = True, width: int \| None = None, height: int \| None = None, card: bool = False)` | `Flex` | 调用 `column` 方法 |
| `.padding` | `.padding(value: PaddingValue)` | `Flex` | 更新组件或容器的内边距 |
| `.gap` | `.gap(gap: int)` | `Flex` | 更新内部子元素之间的间距 |
| `.align` | `.align(align: FlexAlignValue)` | `Flex` | 设置水平或交叉轴对齐方式 |
| `.justify` | `.justify(justify: FlexJustifyValue)` | `Flex` | 设置容器主轴排布方式 |
| `.fill` | `.fill(fill: bool)` | `Flex` | 设置是否自动填满父容器剩余空间 |
| `.flex` | `.flex(weight: float)` | `Flex` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Flex` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `Flex` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.clear` | `.clear()` | `Flex` | 清空全部子元素、列表项、标签或通知 |
| `.width` | `.width(width: int)` | `Flex` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Flex` | 设置固定逻辑像素高度，返回自身支持链式调用 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

