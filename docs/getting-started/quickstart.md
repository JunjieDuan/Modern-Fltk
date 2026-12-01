# 5 分钟快速入门

本节带你从零编写一个包含**声明式卡片布局、输入框、链式样式修饰、事件回调与右下角轻提示**的完整 `ModernFltk` 桌面应用。

---

## 1. 最小可运行程序

新建 `hello_app.py`：

```python
from modernfltk import App, Flex, PrimaryButton, Text, Window

# 1. 初始化应用运行时（指定默认主题与界面语言）
app = App(theme="zinc-dark", locale="zh-CN")

# 2. 使用 with 上下文声明顶层窗口与内部容器树
with Window(title="第一个 ModernFltk 应用", width=480, height=260) as win:
    with Flex.column(padding=24, gap=14, align="center", justify="center"):
        title = Text("你好，ModernFltk！").size(24).weight("bold")
        subtitle = Text("点击下方按钮体验主线程安全事件回调。").size(13).muted()

        PrimaryButton("点我更新文案", icon="check").width(160).height(38).on_click(
            lambda ev: subtitle.set_text(f"已触发来自 {ev.widget_id} 的点击事件！")
        )

# 3. 进入主事件循环（等待期间自动释放 Python GIL）
app.run()
```

运行 `python hello_app.py`，即可看到抗锯齿圆角按钮与深色现代主题窗口。

---

## 2. 进阶实战：带表单联动与轻提示的任务清单

下面我们组合 `Card`、`Input`、`Select`、`ListView`、`Badge` 与 `Toast`，用不到 60 行代码完成一个交互完整的迷你任务管理器：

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
tasks: list[str] = ["[高优] 完成 Rust 核心层编译", "[常规] 编写 MkDocs 组件手册"]

with Window(title="迷你待办工作台", width=620, height=440) as win:
    with Flex.column(padding=0, gap=0, fill=True):
        with Flex.column(padding=18, gap=12, fill=True).flex(1.0):
            # 标题栏行：Spacer() 自动将右侧徽章推到最右端
            with Flex.row(align="center", gap=8, fill=False):
                Text("团队迭代待办清单").size(20).weight("bold")
                Spacer()
                count_badge = Badge(f"共 {len(tasks)} 项", variant="default")

            # 输入工具栏卡片
            with Card(padding=12, gap=10):
                with Flex.row(gap=8, align="center", fill=False):
                    prio_sel = Select(["高优", "常规", "低优"], value="高优").width(100)
                    task_in = Input(placeholder="输入新待办事项，按回车或点击添加...").flex(1.0)
                    add_btn = PrimaryButton("添加事项", icon="plus")
                    del_btn = Button("删除选中", variant="danger", icon="trash")

            # 列表展示区（.flex(1.0) 填满剩余纵向高度）
            task_list = ListView(items=tasks, selected=0).flex(1.0)

        status = StatusBar(text="就绪", right_text="回车快速提交")


def refresh_ui(msg: str) -> None:
    task_list.set_items(tasks)
    count_badge.set_text(f"共 {len(tasks)} 项")
    status.set_text(msg)


def add_task() -> None:
    raw = task_in.value.strip()
    if not raw:
        task_in.invalid(True)
        Toast.show(win, "请先输入待办内容！", variant="warning")
        return
    task_in.invalid(False)
    tasks.append(f"[{prio_sel.value}] {raw}")
    task_in.set_value("")
    refresh_ui(f"已新增事项：{raw}")
    Toast.show(win, "已成功添加新事项", variant="success")


def remove_selected() -> None:
    idx = task_list.selected_index
    if idx is None or idx >= len(tasks):
        return
    removed = tasks.pop(idx)
    refresh_ui(f"已删除：{removed}")


add_btn.on_click(lambda _e: add_task())
task_in.on_submit(lambda _e: add_task())
del_btn.on_click(lambda _e: remove_selected())

app.run()
```

---

## 3. 刚学到的四个核心模式

1. **声明式上下文嵌套（`with ...:`）**：进入 `with Window / Flex / Card:` 时自动压栈父容器，内部实例化的所有控件自动挂载为当前容器的子节点，退出 `with` 块时自动闭合计算布局，无需手动调用 `add()` 或 `begin()/end()`。
2. **链式构建修饰（Builder Chaining）**：`.size(20).weight("bold")`、`.width(100)`、`.flex(1.0)`、`.on_click(...)` 全部返回控件自身（`Self`），支持一气呵成配置样式与事件。
3. **命令式动态更新**：保存需要后续修改的控件变量（如 `count_badge`、`task_list`），在回调中调用 `.set_text(...)`、`.set_items(...)`、`.invalid(True)`，框架会自动触发局部重算与无闪烁重绘。
4. **统一 `Event` 对象**：所有交互回调均接收强类型 [`Event`](../reference/api-index.md#event) 实例，统一提供 `event.widget_id`、`event.event_type`、`event.value`、`event.checked`、`event.index` 等结构化字段。
