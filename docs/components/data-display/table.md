# Table 基础数据表格

轻量只读多列数据表格，支持表头点击排序、列宽权重分配、对齐控制与拖拽列宽记忆。

---

## 何时使用

- 展示结构简洁的静态或周期刷新指标汇总表。

---

## 运行效果预览

![Table 基础数据表格](../../assets/screenshots/components/table.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.table`
- **独立源码**：[`examples/components/table.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/table.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Spacer, Table, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Table 基础数据表格", width=660, height=320) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Table 轻量可排序数据表格").size(18).weight("bold")
                Spacer()
                sel_badge = Badge("点击表头可升/降序排序", variant="secondary")

            with Card(padding=10, fill=True):
                tbl = (
                    Table(
                        columns=["模块名", "语言", "代码行数", "平均耗时"],
                        rows=[
                            ["modernfltk._core", "Rust", "18,420", "0.24 ms"],
                            ["modernfltk.__init__.pyi", "Python Stub", "2,910", "--"],
                            ["examples.crud_manager", "Python", "829", "1.10 ms"],
                            ["examples.node_editor", "Python", "612", "0.85 ms"],
                        ],
                        sortable=True,
                    )
                    .column_weights([1.8, 1.0, 1.0, 1.0])
                    .column_aligns(["left", "center", "right", "right"])
                    .select_row(0)
                    .flex(1.0)
                )

    tbl.on_select(
        lambda _e: sel_badge.set_text(f"选中行 #{tbl.selected_row}: {(tbl.selected_data or [''])[0]}")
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
Table(columns: Sequence[str], rows: Sequence[Sequence[str]] | None = None, sortable: bool = False, multi_select: bool = False)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `columns` | `Sequence[str]` | *必填* | 网格列数或表格列标题序列 |
| `rows` | `Sequence[Sequence[str]] \| None` | `None` | 二维字符串行数据序列 |
| `sortable` | `bool` | `False` | 是否允许点击表头进行升/降序排序 |
| `multi_select` | `bool` | `False` | 是否允许多行选择 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_columns` | `.set_columns(columns: Sequence[str])` | `Table` | 动态更新表格列名列表 |
| `.set_headers` | `.set_headers(columns: Sequence[str])` | `Table` | 动态更新表格列头名称序列 |
| `.i18n_headers` | `.i18n_headers(keys: Sequence[str])` | `Table` | 将表格列头批量绑定至多国语词条键列表 |
| `.set_rows` | `.set_rows(rows: Sequence[Sequence[str]], preserve_selection: bool = True)` | `Table` | 替换表格行数据（`preserve_selection=True` 默认保留选中行与滚动位置） |
| `.append_row` | `.append_row(row: Sequence[str])` | `Table` | 在表格末尾追加一行数据 |
| `.clear` | `.clear()` | `Table` | 清空全部子元素、列表项、标签或通知 |
| `.select_row` | `.select_row(row: int)` | `Table` | 编程式选中指定 0 基行号（传入 `None` 取消选中） |
| `.copy_selection` | `.copy_selection(include_headers: bool = False)` | `str` | 将选中行导出为制表符分隔文本（TSV）写入系统剪贴板并返回字符串；聚焦时按 `Ctrl+C` 自动复制 |
| `.sort_by` | `.sort_by(column: int, ascending: bool = True)` | `Table` | 按指定列执行升序或降序排序 |
| `.column_weights` | `.column_weights(weights: Sequence[float])` | `Table` | 设置各列不等宽分配权重 |
| `.set_column_width` | `.set_column_width(col: int, width: int)` | `Table` | 显式设置指定列的像素宽度并记入列宽记忆 |
| `.reset_column_widths` | `.reset_column_widths()` | `Table` | 清除手动拖拽列宽记忆，恢复按比例分配列宽 |
| `.column_aligns` | `.column_aligns(aligns: Sequence[TextAlignValue \| str])` | `Table` | 设置各列文本水平对齐方式（`'left'` / `'center'` / `'right'`） |
| `.fill` | `.fill(fill: bool)` | `Table` | 设置是否自动填满父容器剩余空间 |
| `.width` | `.width(width: int)` | `Table` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Table` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `Table` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Table` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `Table` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Table` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `Table` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_select(callback)` | `Table` | 列表、表格或树节点选中项改变时触发 |
| `.on_double_click(callback)` | `Table` | 鼠标左键双击时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.columns` | `list[str]` | 表格当前列名列表 |
| `.row_count` | `int` | 当前总数据行数 |
| `.selected_row` | `int \| None` | 表格当前选中的 0 基行号（未选中为 `None`） |
| `.selected_rows` | `list[int]` | 多选表格当前选中的所有行号列表 |
| `.selected_data` | `list[str] \| None` | 表格当前选中行的完整单元格字符串列表 |
| `.column_widths` | `list[int]` | 当前各列实际像素宽度列表（含用户手动拖拽调整结果） |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

