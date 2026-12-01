"""组件专题 10：浮层容器、全局命令面板与加载/通知反馈套件
（Drawer / Popover / ContextMenu / CommandPalette / Alert / Toast / Tooltip / Notification / ProgressBar / Spinner / Skeleton / EmptyState）

涵盖组件：
  - `Drawer`：四向贴边滑出抽屉（`right`/`left`/`top`/`bottom`），基于双层浮层栈架构，内部打开下拉框绝不误关抽屉。
  - `Popover`：锚定在任意目标按钮旁弹出的圆角气泡卡片容器（`toggle_at(anchor)`）。
  - `ContextMenu`：自绘圆角右键上下文菜单，支持快捷键标注与分割线。
  - `CommandPalette`：`Ctrl+K` 居中模糊搜索命令面板，带分组、矢量图标与扁平键帽徽章。
  - `Alert`：4 种语义色条横幅提示（`info` / `success` / `warning` / `danger`）。
  - `Toast`：窗口右下角多条垂直堆叠轻提示队列（每条独立倒计时与 `×` 关闭按钮）。
  - `Tooltip`：自动接管所有控件 `.tooltip("...")` 的 4×4 MSAA 圆角悬浮气泡提示。
  - `ProgressBar`、`Spinner`、`Skeleton`（不可见时自动 0% CPU 休眠）与 `EmptyState` 空状态占位引导。

运行方式：
  python -m examples.components.overlays_and_feedback
"""

from __future__ import annotations

from dataclasses import dataclass

from examples.components._runner import run_component_demo
from modernfltk import (
    Alert,
    App,
    Badge,
    Button,
    Card,
    CommandPalette,
    ContextMenu,
    Drawer,
    EmptyState,
    Flex,
    FormField,
    Grid,
    Icon,
    Input,
    Kbd,
    Notification,
    Popover,
    PrimaryButton,
    ProgressBar,
    SecondaryButton,
    Select,
    Skeleton,
    Spacer,
    Spinner,
    Text,
    Toast,
    Tooltip,
    Window,
)


@dataclass
class OverlayDemoHandles:
    window: Window
    drawer: Drawer
    popover: Popover
    popover_btn: SecondaryButton
    palette: CommandPalette


