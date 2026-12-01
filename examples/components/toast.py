"""Toast 右下角堆叠轻提示队列组件示例：展示多条并发通知堆叠、独立关闭与一键清空。

运行方式：
  python -m examples.components.toast
"""

from __future__ import annotations

from modernfltk import App, Button, Card, Flex, PrimaryButton, SecondaryButton, Text, Toast, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Toast 轻提示通知队列", width=680, height=340) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("Toast 多条垂直堆叠轻提示").size(18).weight("bold")
            with Card(padding=16, gap=10, width=330):
                Text("点击按钮向右下角队列推入通知卡片：").size(12).muted()
                PrimaryButton("推送 Success 提示", icon="check").on_click(
                    lambda _e: Toast.show(win, "配置保存已生效！", variant="success")
                )
                SecondaryButton("推送 Warning 提示", icon="warning").on_click(
                    lambda _e: Toast.show(win, "检测到高延迟抖动 (48ms)", variant="warning")
                )
                Button("清空全部通知", variant="outline", icon="trash").on_click(
                    lambda _e: Toast.clear(win)
                )
    return win


def prepare_screenshot(app: App, win: Window) -> None:
    Toast.show(win, "异步分片索引构建已启动", variant="info", duration_ms=10000)
    Toast.show(win, "节点 shanghai-02 延迟略高", variant="warning", duration_ms=10000)
    Toast.show(win, "SSL 证书热更新全量完成！", variant="success", duration_ms=10000)
    app.flush()


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
