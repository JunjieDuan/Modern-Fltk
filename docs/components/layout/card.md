# Card 卡片容器

自带圆角底色、细边框与内部 `Flex` 排布能力的表面分组容器。

---

## 何时使用

- 将逻辑相关的表单字段、图表或数据摘要聚合为独立视觉模块。

---

## 运行效果预览

![Card 卡片容器](../../assets/screenshots/components/card.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.card`
- **独立源码**：[`examples/components/card.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/card.py)

```python
from __future__ import annotations

from modernfltk import (
    App,
    Badge,
    Card,
    Flex,
    Grid,
    Icon,
    PrimaryButton,
    SecondaryButton,
    Separator,
    Spacer,
    Text,
    Window,
)

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Card 卡片容器组件", width=660, height=320) as win:
        with Flex.column(padding=20, gap=14, fill=True):
            with Grid(columns=2, gap=14, fill=True):
                with Card(padding=18, gap=10):
                    with Flex.row(align="center", gap=8, fill=False):
                        Icon("server", size=18, color="primary")
                        Text("生产数据库实例").size(15).weight("bold")
                        Spacer()
                        Badge("运行中", variant="success")
                    Text("规格：16 vCPU · 64 GB RAM · NVMe SSD").size(12).muted()
                    Separator()
                    Spacer()
                    with Flex.row(gap=8, justify="end", fill=False):
                        SecondaryButton("监控详情")
                        PrimaryButton("连接终端")

                with Card(padding=18, gap=10) as custom_card:
                    custom_card.radius(16)
                    Badge("自定义大圆角 .radius(16)", variant="outline")
                    Text("支持任意嵌套子卡片或表单控件").size(15).weight("bold")
                    Text("Card 自动映射当前明暗主题的 card 表面色与 1px 细描边。").size(12).muted()
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
```

---

## API 参考

!!! tip "支持 `with` 上下文管理器"
    `Card` 是容器组件，可使用 `with Card(...):` 自动挂载内部声明的所有子组件。

### 构造函数

```python
Card(padding: PaddingValue | None = None, gap: int = 12, align: FlexAlignValue = 'stretch', justify: FlexJustifyValue = 'start', fill: bool = False, width: int | None = None, height: int | None = None, direction: DirectionValue = 'column')
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `padding` | `PaddingValue \| None` | `None` | 内边距（支持单值 `int`、`(水平, 垂直)` 或 `(左, 上, 右, 下)`） |
| `gap` | `int` | `12` | 相邻可见子项之间的逻辑像素间距 |
| `align` | `FlexAlignValue` | `'stretch'` | 对齐方式（`'stretch'` / `'start'` / `'center'` / `'end'` 或文本对齐） |
| `justify` | `FlexJustifyValue` | `'start'` | 主轴排布方式（`'start'` / `'center'` / `'end'` / `'space-between'`） |
| `fill` | `bool` | `False` | 在父容器中是否自动拉伸填满剩余空间 |
| `width` | `int \| None` | `None` | 显式固定逻辑像素宽度 |
| `height` | `int \| None` | `None` | 显式固定逻辑像素高度 |
| `direction` | `DirectionValue` | `'column'` | 排列、滚动或分割方向 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.padding` | `.padding(value: PaddingValue)` | `Card` | 更新组件或容器的内边距 |
| `.gap` | `.gap(gap: int)` | `Card` | 更新内部子元素之间的间距 |
| `.radius` | `.radius(radius: int)` | `Card` | 自定义圆角逻辑像素半径 |
| `.align` | `.align(align: FlexAlignValue)` | `Card` | 设置水平或交叉轴对齐方式 |
| `.justify` | `.justify(justify: FlexJustifyValue)` | `Card` | 设置容器主轴排布方式 |
| `.fill` | `.fill(fill: bool)` | `Card` | 设置是否自动填满父容器剩余空间 |
| `.flex` | `.flex(weight: float)` | `Card` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Card` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `Card` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.clear` | `.clear()` | `Card` | 清空全部子元素、列表项、标签或通知 |
| `.width` | `.width(width: int)` | `Card` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Card` | 设置固定逻辑像素高度，返回自身支持链式调用 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

