"""Tabs 标签页容器组件示例：展示多标签切换、键盘方向键导航与编程式激活。

运行方式：
  python -m examples.components.tabs
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, SecondaryButton, Spacer, Tab, Tabs, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Tabs 标签页组件", width=640, height=320) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Tabs 分段胶囊标签栏").size(16).weight("bold")
                Spacer()
                active_badge = Badge("当前激活: 概览 (#0)", variant="secondary")
                jump_btn = SecondaryButton("跳至安全策略").padding((10, 4)).height(28)

            with Tabs(active=0, fill=True) as tabs:
                with Tab("概览", padding=14, gap=8):
                    with Card(padding=16, gap=6, fill=True):
                        Text("实例基础概览").size(14).weight("bold")
                        Text("支持点击顶部胶囊切换面板，或在聚焦时按键盘左右方向键切换。").size(12).muted()
                with Tab("监控指标", padding=14, gap=8):
                    with Card(padding=16, gap=6, fill=True):
                        Text("实时性能采集").size(14).weight("bold")
                        Text("CPU 平均利用率 24.5%，内存水位健康。").size(12).muted()
                with Tab("安全策略", padding=14, gap=8):
                    with Card(padding=16, gap=6, fill=True):
                        Text("TLS 与访问控制白名单").size(14).weight("bold")
                        Text("所有入站流量均已启用双向 mTLS 认证。").size(12).muted()

    tabs.on_change(lambda ev: active_badge.set_text(f"当前激活: {ev.value} (#{ev.index})"))
    jump_btn.on_click(lambda _e: tabs.set_active(2))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
