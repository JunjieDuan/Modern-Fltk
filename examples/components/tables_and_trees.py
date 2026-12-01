"""组件专题 11：企业级虚拟化数据网格、排序表格、列表与层级树（DataGrid / Table / ListView / TreeView）

涵盖组件：
  - `DataGrid`：旗舰级高性能数据表格：
      1) 支持 `selection_mode="checkbox" | "radio" | "none"`（含表头全选/半选复选框）与 `row_numbers=True` 序号列；
      2) 支持 `column_badges` 语义状态胶囊列与 `column_actions` 行内胶囊操作按钮（编辑/删除）；
      3) 双击单元格唤醒原生 `Fl_Input` 行内编辑器（完整支持中文/日文输入法 IME 与 `Tab`/`Shift+Tab` 跨列连跳）
         或 `column_editors` 枚举下拉编辑器；
      4) 手动拖拽表头分隔线调整列宽后自动记忆，刷新数据保留选中行与滚动条位置（`preserve_selection=True`）；
      5) 支持 `set_virtual_source(100_000, fn)` 十万行 $O(1)$ 视口按需虚拟化渲染！
  - `Table`：轻量排序多列表格。
  - `ListView`：带现代胶囊滚动条的高性能单选列表框。
  - `TreeView`：支持斜杠路径语法（`"src/widgets/datagrid.rs"`）快速构建的层级树视图。

运行方式：
  python -m examples.components.tables_and_trees
"""

from __future__ import annotations

from examples.components._runner import run_component_demo
from modernfltk import (
    App,
    Badge,
    Button,
    Card,
    ContextMenu,
    DataGrid,
    Flex,
    Icon,
    ListView,
    SegmentedControl,
    Spacer,
    SplitPane,
    Tab,
    Table,
    Tabs,
    Text,
    Toast,
    TreeView,
    Window,
)


