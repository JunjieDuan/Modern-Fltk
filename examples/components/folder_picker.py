"""FolderPicker 文件夹选择器组件示例：展示目录路径选取、一键清空与三语自适应浏览按钮。

运行方式：
  python -m examples.components.folder_picker
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, FolderPicker, SegmentedControl, Spacer, Text, Window


def build_demo(app: App) -> Window:
    with Window(title="FolderPicker 文件夹选择器", width=620, height=250) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("FolderPicker 文件夹选择器").size(18).weight("bold")
                Spacer()
                lang_seg = SegmentedControl(["中文", "EN", "日本語"], value="中文")

            with Card(padding=18, gap=10, fill=True):
                Text("本地知识库索引目录（切换右上角语言观察按钮文案自动本地化）：").size(13)
                fp = FolderPicker(
                    value="D:/workspace/datasets/enterprise-rag-documents",
                )
                path_badge = Badge("状态: 路径有效", variant="success")

    lang_seg.on_change(
        lambda _e: app.set_locale(
            {"中文": "zh-CN", "EN": "en-US", "日本語": "ja-JP"}[lang_seg.value]
        )
    )
    fp.on_change(lambda ev: path_badge.set_text(f"当前目录: {ev.value or '已清空'}"))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
