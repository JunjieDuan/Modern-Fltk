# Calendar 日历面板

直接内嵌于页面卡片中的公历月视图日历面板。

---

## 何时使用

- 日程排班预览、按日归档查询面板等需要常驻展示整月日历的场景。

---

## 运行效果预览

![Calendar 日历面板](../../assets/screenshots/components/calendar_panel.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.calendar_panel`
- **独立源码**：[`examples/components/calendar_panel.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/calendar_panel.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Calendar, Card, Flex, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Calendar 日历面板组件", width=520, height=380) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Calendar 内联日历面板").size(18).weight("bold")
                Spacer()
                picked = Badge("选中: 2026-12-01", variant="default")

            with Card(padding=16, align="center", justify="center", fill=True):
                cal = Calendar(
                    value="2026-12-01",
                    min_date="2026-01-01",
                    max_date="2027-12-31",
                )

    cal.on_change(lambda ev: picked.set_text(f"选中: {ev.value}"))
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
Calendar(value: str | None = None, min_date: str | None = None, max_date: str | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `value` | `str \| None` | `None` | 当前初始值 |
| `min_date` | `str \| None` | `None` | 可选最小日期（ISO `'YYYY-MM-DD'`） |
| `max_date` | `str \| None` | `None` | 可选最大日期（ISO `'YYYY-MM-DD'`） |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_value` | `.set_value(value: str \| None = None)` | `Calendar` | 动态更新当前控件数值或选中项 |
| `.disabled` | `.disabled(disabled: bool = True)` | `Calendar` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.visible` | `.visible(visible: bool = True)` | `Calendar` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Calendar` | 绑定鼠标悬停圆角气泡提示文案 |
| `.col_span` | `.col_span(span: int)` | `Calendar` | 设置在父级 `Grid` 网格中横向跨越的列数 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `Calendar` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `str \| None` | 当前组件核心值 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

