"""Checkbox 复选框组件示例：展示抗锯齿对勾渲染、选中状态联动与禁用态。

运行方式：
  python -m examples.components.checkbox
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Checkbox, Flex, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Checkbox 复选框组件", width=560, height=270) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Checkbox 复选框").size(18).weight("bold")
                Spacer()
                summary = Badge("已启用 2 项安全策略", variant="default")

            with Card(padding=18, gap=12, fill=True):
                c1 = Checkbox("启用双向 TLS 1.3 传输加密", checked=True)
                c2 = Checkbox("开启敏感接口操作审计日志", checked=True)
                c3 = Checkbox("允许公网匿名调试访问", checked=False)
                Checkbox("只读锁定基线策略（Disabled 禁用态）", checked=True).disabled(True)

    def update_count() -> None:
        enabled = sum(1 for c in (c1, c2, c3) if c.checked)
        summary.set_text(f"已启用 {enabled} 项安全策略")

    for cb in (c1, c2, c3):
        cb.on_change(lambda _e: update_count())
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
