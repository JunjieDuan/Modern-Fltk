# DatePicker 日期选择器

点击弹出公历月视图浮层的单行 ISO `'YYYY-MM-DD'` 日期录入控件。

---

## 何时使用

- 在紧凑表单或筛选栏中选取单个日期并限制起止可选范围。

---

## 运行效果预览

![DatePicker 日期选择器](../../assets/screenshots/components/date_picker.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.date_picker`
- **独立源码**：[`examples/components/date_picker.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/date_picker.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, DatePicker, Flex, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app

    with Window(title="DatePicker 日期选择器", width=560, height=400) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("DatePicker 弹出式日期选择器").size(18).weight("bold")
                Spacer()
                date_badge = Badge("2026-12-01", variant="default")

            with Card(padding=18, gap=10, fill=True):
                Text("计划投产上线日期（支持 min_date / max_date 约束）：").size(13)
                dp = DatePicker(
                    value="2026-12-01",
                    min_date="2026-01-01",
                    max_date="2027-12-31",
                ).width(240)
                Spacer()

    dp.on_change(lambda ev: date_badge.set_text(str(ev.value)))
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
DatePicker(value: str | None = None, placeholder: str = 'Select date...', min_date: str | None = None, max_date: str | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `value` | `str \| None` | `None` | 当前初始值 |
| `placeholder` | `str` | `'Select date...'` | 为空或未选择时的占位提示语 |
| `min_date` | `str \| None` | `None` | 可选最小日期（ISO `'YYYY-MM-DD'`） |
| `max_date` | `str \| None` | `None` | 可选最大日期（ISO `'YYYY-MM-DD'`） |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_value` | `.set_value(value: str \| None = None)` | `DatePicker` | 动态更新当前控件数值或选中项 |
| `.width` | `.width(width: int)` | `DatePicker` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `DatePicker` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.disabled` | `.disabled(disabled: bool = True)` | `DatePicker` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.invalid` | `.invalid(invalid: bool = True)` | `DatePicker` | 手动开启或解除校验报错红框高亮态 |
| `.visible` | `.visible(visible: bool = True)` | `DatePicker` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `DatePicker` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `DatePicker` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `DatePicker` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `DatePicker` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `DatePicker` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `str \| None` | 当前组件核心值 |
| `.is_invalid` | `bool` | 当前是否处于表单报错红框高亮状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

