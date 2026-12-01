# 企业级用户权限与许可证 CRUD 工作台

![CRUD 权限工作台运行截图](../assets/screenshots/showcase_crud_manager.png)

- **启动命令**：`python -m examples.crud_manager`
- **工程源码**：[`examples/crud_manager.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/crud_manager.py)

---

## 架构与组件组合亮点

1. **`DataGrid` 全功能 CRUD 表格**：
   - 前置动态行号（`row_numbers` 随分页偏移自动计算，如第 2 页从 `11` 开始）；
   - 一键切换**多选复选框**（含表头全选/半选状态与顶部批量启停/批量删除）与**单选框**模式；
   - `column_badges` 状态胶囊列与 `column_actions` 行内 `[编辑] [启停] [删除]` 胶囊按钮；
   - 双击唤醒原生中文输入法行内编辑与下拉枚举选择，右键点击自动选中目标行并弹出 `ContextMenu`。
2. **多维检索与 `Pagination` 分页联动**：
   - 实时组合关键字搜索框、`ComboBox` 部门筛选、`SegmentedControl` 状态过滤、每页条数切换与底部 `Pagination`，零检索结果时自动切换显示 `EmptyState` 引导面板。
3. **双 `Drawer` 业务抽屉**：
   - **新建/编辑抽屉**：使用 `FormField` 必填红框校验包裹 `Input`、`Select`、`NumberInput`、`MultiSelect` 多选权限芯片与 `RadioGroup`。
   - **RBAC 权限审批抽屉**：组合 `Steps` 四步审批向导、`Transfer` 双列表策略穿梭框与 `Timeline` 历史审计时间轴。
