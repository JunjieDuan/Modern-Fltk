"""组件专题 09：工作台导航、分页、手风琴、步骤条与时间轴
（Sidebar / Breadcrumb / Pagination / Tabs / Tab / Accordion / Collapsible / Steps / Timeline）

涵盖组件：
  - `Sidebar`：可折叠现代侧边导航栏，一键切换展开态（`220px` 带分组标题与徽章）与紧凑图标轨态（`56px` Icon Rail）。
  - `Breadcrumb`：层级面包屑路径导航，前序节点可点击跳转，窄宽自动省略折叠。
  - `Pagination`：7 槽位智能省略号分页器（支持数百页零溢出与方向键翻页）。
  - `Tabs` & `Tab`：胶囊分段式多标签页容器。
  - `Accordion` & `Collapsible`：互斥/多开手风琴折叠卡片组，展开收起自动触发父容器高度重算。
  - `Steps`：水平/垂直流程向导步骤条（支持 `process` / `finish` / `error` 状态与点击跳步）。
  - `Timeline`：支持自动折行测高（`height_for_width`）的纵向事件审计时间轴。

运行方式：
  python -m examples.components.navigation_and_steps
"""

from __future__ import annotations

from examples.components._runner import run_component_demo
from modernfltk import (
    Accordion,
    App,
    Badge,
    Breadcrumb,
    Button,
    Card,
    Collapsible,
    Flex,
    Grid,
    Pagination,
    SecondaryButton,
    Sidebar,
    Spacer,
    Steps,
    Tab,
    Tabs,
    Text,
    Timeline,
    Window,
)


def build_demo(app: App) -> Window:
    """构建工作台导航、分页器、步骤条与时间轴综合教学窗口。"""
    _ = app
    with Window(title="ModernFltk · 导航、分页、手风琴、步骤条与时间轴教学", width=1080, height=620) as win:
        with Flex.row(padding=0, gap=0, fill=True):
            # 1. 左侧可折叠 Sidebar（支持点击顶部折叠图标切换 210px <-> 56px Icon Rail）
            sidebar = (
                Sidebar(width=206, collapsed_width=56)
                .section("部署中心")
                .item("pipeline", "发布流水线", icon="layers", badge="3")
                .item("faq", "架构手风琴", icon="folder")
                .section("运维治理")
                .item("audit", "变更审计轴", icon="activity", badge="New")
                .footer_item("collapse_toggle", "收起/展开导航", icon="panel-left")
            )

            # 右侧主内容工作区
            with Flex.column(padding=18, gap=12, fill=True).flex(1.0):
                # 2. 顶部 Breadcrumb 面包屑 + 状态徽章
                with Flex.row(align="center", gap=10, fill=False):
                    crumb = Breadcrumb(["控制台首页", "云原生交付", "v1.3 生产发布流水线"])
                    Spacer()
                    nav_badge = Badge("当前模块: 发布流水线", variant="default")
                    toggle_rail_btn = SecondaryButton("切换侧栏折叠").padding((10, 4)).height(28)

                # 3. Steps 水平流程步骤条
                with Card(padding=14, gap=10):
                    with Flex.row(align="center", gap=8, fill=False):
                        Text("Steps 交互式步骤向导（支持点击任意节点切换步骤）").size(13).weight("bold")
                        Spacer()
                        prev_step_btn = Button("上一步", variant="outline").padding((10, 4)).height(28)
                        next_step_btn = Button("下一步", variant="primary").padding((10, 4)).height(28)

                    steps = Steps(
                        items=[
                            ("代码静态检查", "Clippy & mypy --strict"),
                            ("构建原生扩展", "maturin abi3 wheel"),
                            ("灰度金丝雀验证", "10% 生产流量观测中"),
                            ("全量正式上线", "全球边缘节点同步"),
                        ],
                        current=2,
                    )

                # 4. Tabs 标签页承载 Timeline 时间轴与 Accordion 手风琴
                with Tabs(active=0, fill=True) as main_tabs:
                    with Tab("Timeline 审计时间轴 & Accordion", padding=10, gap=12):
                        with Grid(columns=2, gap=12, fill=True):
                            with Card(padding=14, gap=8):
                                Text("Timeline 纵向事件时间轴").size(14).weight("bold")
                                Timeline(
                                    items=[
                                        ("完成 Rust 核心安全编译", "零 unsafe、零告警通过全平台检查", "10:15", "success"),
                                        ("生成 97 个公开符号类型存根", "通过 mypy --strict 严格静态验证", "10:28", "default"),
                                        ("金丝雀集群流量切换中", "实时监控 P99 延迟稳定在 0.3ms", "10:42", "warning"),
                                    ]
                                )

                            with Card(padding=14, gap=8):
                                Text("Accordion 互斥手风琴折叠面板").size(14).weight("bold")
                                with Accordion(multiple=False, gap=8):
                                    with Collapsible("为什么选择 Rust + FLTK 架构？", open=True, icon="zap"):
                                        Text("数 MB 轻量分发、毫秒级冷启动，兼顾现代抗锯齿自绘与内存安全。").size(12).muted()
                                    with Collapsible("Pagination 如何处理超大页数？", open=False, icon="layers"):
                                        Text("固定 7 个槽位智能计算省略号，上万页宽度恒定不抖动。").size(12).muted()
                                    with Collapsible("Sidebar 折叠后徽章如何展示？", open=False, icon="bell"):
                                        Text("自动切换为右上角状态圆点，并在悬停时显示圆角 Tooltip。").size(12).muted()

                    with Tab("独立 Collapsible 面板演示", padding=12, gap=10):
                        with Collapsible("点击展开/收起高级编译参数说明", open=True, icon="settings"):
                            Text("启用 abi3-py310 后，单次编译产物可直接运行于 Python 3.10 ~ 3.13 所有小版本。").size(13)

                # 5. 底部 Pagination 7 槽位智能省略分页器
                with Flex.row(align="center", gap=10, fill=False):
                    page_info = Text("分页演示：第 5 / 24 页（共 480 条部署记录）").size(12).muted()
                    Spacer()
                    pager = Pagination(total=480, page_size=20, page=5)

    sidebar.on_change(
        lambda ev: (
            sidebar.toggle()
            if ev.value == "collapse_toggle"
            else (
                nav_badge.set_text(f"当前模块: {ev.value}"),
                main_tabs.set_active(1 if ev.value == "faq" else 0),
            )
        )
    )
    toggle_rail_btn.on_click(lambda _e: sidebar.toggle())
    crumb.on_click(lambda ev: nav_badge.set_text(f"面包屑跳转 -> {ev.value}"))
    prev_step_btn.on_click(lambda _e: steps.prev())
    next_step_btn.on_click(lambda _e: steps.next())
    steps.on_change(lambda ev: nav_badge.set_text(f"当前步骤 #{int(ev.index or 0) + 1}"))
    pager.on_change(
        lambda _e: page_info.set_text(
            f"分页演示：第 {pager.page} / {pager.page_count} 页（共 {pager.total} 条部署记录）"
        )
    )
    return win


def main() -> None:
    app = App(theme="zinc-dark", locale="zh-CN")
    win = build_demo(app)
    run_component_demo(app, win)


if __name__ == "__main__":
    main()
