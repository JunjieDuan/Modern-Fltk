"""DataGrid 高级数据网格组件示例：展示复选框、序号列、状态徽章列、行内操作按钮与双击原地编辑。

运行方式：
  python -m examples.components.data_grid
"""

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