def build_demo(app: App) -> Window:
    """构建 DataGrid CRUD/十万行虚拟化、Table、ListView 与 TreeView 教学窗口。"""
    _ = app
    crud_rows: list[list[str]] = [
        ["SRV-101", "api-gateway-prod", "上海一区", "核心网关", "12.4%", "运行中", ""],
        ["SRV-102", "llm-infer-worker-01", "北京智算", "GPU 推理", "86.2%", "高负载", ""],
        ["SRV-103", "pg-primary-cluster", "上海一区", "存储引擎", "31.0%", "运行中", ""],
        ["SRV-104", "redis-session-cache", "东京边缘", "缓存节点", "8.5%", "运行中", ""],
        ["SRV-105", "audit-cold-archiver", "法兰克福", "归档任务", "0.0%", "维护中", ""],
        ["SRV-106", "metrics-ingestor-02", "北京智算", "监控采集", "44.8%", "运行中", ""],
    ]

    with Window(title="ModernFltk · 数据网格 DataGrid、表格与树视图教学", width=1140, height=620) as win:
        with Flex.column(padding=18, gap=12, fill=True):
            with Flex.row(align="center", gap=10, fill=False):
                Icon("database", size=18, color="primary")
                Text("DataGrid 富交互 CRUD / 十万行虚拟化 & TreeView / ListView").size(20).weight("bold")
                Spacer()
                info_badge = Badge("双击名称/角色可原地编辑 · Tab 跨列跳转", variant="secondary")

            with SplitPane(direction="horizontal", ratio=0.73, fill=True):
                # 左主区：DataGrid（支持切换 CRUD 富交互模式 vs 100,000 行虚拟数据源模式）
                with Card(padding=14, gap=10, fill=True):
                    with Flex.row(align="center", gap=8, fill=False):
                        Text("1. DataGrid").size(14).weight("bold")
                        dataset_seg = SegmentedControl(["CRUD 交互表", "100,000 行虚拟源"], value="CRUD 交互表")
                        sel_seg = SegmentedControl(["复选框", "单选框", "无选择"], value="复选框")
                        Spacer()
                        reset_col_btn = Button("重置列宽", variant="ghost").padding((8, 4)).height(28)

                    row_menu = ContextMenu()
                    grid = (
                        DataGrid(
                            headers=["ID", "服务名称 (可编辑)", "可用区", "角色 (下拉)", "CPU", "状态", "操作"],
                            rows=crud_rows,
                            editable_columns=[1, 3],
                            sortable=True,
                            selection_mode="checkbox",
                            row_numbers=True,
                        )
                        .column_editors({3: ["核心网关", "GPU 推理", "存储引擎", "缓存节点", "监控采集", "归档任务"]})
                        .column_badges(5, {"运行中": "success", "高负载": "warning", "维护中": "secondary"})
                        .column_actions(6, [("详情", "outline"), ("重启", "danger")])
                        .column_aligns(["left", "left", "center", "center", "right", "center", "center"])
                        .column_weights([0.9, 1.9, 0.9, 1.1, 0.8, 0.9, 1.4])
                        .set_checked_rows([0, 2])
                        .context_menu(row_menu)
                        .flex(1.0)
                    )

                # 右侧栏：Tabs 切换展示 TreeView + ListView + Table
                with Card(padding=12, gap=10, fill=True):
                    with Tabs(active=0, fill=True):
                        with Tab("TreeView & ListView", padding=8, gap=10):
                            Text("2. TreeView 层级工程树").size(13).weight("bold")
                            tree = (
                                TreeView(
                                    items=[
                                        "Modern-Fltk/Cargo.toml",
                                        "Modern-Fltk/src/lib.rs",
                                        "Modern-Fltk/src/widgets/datagrid.rs",
                                        "Modern-Fltk/src/widgets/overlay.rs",
                                        "Modern-Fltk/src/drawing/primitives.rs",
                                        "Modern-Fltk/python/modernfltk/__init__.pyi",
                                    ]
                                )
                                .flex(1.2)
                            )
                            Text("3. ListView 快速单选列表").size(13).weight("bold")
                            lv = ListView(
                                items=["活跃告警队列 (2)", "慢查询分析日志", "连接池健康快照", "自动扩缩容历史"],
                                selected=0,
                            ).flex(1.0)

                        with Tab("轻量 Table", padding=8, gap=8):
                            Text("4. Table 轻量可排序多列表格").size(13).weight("bold")
                            Table(
                                columns=["指标名", "当前值", "P99"],
                                rows=[
                                    ["QPS", "14,820", "18,400"],
                                    ["延迟", "1.4 ms", "4.2 ms"],
                                    ["错误率", "0.01%", "0.05%"],
                                ],
                                sortable=True,
                            ).column_aligns(["left", "right", "right"]).flex(1.0)

    row_menu.add(
        "查看当前选中行数据",
        lambda _e: Toast.show(win, f"选中行: {grid.selected_data}", variant="info"),
        icon="eye",
    )

    def switch_dataset() -> None:
        if dataset_seg.value.startswith("100,000"):
            grid.column_actions(6, [])
            grid.set_virtual_source(
                100_000,
                lambda r, c: (
                    f"ROW-{r + 1:06d}",
                    f"virtual-node-{(r % 512) + 1:03d}",
                    ("上海一区", "北京智算", "东京边缘")[r % 3],
                    ("核心网关", "GPU 推理", "存储引擎")[r % 3],
                    f"{(r * 17) % 95 + 3}.{(r * 7) % 10}%",
                    ("运行中", "高负载", "维护中")[r % 3],
                    "虚拟按需渲染",
                )[c],
                preserve_selection=False,
            )
            info_badge.set_text("已切换至 100,000 行 O(1) 虚拟数据源！任意拖拽滚动条零卡顿")
        else:
            grid.column_actions(6, [("详情", "outline"), ("重启", "danger")])
            grid.set_rows(crud_rows, preserve_selection=False)
            info_badge.set_text("CRUD 模式：支持双击编辑、勾选与行内动作按钮")

    dataset_seg.on_change(lambda _e: switch_dataset())
    sel_seg.on_change(
        lambda _e: grid.selection_mode(
            {"复选框": "checkbox", "单选框": "radio", "无选择": "none"}.get(sel_seg.value, "checkbox")
        )
    )
    reset_col_btn.on_click(lambda _e: (grid.reset_column_widths(), info_badge.set_text("已恢复比例列宽")))
    grid.on_check(lambda _e: info_badge.set_text(f"当前已勾选行数: {len(grid.checked_rows)} 行"))
    grid.on_action(
        lambda ev: Toast.show(
            win,
            f"触发第 {(ev.index or 0) + 1} 行动作按钮: [{ev.value}]",
            variant="warning" if ev.value == "重启" else "info",
        )
    )
    grid.on_cell_edit(lambda ev: info_badge.set_text(f"单元格修改已提交: {ev.value}"))
    tree.on_select(lambda _e: info_badge.set_text(f"选中树节点: {tree.selected_path}"))
    lv.on_select(lambda _e: info_badge.set_text(f"选中列表项: {lv.selected_value}"))
    return win


def main() -> None:
    app = App(theme="zinc-dark", locale="zh-CN")
    win = build_demo(app)
    run_component_demo(app, win)


if __name__ == "__main__":
    main()
