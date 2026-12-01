# DataGrid 高级数据网格

支持复选框/单选框、自动行号、语义徽章列、行内动作按钮、原生输入法双击编辑、拖拽列宽记忆与十万行 $O(1)$ 视口虚拟化的旗舰表格。

---

## 何时使用

- 构建企业级 CRUD 数据管理台，或展示数万至十万行实时监控/审计日志记录。

---

## 运行效果预览

![DataGrid 高级数据网格](../../assets/screenshots/components/data_grid.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.data_grid`
- **独立源码**：[`examples/components/data_grid.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/data_grid.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, DataGrid, Flex, SegmentedControl, Spacer, Text, Toast, Window

def build_demo(app: App) -> Window:
    _ = app
    rows = [
        ["SRV-101", "api-gateway-prod", "上海一区", "核心网关", "运行中", ""],
        ["SRV-102", "llm-infer-node-01", "北京智算", "GPU 推理", "高负载", ""],
        ["SRV-103", "pg-primary-db", "上海一区", "存储引擎", "运行中", ""],
        ["SRV-104", "redis-session-02", "东京边缘", "缓存节点", "运行中", ""],
        ["SRV-105", "cold-backup-job", "法兰克福", "归档任务", "维护中", ""],
    ]

    with Window(title="DataGrid 高级数据网格", width=820, height=380) as win:
        with Flex.column(padding=18, gap=10, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("DataGrid 富交互数据网格").size(18).weight("bold")
                mode_seg = SegmentedControl(["CRUD 模式", "100,000 行虚拟源"], value="CRUD 模式")
                Spacer()
                log_badge = Badge("双击服务名/角色可原地编辑", variant="secondary")

            with Card(padding=10, fill=True):
                grid = (
                    DataGrid(
                        headers=["实例 ID", "服务名称", "可用区", "角色", "状态", "操作"],
                        rows=rows,
                        editable_columns=[1, 3],
                        sortable=True,
                        selection_mode="checkbox",
                        row_numbers=True,
                    )
                    .column_editors({3: ["核心网关", "GPU 推理", "存储引擎", "缓存节点", "归档任务"]})
                    .column_badges(4, {"运行中": "success", "高负载": "warning", "维护中": "secondary"})
                    .column_actions(5, [("编辑", "outline"), ("重启", "danger")])
                    .column_weights([1.0, 1.8, 1.0, 1.2, 1.0, 1.4])
                    .column_aligns(["left", "left", "center", "center", "center", "center"])
                    .set_checked_rows([0, 2])
                    .flex(1.0)
                )

    def switch_mode() -> None:
        if mode_seg.value.startswith("100,000"):
            grid.column_actions(5, [])
            grid.set_virtual_source(
                100_000,
                lambda r, c: (
                    f"ROW-{r + 1:06d}",
                    f"virtual-service-{r % 256:03d}",
                    ("上海一区", "北京智算", "东京边缘")[r % 3],
                    ("核心网关", "GPU 推理", "存储引擎")[r % 3],
                    ("运行中", "高负载", "维护中")[r % 3],
                    "--",
                )[c],
                preserve_selection=False,
            )
            log_badge.set_text("十万行 O(1) 视口虚拟渲染已开启")
        else:
            grid.column_actions(5, [("编辑", "outline"), ("重启", "danger")])
            grid.set_rows(rows, preserve_selection=False)
            log_badge.set_text("CRUD 模式：支持勾选、编辑与行内按钮")

    mode_seg.on_change(lambda _e: switch_mode())
    grid.on_check(lambda _e: log_badge.set_text(f"已勾选 {len(grid.checked_rows)} 行"))
    grid.on_action(lambda ev: Toast.show(win, f"第 {(ev.index or 0) + 1} 行执行: {ev.value}", variant="info"))
    grid.on_cell_edit(lambda ev: log_badge.set_text(f"已修改单元格: {ev.value}"))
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
DataGrid(headers: Sequence[str], rows: Sequence[Sequence[str]] | None = None, editable_columns: Sequence[int] | None = None, sortable: bool = True, selection_mode: Literal['none', 'checkbox', 'radio'] | str = 'none', row_numbers: bool = False)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `headers` | `Sequence[str]` | *必填* | 数据网格表头列名序列 |
| `rows` | `Sequence[Sequence[str]] \| None` | `None` | 二维字符串行数据序列 |
| `editable_columns` | `Sequence[int] \| None` | `None` | 允许双击原地编辑的 0 基列索引集合 |
| `sortable` | `bool` | `True` | 是否允许点击表头进行升/降序排序 |
| `selection_mode` | `Literal['none', 'checkbox', 'radio'] \| str` | `'none'` | 行首选择列模式（`'none'` | `'checkbox'` 复选框 | `'radio'` 单选框） |
| `row_numbers` | `bool` | `False` | 是否在首列自动渲染行号 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_headers` | `.set_headers(headers: Sequence[str])` | `DataGrid` | 动态更新表格列头名称序列 |
| `.set_columns` | `.set_columns(headers: Sequence[str])` | `DataGrid` | 动态更新表格列名列表 |
| `.i18n_headers` | `.i18n_headers(keys: Sequence[str])` | `DataGrid` | 将表格列头批量绑定至多国语词条键列表 |
| `.set_rows` | `.set_rows(rows: Sequence[Sequence[str]], preserve_selection: bool = True)` | `DataGrid` | 替换表格行数据（`preserve_selection=True` 默认保留选中行与滚动位置） |
| `.set_virtual_source` | `.set_virtual_source(row_count: int, provider: Callable[[int, int], str], preserve_selection: bool = True)` | `DataGrid` | 启用十万行级 $O(1)$ 视口虚拟数据源 `provider(row, col) -> str` |
| `.refresh` | `.refresh()` | `DataGrid` | 通知虚拟表格重新拉取当前可见视口单元格并重绘 |
| `.set_cell` | `.set_cell(row: int, col: int, value: str)` | `DataGrid` | 修改指定 `(row, col)` 单元格的值 |
| `.get_cell` | `.get_cell(row: int, col: int)` | `str` | 读取指定 `(row, col)` 单元格的字符串值 |
| `.edit_cell` | `.edit_cell(row: int, col: int)` | `bool` | 编程式激活指定单元格的行内输入或枚举下拉编辑器 |
| `.column_editors` | `.column_editors(editors: Mapping[int, Sequence[str]])` | `DataGrid` | 为指定列配置双击下拉枚举选项字典 `{col_idx: [选项...]}` |
| `.column_weights` | `.column_weights(weights: Sequence[float])` | `DataGrid` | 设置各列不等宽分配权重 |
| `.set_column_width` | `.set_column_width(col: int, width: int)` | `DataGrid` | 显式设置指定列的像素宽度并记入列宽记忆 |
| `.copy_selection` | `.copy_selection(include_headers: bool = False)` | `str` | 将当前已勾选行（或当前选中行）导出为制表符分隔文本（TSV，可直接粘贴进 Excel）写入系统剪贴板并返回字符串；表格聚焦时按 `Ctrl+C` 同样自动触发复制 |
| `.set_column_widths` | `.set_column_widths(widths: Sequence[int])` | `DataGrid` | 批量设置所有列的像素宽度 |
| `.reset_column_widths` | `.reset_column_widths()` | `DataGrid` | 清除手动拖拽列宽记忆，恢复按比例分配列宽 |
| `.column_aligns` | `.column_aligns(aligns: Sequence[TextAlignValue \| str])` | `DataGrid` | 设置各列文本水平对齐方式（`'left'` / `'center'` / `'right'`） |
| `.selection_mode` | `.selection_mode(mode: Literal['none', 'checkbox', 'radio'] \| str)` | `DataGrid` | 动态切换表格行首选择模式（`'none'` / `'checkbox'` / `'radio'`） |
| `.row_numbers` | `.row_numbers(enabled: bool = True, start: int = 1, header: str = '#')` | `DataGrid` | 开启或关闭行号列并设置起始序号（便于分页偏移同步） |
| `.striped` | `.striped(enabled: bool = True)` | `DataGrid` | 开启或关闭奇偶交替斑马纹底色 |
| `.hover_highlight` | `.hover_highlight(enabled: bool = True)` | `DataGrid` | 开启或关闭鼠标滑过整行高亮反馈 |
| `.row_height` | `.row_height(height: int)` | `DataGrid` | 设置数据行像素高度（默认 `38px`） |
| `.header_height` | `.header_height(height: int)` | `DataGrid` | 设置表头像素高度（默认 `38px`） |
| `.column_badges` | `.column_badges(col: int, mapping: Mapping[str, BadgeVariantValue \| str])` | `DataGrid` | 将指定列配置为语义状态胶囊渲染 `{文本值: 变体名}` |
| `.column_actions` | `.column_actions(col: int, actions: Sequence[str \| tuple[str, ButtonVariantValue \| str]])` | `DataGrid` | 在指定列渲染行内操作按钮组（点击触发 `on_action`） |
| `.scroll_to_row` | `.scroll_to_row(row: int)` | `DataGrid` | 将指定 0 基行号平滑滚动至表格可见视口内 |
| `.select_row` | `.select_row(row: int \| None)` | `DataGrid` | 编程式选中指定 0 基行号（传入 `None` 取消选中） |
| `.set_checked_rows` | `.set_checked_rows(rows: Sequence[int])` | `DataGrid` | 批量设置复选框已勾选的 0 基行号集合 |
| `.clear_checked` | `.clear_checked()` | `DataGrid` | 清空所有复选框勾选状态 |
| `.toggle_row_check` | `.toggle_row_check(row: int)` | `bool` | 切换指定行的复选框勾选状态 |
| `.trigger_action` | `.trigger_action(row: int, col: int, action_index: int = 0)` | `bool` | 编程式触发指定行与动作索引的行内按钮事件 |
| `.sort_by` | `.sort_by(col: int, ascending: bool = True)` | `DataGrid` | 按指定列执行升序或降序排序 |
| `.width` | `.width(width: int)` | `DataGrid` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `DataGrid` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float = 1.0)` | `DataGrid` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `DataGrid` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `DataGrid` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `DataGrid` | 绑定鼠标悬停圆角气泡提示文案 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `DataGrid` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_select(callback)` | `DataGrid` | 列表、表格或树节点选中项改变时触发 |
| `.on_click(callback)` | `DataGrid` | 鼠标左键点击时触发 |
| `.on_double_click(callback)` | `DataGrid` | 鼠标左键双击时触发 |
| `.on_right_click(callback)` | `DataGrid` | 鼠标右键点击数据行时触发（先自动选中该行，再触发回调与右键菜单） |
| `.on_check(callback)` | `DataGrid` | 表格复选框或全选框状态改变时触发 |
| `.on_action(callback)` | `DataGrid` | 点击空状态引导按钮或 `DataGrid` 行内操作按钮时触发（`ev.index` 为行号，`ev.value` 为按钮文案） |
| `.on_cell_edit(callback)` | `DataGrid` | `DataGrid` 单元格原地编辑提交后触发（`ev.value` 为 `[row, col, old_val, new_val]`） |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.headers` | `list[str]` | 数据网格当前表头列名列表 |
| `.column_widths` | `list[int]` | 当前各列实际像素宽度列表（含用户手动拖拽调整结果） |
| `.row_count` | `int` | 当前总数据行数 |
| `.selected_row` | `int \| None` | 表格当前选中的 0 基行号（未选中为 `None`） |
| `.selected_data` | `list[str] \| None` | 表格当前选中行的完整单元格字符串列表 |
| `.checked_rows` | `list[int]` | `DataGrid` 当前复选框已勾选的 0 基行号列表 |
| `.is_editing` | `bool` | 数据网格当前是否有活跃的行内编辑框 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

