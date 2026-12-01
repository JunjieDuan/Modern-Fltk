"""Table 基础数据表格组件示例：展示表头点击排序、列宽比例分配、对齐方式与行选择。

运行方式：
  python -m examples.components.table
"""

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
