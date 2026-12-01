"""StatusBar 底部状态栏组件示例：展示底部双栏状态信息与动态实时更新。

运行方式：
  python -m examples.components.status_bar
"""

from __future__ import annotations

from modernfltk import App, Card, Flex, PrimaryButton, SecondaryButton, StatusBar, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="StatusBar 底部状态栏", width=620, height=240) as win:
        with Flex.column(padding=0, gap=0, fill=True):
            with Flex.column(padding=20, gap=12, fill=True):
                with Card(padding=16, gap=10, fill=True):
                    Text("StatusBar 固定 28px 底部状态栏").size(15).weight("bold")
                    with Flex.row(gap=10, fill=False):
                        sync_btn = PrimaryButton("模拟同步完成", icon="check")
                        err_btn = SecondaryButton("模拟网络重连", icon="refresh")

            bar = StatusBar(
                text="就绪 · 已连接本地语言服务器",
                right_text="Ln 42, Col 18 | UTF-8 | Rust + Python",
            )

    sync_btn.on_click(lambda _e: bar.set_text("同步成功 · 全部 12 个工作区已最新").set_right_text("耗时 18ms | UTF-8"))
    err_btn.on_click(lambda _e: bar.set_text("正在尝试重新连接节点...").set_right_text("重试 #1 | UTF-8"))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
