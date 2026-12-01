# NumberInput 数字输入框

右侧集成 `-` / `+` 步进按钮并支持上下限钳制与小数位数格式化的数值框。

---

## 何时使用

- 精确录入端口号、并发线程数、配额上限或浮点超参数。

---

## 运行效果预览

![NumberInput 数字输入框](../../assets/screenshots/components/number_input.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.number_input`
- **独立源码**：[`examples/components/number_input.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/number_input.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, NumberInput, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="NumberInput 数字输入框", width=560, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("NumberInput 数字输入框").size(18).weight("bold")
                Spacer()
                val_badge = Badge("线程: 8 | 温度: 0.70", variant="default")

            with Card(padding=16, gap=14, fill=True):
                with Flex.row(align="center", gap=12, fill=False):
                    Text("并发工作线程数（整数 1～64，步长 1）：").size(13)
                    Spacer()
                    workers = NumberInput(value=8, min=1, max=64, step=1, precision=0).width(140)

                with Flex.row(align="center", gap=12, fill=False):
                    Text("采样温度系数（2 位小数 0.00～2.00）：").size(13)
                    Spacer()
                    temp = NumberInput(value=0.70, min=0.0, max=2.0, step=0.05, precision=2).width(140)

    def sync() -> None:
        val_badge.set_text(f"线程: {int(workers.value)} | 温度: {temp.value:.2f}")

    workers.on_change(lambda _e: sync())
    temp.on_change(lambda _e: sync())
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
NumberInput(value: float = 0.0, min: float | None = None, max: float | None = None, step: float = 1.0, precision: int = 0)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `value` | `float` | `0.0` | 当前初始值 |
| `min` | `float \| None` | `None` | 允许的最小数值 |
| `max` | `float \| None` | `None` | 允许的最大数值 |
| `step` | `float` | `1.0` | 每次步进或滑动的数值增量 |
| `precision` | `int` | `0` | 保留的小数位数（`0` 表示整数） |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_value` | `.set_value(value: float)` | `NumberInput` | 动态更新当前控件数值或选中项 |
| `.invalid` | `.invalid(invalid: bool = True)` | `NumberInput` | 手动开启或解除校验报错红框高亮态 |
| `.disabled` | `.disabled(disabled: bool = True)` | `NumberInput` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.width` | `.width(width: int)` | `NumberInput` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `NumberInput` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `NumberInput` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `NumberInput` | 绑定鼠标悬停圆角气泡提示文案 |
| `.col_span` | `.col_span(span: int)` | `NumberInput` | 设置在父级 `Grid` 网格中横向跨越的列数 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `NumberInput` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `float` | 当前组件核心值 |
| `.is_invalid` | `bool` | 当前是否处于表单报错红框高亮状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

