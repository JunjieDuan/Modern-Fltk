# Grid 网格布局

支持不等宽列权重（`column_weights`）与子项跨列（`.col_span(n)`）的二维网格容器。

---

## 何时使用

- 构建监控大屏多列 KPI 指标阵列或多列规整对齐的表单面板。

---

## 运行效果预览

![Grid 网格布局](../../assets/screenshots/components/grid.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.grid`
- **独立源码**：[`examples/components/grid.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/grid.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Grid, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Grid 网格布局组件", width=660, height=340) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("Grid 3 列网格（column_weights=[1.0, 1.0, 1.5] + .col_span）").size(16).weight("bold")
            with Grid(columns=3, gap=12, column_weights=[1.0, 1.0, 1.5], fill=True):
                with Card(padding=14, gap=6).col_span(2):
                    Badge(".col_span(2)", variant="default")
                    Text("横跨第 1～2 列的主概览面板").size(14).weight("bold")
                with Card(padding=14, gap=6):
                    Badge("权重 1.5x", variant="success")
                    Text("第 3 列宽侧栏").size(14).weight("bold")

                for col in range(1, 4):
                    with Card(padding=14, gap=4):
                        Text(f"网格单元 (2, {col})").size(13).weight("medium")
                        Text("自动等高对齐").size(12).muted()
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
```

---

## API 参考

!!! tip "支持 `with` 上下文管理器"
    `Grid` 是容器组件，可使用 `with Grid(...):` 自动挂载内部声明的所有子组件。

### 构造函数

```python
Grid(columns: int = 2, gap: int = 12, row_gap: int | None = None, col_gap: int | None = None, padding: PaddingValue | None = None, fill: bool = False, width: int | None = None, height: int | None = None, column_weights: Sequence[float] | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `columns` | `int` | `2` | 网格列数或表格列标题序列 |
| `gap` | `int` | `12` | 相邻可见子项之间的逻辑像素间距 |
| `row_gap` | `int \| None` | `None` | 网格行间距像素（覆盖统一 `gap`） |
| `col_gap` | `int \| None` | `None` | 网格列间距像素（覆盖统一 `gap`） |
| `padding` | `PaddingValue \| None` | `None` | 内边距（支持单值 `int`、`(水平, 垂直)` 或 `(左, 上, 右, 下)`） |
| `fill` | `bool` | `False` | 在父容器中是否自动拉伸填满剩余空间 |
| `width` | `int \| None` | `None` | 显式固定逻辑像素宽度 |
| `height` | `int \| None` | `None` | 显式固定逻辑像素高度 |
| `column_weights` | `Sequence[float] \| None` | `None` | 各列不等宽分配权重列表 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.columns` | `.columns(columns: int)` | `Grid` | 动态修改网格列数 |
| `.column_weights` | `.column_weights(weights: Sequence[float])` | `Grid` | 设置各列不等宽分配权重 |
| `.gap` | `.gap(gap: int)` | `Grid` | 更新内部子元素之间的间距 |
| `.padding` | `.padding(value: PaddingValue)` | `Grid` | 更新组件或容器的内边距 |
| `.fill` | `.fill(fill: bool)` | `Grid` | 设置是否自动填满父容器剩余空间 |
| `.visible` | `.visible(visible: bool = True)` | `Grid` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.clear` | `.clear()` | `Grid` | 清空全部子元素、列表项、标签或通知 |
| `.width` | `.width(width: int)` | `Grid` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Grid` | 设置固定逻辑像素高度，返回自身支持链式调用 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

