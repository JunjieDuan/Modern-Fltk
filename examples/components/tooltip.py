"""Tooltip 圆角悬浮文字提示组件示例：展示控件 .tooltip() 绑定与延迟控制。

运行方式：
  python -m examples.components.tooltip
"""

from __future__ import annotations

from modernfltk import App, Button, Card, Flex, PrimaryButton, SecondaryButton, Text, Tooltip, Window

_TARGET_BTN: PrimaryButton | None = None


def build_demo(app: App) -> Window:
    global _TARGET_BTN
    _ = app
    Tooltip.set_delay(200)

    with Window(title="Tooltip 悬浮气泡提示", width=600, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("Tooltip 4×4 超采样圆角提示气泡").size(18).weight("bold")
            with Card(padding=20, gap=12, fill=True):
                Text("将鼠标悬停在下方任意按钮上即可弹出自适应边界的圆角提示气泡：").size(12).muted()
                with Flex.row(gap=14, align="center", fill=False):
                    b1 = PrimaryButton("生产环境发布", icon="upload").tooltip("快捷键 Ctrl+Shift+P · 立即推送至生产集群")
                    SecondaryButton("导出审计报表", icon="download").tooltip("导出当前筛选条件下的 CSV 明细")
                    Button("重置缓存", variant="danger", icon="trash").tooltip("清空本地磁盘 LRU 缓存索引")

    _TARGET_BTN = b1
    return win


def prepare_screenshot(app: App, win: Window) -> None:
    if _TARGET_BTN is not None:
        bx, by, bw, bh = _TARGET_BTN.bounds
        Tooltip.show(win, bx + bw // 2, by + bh, "快捷键 Ctrl+Shift+P · 立即推送至生产集群")
        app.flush()


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
