# Pagination 分页器

固定 7 槽位智能省略号分页导航组件，支持上万页零溢出跳页。

---

## 何时使用

- 对表格数据集或检索结果进行分页加载与翻页浏览。

---

## 运行效果预览

![Pagination 分页器](../../assets/screenshots/components/pagination.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.pagination`
- **独立源码**：[`examples/components/pagination.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/pagination.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Pagination, Select, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Pagination 分页器组件", width=660, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Pagination 7 槽位智能省略分页器").size(18).weight("bold")
                Spacer()
                info_badge = Badge("第 6 / 50 页 · 共 1,000 条", variant="default")

            with Card(padding=18, gap=14, fill=True):
                Text("无论总页数为 5 页还是 5,000 页，始终保持固定 7 个按钮槽位，绝不横向溢出抖动：").size(12).muted()
                with Flex.row(align="center", gap=10, fill=False):
                    Text("每页条数:").size(12).muted()
                    size_sel = Select(["10", "20", "50"], value="20").width(86)
                    Spacer()
                    pager = Pagination(total=1000, page_size=20, page=6)

    def sync_info() -> None:
        info_badge.set_text(f"第 {pager.page} / {pager.page_count} 页 · 共 {pager.total:,} 条")

    def on_size_change() -> None:
        pager.set_page_size(int(size_sel.value or "20"))
        sync_info()

    pager.on_change(lambda _e: sync_info())
    size_sel.on_change(lambda _e: on_size_change())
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
Pagination(total: int, page_size: int = 20, page: int = 1)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `total` | `int` | *必填* | 数据总记录条数 |
| `page_size` | `int` | `20` | 每页展示的记录条数 |
| `page` | `int` | `1` | 当前页码（从 1 开始计数） |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_page` | `.set_page(page: int)` | `Pagination` | 跳转至指定页码（1 基） |
| `.set_total` | `.set_total(total: int)` | `Pagination` | 更新总记录条数并重算总页数 |
| `.set_page_size` | `.set_page_size(page_size: int)` | `Pagination` | 更新每页条数并重算总页数 |
| `.width` | `.width(width: int)` | `Pagination` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Pagination` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float = 1.0)` | `Pagination` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Pagination` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `Pagination` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.disabled` | `.disabled(disabled: bool = True)` | `Pagination` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.tooltip` | `.tooltip(text: str)` | `Pagination` | 绑定鼠标悬停圆角气泡提示文案 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `Pagination` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `Pagination` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.page` | `int` | 当前页码（1 基） |
| `.page_count` | `int` | 自动计算出的总页数 |
| `.total` | `int` | 数据总条数 |
| `.page_size` | `int` | 每页展示条数 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

