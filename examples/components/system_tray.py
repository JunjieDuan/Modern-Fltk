"""SystemTray 系统托盘组件示例：展示托盘菜单构建、主窗口绑定与关闭最小化至托盘。

运行方式：
  python -m examples.components.system_tray
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, PrimaryButton, Spacer, SystemTray, Text, Window


def build_demo(app: App, *, create_os_tray: bool = False) -> Window:
    with Window(title="SystemTray 系统托盘", width=600, height=270) as win:
        win.close_to_tray(create_os_tray)
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("SystemTray 后台常驻托盘").size(18).weight("bold")
                Spacer()
                status_badge = Badge("close_to_tray 已配置", variant="success")

            with Card(padding=16, gap=10, fill=True):
                Text("支持左键单击托盘图标一键切换主窗口显隐、勾选菜单项及三语菜单热切换：").size(13).muted()
                Text(
                    "tray = SystemTray(icon='activity', tooltip='守护助手')\n"
                    "    .bind_window(win, toggle_on_click=True)\n"
                    "    .add_check('开机自动监控', True, on_toggle)\n"
                    "    .add('彻底退出', lambda _e: app.quit())"
                ).size(12).mono().color("primary")

    if create_os_tray:
        (
            SystemTray(icon="activity", tooltip="ModernFltk 守护助手")
            .bind_window(win, toggle_on_click=True)
            .add("显示主窗口", lambda _e: win.present())
            .add_check("开启静默守护", True, lambda ev: status_badge.set_text(f"静默守护: {ev.checked}"))
            .add_separator()
            .add("彻底退出程序", lambda _e: app.quit())
        )
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app, create_os_tray=True)
    app.run()
