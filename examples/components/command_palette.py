"""CommandPalette 全局命令面板组件示例：展示 Ctrl+K 模糊搜索、分组图标与快捷键提示。

运行方式：
  python -m examples.components.command_palette
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, CommandPalette, Flex, Kbd, PrimaryButton, Spacer, Text, Window

_LAST_PALETTE: CommandPalette | None = None


def build_demo(app: App) -> Window:
    global _LAST_PALETTE
    _ = app

    with Window(title="CommandPalette 命令面板", width=680, height=380) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("CommandPalette 全局命令面板").size(18).weight("bold")
                Spacer()
                Kbd("Ctrl+K")
                open_btn = PrimaryButton("唤起命令面板", icon="search")

            with Card(padding=16, gap=8, fill=True):
                chosen = Badge("最近执行命令: 无", variant="secondary")
                Text("支持按命令标题、分组或隐藏 keywords 拼音/英文别名实时加权检索。").size(12).muted()

    palette = (
        CommandPalette(placeholder="输入命令名称或关键字搜索...", width=480)
        .add("new_file", "新建 Python 脚本文件", lambda _e: chosen.set_text("已执行: 新建文件"), group="文件操作", icon="plus", shortcut="Ctrl+N", keywords="create file")
        .add("run_test", "运行全量 pytest 测试套件", lambda _e: chosen.set_text("已执行: 运行测试"), group="开发构建", icon="play", shortcut="Ctrl+Shift+T", keywords="pytest test")
        .add("sync_db", "同步远端生产数据库架构", lambda _e: chosen.set_text("已执行: 同步数据库"), group="开发构建", icon="database", keywords="schema migrate")
        .add("switch_theme", "切换明暗主题配色", lambda _e: chosen.set_text("已执行: 切换主题"), group="界面偏好", icon="sun", shortcut="Ctrl+T")
        .bind_shortcut(win, "Ctrl+K")
    )
    open_btn.on_click(lambda _e: palette.open(win))
    _LAST_PALETTE = palette
    return win


def prepare_screenshot(app: App, win: Window) -> None:
    if _LAST_PALETTE is not None:
        _LAST_PALETTE.open(win)
        app.flush()


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
