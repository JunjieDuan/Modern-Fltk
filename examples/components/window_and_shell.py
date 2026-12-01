"""组件专题 01：窗口与桌面系统壳（Window / TitleBar / MenuBar / StatusBar / Modal / SystemTray / GlobalHotkey / Dialog）

涵盖组件：
  - `App`：GUI 运行时单例，统一管理主题、语言、字体与主线程事件循环。
  - `Window`：双缓冲顶层窗口，支持 `frameless=True` 无边框模式、Win11 原生圆角 `corner_radius`、
    `min_size`、`shortcut` 窗口快捷键、`on_close` 关闭拦截与 `close_to_tray` 最小化到托盘。
  - `TitleBar`：无边框窗口专用可组合标题栏，自动处理跨屏 DPI 拖拽、双击最大化与右上角三联控制键。
  - `MenuBar`：桌面菜单栏，使用 `"分组/菜单项"` 路径语法声明多级菜单。
  - `StatusBar`：底部固定 28px 双栏状态条，左侧显示主状态，右侧显示辅助元信息。
  - `Modal`：可嵌套任意声明式布局树的模态子窗口。
  - `Dialog`：系统原生消息框与文件/文件夹对话框（`info` / `alert` / `confirm` / `open_file` / `save_file`）。
  - `SystemTray` & `GlobalHotkey`：后台常驻系统托盘图标菜单与跨进程全局热键唤醒。

运行方式：
  python -m examples.components.window_and_shell
"""

from __future__ import annotations

from examples.components._runner import run_component_demo
from modernfltk import (
    App,
    Badge,
    Button,
    Card,
    Dialog,
    Flex,
    Grid,
    Icon,
    Kbd,
    MenuBar,
    Modal,
    PrimaryButton,
    SecondaryButton,
    Spacer,
    StatusBar,
    Text,
    TitleBar,
    Toast,
    Window,
)


