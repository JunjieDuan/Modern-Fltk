# Slider 滑块

支持连续滑动、固定步长吸附与键盘方向键微调的单值滑轨控件。

---

## 何时使用

- 调节音量、不透明度、采样温度或缩放比例等区间数值。

---

## 运行效果预览

![Slider 滑块](../../assets/screenshots/components/slider.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.slider`
- **独立源码**：[`examples/components/slider.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/slider.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Slider, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Slider 滑块组件", width=560, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("Slider 数值滑块").size(18).weight("bold")
            with Card(padding=18, gap=12, fill=True):
                with Flex.row(align="center", fill=False):
                    Text("主输出音量（步长 1%）：").size(13)
                    Spacer()
                    vol_badge = Badge("68%", variant="default")
                vol = Slider(min=0.0, max=100.0, value=68.0, step=1.0)

                with Flex.row(align="center", fill=False):
                    Text("推理并发批次大小（步长 8）：").size(13)
                    Spacer()
                    batch_badge = Badge("32", variant="secondary")
                batch = Slider(min=8.0, max=64.0, value=32.0, step=8.0)

    vol.on_change(lambda _e: vol_badge.set_text(f"{int(vol.value)}%"))
    batch.on_change(lambda _e: batch_badge.set_text(f"{int(batch.value)}"))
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
Slider(min: float = 0.0, max: float = 100.0, value: float = 50.0, step: float = 1.0)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `min` | `float` | `0.0` | 允许的最小数值 |
| `max` | `float` | `100.0` | 允许的最大数值 |
| `value` | `float` | `50.0` | 当前初始值 |
| `step` | `float` | `1.0` | 每次步进或滑动的数值增量 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_value` | `.set_value(value: float)` | `Slider` | 动态更新当前控件数值或选中项 |
| `.step` | `.step(step: float)` | `Slider` | 修改滑块步进增量 |
| `.disabled` | `.disabled(disabled: bool = True)` | `Slider` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.width` | `.width(width: int)` | `Slider` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Slider` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `Slider` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Slider` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `Slider` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Slider` | 设置在父级 `Grid` 网格中横向跨越的列数 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `Slider` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `float` | 当前组件核心值 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

