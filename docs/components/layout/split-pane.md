# SplitPane 分割面板

支持鼠标拖拽分隔条、双击把手复位初始比例与边缘吸附折叠的双栏工作台容器。

---

## 何时使用

- 搭建「左树右编辑器」或「上画布下控制台」等用户可自由调节宽高的专业工作台。

---

## 运行效果预览

![SplitPane 分割面板](../../assets/screenshots/components/split_pane.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.split_pane`
- **独立源码**：[`examples/components/split_pane.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/split_pane.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Button, Card, Flex, SecondaryButton, Spacer, SplitPane, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="SplitPane 分割面板组件", width=680, height=340) as win:
        with Flex.column(padding=18, gap=10, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("SplitPane 可拖拽分栏").size(16).weight("bold")
                Spacer()
                ratio_badge = Badge("比例: 36%", variant="secondary")
                toggle_btn = SecondaryButton("折叠/展开左栏").padding((10, 4)).height(28)
                reset_btn = Button("复位比例", variant="outline").padding((10, 4)).height(28)

            with SplitPane(direction="horizontal", ratio=0.36, min_pane_size=120, collapsible=True, fill=True) as split:
                with Card(padding=14, gap=8, fill=True):
                    Badge("左侧导航面板", variant="default")
                    Text("拖拽右侧把手调整宽度，或双击把手一键恢复 36% 初始比例。").size(12).muted()

                with SplitPane(direction="vertical", ratio=0.58, min_pane_size=70, fill=True):
                    with Card(padding=14, gap=6, fill=True):
                        Text("右上方主编辑工作区（嵌套垂直 SplitPane）").size(14).weight("bold")
                        Text("支持水平与垂直无限组合构建 IDE 级多栏界面。").size(12).muted()
                    with Card(padding=12, gap=4, fill=True):
                        Text("右下方终端输出面板").size(12).mono().color("primary")

    split.on_change(
        lambda _e: ratio_badge.set_text(
            "已折叠" if split.is_collapsed else f"比例: {round(split.ratio * 100)}%"
        )
    )
    toggle_btn.on_click(
        lambda _e: (
            split.expand() if split.is_collapsed else split.collapse("first"),
            ratio_badge.set_text("已折叠" if split.is_collapsed else f"比例: {round(split.ratio * 100)}%"),
        )
    )
    reset_btn.on_click(lambda _e: (split.reset(), ratio_badge.set_text(f"比例: {round(split.ratio * 100)}%")))
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
```

---

## API 参考

!!! tip "支持 `with` 上下文管理器"
    `SplitPane` 是容器组件，可使用 `with SplitPane(...):` 自动挂载内部声明的所有子组件。

### 构造函数

```python
SplitPane(direction: SplitDirectionValue = 'horizontal', ratio: float = 0.35, min_pane_size: int = 80, fill: bool = True, width: int | None = None, height: int | None = None, collapsible: bool = False)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `direction` | `SplitDirectionValue` | `'horizontal'` | 排列、滚动或分割方向 |
| `ratio` | `float` | `0.35` | 左右/上下初始分栏比例（`0.05 ~ 0.95`） |
| `min_pane_size` | `int` | `80` | 分栏两侧最小保留像素尺寸 |
| `fill` | `bool` | `True` | 在父容器中是否自动拉伸填满剩余空间 |
| `width` | `int \| None` | `None` | 显式固定逻辑像素宽度 |
| `height` | `int \| None` | `None` | 显式固定逻辑像素高度 |
| `collapsible` | `bool` | `False` | 是否允许折叠收起 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_ratio` | `.set_ratio(ratio: float)` | `SplitPane` | 动态设置分栏比例（`0.05 ~ 0.95`） |
| `.collapsible` | `.collapsible(enabled: bool = True)` | `SplitPane` | 开启或关闭分栏边缘吸附折叠能力 |
| `.collapse` | `.collapse(side: Literal['first', 'second', 'left', 'right', 'top', 'bottom'] \| str = 'first')` | `SplitPane` | 折叠分栏侧面板或收起指定路径树节点 |
| `.expand` | `.expand()` | `SplitPane` | 展开已折叠的分栏面板或展开指定路径树节点 |
| `.reset` | `.reset()` | `SplitPane` | 恢复分栏初始比例 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `SplitPane` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.ratio` | `float` | 当前分栏比例浮点数（`0.0 ~ 1.0`） |
| `.is_collapsed` | `bool` | 分栏或侧边栏当前是否处于折叠状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.divider_bounds` | `BoundsTuple` | 分栏把手的窗口几何矩形 `(x, y, w, h)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

