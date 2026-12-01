"""TreeView 层级树视图组件示例：展示斜杠路径构建树节点、编程式展开/收起与选中监听。

运行方式：
  python -m examples.components.tree_view
"""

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
