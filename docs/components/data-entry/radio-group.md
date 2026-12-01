# RadioGroup 单选框组

支持横向或纵向排布的互斥单选按钮组（4×4 MSAA 双同心圆环绘制）。

---

## 何时使用

- 选项数量较少（2～5 项）且希望全部平铺直观展示的互斥单选场景。

---

## 运行效果预览

![RadioGroup 单选框组](../../assets/screenshots/components/radio_group.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.radio_group`
- **独立源码**：[`examples/components/radio_group.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/radio_group.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, RadioGroup, Separator, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="RadioGroup 单选框组", width=580, height=310) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("RadioGroup 互斥单选按钮组").size(18).weight("bold")
                Spacer()
                sel_badge = Badge("Prod · 每小时增量", variant="default")

            with Card(padding=18, gap=12, fill=True):
                Text("1. 水平单选组（direction='row'）：").size(12).muted()
                env_rg = RadioGroup(
                    options=["开发环境 Dev", "预发布 Staging", "生产环境 Prod"],
                    value="生产环境 Prod",
                    direction="row",
                    gap=18,
                )
                Separator()
                Text("2. 垂直单选组（direction='column'）：").size(12).muted()
                plan_rg = RadioGroup(
                    options=["每小时增量快照（推荐）", "每日凌晨冷备归档", "仅手动触发快照"],
                    value="每小时增量快照（推荐）",
                    direction="column",
                    gap=8,
                )

    def sync() -> None:
        sel_badge.set_text(f"{env_rg.value} · {(plan_rg.value or '')[:5]}")

    env_rg.on_change(lambda _e: sync())
    plan_rg.on_change(lambda _e: sync())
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
RadioGroup(options: Sequence[str], value: str | None = None, direction: DirectionValue = 'column', gap: int = 8)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `options` | `Sequence[str]` | *必填* | 可选项字符串列表 |
| `value` | `str \| None` | `None` | 当前初始值 |
| `direction` | `DirectionValue` | `'column'` | 排列、滚动或分割方向 |
| `gap` | `int` | `8` | 相邻可见子项之间的逻辑像素间距 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_value` | `.set_value(value: str)` | `RadioGroup` | 动态更新当前控件数值或选中项 |
| `.disabled` | `.disabled(disabled: bool = True)` | `RadioGroup` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.width` | `.width(width: int)` | `RadioGroup` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `RadioGroup` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `RadioGroup` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `RadioGroup` | 绑定鼠标悬停圆角气泡提示文案 |
| `.col_span` | `.col_span(span: int)` | `RadioGroup` | 设置在父级 `Grid` 网格中横向跨越的列数 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `RadioGroup` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `str \| None` | 当前组件核心值 |
| `.selected_index` | `int \| None` | 当前选中项的 0 基索引（未选中时为 `None`） |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

