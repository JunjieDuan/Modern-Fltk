"""Accordion 手风琴与 Collapsible 折叠面板组件示例：展示互斥展开与动态高度重排。

运行方式：
  python -m examples.components.accordion
"""

from __future__ import annotations

from modernfltk import Accordion, App, Collapsible, Flex, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Accordion 手风琴组件", width=620, height=340) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("Accordion 互斥手风琴 & Collapsible 折叠面板").size(18).weight("bold")

            with Accordion(multiple=False, gap=8):
                with Collapsible("1. 为什么选择 Rust + PyO3 构建桌面框架？", open=True, icon="zap"):
                    Text(
                        "单扩展文件仅数 MB，无需打包百兆浏览器内核，同时通过 #![forbid(unsafe_code)] 从根源杜绝悬垂指针。"
                    ).size(13).muted()

                with Collapsible("2. 是否支持高分屏与暗色/浅色实时换肤？", open=False, icon="palette"):
                    Text(
                        "内置 10 套明暗预设与 Theme.custom() 自定义品牌令牌，搭配 4×4 超采样抗锯齿绘制圆润边缘。"
                    ).size(13).muted()

                with Collapsible("3. 如何打包分发给没有安装 Python 的最终用户？", open=False, icon="download"):
                    Text(
                        "直接使用 pyinstaller --noconsole --onefile main.py 即可生成独立免安装可执行文件。"
                    ).size(13).muted()
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
