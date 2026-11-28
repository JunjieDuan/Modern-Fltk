"""ModernFltk v1.2 Productivity & AI Workbench Showcase (Phases Q-V).

Demonstrates:
- Phase Q: Searchable `ComboBox` with 30+ AI models & substring highlighting
- Phase R: `FormField` declarative validation + automatic `.invalid()` red focus/border
- Phase S: `app.spawn(...)` + `TaskContext` background worker with live progress & cancellation
- Phase T: `CommandPalette` (`Ctrl+K`) fuzzy action launcher with keycap shortcut badges
- Phase U: `AppStorage` (`persist_preferences` + `Window.persist`) & OS `Notification`
- Phase V: `TimePicker`, `RangeSlider`, `EmptyState`, `Avatar`, and `Kbd`
"""

from __future__ import annotations

import time

from modernfltk import (
    App,
    AppStorage,
    Avatar,
    Badge,
    Card,
    ComboBox,
    CommandPalette,
    EmptyState,
    Event,
    FilePicker,
    Flex,
    FolderPicker,
    FormField,
    Grid,
    Input,
    Kbd,
    Notification,
    NumberInput,
    PrimaryButton,
    ProgressBar,
    RangeSlider,
    Scroll,
    SecondaryButton,
    Sidebar,
    Spacer,
    StatusBar,
    Tab,
    Tabs,
    TaskContext,
    TaskHandle,
    Text,
    TimePicker,
    TitleBar,
    Toast,
    Window,
)

MODEL_CATALOG = [
    "deepseek-r1-671b",
    "deepseek-r1-distill-qwen-32b",
    "deepseek-v3-0324",
    "qwen-2.5-coder-32b-instruct",
    "qwen-2.5-72b-instruct",
    "gpt-4o-2024-11-20",
    "gpt-4.1-mini",
    "claude-3.7-sonnet",
    "claude-3.5-haiku",
    "gemini-2.5-pro",
    "llama-3.3-70b-instruct",
    "mistral-large-2411",
]