def build_demo(app: App) -> OverlayDemoHandles:
    """构建浮层、命令面板、加载态与多条堆叠 Toast 教学窗口。"""
    _ = app
    with Window(title="ModernFltk · 浮层、命令面板与通知反馈教学", width=1060, height=640) as win:
        # 1. 预声明右侧滑出 Drawer 抽屉与锚定 Popover 气泡
        with Drawer(
            title="节点运行参数配置抽屉",
            subtitle="双层浮层栈：在抽屉内展开 Select 不会误关闭底层抽屉",
            side="right",
            size=360,
            padding=16,
            gap=12,
        ) as right_drawer:
            with FormField(label="实例别名", required=True):
                Input(value="edge-gateway-shanghai-01")
            with FormField(label="负载均衡策略", description="点击展开测试双层浮层共存"):
                Select(["RoundRobin 轮询", "LeastConn 最少连接", "IPHash 会话保持"], value="LeastConn 最少连接")
            Spacer()
            with Flex.row(gap=8, justify="end", fill=False):
                SecondaryButton("关闭抽屉").on_click(lambda _e: right_drawer.close())
                PrimaryButton("保存生效", icon="check").on_click(
                    lambda _e: (
                        right_drawer.close(),
                        Toast.show(win, "抽屉配置已保存生效", variant="success"),
                    )
                )

        with Popover(width=270, padding=14, gap=8) as quick_pop:
            Text("Popover 锚定式气泡卡片").size(13).weight("bold")
            Text("自动贴合目标控件边缘弹出，点击外部空白或按 Esc 自动收起。").size(12).muted()
            PrimaryButton("知道了").on_click(lambda _e: quick_pop.close())

        # 2. 注册 Ctrl+K 全局命令面板
        palette = (
            CommandPalette(placeholder="输入命令关键字检索（如 toast / drawer / notify）...")
            .add("open_drawer", "打开右侧参数配置抽屉", lambda _e: right_drawer.open(), group="浮层操作", icon="layers", shortcut="Ctrl+D")
            .add("stack_toast", "连续推送 3 条堆叠 Toast 通知", lambda _e: push_stacked_toasts(), group="通知反馈", icon="bell", shortcut="Ctrl+T")
            .add("os_notify", "发送系统级桌面通知 (Notification.send)", lambda _e: trigger_os_notify(), group="系统集成", icon="info")
            .bind_shortcut(win, "Ctrl+K")
        )

        # 右键上下文菜单
        ctx_menu = (
            ContextMenu()
            .add("推送成功 Toast", lambda _e: Toast.show(win, "来自右键菜单的成功提示", variant="success"), icon="check")
            .add("打开右侧配置抽屉", lambda _e: right_drawer.open(), shortcut="Ctrl+D", icon="settings")
            .separator()
            .add("清空当前所有 Toast", lambda _e: Toast.clear(win), icon="trash")
        )

        # 3. 主界面布局
        with Flex.column(padding=18, gap=10, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Icon("bell", size=18, color="primary")
                Text("抽屉、气泡、命令面板、堆叠 Toast 与骨架屏").size(19).weight("bold")
                Spacer()
                Kbd("Ctrl+K")
                open_cmd_btn = PrimaryButton("命令面板", icon="search").tooltip("快捷键 Ctrl+K 呼出全局命令搜索")
                open_drawer_btn = SecondaryButton("右侧 Drawer").tooltip("从窗口右侧滑出抽屉面板")
                pop_btn = SecondaryButton("锚定 Popover").tooltip("在按钮正下方锚定弹出圆角卡片")
                toast_btn = Button("推送 Toast", variant="outline", icon="bell").tooltip("连续推入多条右下角堆叠通知")

            # Alert 横幅展示
            with Grid(columns=2, gap=10, fill=False):
                Alert("系统升级就绪 (Info)", "已启用 4×4 超采样抗锯齿与圆角悬浮 Tooltip。", variant="info")
                Alert("磁盘水位预警 (Warning)", "日志分区使用率达 82%，建议开启自动归档。", variant="warning")

            with Grid(columns=2, gap=14, fill=True):
                # 左卡：EmptyState 空状态引导组件（避开右下角堆叠 Toast 区域，按钮完整展示）
                with Card(padding=16, gap=10, fill=True):
                    Text("1. EmptyState 空数据/无搜索结果引导占位").size(14).weight("bold")
                    empty = EmptyState(
                        title="暂无告警工单记录",
                        description="当前所有微服务均运行健康，点击下方按钮可发送演练通知。",
                        icon="inbox",
                        action_label="发送模拟演练 Toast",
                    ).height(250)

                # 右卡：ProgressBar + Spinner + Skeleton 加载反馈
                with Card(padding=16, gap=12, fill=True):
                    with Flex.row(align="center", gap=8, fill=False):
                        Text("2. 加载进度与零耗电骨架屏").size(14).weight("bold").context_menu(ctx_menu)
                        Spacer()
                        Button("右键菜单演示", variant="outline").padding((8, 3)).height(26).context_menu(ctx_menu)

                    with Flex.row(align="center", gap=12, fill=False):
                        Spinner(size=22, label="正在同步远端分片索引...").width(220)
                        Spacer()
                        prog_lbl = Badge("进度: 74%", variant="default")

                    prog = ProgressBar(value=74.0, max=100.0).height(10)

                    Text("Skeleton 呼吸占位骨架（不可见时自动停表 0% CPU）：").size(12).muted()
                    Skeleton(height=16, radius=6)
                    with Flex.row(gap=10, fill=False):
                        Skeleton(width=120, height=16, radius=6)
                        Skeleton(height=16, radius=6).flex(1.0)

                    with Flex.row(gap=8, fill=False):
                        Button("+10% 进度", variant="outline").on_click(
                            lambda _e: (
                                prog.set_value(min(100.0, prog.value + 10.0)),
                                prog_lbl.set_text(f"进度: {int(prog.value)}%"),
                            )
                        )
                        Button("重置为 25%", variant="ghost").on_click(
                            lambda _e: (prog.set_value(25.0), prog_lbl.set_text("进度: 25%"))
                        )

    def push_stacked_toasts() -> None:
        Toast.show(win, "备份任务 #104 已加入后台队列", variant="info", duration_ms=4000)
        Toast.show(win, "节点 shanghai-02 延迟略微升高 (48ms)", variant="warning", duration_ms=4500)
        Toast.show(win, "SSL 证书热更新已全量生效！", variant="success", duration_ms=5000)

    def trigger_os_notify() -> None:
        Notification.send("ModernFltk 桌面通知", "后台构建任务已成功完成！", level="info", dispatch_os=False)
        Toast.show(win, "已触发 Notification.send 通知记录", variant="info")

    open_cmd_btn.on_click(lambda _e: palette.open(win))
    open_drawer_btn.on_click(lambda _e: right_drawer.open())
    pop_btn.on_click(lambda _e: quick_pop.toggle_at(pop_btn))
    toast_btn.on_click(lambda _e: push_stacked_toasts())
    empty.on_action(lambda _e: push_stacked_toasts())
    Tooltip.set_delay(220)

    return OverlayDemoHandles(
        window=win,
        drawer=right_drawer,
        popover=quick_pop,
        popover_btn=pop_btn,
        palette=palette,
    )


def main() -> None:
    app = App(theme="zinc-dark", locale="zh-CN")
    handles = build_demo(app)
    run_component_demo(app, handles.window)


if __name__ == "__main__":
    main()