def build_demo(app: App) -> Window:
    """构建无边框现代桌面壳教学窗口。"""
    # 1. 创建无边框圆角窗口：frameless=True 开启自定义标题栏能力，corner_radius=10 启用平台圆角裁剪
    with Window(
        title="ModernFltk · 窗口与桌面壳教学",
        width=960,
        height=540,
        frameless=True,
        corner_radius=10,
    ) as win:
        win.min_size(720, 440).icon("layers")

        # 2. TitleBar 必须作为 Window 的直接子容器，内部可自由组合图标、标题、徽章与快捷按钮
        with TitleBar(height=42, gap=8):
            Icon("layers", size=16, color="primary")
            Text("ModernFltk Desktop Shell").size(13).weight("bold")
            Badge("Frameless + Win11 Rounded", variant="secondary")
            Spacer()
            Kbd("Ctrl+M")
            theme_btn = Button("切换明暗", variant="ghost", icon="sun").padding((10, 4))

        # 3. 主体纵向容器：顶部 MenuBar + 中部业务内容区 + 底部 StatusBar
        with Flex.column(padding=0, gap=0, fill=True):
            menubar = MenuBar()

            with Flex.column(padding=20, gap=14, fill=True).flex(1.0):
                with Flex.row(align="center", gap=10, fill=False):
                    Text("窗口、菜单栏、模态框与系统对话框").size(20).weight("bold")
                    Spacer()
                    state_badge = Badge("就绪 · 主窗口活跃", variant="success")

                Text(
                    "ModernFltk 将复杂的系统窗口句柄、任务栏同步、无边框八向缩放与模态生命周期封装为简洁的上下文管理器。"
                ).size(13).muted()

                with Grid(columns=2, gap=14, fill=True):
                    # 左卡：模态窗口与窗口控制演示
                    with Card(padding=16, gap=12):
                        with Flex.row(align="center", gap=8, fill=False):
                            Icon("settings", size=16, color="primary")
                            Text("1. 自定义 Modal 模态窗与窗口状态").size(15).weight("bold")
                        Text(
                            "通过 with Modal(...) 可弹出任意复杂布局的模态子窗口，并支持关闭事件拦截。"
                        ).size(12).muted()
                        with Flex.row(gap=8, align="center", fill=False):
                            open_modal_btn = PrimaryButton("打开 Modal 模态窗", icon="plus")
                            center_btn = SecondaryButton("窗口居中 (.center)")
                        with Flex.row(gap=8, align="center", fill=False):
                            Badge("close_policy='auto'", variant="outline")
                            Badge("min_size=(720, 440)", variant="outline")

                    # 右卡：原生系统 Dialog 与托盘/热键架构说明
                    with Card(padding=16, gap=12):
                        with Flex.row(align="center", gap=8, fill=False):
                            Icon("bell", size=16, color="primary")
                            Text("2. 原生 Dialog、SystemTray 与 GlobalHotkey").size(15).weight("bold")
                        Text(
                            "Dialog 提供零阻塞之外的原生系统确认框与文件选择；SystemTray 与 GlobalHotkey 支持隐藏主窗口后台常驻。"
                        ).size(12).muted()
                        with Flex.row(gap=8, align="center", fill=False):
                            info_btn = SecondaryButton("系统提示框", icon="info")
                            confirm_btn = Button("二次确认框", variant="outline", icon="check")
                        with Flex.row(gap=8, align="center", fill=False):
                            Badge("SystemTray.bind_window()", variant="default")
                            Badge("GlobalHotkey('Ctrl+Alt+M')", variant="secondary")

            # 4. 底部状态栏：左栏显示操作反馈，右栏显示快捷键与几何尺寸提示
            status_bar = StatusBar(
                text="状态：窗口已挂载自定义 TitleBar、MenuBar 与 StatusBar",
                right_text="快捷键 Ctrl+M 打开模态窗 | UTF-8",
            )

    # 定义弹出自定义 Modal 模态窗口的函数
    def open_demo_modal() -> None:
        state_badge.set_text("模态对话框打开中")
        status_bar.set_text("状态：正在显示自定义 Modal 子窗口")
        with Modal(title="创建新工作空间", width=400, height=220, corner_radius=8) as modal:
            with Flex.column(padding=20, gap=12, fill=True):
                Text("确认初始化新的桌面工程配置？").size(16).weight("bold")
                Text("Modal 内部与 Window 完全一致，可自由嵌套 Flex、Card、FormField 等任意组件。").size(12).muted()
                Spacer()
                with Flex.row(gap=8, justify="end", fill=False):
                    SecondaryButton("取消").on_click(lambda _e: modal.close())
                    PrimaryButton("确认创建", icon="check").on_click(
                        lambda _e: (
                            modal.close(),
                            Toast.show(win, "已通过 Modal 创建工作空间配置", variant="success"),
                            state_badge.set_text("已确认创建"),
                        )
                    )

    # 绑定菜单栏命令、按钮事件与窗口级快捷键
    menubar.add("文件(File)/新建工作区", lambda _e: open_demo_modal(), shortcut="Ctrl+N")
    menubar.add("文件(File)/窗口居中", lambda _e: win.center(), divider=True)
    menubar.add("文件(File)/退出示例", lambda _e: win.close(), shortcut="Ctrl+Q")
    menubar.add("视图(View)/切换明暗主题", lambda _e: toggle_theme())
    menubar.add("帮助(Help)/关于 ModernFltk", lambda _e: Toast.show(win, "ModernFltk Rust + PyO3 GUI", variant="info"))

    def toggle_theme() -> None:
        next_theme = "zinc-light" if app.theme_name.endswith("dark") else "zinc-dark"
        app.set_theme(next_theme)
        status_bar.set_text(f"状态：已实时切换主题至 {next_theme}")

    theme_btn.on_click(lambda _e: toggle_theme())
    open_modal_btn.on_click(lambda _e: open_demo_modal())
    center_btn.on_click(
        lambda _e: (
            win.center(),
            Toast.show(win, "窗口已在当前显示器居中对齐", variant="info"),
        )
    )
    info_btn.on_click(
        lambda _e: Dialog.info("这是系统原生信息提示对话框（Dialog.info）。", title="ModernFltk 提示")
    )
    confirm_btn.on_click(
        lambda _e: state_badge.set_text(
            "用户点击了确认" if Dialog.confirm("是否执行当前桌面同步操作？", title="操作确认") else "用户取消了操作"
        )
    )
    win.shortcut("Ctrl+M", lambda _e: open_demo_modal())
    return win


def main() -> None:
    app = App(theme="zinc-dark", locale="zh-CN")
    win = build_demo(app)
    run_component_demo(app, win)


if __name__ == "__main__":
    main()
