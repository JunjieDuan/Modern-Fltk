# Breadcrumb 面包屑

展示当前层级位置并支持点击任意前序节点快速回退的路径导航条。

---

## 何时使用

- 文件系统目录浏览或云资源多层下钻详情页。

---

## 运行效果预览

![Breadcrumb 面包屑](../../assets/screenshots/components/breadcrumb.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.breadcrumb`
- **独立源码**：[`examples/components/breadcrumb.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/breadcrumb.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Breadcrumb, Card, Flex, Separator, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    full_path = ["云控制台", "容器服务 K8s", "上海生产集群", "Pod 详情"]

    with Window(title="Breadcrumb 面包屑组件", width=640, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Breadcrumb 层级面包屑").size(18).weight("bold")
                Spacer()
                hint_badge = Badge("点击前序层级可回退路径", variant="secondary")

            with Card(padding=16, gap=12, fill=True):
                crumb1 = Breadcrumb(full_path)
                Separator()
                Text("自定义分隔符（separator='>'）：").size(12).muted()
                Breadcrumb(["Workspace", "src", "widgets", "navigation.rs"], separator=">")

    def on_jump(idx: int | None) -> None:
        if idx is not None:
            sliced = full_path[: idx + 1]
            crumb1.set_items(sliced)
            hint_badge.set_text(f"已跳转至: {sliced[-1]}")

    crumb1.on_click(lambda ev: on_jump(ev.index))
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
Breadcrumb(items: Sequence[str], separator: str | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `items` | `Sequence[str]` | *必填* | 子条目序列 |
| `separator` | `str \| None` | `None` | 自定义层级分隔符字符串 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_items` | `.set_items(items: Sequence[str])` | `Breadcrumb` | 替换全部条目序列 |
| `.width` | `.width(width: int)` | `Breadcrumb` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Breadcrumb` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float = 1.0)` | `Breadcrumb` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Breadcrumb` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `Breadcrumb` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.disabled` | `.disabled(disabled: bool = True)` | `Breadcrumb` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.tooltip` | `.tooltip(text: str)` | `Breadcrumb` | 绑定鼠标悬停圆角气泡提示文案 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `Breadcrumb` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_click(callback)` | `Breadcrumb` | 鼠标左键点击时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.items` | `list[str]` | 当前条目字符串列表 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

