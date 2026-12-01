# Steps 步骤条

展示任务阶段进度并引导用户逐步完成流程的步骤条组件。

---

## 何时使用

- 多步创建向导、部署流水线阶段跟踪或审批流程可视化。

---

## 运行效果预览

![Steps 步骤条](../../assets/screenshots/components/steps.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.steps`
- **独立源码**：[`examples/components/steps.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/steps.py)

```python
from __future__ import annotations

from modernfltk import App, Button, Card, Flex, PrimaryButton, SegmentedControl, Spacer, Steps, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Steps 步骤条组件", width=740, height=280) as win:
        with Flex.column(padding=20, gap=14, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Steps 流程向导步骤条").size(18).weight("bold")
                Spacer()
                status_seg = SegmentedControl(["process", "finish", "error"], value="process")

            with Card(padding=18, gap=16, fill=True):
                wizard = Steps(
                    items=[
                        ("配置数据源", "填写数据库连接串"),
                        ("字段映射", "校验主键与类型约束"),
                        ("灰度同步", "正在同步增量分片"),
                        ("正式切流", "全量读写切换上线"),
                    ],
                    current=2,
                    clickable=True,
                )

                with Flex.row(align="center", gap=8, fill=False):
                    step_txt = Text("当前所处阶段：第 3 步（支持直接点击上方圆圈跳步）").size(12).muted()
                    Spacer()
                    prev_btn = Button("上一步", variant="outline")
                    next_btn = PrimaryButton("下一步")

    wizard.on_change(lambda ev: step_txt.set_text(f"当前所处阶段：第 {(ev.index or 0) + 1} 步"))
    prev_btn.on_click(lambda _e: (wizard.prev(), step_txt.set_text(f"当前所处阶段：第 {wizard.current + 1} 步")))
    next_btn.on_click(lambda _e: (wizard.next(), step_txt.set_text(f"当前所处阶段：第 {wizard.current + 1} 步")))
    status_seg.on_change(lambda _e: wizard.set_status(status_seg.value))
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
Steps(items: Sequence[StepItemInput], current: int = 0, direction: SplitDirectionValue | str = 'horizontal', clickable: bool = True, status: StepStatusValue | str = 'process')
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `items` | `Sequence[StepItemInput]` | *必填* | 子条目序列 |
| `current` | `int` | `0` | 当前所处步骤的 0 基索引 |
| `direction` | `SplitDirectionValue \| str` | `'horizontal'` | 排列、滚动或分割方向 |
| `clickable` | `bool` | `True` | 是否允许鼠标直接点击节点切换步骤 |
| `status` | `StepStatusValue \| str` | `'process'` | 状态标识（步骤状态或头像在线状态） |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_current` | `.set_current(index: int)` | `Steps` | 跳转至指定 0 基步骤索引 |
| `.next` | `.next()` | `Steps` | 前进至下一步骤 |
| `.prev` | `.prev()` | `Steps` | 返回上一步骤 |
| `.set_status` | `.set_status(status: StepStatusValue \| str)` | `Steps` | 动态更新在线状态点或步骤状态 |
| `.set_items` | `.set_items(items: Sequence[StepItemInput])` | `Steps` | 替换全部条目序列 |
| `.clickable` | `.clickable(enabled: bool = True)` | `Steps` | 设置步骤圆圈是否可点击跳转 |
| `.width` | `.width(width: int)` | `Steps` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Steps` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float = 1.0)` | `Steps` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Steps` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `Steps` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.disabled` | `.disabled(disabled: bool = True)` | `Steps` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.tooltip` | `.tooltip(text: str)` | `Steps` | 绑定鼠标悬停圆角气泡提示文案 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `Steps` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `Steps` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.current` | `int` | 当前步骤的 0 基索引 |
| `.step_count` | `int` | 总步骤数 |
| `.status` | `str` | 当前步骤状态字符串 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

