"""组件专题 04：按钮家族与分段胶囊控制器（Button / PrimaryButton / SecondaryButton / SegmentedControl）

涵盖组件：
  - `Button`：支持 5 种视觉变体（`primary` / `secondary` / `outline` / `ghost` / `danger`）、
    前置矢量图标 `icon="..."`、自定义圆角 `.radius(px)`、自定义内边距 `.padding((px_x, px_y))`、
    禁用态 `.disabled(True)` 与悬停 `.tooltip("...")`。
  - `PrimaryButton` / `SecondaryButton`：语义化快捷主次动作按钮类。
  - `SegmentedControl`：4x4 超采样圆角胶囊切换器，支持鼠标点击、左右方向键导航与实时 `on_change` 事件。

运行方式：
  python -m examples.components.buttons_and_actions
"""

from __future__ import annotations

from examples.components._runner import run_component_demo
from modernfltk import (
    App,
    Badge,
    Button,
    Card,
    Flex,
    Icon,
    PrimaryButton,
    SecondaryButton,
    SegmentedControl,
    Separator,
    Spacer,
    Text,
    Toast,
    Window,
)


def build_demo(app: App) -> Window:
    """构建按钮五态变体与分段切换器教学窗口。"""
    _ = app
    click_count = 0

    with Window(title="ModernFltk · 按钮与分段控制器教学", width=980, height=520) as win:
        with Flex.column(padding=20, gap=14, fill=True):
            with Flex.row(align="center", gap=10, fill=False):
                Icon("zap", size=18, color="primary")
                Text("按钮变体、圆角/内边距定制与分段胶囊切换器").size(20).weight("bold")
                Spacer()
                event_badge = Badge("最近触发: 暂无点击", variant="secondary")

            # 1. 五种标准语义变体
            with Card(padding=16, gap=10):
                Text("1. 五种标准视觉变体（4×4 MSAA 超采样抗锯齿圆角）").size(14).weight("bold")
                Text("所有按钮均内置 Normal / Hover / Pressed / Fokus-Ring / Disabled 五态色彩令牌映射：").size(12).muted()
                with Flex.row(gap=10, align="center", fill=False):
                    b1 = PrimaryButton("主操作 Primary", icon="check")
                    b2 = SecondaryButton("次操作 Secondary", icon="layers")
                    b3 = Button("描边 Outline", variant="outline", icon="download")
                    b4 = Button("幽灵 Ghost", variant="ghost", icon="refresh")
                    b5 = Button("危险 Danger", variant="danger", icon="trash")
                    Button("禁用态 Disabled", variant="primary").disabled(True)

            # 2. 图标按钮、全胶囊圆角与紧凑内边距定制
            with Card(padding=16, gap=10):
                Text("2. 自定义圆角 (.radius) 与紧凑/宽松内边距 (.padding)").size(14).weight("bold")
                with Flex.row(gap=12, align="center", fill=False):
                    pill_btn = PrimaryButton("全圆角胶囊按钮 .radius(18)", icon="zap").radius(18).padding((18, 8))
                    compact_btn = Button("紧凑工具栏按钮", variant="outline", icon="settings").padding((10, 4)).height(28)
                    square_btn = SecondaryButton("小圆角 .radius(3)").radius(3)
                    Spacer()
                    counter_btn = PrimaryButton("点我计数 (0)", icon="plus")

            # 3. SegmentedControl 分段切换器
            with Card(padding=16, gap=12).flex(1.0):
                Text("3. SegmentedControl 分段胶囊控制器").size(14).weight("bold")
                Text("常用于时间窗口筛选、视图模式切换或语言切换，支持键盘左右方向键无障碍切换：").size(12).muted()
                Separator()
                with Flex.row(gap=16, align="center", fill=False):
                    Text("监控时间窗：").size(13)
                    range_seg = SegmentedControl(["实时 1m", "近 1 小时", "近 24 小时", "近 7 天"], value="近 1 小时")
                    Spacer()
                    Text("渲染精度：").size(13)
                    mode_seg = SegmentedControl(["标准模式", "4×4 超采样", "极速模式"], value="4×4 超采样")

                selection_summary = Text("当前分段状态：时间窗 = [近 1 小时]  |  渲染精度 = [4×4 超采样]").size(13).color("primary")

    def record_action(name: str) -> None:
        event_badge.set_text(f"最近触发: {name}")
        Toast.show(win, f"点击了按钮：{name}", variant="info", duration_ms=1800)

    b1.on_click(lambda _e: record_action("Primary"))
    b2.on_click(lambda _e: record_action("Secondary"))
    b3.on_click(lambda _e: record_action("Outline"))
    b4.on_click(lambda _e: record_action("Ghost"))
    b5.on_click(lambda _e: record_action("Danger"))
    pill_btn.on_click(lambda _e: record_action("Pill .radius(18)"))
    compact_btn.on_click(lambda _e: record_action("Compact 28px"))
    square_btn.on_click(lambda _e: record_action("Radius 3px"))

    def inc_counter() -> None:
        nonlocal click_count
        click_count += 1
        counter_btn.set_text(f"点我计数 ({click_count})")
        event_badge.set_text(f"累计点击 {click_count} 次")

    counter_btn.on_click(lambda _e: inc_counter())

    def sync_segments() -> None:
        selection_summary.set_text(
            f"当前分段状态：时间窗 = [{range_seg.value}]  |  渲染精度 = [{mode_seg.value}]"
        )
        event_badge.set_text(f"切换分段 -> {range_seg.value} / {mode_seg.value}")

    range_seg.on_change(lambda _e: sync_segments())
    mode_seg.on_change(lambda _e: sync_segments())
    return win


def main() -> None:
    app = App(theme="zinc-dark", locale="zh-CN")
    win = build_demo(app)
    run_component_demo(app, win)


if __name__ == "__main__":
    main()
