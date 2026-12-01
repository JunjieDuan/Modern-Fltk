# ListView 列表视图

配备现代胶囊细滚动条与刷新选中保持能力的单列高性能列表。

---

## 何时使用

- 展示会话列表、算子工具箱、待办队列或简单导航条目。

---

## 运行效果预览

![ListView 列表视图](../../assets/screenshots/components/list_view.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.list_view`
- **独立源码**：[`examples/components/list_view.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/list_view.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, ListView, SecondaryButton, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="ListView 列表视图", width=560, height=300) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("ListView 单选列表视图").size(18).weight("bold")
                Spacer()
                picked = Badge("选中: 实时性能遥测队列", variant="default")
                add_btn = SecondaryButton("+ 追加条目").padding((10, 4)).height(28)

            with Card(padding=10, fill=True):
                lv = ListView(
                    items=[
                        "实时性能遥测队列 (Active)",
                        "集群慢查询分析快照",
                        "TLS 证书轮换计划任务",
                        "对象存储冷备归档记录",
                        "跨可用区容灾演练日志",
                    ],
                    selected=0,
                ).flex(1.0)

    lv.on_select(lambda _e: picked.set_text(f"选中: {lv.selected_value}"))
    add_btn.on_click(lambda _e: lv.append(f"新任务队列 #{len(lv.items) + 1}"))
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
ListView(items: Sequence[str] | None = None, selected: int | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `items` | `Sequence[str] \| None` | `None` | 子条目序列 |
| `selected` | `int \| None` | `None` | 初始选中的索引或右侧已选条目列表 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_items` | `.set_items(items: Sequence[str], preserve_selection: bool = True)` | `ListView` | 替换全部条目序列 |
| `.append` | `.append(item: str)` | `ListView` | 在列表末尾追加单个条目 |
| `.clear` | `.clear()` | `ListView` | 清空全部子元素、列表项、标签或通知 |
| `.select` | `.select(index: int)` | `ListView` | 按标识、路径或索引选中指定项 |
| `.fill` | `.fill(fill: bool)` | `ListView` | 设置是否自动填满父容器剩余空间 |
| `.width` | `.width(width: int)` | `ListView` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `ListView` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `ListView` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `ListView` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `ListView` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `ListView` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `ListView` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_select(callback)` | `ListView` | 列表、表格或树节点选中项改变时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.items` | `list[str]` | 当前条目字符串列表 |
| `.selected_index` | `int \| None` | 当前选中项的 0 基索引（未选中时为 `None`） |
| `.selected_value` | `str \| None` | 列表当前选中项的字符串值 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

