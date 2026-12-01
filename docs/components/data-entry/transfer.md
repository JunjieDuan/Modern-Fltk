# Transfer 穿梭框

左右双栏直观对比「可选池」与「已选列表」并支持双向批量移动与独立搜索的复合穿梭组件。

---

## 何时使用

- RBAC 细粒度权限分配、导出报表字段挑选或集群节点编组。

---

## 运行效果预览

![Transfer 穿梭框](../../assets/screenshots/components/transfer.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.transfer`
- **独立源码**：[`examples/components/transfer.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/transfer.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Spacer, Text, Transfer, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Transfer 穿梭框组件", width=680, height=420) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Transfer 可搜索双列表穿梭框").size(18).weight("bold")
                Spacer()
                count_badge = Badge("已授权: 3 项", variant="default")

            with Card(padding=14, gap=8, fill=True):
                shuttle = Transfer(
                    options=[
                        "nodes:view",
                        "nodes:drain",
                        "pods:exec",
                        "pods:logs",
                        "secrets:rotate",
                        "ingress:publish",
                        "metrics:export",
                        "audit:download",
                    ],
                    selected=["nodes:view", "pods:logs", "metrics:export"],
                    titles=("可选策略池", "已授权策略"),
                    searchable=True,
                ).flex(1.0)

    shuttle.on_change(lambda _e: count_badge.set_text(f"已授权: {len(shuttle.selected)} 项"))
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
Transfer(options: Sequence[str], selected: Sequence[str] | None = None, titles: tuple[str, str] | None = None, searchable: bool = True)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `options` | `Sequence[str]` | *必填* | 可选项字符串列表 |
| `selected` | `Sequence[str] \| None` | `None` | 初始选中的索引或右侧已选条目列表 |
| `titles` | `tuple[str, str] \| None` | `None` | 穿梭框左右两侧面板顶部标题二元组 `(源标题, 目标标题)` |
| `searchable` | `bool` | `True` | 是否在穿梭框面板顶部渲染实时搜索过滤框 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_value` | `.set_value(selected: Sequence[str])` | `Transfer` | 动态更新当前控件数值或选中项 |
| `.set_options` | `.set_options(options: Sequence[str])` | `Transfer` | 动态替换下拉框或穿梭框的可选项列表 |
| `.set_titles` | `.set_titles(source_title: str, target_title: str)` | `Transfer` | 动态修改穿梭框左右面板标题 |
| `.move_all_right` | `.move_all_right()` | `Transfer` | 将左侧全部可选项移入右侧已选列表 |
| `.move_all_left` | `.move_all_left()` | `Transfer` | 将右侧全部已选项移回左侧可选池 |
| `.invalid` | `.invalid(invalid: bool = True)` | `Transfer` | 手动开启或解除校验报错红框高亮态 |
| `.disabled` | `.disabled(disabled: bool = True)` | `Transfer` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.width` | `.width(width: int)` | `Transfer` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Transfer` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float = 1.0)` | `Transfer` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Transfer` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `Transfer` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Transfer` | 绑定鼠标悬停圆角气泡提示文案 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `Transfer` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `Transfer` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `list[str]` | 当前组件核心值 |
| `.selected` | `list[str]` | 穿梭框右侧当前已选字符串列表 |
| `.is_invalid` | `bool` | 当前是否处于表单报错红框高亮状态 |
| `.is_disabled` | `bool` | 当前是否处于禁用状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

