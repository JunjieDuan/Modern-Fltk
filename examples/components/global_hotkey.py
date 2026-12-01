"""GlobalHotkey 系统全局热键组件示例：展示跨进程快捷键注册、唤醒回调与模拟触发。

运行方式：
  python -m examples.components.global_hotkey
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, GlobalHotkey, Kbd, PrimaryButton, Spacer, Text, Window


def build_demo(app: App, *, register_os: bool = False) -> Window:
    _ = app
    triggers = 0
    hk: GlobalHotkey | None = None

    with Window(title="GlobalHotkey 全局热键", width=600, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("GlobalHotkey 跨进程全局热键").size(18).weight("bold")
                Spacer()
                count_badge = Badge("触发次数: 0", variant="secondary")

            with Card(padding=16, gap=12, fill=True):
                with Flex.row(align="center", gap=10, fill=False):
                    Text("绑定全局热键组合：").size(13)
                    Kbd("Ctrl+Alt+Shift+M")
                    Spacer()
                    sim_btn = PrimaryButton("模拟触发热键回调", icon="zap")
                Text("即使主窗口隐藏在系统托盘且当前焦点位于浏览器或其他应用中，按下热键仍可安全唤醒主线程回调。").size(12).muted()

    def on_hotkey() -> None:
        nonlocal triggers
        triggers += 1
        count_badge.variant("success").set_text(f"触发次数: {triggers}")
        win.present()

    if register_os:
        hk = GlobalHotkey("Ctrl+Alt+Shift+M", lambda _e: on_hotkey())

    sim_btn.on_click(lambda _e: hk.simulate_trigger() if hk is not None else on_hotkey())
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app, register_os=True)
    app.run()
