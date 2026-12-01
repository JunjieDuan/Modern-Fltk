# MultiSelect 多选下拉框

触发器内直接渲染可删除标签胶囊、`+N` 溢出汇总徽章，弹出层支持搜索与一键全选/清空的多选下拉组件。

---

## 何时使用

- 角色权限绑定、多标签过滤条件选择等多值枚举录入场景。

---

## 运行效果预览

![MultiSelect 多选下拉框](../../assets/screenshots/components/multi_select.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.multi_select`
- **独立源码**：[`examples/components/multi_select.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/multi_select.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, MultiSelect, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app

    with Window(title="MultiSelect 多选下拉框", width=620, height=400) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("MultiSelect 可搜索多选下拉").size(18).weight("bold")
                Spacer()
                count_badge = Badge("已选 4 项", variant="default")

            with Card(padding=18, gap=10, fill=True):
                Text("分配细粒度 API 访问权限（超出 max_tags_shown=3 自动显示 +N 徽章）：").size(13)
                ms = MultiSelect(
                    options=[
                        "cluster:read",
                        "cluster:deploy",
                        "metrics:export",
                        "audit:viewer",
                        "billing:admin",
                        "secret:rotate",
                    ],
                    values=["cluster:read", "cluster:deploy", "metrics:export", "audit:viewer"],
                    max_tags_shown=3,
                )
                Spacer()

    ms.on_change(lambda _e: count_badge.set_text(f"已选 {len(ms.values)} 项"))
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
MultiSelect(options: Sequence[str], values: Sequence[str] | None = None, placeholder: str | None = None, max_tags_shown: int = 3, max_selections: int | None = None, clearable: bool = True, max_visible: int = 8)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `options` | `Sequence[str]` | *必填* | 可选项字符串列表 |
| `values` | `Sequence[str] \| None` | `None` | 多选选中值列表或数值序列 |
| `placeholder` | `str \| None` | `None` | 为空或未选择时的占位提示语 |
| `max_tags_shown` | `int` | `3` | 触发器内直接展示的最大胶囊数量（超出显示 `+N`） |
| `max_selections` | `int \| None` | `None` | 允许勾选的最大选项数上限 |
| `clearable` | `bool` | `True` | 右侧是否显示一键 `×` 清空图标 |
| `max_visible` | `int` | `8` | 弹出列表单屏最大可见行数 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_values` | `.set_values(values: Sequence[str])` | `MultiSelect` | 动态批量更新多选值或趋势图序列 |
| `.set_value` | `.set_value(values: Sequence[str])` | `MultiSelect` | 动态更新当前控件数值或选中项 |
| `.set_options` | `.set_options(options: Sequence[str])` | `MultiSelect` | 动态替换下拉框或穿梭框的可选项列表 |
| `.select_all` | `.select_all()` | `MultiSelect` | 一键全选当前所有可选项 |
| `.clear` | `.clear()` | `MultiSelect` | 清空全部子元素、列表项、标签或通知 |
| `.placeholder` | `.placeholder(placeholder: str \| None = None)` | `MultiSelect` | 链式修改占位提示语 |
| `.i18n_placeholder` | `.i18n_placeholder(key: str, **params)` | `MultiSelect` | 将输入/选择器的占位提示语绑定至多国语词条键 |
| `.open` | `.open()` | `MultiSelect` | 展开下拉框、抽屉或命令面板 |
| `.close` | `.close()` | `MultiSelect` | 关闭窗口、模态框、抽屉、气泡或下拉浮层 |
| `.radius` | `.radius(radius: int)` | `MultiSelect` | 自定义圆角逻辑像素半径 |
| `.invalid` | `.invalid(invalid: bool = True)` | `MultiSelect` | 手动开启或解除校验报错红框高亮态 |
| `.disabled` | `.disabled(disabled: bool = True)` | `MultiSelect` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.width` | `.width(width: int)` | `MultiSelect` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `MultiSelect` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float = 1.0)` | `MultiSelect` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `MultiSelect` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `MultiSelect` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `MultiSelect` | 绑定鼠标悬停圆角气泡提示文案 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `MultiSelect` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `MultiSelect` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.values` | `list[str]` | 当前多选选中项列表或序列数值列表 |
| `.value` | `list[str]` | 当前组件核心值 |
| `.is_invalid` | `bool` | 当前是否处于表单报错红框高亮状态 |
| `.is_open` | `bool` | 弹出层、折叠面板、抽屉或命令面板是否处于展开状态 |
| `.is_disabled` | `bool` | 当前是否处于禁用状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

