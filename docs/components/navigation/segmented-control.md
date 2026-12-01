# SegmentedControl 分段控制器

单行紧凑胶囊切换器，用于 2～6 个互斥选项之间的高频切换。

---

## 何时使用

- 切换图表时间粒度、列表选择模式或界面显示语种。

---

## 运行效果预览

![SegmentedControl 分段控制器](../../assets/screenshots/components/segmented_control.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.segmented_control`
- **独立源码**：[`examples/components/segmented_control.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/segmented_control.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, SegmentedControl, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="SegmentedControl 分段控制器", width=620, height=270) as win:
        with Flex.column(padding=20, gap=14, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("SegmentedControl 分段胶囊切换器").size(18).weight("bold")
                Spacer()
                summary = Badge("1H · 折线图", variant="default")

            with Card(padding=16, gap=12, fill=True):
                with Flex.row(align="center", gap=12, fill=False):
                    Text("时间跨度：").size(13).width(80)
                    span_seg = SegmentedControl(["15M", "1H", "24H", "7D", "30D"], value="1H")

                with Flex.row(align="center", gap=12, fill=False):
                    Text("图表类型：").size(13).width(80)
                    kind_seg = SegmentedControl(["折线图", "柱状图", "面积图"], value="折线图")

    def sync() -> None:
        summary.set_text(f"{span_seg.value} · {kind_seg.value}")

    span_seg.on_change(lambda _e: sync())
    kind_seg.on_change(lambda _e: sync())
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
SegmentedControl(options: Sequence[str], value: str | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `options` | `Sequence[str]` | *必填* | 可选项字符串列表 |
| `value` | `str \| None` | `None` | 当前初始值 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_value` | `.set_value(value: str)` | `SegmentedControl` | 动态更新当前控件数值或选中项 |
| `.select` | `.select(index: int)` | `SegmentedControl` | 按标识、路径或索引选中指定项 |
| `.padding` | `.padding(pad_x: int)` | `SegmentedControl` | 更新组件或容器的内边距 |
| `.radius` | `.radius(radius: int)` | `SegmentedControl` | 自定义圆角逻辑像素半径 |
| `.disabled` | `.disabled(disabled: bool = True)` | `SegmentedControl` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.width` | `.width(width: int)` | `SegmentedControl` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `SegmentedControl` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `SegmentedControl` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `SegmentedControl` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `SegmentedControl` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `SegmentedControl` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `SegmentedControl` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `SegmentedControl` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `str` | 当前组件核心值 |
| `.selected_index` | `int` | 当前选中项的 0 基索引（未选中时为 `None`） |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

