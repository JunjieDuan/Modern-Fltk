"""组件专题 14：主题设计系统、中英日三语热切换、响应式状态、多线程并发与持久化
（Theme / Color / I18n / State[T] / App.spawn / TaskContext / TaskHandle / AppStorage）

涵盖核心基础设施：
  - `Theme` & `Color`：内置 10 套明暗预设（`zinc` / `slate` / `blue` / `emerald` / `rose` × `light/dark`）
    以及 `Theme.custom(...)` 自定义品牌色令牌实时换肤。
  - `I18n`：内置 `zh-CN` / `en-US` / `ja-JP` 三套系统级词包，组件通过 `.i18n("key")` 声明式绑定后，
    调用 `app.set_locale(...)` 即可实现**零重建全窗口实时热切换**（含中日英系统原生字体自动优选！）。
  - `State[T]`：主线程轻量级响应式状态容器（`.set()` / `.update()` / `.subscribe()`）。
  - `App.spawn`（`TaskContext` / `TaskHandle`）：安全的工作线程并发执行器，后台释放 GIL 计算，
    通过 `ctx.report(pct, msg)` 将进度自动投递回 GUI 主线程更新控件，并支持 `handle.cancel()` 协作取消。
  - `AppStorage`：跨平台原子写盘 JSON 状态存储。

运行方式：
  python -m examples.components.themes_i18n_runtime
"""

from __future__ import annotations

import tempfile
import time
from pathlib import Path

from examples.components._runner import run_component_demo
from modernfltk import (
    App,
    AppStorage,
    Badge,
    Button,
    Card,
    Color,
    DatePicker,
    FilePicker,
    Flex,
    Grid,
    I18n,
    Icon,
    PrimaryButton,
    ProgressBar,
    SecondaryButton,
    SegmentedControl,
    Select,
    Spacer,
    State,
    TaskContext,
    TaskHandle,
    Text,
    Theme,
    TimePicker,
    Toast,
    Window,
)

DEMO_I18N = {
    "zh-CN": {
        "rt.title": "主题换肤、三语热切换与多线程并发运行时",
        "rt.subtitle": "切换上方语言或主题下拉框，所有绑定 .i18n() 的文本与内置选择器将零闪烁原地重排。",
        "rt.picker_hint": "内置组件（文件浏览按钮 / 时间选择器）自动跟随当前语种：",
        "rt.state_title": "State[int] 响应式计数器与 AppStorage 持久化",
        "rt.task_title": "App.spawn 后台工作线程（不阻塞主线程 UI）",
        "rt.start_task": "启动后台计算任务",
        "rt.cancel_task": "取消任务",
    },
    "en-US": {
        "rt.title": "Live Theme Engine, Trilingual Hot-Swap & Async Worker",
        "rt.subtitle": "Switch locale or theme preset above — every .i18n() widget and built-in picker updates in place.",
        "rt.picker_hint": "Built-in pickers (Browse button / TimePicker) localize automatically:",
        "rt.state_title": "State[int] Reactive Store & AppStorage Persistence",
        "rt.task_title": "App.spawn Background Worker (Non-blocking GUI)",
        "rt.start_task": "Start Background Task",
        "rt.cancel_task": "Cancel Task",
    },
    "ja-JP": {
        "rt.title": "テーマ切替・日中英ホットスワップ・非同期タスク基盤",
        "rt.subtitle": "言語やテーマを切り替えると、ウィンドウ再生成なしで全コンポーネントが即座に更新されます。",
        "rt.picker_hint": "標準ピッカー（参照ボタン・時刻選択）も現在の言語に自動追従します：",
        "rt.state_title": "State[int] リアクティブ状態と AppStorage 永続化",
        "rt.task_title": "App.spawn バックグラウンドスレッド実行",
        "rt.start_task": "非同期タスク開始",
        "rt.cancel_task": "キャンセル",
    },
}


