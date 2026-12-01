"""TitleBar 无边框自定义标题栏组件示例：展示内嵌图标、标题、分段切换器与系统三联控制键。

运行方式：
  python -m examples.components.title_bar
"""

from __future__ import annotations

from modernfltk import (
    App,
    Badge,
    Button,
    Card,
    Flex,
    Icon,
    SegmentedControl,
    Spacer,
    Text,
    TitleBar,
    Window,
)


def build_demo(app: App) -> Window:
    with Window(
        title="TitleBar 无边框标题栏",
        width=680,
        height=280,
        frameless=True,
        corner_radius=10,
    ) as win:
        with TitleBar(height=42, gap=8):
            Icon("layers", size=16, color="primary")
            Text("ModernFltk Studio").size(13).weight("bold")
            Badge("Frameless", variant="secondary")
            Spacer()
            mode_seg = SegmentedControl(["代码", "设计", "预览"], value="设计")
            Spacer()
            theme_btn = Button("明暗", variant="ghost", icon="sun").padding((8, 4))

        with Flex.column(padding=20, gap=10, fill=True):
            with Card(padding=16, gap=8, fill=True):
                state_txt = Text("当前工作区模式：设计视图").size(15).weight("bold")
                Text(
                    "TitleBar 空白区域自动支持跨混合 DPI 多显示器平滑拖拽与双击最大化还原，右上角自动绘制最小化、最大化与红色关闭按钮。"
                ).size(12).muted()

    mode_seg.on_change(lambda _e: state_txt.set_text(f"当前工作区模式：{mode_seg.value}视图"))
    theme_btn.on_click(
        lambda _e: app.set_theme("zinc-light" if app.theme_name.endswith("dark") else "zinc-dark")
    )
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