def build_productivity_suite(storage_path: str | None = None) -> tuple[App, Window, CommandPalette]:
    storage = AppStorage("com.modernfltk.productivity_suite", custom_path=storage_path)
    app = App(theme="zinc-dark", locale="zh-CN").persist_preferences(storage)

    active_task: list[TaskHandle | None] = [None]

    with Window(
        title="ModernFltk v1.2 生产力工作台",
        width=1080,
        height=720,
        frameless=True,
    ).persist(storage, "main_window") as win:
        with TitleBar(height=42, padding=(12, 0, 8, 0), gap=10):
            Avatar(text="JD", size=26, status="online", color="primary")
            Text("ModernFltk v1.2 · AI 生产力工作台").size(13).weight("bold")
            Badge("v1.2 Ready", variant="success")
            Spacer()
            cmd_btn = SecondaryButton("命令面板", icon="search").padding((4, 10)).height(28)
            Kbd("Ctrl+K")

        with Flex.row(fill=True):
            sidebar = (
                Sidebar(width=210, collapsed_width=56)
                .section("工作空间")
                .item("pipeline", "推理与表单校验", icon="cpu", badge="P1")
                .item("datasets", "空状态与数据仓", icon="database", badge="P2")
            )

            with Scroll(padding=20, gap=16, fill=True):
                tabs = Tabs(fill=False, height=600)
                with tabs:
                    with Tab("模型部署与后台任务", gap=14):
                        with Card(padding=18, gap=14, fill=False):
                            with Flex.row(gap=10, align="center", fill=False):
                                Text("推理管道配置（含 FormField 实时校验）").size(16).weight("bold")
                                Spacer()
                                Kbd("Ctrl+Enter")

                            with Grid(columns=2, gap=14):
                                with FormField(
                                    label="基础推理模型",
                                    description="支持输入关键字实时过滤 12+ 预置模型",
                                    required=True,
                                ) as model_field:
                                    model_cb = ComboBox(
                                        MODEL_CATALOG,
                                        value="deepseek-r1-distill-qwen-32b",
                                    )

                                with FormField(
                                    label="本地服务监听端口",
                                    description="允许范围：1024 ～ 65535",
                                    required=True,
                                ) as port_field:
                                    port_inp = Input(value="8080", placeholder="1024-65535")

                                with FormField(
                                    label="每日自动快照时间",
                                    description="点击时钟选择或按上下方向键微调",
                                ):
                                    TimePicker(value="02:30", step_minutes=5)

                                with FormField(
                                    label="GPU 温度告警区间 (°C)",
                                    description="拖动双滑块设定预警与降频阈值",
                                ):
                                    temp_range = RangeSlider(
                                        min=30.0, max=100.0, value=(65.0, 85.0), step=1.0
                                    )

                                with FormField(
                                    label="模型权重文件",
                                    required=True,
                                ) as weight_field:
                                    weight_fp = FilePicker(
                                        value="D:/models/deepseek-r1-q4.gguf",
                                        filter="*.gguf\t*.safetensors",
                                    )

                                with FormField(
                                    label="索引产物输出目录",
                                ):
                                    FolderPicker(value="D:/workspace/vector_store")

                                with FormField(label="最大并发 Batch"):
                                    NumberInput(value=16, min=1, max=128, step=1)

                        with Card(padding=18, gap=12, fill=False):
                            Text("主线程安全后台并发任务 (App.spawn)").size(15).weight("bold")
                            job_progress = ProgressBar(value=0.0)
                            with Flex.row(gap=10, align="center", fill=False):
                                run_btn = PrimaryButton("校验并启动后台索引", icon="play")
                                cancel_btn = SecondaryButton("取消任务", icon="close").disabled(True)
                                range_lbl = Text("告警区间: 65°C - 85°C").size(12).muted()

                    with Tab("知识库数据集", gap=14):
                        empty_box = EmptyState(
                            title="尚未挂载本地知识库分片",
                            description="点击下方按钮一键生成示例向量分片，或按 Ctrl+K 呼出全局命令面板。",
                            icon="inbox",
                            action_label="生成示例分片",
                        ).height(260)

        status_bar = StatusBar("就绪 · 按 Ctrl+K 呼出全局命令面板", "v1.2 Suite")

    temp_range.on_change(
        lambda ev: range_lbl.set_text(
            f"告警区间: {ev.value[0]:.0f}°C - {ev.value[1]:.0f}°C"  # type: ignore[index]
        )
    )

    def validate_and_launch(_ev: Event | None = None) -> None:
        ok = True
        if not model_cb.value:
            model_field.set_error("请先选择一个推理模型")
            ok = False
        else:
            model_field.clear_error()

        ptxt = port_inp.value.strip()
        if not ptxt.isdigit() or not (1024 <= int(ptxt) <= 65535):
            port_field.set_error("端口必须是 1024 ～ 65535 之间的整数")
            ok = False
        else:
            port_field.clear_error()

        if not weight_fp.value.strip():
            weight_field.set_error("模型权重路径不能为空")
            ok = False
        else:
            weight_field.clear_error()

        if not ok:
            Toast.show(win, "表单校验未通过，请检查红框字段", variant="danger")
            return

        run_btn.disabled(True)
        cancel_btn.disabled(False)
        job_progress.set_value(0.0)

        def bg_indexer(ctx: TaskContext) -> str:
            steps = 20
            for idx in range(steps):
                if ctx.is_cancelled:
                    return "cancelled"
                pct = (idx + 1) * 100.0 / steps
                ctx.report(pct, f"后台构建向量索引 ({idx + 1}/{steps})...")
                time.sleep(0.04)
            return f"索引构建完成（模型：{model_cb.value}）"

        def on_done(msg: str) -> None:
            run_btn.disabled(False)
            cancel_btn.disabled(True)
            status_bar.set_text(msg)
            Toast.show(win, msg, variant="success")
            Notification.send("ModernFltk 后台任务完成", msg, dispatch_os=False)

        def on_err(err: str) -> None:
            run_btn.disabled(False)
            cancel_btn.disabled(True)
            Toast.show(win, err, variant="danger")

        active_task[0] = app.spawn(
            bg_indexer,
            window=win,
            on_progress=lambda pct, msg: (
                job_progress.set_value(pct),
                status_bar.set_text(msg),
            ),
            on_done=on_done,
            on_error=on_err,
        )

    def cancel_job(_ev: Event) -> None:
        if active_task[0] is not None:
            active_task[0].cancel()
            run_btn.disabled(False)
            cancel_btn.disabled(True)
            status_bar.set_text("后台任务已取消")

    run_btn.on_click(validate_and_launch)
    cancel_btn.on_click(cancel_job)
    win.shortcut("Ctrl+Enter", validate_and_launch)

    empty_box.on_action(
        lambda _e: (
            empty_box.set_title("已挂载 3 个本地向量分片").set_action_label(None),
            Toast.show(win, "示例分片已就绪", variant="success"),
        )
    )

    sidebar.on_change(
        lambda ev: tabs.set_active(0 if str(ev.value) == "pipeline" else 1)
    )

    palette = (
        CommandPalette()
        .add(
            "run.index",
            "校验并启动后台向量索引",
            validate_and_launch,
            group="任务操作",
            icon="play",
            shortcut="Ctrl+Enter",
            keywords="start build index",
        )
        .add(
            "nav.datasets",
            "前往：知识库数据集标签页",
            lambda _e: tabs.set_active(1),
            group="页面导航",
            icon="database",
            keywords="dataset empty",
        )
        .add(
            "theme.light",
            "切换为亮色主题 (Zinc Light)",
            lambda _e: app.set_theme("zinc-light"),
            group="外观与语言",
            icon="sun",
            keywords="light theme",
        )
        .add(
            "theme.dark",
            "切换为暗色主题 (Zinc Dark)",
            lambda _e: app.set_theme("zinc-dark"),
            group="外观与语言",
            icon="moon",
            keywords="dark theme",
        )
        .add(
            "lang.ja",
            "切换语言：日本語 (ja-JP)",
            lambda _e: app.set_locale("ja-JP"),
            group="外观与语言",
            icon="globe",
            keywords="japanese locale",
        )
        .add(
            "lang.zh",
            "切换语言：简体中文 (zh-CN)",
            lambda _e: app.set_locale("zh-CN"),
            group="外观与语言",
            icon="globe",
            keywords="chinese locale",
        )
        .bind_shortcut(win, "Ctrl+K")
    )
    cmd_btn.on_click(lambda _e: palette.open(win))

    return app, win, palette


if __name__ == "__main__":
    suite_app, _win, _pal = build_productivity_suite()
    suite_app.run()