def build_demo(app: App) -> Window:
    """构建主题设计系统、中英日三语热切换、State 响应式容器与 App.spawn 并发教学窗口。"""
    I18n.load(DEMO_I18N)
    storage_file = Path(tempfile.gettempdir()) / "modernfltk_doc_runtime_demo.json"
    storage = AppStorage("modernfltk-doc-demo", custom_path=str(storage_file))

    counter: State[int] = State(int(storage.get("counter", 42)))
    active_task: TaskHandle | None = None

    with Window(title="ModernFltk · 主题、多国语热切换与并发运行时教学", width=980, height=590) as win:
        with Flex.column(padding=20, gap=14, fill=True):
            # 顶部控制栏：10 套预设主题切换 + 自定义品牌主题按钮 + 中/英/日三语实时热切换
            with Flex.row(align="center", gap=10, fill=False):
                Icon("globe", size=18, color="primary")
                Text(I18n.t("rt.title")).i18n("rt.title").size(19).weight("bold")
                Spacer()
                theme_sel = Select(options=Theme.available_themes(), value=app.theme_name).width(156)
                custom_theme_btn = SecondaryButton("自定义紫金主题").padding((10, 5))
                locale_seg = SegmentedControl(
                    ["中文", "English", "日本語"],
                    value={"zh-CN": "中文", "en-US": "English", "ja-JP": "日本語"}.get(app.locale, "中文"),
                )

            Text(I18n.t("rt.subtitle")).i18n("rt.subtitle").size(13).muted()

            # 1. 内置本地化选择器展示（zh-CN 浏览... / en-US Browse... / ja-JP 参照...）
            with Card(padding=16, gap=10):
                Text(I18n.t("rt.picker_hint")).i18n("rt.picker_hint").size(14).weight("bold")
                with Flex.row(gap=12, align="center", fill=False):
                    FilePicker(value="D:/reports/quarterly_metrics.parquet").flex(1.4)
                    DatePicker(value="2026-12-01").flex(1.0)
                    TimePicker(value="09:45").flex(0.9)

            with Grid(columns=2, gap=14, fill=True):
                # 2. State[T] 响应式状态订阅 + AppStorage 原子落盘
                with Card(padding=16, gap=12):
                    Text(I18n.t("rt.state_title")).i18n("rt.state_title").size(14).weight("bold")
                    state_badge = Badge(f"State 当前值 = {counter.value}", variant="default")
                    storage_txt = Text(f"AppStorage 路径: {Path(storage.path).name} (自动原子写盘)").size(12).muted()
                    with Flex.row(gap=8, align="center", fill=False):
                        PrimaryButton("+1 递增", icon="plus").on_click(
                            lambda _e: counter.update(lambda v: v + 1)
                        )
                        SecondaryButton("+10 批量").on_click(
                            lambda _e: counter.update(lambda v: v + 10)
                        )
                        Button("归零重置", variant="outline").on_click(lambda _e: counter.set(0))
                    Spacer()
                    # 展示当前激活主题的主色 HEX 值
                    color_info = Text(
                        f"当前主题: {app.theme_name}  |  Primary HEX = {app.theme.primary.to_hex()}"
                    ).size(12).mono().color("primary")

                # 3. App.spawn 后台工作线程进度汇报与协作取消
                with Card(padding=16, gap=12):
                    Text(I18n.t("rt.task_title")).i18n("rt.task_title").size(14).weight("bold")
                    task_status = Badge("空闲待命 · 主线程 60fps 流畅响应", variant="secondary")
                    task_bar = ProgressBar(value=35.0, max=100.0).height(10)
                    task_msg = Text("点击下方按钮在独立工作线程执行耗时任务，并通过 TaskContext 安全回传进度。").size(12).muted()
                    Spacer()
                    with Flex.row(gap=10, align="center", fill=False):
                        start_btn = PrimaryButton(I18n.t("rt.start_task"), icon="zap").i18n("rt.start_task")
                        cancel_btn = Button(I18n.t("rt.cancel_task"), variant="danger").i18n("rt.cancel_task").disabled(True)

    # 订阅 State[int] 变更并同步写入 AppStorage
    def on_counter_changed(val: int) -> None:
        state_badge.set_text(f"State 当前值 = {val}")
        storage.set("counter", val)
        storage_txt.set_text(f"已持久化 counter={val} -> {Path(storage.path).name}")

    counter.subscribe(on_counter_changed)

    def apply_selected_theme(theme_obj: Theme | str) -> None:
        app.set_theme(theme_obj)
        primary_hex = Color.semantic("primary").to_hex()
        color_info.set_text(f"当前主题: {app.theme_name}  |  Primary HEX = {primary_hex}")

    theme_sel.on_change(lambda ev: apply_selected_theme(str(ev.value or "zinc-dark")))
    custom_theme_btn.on_click(
        lambda _e: apply_selected_theme(
            Theme.custom(
                name="violet-gold-dark",
                base="zinc-dark",
                primary="#8B5CF6",
                primary_foreground="#FFFFFF",
                focus_ring="#A78BFA",
                warning="#F59E0B",
            )
        )
    )
    locale_seg.on_change(
        lambda _e: app.set_locale(
            {"中文": "zh-CN", "English": "en-US", "日本語": "ja-JP"}.get(locale_seg.value, "zh-CN")
        )
    )

    # App.spawn 工作线程函数（在 Python 后台线程运行，不得直接触碰 Widget，仅通过 TaskContext 汇报）
    def heavy_worker(ctx: TaskContext) -> str:
        steps = 20
        for step in range(1, steps + 1):
            if ctx.is_cancelled:
                return "已响应取消信号"
            time.sleep(0.08)
            pct = (step / steps) * 100.0
            ctx.report(pct, f"正在归并分片 {step}/{steps} ({pct:.0f}%)...")
        return "全部分片归并校验完成！"

    def start_worker() -> None:
        nonlocal active_task
        if active_task is not None and active_task.is_running:
            return
        start_btn.disabled(True)
        cancel_btn.disabled(False)
        task_status.variant("warning").set_text("后台线程运行中...")
        active_task = app.spawn(
            heavy_worker,
            window=win,
            on_progress=lambda pct, msg: (
                task_bar.set_value(float(pct)),
                task_msg.set_text(str(msg)),
            ),
            on_done=lambda result: (
                start_btn.disabled(False),
                cancel_btn.disabled(True),
                task_status.variant("success").set_text(str(result)),
                Toast.show(win, str(result), variant="success"),
            ),
            on_error=lambda err: (
                start_btn.disabled(False),
                cancel_btn.disabled(True),
                task_status.variant("danger").set_text(f"异常: {err}"),
            ),
        )

    def cancel_worker() -> None:
        if active_task is not None:
            active_task.cancel()

    start_btn.on_click(lambda _e: start_worker())
    cancel_btn.on_click(lambda _e: cancel_worker())
    return win


def main() -> None:
    app = App(theme="zinc-dark", locale="zh-CN")
    win = build_demo(app)
    run_component_demo(app, win)


if __name__ == "__main__":
    main()
