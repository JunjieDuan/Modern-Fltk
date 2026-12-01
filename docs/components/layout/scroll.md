# Scroll 滚动视图

配备现代无箭头胶囊细滚动条与防漂移原点锚点的滚动视口容器。

---

## 何时使用

- 包裹高度或宽度可能超出窗口可视范围的长设置页或动态卡片流。

---

## 运行效果预览

![Scroll 滚动视图](../../assets/screenshots/components/scroll.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.scroll`
- **独立源码**：[`examples/components/scroll.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/scroll.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Button, Card, Flex, Scroll, SecondaryButton, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Scroll 滚动视图组件", width=620, height=340) as win:
        with Flex.column(padding=18, gap=10, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Scroll 滚动视口").size(16).weight("bold")
                Spacer()
                top_btn = Button("滚回顶部", variant="outline").padding((10, 4)).height(28)
                bot_btn = SecondaryButton("滚到底部").padding((10, 4)).height(28)

            with Scroll(direction="vertical", padding=4, gap=8, fill=True) as scroller:
                for i in range(1, 9):
                    with Card(padding=12, gap=4):
                        with Flex.row(align="center", gap=8, fill=False):
                            Badge(f"#{i:02d}", variant="outline")
                            Text(f"可滚动日志卡片条目 {i}").size(13).weight("bold")
                            Spacer()
                            Text("胶囊无箭头滚动条").size(11).muted()

    top_btn.on_click(lambda _e: scroller.scroll_to_top())
    bot_btn.on_click(lambda _e: scroller.scroll_to_bottom())
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
```

---

## API 参考

!!! tip "支持 `with` 上下文管理器"
    `Scroll` 是容器组件，可使用 `with Scroll(...):` 自动挂载内部声明的所有子组件。

### 构造函数

```python
Scroll(direction: ScrollDirectionValue = 'vertical', padding: PaddingValue | None = None, gap: int = 12, fill: bool = True, width: int | None = None, height: int | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `direction` | `ScrollDirectionValue` | `'vertical'` | 排列、滚动或分割方向 |
| `padding` | `PaddingValue \| None` | `None` | 内边距（支持单值 `int`、`(水平, 垂直)` 或 `(左, 上, 右, 下)`） |
| `gap` | `int` | `12` | 相邻可见子项之间的逻辑像素间距 |
| `fill` | `bool` | `True` | 在父容器中是否自动拉伸填满剩余空间 |
| `width` | `int \| None` | `None` | 显式固定逻辑像素宽度 |
| `height` | `int \| None` | `None` | 显式固定逻辑像素高度 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.scroll_to` | `.scroll_to(x: int, y: int)` | `Scroll` | 滚动视口至指定 `(x, y)` 像素坐标 |
| `.scroll_to_top` | `.scroll_to_top()` | `Scroll` | 滚动至内容最顶部 |
| `.scroll_to_bottom` | `.scroll_to_bottom()` | `Scroll` | 滚动至内容最底部 |
| `.clear` | `.clear()` | `Scroll` | 清空全部子元素、列表项、标签或通知 |
| `.padding` | `.padding(value: PaddingValue)` | `Scroll` | 更新组件或容器的内边距 |
| `.gap` | `.gap(gap: int)` | `Scroll` | 更新内部子元素之间的间距 |
| `.width` | `.width(width: int)` | `Scroll` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Scroll` | 设置固定逻辑像素高度，返回自身支持链式调用 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

