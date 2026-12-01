# 快速上手教程

本节通过两个渐进示例，帮助你快速掌握 `ModernFltk` 的窗口创建、声明式容器嵌套、链式样式配置与事件回调响应。

---

## 1. 第一个桌面窗口

创建 `hello.py` 并运行：

```python
from modernfltk import App, Flex, PrimaryButton, Text, Window

# 1. 初始化应用运行时单例
app = App(theme="zinc-dark", locale="zh-CN")

# 2. 使用 with 上下文声明窗口与纵向弹性容器
with Window(title="Hello ModernFltk", width=460, height=250) as win:
    with Flex.column(padding=24, gap=12, align="center", justify="center"):
        Text("欢迎使用 ModernFltk").size(24).weight("bold")
        msg = Text("点击下方按钮体验响应式事件回调").size(13).muted()

        PrimaryButton("点我触发事件", icon="zap").width(160).height(38).on_click(
            lambda ev: msg.set_text(f"已触发事件！控件 ID = {ev.widget_id}")
        )

# 3. 启动主事件循环
app.run()
```

---

## 2. 完整实战：带表单校验的待办事项清单

组合 [`Card`](../components/layout/card.md)、[`Input`](../components/data-entry/input.md)、[`Select`](../components/data-entry/select.md)、[`ListView`](../components/data-display/list-view.md) 与 [`Toast`](../components/feedback/toast.md) 构建一个完整的迷你桌面工具：

```python
from modernfltk import (
    App,
    Badge,
    Button,
    Card,
    Flex,
    Input,
    ListView,
    PrimaryButton,
    Select,
    Spacer,
    StatusBar,
    Text,
    Toast,
    Window,
)

app = App(theme="zinc-dark", locale="zh-CN")
items: list[str] = ["[高优] 完成数据库索引优化", "[常规] 评审 v1.3 发布清单"]

with Window(title="迭代待办清单", width=620, height=420) as win:
    with Flex.column(padding=0, gap=0, fill=True):
        with Flex.column(padding=18, gap=12, fill=True).flex(1.0):
            with Flex.row(align="center", gap=8, fill=False):
                Text("团队待办事项").size(20).weight("bold")
                Spacer()
                counter = Badge(f"共 {len(items)} 项", variant="default")

            with Card(padding=12):
                with Flex.row(gap=8, align="center", fill=False):
                    prio = Select(["高优", "常规", "低优"], value="高优").width(96)
                    task_in = Input(placeholder="输入新任务后按回车添加...").flex(1.0)
                    add_btn = PrimaryButton("添加", icon="plus")
                    del_btn = Button("删除选中", variant="danger", icon="trash")

            task_list = ListView(items=items, selected=0).flex(1.0)

        status = StatusBar(text="就绪", right_text="Enter 快速提交")


def add_item() -> None:
    content = task_in.value.strip()
    if not content:
        task_in.invalid(True)
        Toast.show(win, "请输入任务内容！", variant="warning")
        return
    task_in.invalid(False)
    items.append(f"[{prio.value}] {content}")
    task_in.set_value("")
    task_list.set_items(items)
    counter.set_text(f"共 {len(items)} 项")
    status.set_text(f"已添加：{content}")


def delete_selected() -> None:
    idx = task_list.selected_index
    if idx is not None and idx < len(items):
        removed = items.pop(idx)
        task_list.set_items(items)
        counter.set_text(f"共 {len(items)} 项")
        status.set_text(f"已删除：{removed}")


add_btn.on_click(lambda _e: add_item())
task_in.on_submit(lambda _e: add_item())
del_btn.on_click(lambda _e: delete_selected())

app.run()
```
