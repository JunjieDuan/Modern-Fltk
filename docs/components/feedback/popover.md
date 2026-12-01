# Popover 气泡卡片

锚定在指定目标按钮旁弹出的轻量圆角交互卡片容器，点击外部或按 `Esc` 自动收起。

---

## 何时使用

- 点击按钮展开轻量筛选面板、快捷设置项或富文本说明卡片。

---

## 运行效果预览

![Popover 气泡卡片](../../assets/screenshots/components/popover.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.popover`
- **独立源码**：[`examples/components/popover.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/popover.py)

```python
from __future__ import annotations

from modernfltk import App, Card, Flex, Input, Popover, PrimaryButton, SecondaryButton, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app

    with Window(title="Popover 气泡卡片组件", width=600, height=340) as win:
        with Popover(width=260, padding=14, gap=10) as pop:
            Text("设置画布缩放百分比").size(13).weight("bold")
            Input(value="125%")
            with Flex.row(gap=8, justify="end", fill=False):
                SecondaryButton("关闭").on_click(lambda _e: pop.close())

        with Flex.column(padding=20, gap=12, fill=True):
            Text("Popover 锚定气泡卡片").size(18).weight("bold")
            with Card(padding=18, gap=10, fill=True):
                with Flex.row(align="center", gap=10, fill=False):
                    anchor_btn = PrimaryButton("点击弹出缩放设置 Popover", icon="settings")
                    Spacer()
                Spacer()

    anchor_btn.on_click(lambda _e: pop.toggle_at(anchor_btn))
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
```

---

## API 参考

!!! tip "支持 `with` 上下文管理器"
    `Popover` 是容器组件，可使用 `with Popover(...):` 自动挂载内部声明的所有子组件。

### 构造函数

```python
Popover(width: int = 260, height: int | None = None, padding: PaddingValue | None = None, gap: int = 10)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `width` | `int` | `260` | 显式固定逻辑像素宽度 |
| `height` | `int \| None` | `None` | 显式固定逻辑像素高度 |
| `padding` | `PaddingValue \| None` | `None` | 内边距（支持单值 `int`、`(水平, 垂直)` 或 `(左, 上, 右, 下)`） |
| `gap` | `int` | `10` | 相邻可见子项之间的逻辑像素间距 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.open_at` | `.open_at(anchor: Any)` | `Popover` | 贴合指定锚点控件边缘打开气泡浮层 |
| `.toggle_at` | `.toggle_at(anchor: Any)` | `Popover` | 在指定锚点控件旁切换气泡浮层开闭状态 |
| `.open_xy` | `.open_xy(x: int, y: int)` | `Popover` | 在窗口指定 `(x, y)` 坐标处打开气泡浮层 |
| `.close` | `.close()` | `Popover` | 关闭窗口、模态框、抽屉、气泡或下拉浮层 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.is_open` | `bool` | 弹出层、折叠面板、抽屉或命令面板是否处于展开状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

