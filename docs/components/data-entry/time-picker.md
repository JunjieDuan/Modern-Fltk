# TimePicker 时间选择器

支持 `'HH:MM'` 与 `'HH:MM:SS'` 多列胶囊滚动选时及本地化「此刻 / 确定」按钮的时间控件。

---

## 何时使用

- 配置定时任务触发时刻、起止排班时间点。

---

## 运行效果预览

![TimePicker 时间选择器](../../assets/screenshots/components/time_picker.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.time_picker`
- **独立源码**：[`examples/components/time_picker.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/time_picker.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Spacer, Text, TimePicker, Window

def build_demo(app: App) -> Window:
    _ = app

    with Window(title="TimePicker 时间选择器", width=560, height=390) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("TimePicker 时间选择器").size(18).weight("bold")
                Spacer()
                time_badge = Badge("14:30:00", variant="default")

            with Card(padding=18, gap=10, fill=True):
                Text("设置每日定时备份窗口（支持 HH:MM 与 seconds=True）：").size(13)
                tp = TimePicker(value="14:30:00", seconds=True).width(220)
                Spacer()

    tp.on_change(lambda ev: time_badge.set_text(str(ev.value)))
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
TimePicker(value: str | None = None, seconds: bool = False, step_minutes: int = 1, placeholder: str | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `value` | `str \| None` | `None` | 当前初始值 |
| `seconds` | `bool` | `False` | 时间选择器是否显示第三列「秒」（`'HH:MM:SS'`） |
| `step_minutes` | `int` | `1` | 分钟列的滚动步进间隔 |
| `placeholder` | `str \| None` | `None` | 为空或未选择时的占位提示语 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_value` | `.set_value(value: str \| None = None)` | `TimePicker` | 动态更新当前控件数值或选中项 |
| `.placeholder` | `.placeholder(placeholder: str \| None = None)` | `TimePicker` | 链式修改占位提示语 |
| `.i18n_placeholder` | `.i18n_placeholder(key: str, **params)` | `TimePicker` | 将输入/选择器的占位提示语绑定至多国语词条键 |
| `.radius` | `.radius(radius: int)` | `TimePicker` | 自定义圆角逻辑像素半径 |
| `.invalid` | `.invalid(invalid: bool = True)` | `TimePicker` | 手动开启或解除校验报错红框高亮态 |
| `.disabled` | `.disabled(disabled: bool = True)` | `TimePicker` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.width` | `.width(width: int)` | `TimePicker` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `TimePicker` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float)` | `TimePicker` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `TimePicker` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `TimePicker` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `TimePicker` | 绑定鼠标悬停圆角气泡提示文案 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `TimePicker` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `TimePicker` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `str \| None` | 当前组件核心值 |
| `.is_invalid` | `bool` | 当前是否处于表单报错红框高亮状态 |
| `.is_disabled` | `bool` | 当前是否处于禁用状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

