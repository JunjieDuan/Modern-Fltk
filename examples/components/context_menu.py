"""ContextMenu 右键上下文菜单组件示例：展示图标、快捷键提示、分割线与控件绑定。

运行方式：
  python -m examples.components.context_menu
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, ContextMenu, Flex, SecondaryButton, Spacer, Text, Window

_LAST_MENU: ContextMenu | None = None


def build_demo(app: App) -> Window:
    global _LAST_MENU
    _ = app

    with Window(title="ContextMenu 右键上下文菜单", width=600, height=340) as win:
        menu = ContextMenu()

        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("ContextMenu 右键上下文菜单").size(18).weight("bold")
                Spacer()
                picked = Badge("右键点击下方按钮唤起菜单", variant="secondary")

            with Card(padding=18, gap=10, fill=True):
                target = SecondaryButton("在此按钮上点击鼠标右键", icon="menu").width(240).context_menu(menu)
                Spacer()

    menu.add("复制节点配置", lambda _e: picked.set_text("已执行: 复制"), shortcut="Ctrl+C", icon="copy")
    menu.add("重命名实例", lambda _e: picked.set_text("已执行: 重命名"), shortcut="F2", icon="edit")
    menu.separator()
    menu.add("重启服务进程", lambda _e: picked.set_text("已执行: 重启"), icon="refresh")
    menu.add("删除节点（已锁定）", lambda _e: None, icon="trash", disabled=True)
    _ = target
    _LAST_MENU = menu
    return win


def prepare_screenshot(app: App, _win: Window) -> None:
    if _LAST_MENU is not None:
        _LAST_MENU.popup(180, 126)
        app.flush()


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
