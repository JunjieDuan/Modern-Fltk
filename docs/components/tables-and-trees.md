# 11. 数据网格 `DataGrid`、排序表格、列表与树视图

本专题重点讲解框架中最核心的数据密集型组件：`DataGrid`，以及轻量级的 `Table`、`ListView` 与 `TreeView`。

![数据网格与树视图运行截图](../assets/screenshots/11_tables_and_trees.png)

- **交互示例运行**：`python -m examples.components.tables_and_trees`
- **完整企业级 CRUD 参考项目**：`python -m examples.crud_manager`
- **完整源码**：[`examples/components/tables_and_trees.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/tables_and_trees.py)

---

## `DataGrid` — 十万行虚拟化与富交互 CRUD 数据表格

`DataGrid` 专为企业级管理后台、实时遥测面板与日志审计工具打造，集成了传统桌面表格需要大量自研代码才能实现的全部高阶特性：

### 核心能力清单

1. **多选复选框与单选框列**：`selection_mode="checkbox" | "radio" | "none"`，复选框模式自带表头**全选 / 半选（Indeterminate）**联动！
2. **自动序号列**：`.row_numbers(True, start=1, header="#")`，配合分页器可动态设置当前页起始序号（如第 2 页传入 `start=21`）。
3. **语义徽章列与行内胶囊操作按钮**：
   - `.column_badges(col, {"正常": "success", "待审批": "warning", "已禁用": "secondary"})`
   - `.column_actions(col, [("编辑", "outline"), ("删除", "danger")])` + `.on_action(cb)`
4. **原生输入法（IME）行内编辑与枚举下拉编辑**：
   - 双击 `editable_columns` 指定的文本列时，精准弹出内嵌原生 `Fl_Input`，完整支持**中文/日文输入法候选框跟随、鼠标选区、剪贴板粘贴**，按 **`Tab` / `Shift+Tab`** 自动提交当前格并跳到同行下一可编辑列！
   - 对枚举列配置 `.column_editors({col_idx: ["管理员", "研发", "访客"]})`，双击即弹出圆角下拉菜单选择。
5. **交互式列宽拖拽自动记忆**：用户鼠标拖拽表头分隔线调整任意列宽后，窗口缩放或刷新数据时自动保留用户设定的列宽（可通过 `.column_widths` 读取持久化，或调用 `.reset_column_widths()` 恢复比例列宽）。
6. **无闪烁实时刷新状态保持**：`set_rows(rows, preserve_selection=True)` 默认在定时刷新数据时**保留当前选中行、勾选集合、正在编辑的输入框与滚动条位置**！
7. **十万行 $O(1)$ 视口虚拟化**：调用 `.set_virtual_source(100_000, lambda row, col: ...)` 无需构造内存二维大数组，仅按需向 Python 请求当前屏幕可见的 ~20 行单元格文本，十万行首帧渲染仅需 **`~0.25 ms`**！

### 典型 CRUD 配置代码示例

```python
grid = (
    DataGrid(
        headers=["工号", "姓名", "角色", "状态", "操作"],
        rows=[
            ["EMP-001", "张伟", "架构师", "正常", ""],
            ["EMP-002", "李娜", "研发", "待审批", ""],
        ],
        editable_columns=[1, 2],
        sortable=True,
        selection_mode="checkbox",
        row_numbers=True,
    )
    .column_editors({2: ["管理员", "架构师", "研发", "审计员"]})
    .column_badges(3, {"正常": "success", "待审批": "warning", "已禁用": "secondary"})
    .column_actions(4, [("编辑", "outline"), ("删除", "danger")])
    .column_weights([1.0, 1.4, 1.2, 1.0, 1.5])
    .column_aligns(["left", "left", "center", "center", "center"])
)
```

### `DataGrid` 事件回调载荷字典

| 回调注册方法 | `Event` 关键字段说明 |
| :--- | :--- |
| `.on_select(cb)` / `.on_click(cb)` | `ev.index` = 行号，`ev.column` = 列号，`ev.row` = 整行字符串列表 |
| `.on_double_click(cb)` | 双击非编辑列时触发，字段同上 |
| `.on_right_click(cb)` | 右键点击某行时**先自动选中该行**再触发回调并弹出 `.context_menu(menu)` |
| `.on_check(cb)` | 勾选或表头全选变更时触发，`grid.checked_rows` 返回已勾选行号列表 `list[int]` |
| `.on_action(cb)` | 点击行内胶囊按钮时触发：`ev.index` = 行号，`ev.value` = 按钮名称（如 `"编辑"` / `"删除"`） |
| `.on_cell_edit(cb)` | 原地编辑提交后触发：`ev.value` = `["行号", "列号", "旧值", "新值"]` |

---

## `Table`、`ListView` 与 `TreeView`

- **`Table(columns, rows, sortable=True, multi_select=False)`**：轻量只读多列表格，同样支持表头点击排序与拖拽列宽记忆。
- **`ListView(items, selected=0)`**：单列高性能列表，提供 `.set_items(seq, preserve_selection=True)`、`.append(item)`、`.selected_index`、`.selected_value` 与 `.on_select(cb)`。
- **`TreeView(items=["root/src/main.rs", ...])`**：使用 `/` 分隔路径字符串即可自动生成多级可展开/折叠目录树，提供 `.add(path)`、`.remove(path)`、`.expand(path)`、`.collapse(path)`、`.selected_path` 与 `.on_select(cb)`。
