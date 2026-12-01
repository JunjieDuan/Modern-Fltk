"""MenuBar 顶部菜单栏组件示例：展示层级路径语法、快捷键标注与菜单分割线。

运行方式：
  python -m examples.components.menu_bar
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, MenuBar, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="MenuBar 顶部菜单栏", width=620, height=260) as win:
        with Flex.column(padding=0, gap=0, fill=True):
            menubar = MenuBar()

            with Flex.column(padding=20, gap=12, fill=True):
                with Card(padding=16, gap=8, fill=True):
                    with Flex.row(align="center", gap=8, fill=False):
                        Text("点击顶部菜单栏触发命令").size(15).weight("bold")
                        Spacer()
                        action_badge = Badge("最近命令: 无", variant="secondary")
                    Text("使用 '一级分组/菜单项' 斜杠语法即可快速声明多级桌面菜单结构。").size(12).muted()

    menubar.add("文件(File)/新建项目", lambda _e: action_badge.set_text("新建项目"), shortcut="Ctrl+N")
    menubar.add("文件(File)/保存配置", lambda _e: action_badge.set_text("保存配置"), shortcut="Ctrl+S", divider=True)
    menubar.add("文件(File)/退出", lambda _e: win.close(), shortcut="Ctrl+Q")
    menubar.add("编辑(Edit)/撤销", lambda _e: action_badge.set_text("撤销"), shortcut="Ctrl+Z")
    menubar.add("编辑(Edit)/查找替换", lambda _e: action_badge.set_text("查找替换"), shortcut="Ctrl+F")
    menubar.add("帮助(Help)/关于 ModernFltk", lambda _e: action_badge.set_text("关于 ModernFltk"))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
