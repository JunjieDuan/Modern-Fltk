# EmptyState 空状态

由圆形图标底衬、标题、说明文案与可选引导按钮组成的居中空数据占位面板。

---

## 何时使用

- 初始化空列表、筛选无匹配结果或新建会话首屏引导。

---

## 运行效果预览

![EmptyState 空状态](../../assets/screenshots/components/empty_state.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.empty_state`
- **独立源码**：[`examples/components/empty_state.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/empty_state.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, EmptyState, Flex, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="EmptyState 空状态组件", width=580, height=340) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("EmptyState 空数据引导占位").size(18).weight("bold")
                Spacer()
                status = Badge("等待创建首条数据", variant="secondary")

            with Card(padding=12, fill=True):
                empty = EmptyState(
                    title="当前工作区暂无部署流水线",
                    description="连接您的 Git 仓库并创建第一条自动化构建与发布任务。",
                    icon="inbox",
                    action_label="立即创建流水线",
                ).flex(1.0)

    empty.on_action(lambda _e: status.variant("success").set_text("已触发主引导动作"))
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
EmptyState(title: str, description: str = '', icon: str | None = 'inbox', action_label: str | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `title` | `str` | *必填* | 标题文本 |
| `description` | `str` | `''` | 辅助说明或描述文案 |
| `icon` | `str \| None` | `'inbox'` | 内置矢量图标名（如 `'check'`、`'search'`）或内联 `'<svg>'` |
| `action_label` | `str \| None` | `None` | 引导主操作按钮文案（为 `None` 时不渲染按钮） |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_title` | `.set_title(title: str)` | `EmptyState` | 动态修改标题文字 |
| `.set_description` | `.set_description(description: str)` | `EmptyState` | 动态修改详细描述文案 |
| `.set_action_label` | `.set_action_label(action_label: str \| None = None)` | `EmptyState` | 动态修改空状态主引导按钮文案 |
| `.i18n` | `.i18n(title_key: str, desc_key: str \| None = None, action_key: str \| None = None, **params)` | `EmptyState` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.width` | `.width(width: int)` | `EmptyState` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `EmptyState` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float)` | `EmptyState` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `EmptyState` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `EmptyState` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_action(callback)` | `EmptyState` | 点击空状态引导按钮或 `DataGrid` 行内操作按钮时触发（`ev.index` 为行号，`ev.value` 为按钮文案） |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

