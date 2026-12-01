# Modal 模态对话框

可自由嵌套任意声明式布局与复杂表单的自定义模态子窗口。

---

## 何时使用

- 需要用户完成一段小型表单填写或重要变更确认后再返回主流程时。

---

## 运行效果预览

![Modal 模态对话框](../../assets/screenshots/components/modal.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.modal`
- **独立源码**：[`examples/components/modal.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/modal.py)

```python
from __future__ import annotations

from modernfltk import (
    App,
    Badge,
    Card,
    Flex,
    FormField,
    Input,
    Modal,
    PrimaryButton,
    SecondaryButton,
    Spacer,
    Text,
    Window,
)

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Modal 模态对话框组件", width=580, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Modal 自定义模态子窗口").size(18).weight("bold")
                Spacer()
                res_badge = Badge("点击下方按钮弹出模态框", variant="secondary")

            with Card(padding=18, gap=12, fill=True):
                Text("与系统固定样式对话框不同，Modal 允许在模态窗口中自由编排任意复杂表单、图表或分栏容器：").size(12).muted()
                open_btn = PrimaryButton("打开新建分支 Modal", icon="plus").width(180)

    def show_modal() -> None:
        with Modal(title="新建发布分支", width=380, height=230, corner_radius=8) as dlg:
            with Flex.column(padding=18, gap=12, fill=True):
                with FormField(label="分支名称", required=True):
                    branch_in = Input(value="release/v1.3.0")
                Spacer()
                with Flex.row(gap=8, justify="end", fill=False):
                    SecondaryButton("取消").on_click(lambda _e: dlg.close())
                    PrimaryButton("确认创建", icon="check").on_click(
                        lambda _e: (
                            res_badge.variant("success").set_text(f"已创建: {branch_in.value}"),
                            dlg.close(),
                        )
                    )

    open_btn.on_click(lambda _e: show_modal())
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
```

---

## API 参考

!!! tip "支持 `with` 上下文管理器"
    `Modal` 是容器组件，可使用 `with Modal(...):` 自动挂载内部声明的所有子组件。

### 构造函数

```python
Modal(title: str = 'Dialog', width: int = 420, height: int = 260, resizable: bool = False, frameless: bool = False, corner_radius: int | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `title` | `str` | `'Dialog'` | 标题文本 |
| `width` | `int` | `420` | 显式固定逻辑像素宽度 |
| `height` | `int` | `260` | 显式固定逻辑像素高度 |
| `resizable` | `bool` | `False` | 是否允许用户拖拽窗口边缘缩放尺寸 |
| `frameless` | `bool` | `False` | 是否启用无系统边框现代模式（配合 `TitleBar` 使用） |
| `corner_radius` | `int \| None` | `None` | 窗口圆角逻辑像素半径（Win11 自动联动 DWM 原生圆角裁剪） |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.title` | `.title(value: str)` | `Modal` | 链式设置标题文字 |
| `.set_title` | `.set_title(value: str)` | `Modal` | 动态修改标题文字 |
| `.i18n_title` | `.i18n_title(key: str, **params)` | `Modal` | 将窗口或对话框标题绑定至多国语词条键 |
| `.corner_radius` | `.corner_radius(radius: int)` | `Modal` | 动态调整窗口或模态框圆角半径 |
| `.close` | `.close()` | `bool` | 关闭窗口、模态框、抽屉、气泡或下拉浮层 |
| `.force_close` | `.force_close()` | `None` | 跳过拦截回调立即强制销毁窗口或模态框 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_close(callback)` | `Modal` | 抽屉收起关闭，或窗口请求关闭时触发（窗口回调返回 `False` 可阻止关闭） |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.is_closed` | `bool` | 窗口或模态框是否已被关闭销毁 |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

