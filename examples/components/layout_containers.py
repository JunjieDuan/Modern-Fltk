"""组件专题 02：声明式布局容器（Flex / Card / Grid / Scroll / SplitPane / Separator / Spacer / Spacing）

涵盖组件：
  - `Flex.row` / `Flex.column`：一维线性弹性容器，支持 `padding`、`gap`、`align`、`justify` 及子项 `.flex(weight)`。
  - `Card`：带圆角、边框与卡片语义背景的表面容器。
  - `Grid`：二维多列网格布局，支持 `columns`、`column_weights` 不等宽权重与子项 `.col_span(n)` 跨列。
  - `SplitPane`：可拖拽水平/垂直分栏容器，支持双击把手复位初始比例与 `collapsible=True` 边缘吸附折叠。
  - `Scroll`：带现代胶囊细滚动条的锚点滚动视口容器。
  - `Separator` & `Spacer`：1px 语义分割线与弹性/定长空白占位器。
  - `Spacing`：基于 4px 栅格的间距常量（`XS=4`, `SM=8`, `MD=12`, `LG=16`, `XL=20`, `XXL=24`, `XXXL=32`）。

运行方式：
  python -m examples.components.layout_containers
"""

from __future__ import annotations

from examples.components._runner import run_component_demo
from modernfltk import (
    App,
    Badge,
    Button,
    Card,
    Flex,
    Grid,
    Icon,
    PrimaryButton,
    Scroll,
    SecondaryButton,
    Separator,
    Spacer,
    Spacing,
    SplitPane,
    Text,
    Window,
)


def build_demo(app: App) -> Window:
    """构建声明式布局容器全景教学窗口。"""
    _ = app
    with Window(title="ModernFltk · 声明式布局容器教学", width=940, height=580) as win:
        with Flex.column(padding=Spacing.LG, gap=Spacing.MD, fill=True):
            # 顶部标题栏行：演示 Flex.row + Spacer 两端推开对齐
            with Flex.row(align="center", gap=Spacing.SM, fill=False):
                Icon("panel-left", size=18, color="primary")
                Text("声明式布局系统（零手写像素坐标）").size(20).weight("bold")
                Spacer()
                ratio_badge = Badge("SplitPane 比例: 44%", variant="secondary")
                collapse_btn = SecondaryButton("折叠/展开左栏").padding((10, 5))
                reset_btn = Button("复位分栏", variant="outline").padding((10, 5))

            Separator()

            # 主体可拖拽分栏：左侧展示 Flex 比例伸缩 + Grid 跨列；右侧展示 Scroll 滚动卡片流
            with SplitPane(
                direction="horizontal",
                ratio=0.56,
                min_pane_size=220,
                collapsible=True,
                fill=True,
            ) as split:
                # 左半栏
                with Flex.column(padding=(0, 0, 8, 0), gap=Spacing.MD, fill=True):
                    # 1. Flex 权重分配演示
                    with Card(padding=Spacing.MD, gap=Spacing.SM):
                        Text("1. Flex.row 弹性权重 (.flex) 与自然行高保护").size(14).weight("bold")
                        Text("单行按钮在拉伸行中保持自然 36px 高度；兄弟容器按 .flex(1) : .flex(2) 分配剩余宽度：").size(12).muted()
                        with Flex.row(gap=Spacing.SM, align="center", fill=False):
                            PrimaryButton("固定自然宽")
                            with Card(padding=8):
                                Text(".flex(1.0)").size(12).align("center")
                            with Card(padding=8).flex(2.0):
                                Text(".flex(2.0) 两倍剩余空间").size(12).align("center")

                    # 2. Grid 多列权重与 .col_span(n) 跨列演示
                    with Card(padding=Spacing.MD, gap=Spacing.SM).flex(1.0):
                        Text("2. Grid 多列不等宽权重与 .col_span(2) 跨列").size(14).weight("bold")
                        Text("3 列网格（column_weights=[1.0, 1.0, 1.5]），首行卡片横跨前 2 列：").size(12).muted()
                        with Grid(columns=3, gap=Spacing.SM, column_weights=[1.0, 1.0, 1.5], fill=True):
                            with Card(padding=10, gap=4).col_span(2):
                                Badge("col_span(2)", variant="default")
                                Text("横跨第 1～2 列的主概览区").size(13).weight("bold")
                            with Card(padding=10, gap=4):
                                Badge("权重 1.5x", variant="success")
                                Text("第 3 列宽面板").size(13).weight("bold")
                            with Card(padding=10, gap=4):
                                Text("单元格 (2, 1)").size(12).muted()
                            with Card(padding=10, gap=4):
                                Text("单元格 (2, 2)").size(12).muted()
                            with Card(padding=10, gap=4):
                                Text("单元格 (2, 3)").size(12).muted()

                # 右半栏：Scroll 纵向滚动容器
                with Card(padding=Spacing.MD, gap=Spacing.SM, fill=True):
                    with Flex.row(align="center", gap=8, fill=False):
                        Text("3. Scroll 纵向滚动视口 + 胶囊细滚动条").size(14).weight("bold")
                        Spacer()
                        bottom_btn = Button("滚到底部", variant="ghost").padding((8, 4))

                    with Scroll(direction="vertical", gap=Spacing.SM, fill=True) as scroll_box:
                        for idx in range(1, 9):
                            with Card(padding=12, gap=4):
                                with Flex.row(align="center", gap=8, fill=False):
                                    Badge(f"区块 #{idx:02d}", variant="outline")
                                    Text(f"响应式卡片流条目 {idx}").size(13).weight("bold")
                                    Spacer()
                                    Text(f"Spacing.MD = {Spacing.MD}px").size(11).muted()
                                Text(
                                    "拖拽中间分隔把手时，左侧 Grid 与右侧 Scroll 内容宽度会自动实时重新计算。"
                                ).size(12).muted()

    split.on_change(
        lambda _e: ratio_badge.set_text(
            "SplitPane: 已折叠" if split.is_collapsed else f"SplitPane 比例: {round(split.ratio * 100)}%"
        )
    )
    collapse_btn.on_click(
        lambda _e: (
            split.expand() if split.is_collapsed else split.collapse("first"),
            ratio_badge.set_text("SplitPane: 已折叠" if split.is_collapsed else f"SplitPane 比例: {round(split.ratio * 100)}%"),
        )
    )
    reset_btn.on_click(
        lambda _e: (
            split.reset(),
            ratio_badge.set_text(f"SplitPane 比例: {round(split.ratio * 100)}%"),
        )
    )
    bottom_btn.on_click(lambda _e: scroll_box.scroll_to_bottom())
    return win


def main() -> None:
    app = App(theme="zinc-dark", locale="zh-CN")
    win = build_demo(app)
    run_component_demo(app, win)


if __name__ == "__main__":
    main()
