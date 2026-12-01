# TreeView 树形视图

通过 `'a/b/c'` 斜杠路径字符串自动生成多级可展开/折叠节点的层级树组件。

---

## 何时使用

- 展示工程源码目录树、组织架构树或分类配置树。

---

## 运行效果预览

![TreeView 树形视图](../../assets/screenshots/components/tree_view.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.tree_view`
- **独立源码**：[`examples/components/tree_view.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/tree_view.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Button, Card, Flex, Spacer, Text, TreeView, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="TreeView 树形视图", width=580, height=330) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("TreeView 层级目录树").size(18).weight("bold")
                Spacer()
                path_badge = Badge("点击任意节点查看完整路径", variant="secondary")
                col_btn = Button("折叠 src", variant="outline").padding((10, 4)).height(28)

            with Card(padding=10, fill=True):
                tree = TreeView(
                    items=[
                        "Modern-Fltk/Cargo.toml",
                        "Modern-Fltk/pyproject.toml",
                        "Modern-Fltk/src/lib.rs",
                        "Modern-Fltk/src/widgets/datagrid.rs",
                        "Modern-Fltk/src/widgets/multiselect.rs",
                        "Modern-Fltk/python/modernfltk/__init__.pyi",
                    ]
                ).flex(1.0)

    tree.on_select(lambda _e: path_badge.set_text(f"路径: {tree.selected_path}"))
    col_btn.on_click(lambda _e: tree.collapse("Modern-Fltk/src"))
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
TreeView(items: Sequence[str] | None = None, show_root: bool = False, multi_select: bool = False)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `items` | `Sequence[str] \| None` | `None` | 子条目序列 |
| `show_root` | `bool` | `False` | 树形视图是否显示虚拟根节点 |
| `multi_select` | `bool` | `False` | 是否允许多行选择 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.add` | `.add(path: str)` | `TreeView` | 追加菜单项、命令项、时间轴节点或树形路径节点 |
| `.remove` | `.remove(path: str)` | `TreeView` | 按标识或树路径移除条目 |
| `.clear` | `.clear()` | `TreeView` | 清空全部子元素、列表项、标签或通知 |
| `.expand` | `.expand(path: str)` | `TreeView` | 展开已折叠的分栏面板或展开指定路径树节点 |
| `.collapse` | `.collapse(path: str)` | `TreeView` | 折叠分栏侧面板或收起指定路径树节点 |
| `.select` | `.select(path: str)` | `TreeView` | 按标识、路径或索引选中指定项 |
| `.fill` | `.fill(fill: bool)` | `TreeView` | 设置是否自动填满父容器剩余空间 |
| `.width` | `.width(width: int)` | `TreeView` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `TreeView` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `TreeView` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `TreeView` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `TreeView` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `TreeView` | 设置在父级 `Grid` 网格中横向跨越的列数 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_select(callback)` | `TreeView` | 列表、表格或树节点选中项改变时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.selected_paths` | `list[str]` | 树形视图当前所有选中节点路径列表 |
| `.selected_path` | `str \| None` | 树形视图当前主选中节点的完整斜杠路径 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

