# Timeline 时间轴

按时间先后纵向串联展示事件节点、语义状态圆点与自适应折行详情的时间流组件。

---

## 何时使用

- 展示工单流转历史、发布审计日志或包裹物流轨迹。

---

## 运行效果预览

![Timeline 时间轴](../../assets/screenshots/components/timeline.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.timeline`
- **独立源码**：[`examples/components/timeline.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/timeline.py)

```python
from __future__ import annotations

from modernfltk import App, Card, Flex, PrimaryButton, Spacer, Text, Timeline, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Timeline 时间轴组件", width=600, height=340) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Timeline 纵向事件时间轴").size(18).weight("bold")
                Spacer()
                add_btn = PrimaryButton("+ 追加新节点").padding((10, 4)).height(28)

            with Card(padding=18, fill=True):
                tl = Timeline(
                    items=[
                        ("创建生产发布单 #2048", "申请人：张伟 · 关联版本 v1.3.0", "09:15", "default"),
                        ("静态安全与类型检查通过", "Clippy 零警告 + mypy --strict 全绿", "09:24", "success"),
                        ("灰度金丝雀流量观察", "10% 生产节点已切流，P99 延迟 1.4ms", "09:40", "warning"),
                    ]
                ).flex(1.0)

    add_btn.on_click(
        lambda _e: tl.add(
            f"全量发布阶段 #{tl.count + 1}",
            "全球边缘集群同步完成。",
            time="10:00",
            variant="success",
        )
    )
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
Timeline(items: Sequence[TimelineItemInput] | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `items` | `Sequence[TimelineItemInput] \| None` | `None` | 子条目序列 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.add` | `.add(title: str, description: str = '', time: str = '', variant: BadgeVariantValue \| str = 'default', icon: str \| None = None)` | `Timeline` | 追加菜单项、命令项、时间轴节点或树形路径节点 |
| `.set_items` | `.set_items(items: Sequence[TimelineItemInput])` | `Timeline` | 替换全部条目序列 |
| `.clear` | `.clear()` | `Timeline` | 清空全部子元素、列表项、标签或通知 |
| `.width` | `.width(width: int)` | `Timeline` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Timeline` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float = 1.0)` | `Timeline` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Timeline` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `Timeline` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Timeline` | 绑定鼠标悬停圆角气泡提示文案 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `Timeline` | 为当前组件绑定右键上下文弹出菜单 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.count` | `int` | 时间轴当前包含的节点数量 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

