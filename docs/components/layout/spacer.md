# Spacer 空白弹簧

自动撑开剩余空间的弹性弹簧（`Spacer()`）或精确像素留白块（`Spacer(size=px)`）。

---

## 何时使用

- 在水平顶栏或页脚中将左右两组元素推向两端贴边对齐。

---

## 运行效果预览

![Spacer 空白弹簧](../../assets/screenshots/components/spacer.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.spacer`
- **独立源码**：[`examples/components/spacer.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/spacer.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, PrimaryButton, SecondaryButton, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Spacer 空白弹簧组件", width=620, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Card(padding=16, gap=10):
                Text("1. 弹性弹簧 Spacer()：自动撑满中间剩余空间实现左右两端对齐").size(13).weight("bold")
                with Flex.row(align="center", fill=False):
                    Badge("左端贴边", variant="default")
                    Spacer()
                    PrimaryButton("右端贴边")

            with Card(padding=16, gap=10):
                Text("2. 定长间距 Spacer(size=32)：插入精确的 32px 固定间隔").size(13).weight("bold")
                with Flex.row(align="center", fill=False):
                    SecondaryButton("按钮 A")
                    Spacer(size=32)
                    SecondaryButton("相距 32px 的按钮 B")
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
Spacer(size: int | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `size` | `int \| None` | `None` | 逻辑像素尺寸、抽屉宽高或字号大小 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.size` | `.size(size: int)` | `Spacer` | 设置字号、图标尺寸或间距像素 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

