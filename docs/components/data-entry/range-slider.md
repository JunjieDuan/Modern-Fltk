# RangeSlider 区间双滑块

带双圆滑块与防交叉保护的数值上下限区间选择器，返回 `(low, high)` 元组。

---

## 何时使用

- 设置价格筛选区间、CPU 告警触发范围或时间段跨度。

---

## 运行效果预览

![RangeSlider 区间双滑块](../../assets/screenshots/components/range_slider.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.range_slider`
- **独立源码**：[`examples/components/range_slider.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/range_slider.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, RangeSlider, SecondaryButton, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="RangeSlider 区间双滑块", width=580, height=250) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("RangeSlider 区间双滑块").size(18).weight("bold")
                Spacer()
                reset_btn = SecondaryButton("重置为 20% ~ 80%").padding((10, 4)).height(28)

            with Card(padding=18, gap=12, fill=True):
                with Flex.row(align="center", fill=False):
                    Text("CPU 自动扩缩容触发阈值区间：").size(13)
                    Spacer()
                    lbl = Badge("25% ~ 85%", variant="default")
                rs = RangeSlider(min=0.0, max=100.0, value=(25.0, 85.0), step=5.0)
                Text("拖拽左右任一圆滑块实时返回 (low, high) 元组，上下限自动防越界交叉。").size(12).muted()

    def sync() -> None:
        lo, hi = rs.value
        lbl.set_text(f"{int(lo)}% ~ {int(hi)}%")

    def reset_range() -> None:
        rs.set_value(20.0, 80.0)
        sync()

    rs.on_change(lambda _e: sync())
    reset_btn.on_click(lambda _e: reset_range())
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
RangeSlider(min: float = 0.0, max: float = 100.0, value: tuple[float, float] = (20.0, 80.0), step: float = 1.0)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `min` | `float` | `0.0` | 允许的最小数值 |
| `max` | `float` | `100.0` | 允许的最大数值 |
| `value` | `tuple[float, float]` | `(20.0, 80.0)` | 当前初始值 |
| `step` | `float` | `1.0` | 每次步进或滑动的数值增量 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_value` | `.set_value(low: float, high: float)` | `RangeSlider` | 动态更新当前控件数值或选中项 |
| `.step` | `.step(step: float)` | `RangeSlider` | 修改滑块步进增量 |
| `.disabled` | `.disabled(disabled: bool = True)` | `RangeSlider` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.width` | `.width(width: int)` | `RangeSlider` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `RangeSlider` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float)` | `RangeSlider` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `RangeSlider` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `RangeSlider` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `RangeSlider` | 绑定鼠标悬停圆角气泡提示文案 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `RangeSlider` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `tuple[float, float]` | 当前组件核心值 |
| `.is_disabled` | `bool` | 当前是否处于禁用状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

