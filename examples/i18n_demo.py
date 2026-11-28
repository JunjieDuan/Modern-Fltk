"""Multilingual (zh-CN / en-US / ja-JP) live hot-swap showcase for ModernFltk.

Demonstrates:
- Zero-rebuild runtime locale switching (`app.set_locale("zh-CN" | "en-US" | "ja-JP")`)
- Automatic CJK font selection (Microsoft YaHei UI / PingFang SC <-> Yu Gothic UI / Hiragino Sans)
- Declarative `.i18n(...)` bindings + `{param}` interpolation + automatic `intrinsic_width` relayout
- Localized built-in chrome (`DatePicker`, `ColorPicker`, `CodeBlock` Copy pill, `SystemTray` menu)
"""

from __future__ import annotations

from modernfltk import (
    Alert,
    App,
    Badge,
    Card,
    Checkbox,
    CodeBlock,
    Collapsible,
    ColorPicker,
    DataGrid,
    DatePicker,
    Drawer,
    Event,
    FilePicker,
    Flex,
    FolderPicker,
    Gauge,
    Grid,
    I18n,
    Input,
    LineChart,
    PrimaryButton,
    ProgressBar,
    Scroll,
    SecondaryButton,
    SegmentedControl,
    Sidebar,
    Spacer,
    StatCard,
    StatusBar,
    Switch,
    SystemTray,
    Tab,
    Tabs,
    Text,
    TitleBar,
    Toast,
    Window,
)

CATALOGS: dict[str, dict[str, object]] = {
    "zh-CN": {
        "app": {
            "title": "ModernFltk 多国语云原生控制台",
            "subtitle": "零重建实时热切换 · 自动中日英字体匹配 · 动态宽度自适应重排",
            "badge": "生产就绪",
        },
        "tray": {
            "tooltip": "ModernFltk 多语言工作台",
            "show": "显示 / 隐藏主窗口",
            "quit": "退出程序",
        },
        "nav": {
            "group_main": "核心工作区",
            "overview": "集群概览",
            "services": "服务编排",
            "preferences": "偏好设置",
        },
        "kpi": {
            "throughput": "每秒请求峰值",
            "throughput_sub": "较昨日同期提升 14.2%",
            "latency": "P99 响应延迟",
            "latency_sub": "东京 / 上海 / 弗吉尼亚三区均值",
            "chart_title": "跨区域流量趋势 (RPS)",
            "gauge_label": "集群健康度",
        },
        "tabs": {
            "services": "服务矩阵",
            "config": "表单与选择器",
            "code": "配置片段",
        },
        "grid": {
            "service": "服务名称",
            "region": "可用区",
            "status": "运行状态",
            "replicas": "副本数",
        },
        "form": {
            "alert_title": "多语言排版提示",
            "alert_desc": "切换语言时，按钮、徽章和表头会自动重新测量字宽并触发 Flex 重排。",
            "search_ph": "搜索微服务、节点或标签...",
            "auto_heal": "启用跨可用区故障自愈",
            "telemetry": "实时推送审计遥测指标",
            "section_sched": "发布窗口与主题色",
            "save": "保存配置",
            "open_drawer": "打开详情抽屉",
            "toast_saved": "已保存当前语言环境 ({lang}) 下的工作区设置！",
        },
        "drawer": {
            "title": "节点巡检详情",
            "subtitle": "实时查看多语言绑定与内置组件本地化效果",
            "body": "日历选择器、取色器按钮、代码块复制按钮以及系统托盘菜单均已同步切换为中文。",
            "close": "关闭抽屉",
        },
        "status": {
            "left": "就绪 · 在线服务数: {count}",
            "right": "当前语言: 简体中文 (zh-CN)",
        },
    },
    "en-US": {
        "app": {
            "title": "ModernFltk Multilingual Cloud Console",
            "subtitle": "Zero-rebuild hot-swap · Auto CJK/Latin font tuning · Dynamic width relayout",
            "badge": "Production Ready",
        },
        "tray": {
            "tooltip": "ModernFltk Multilingual Workbench",
            "show": "Show / Hide Window",
            "quit": "Quit Application",
        },
        "nav": {
            "group_main": "WORKSPACE",
            "overview": "Cluster Overview",
            "services": "Service Mesh",
            "preferences": "Preferences",
        },
        "kpi": {
            "throughput": "Peak Throughput",
            "throughput_sub": "+14.2% vs yesterday baseline",
            "latency": "P99 Latency",
            "latency_sub": "Tokyo / Shanghai / Virginia avg",
            "chart_title": "Cross-Region Traffic (RPS)",
            "gauge_label": "Cluster Health",
        },
        "tabs": {
            "services": "Service Matrix",
            "config": "Forms & Pickers",
            "code": "Deploy Snippet",
        },
        "grid": {
            "service": "Service Name",
            "region": "Region",
            "status": "Health Status",
            "replicas": "Replicas",
        },
        "form": {
            "alert_title": "Multilingual Layout Engine",
            "alert_desc": "Buttons, badges, and headers re-measure glyph widths and relayout automatically.",
            "search_ph": "Filter microservices, nodes, or tags...",
            "auto_heal": "Enable cross-AZ automatic failover",
            "telemetry": "Stream live audit telemetry",
            "section_sched": "Maintenance Window & Accent Color",
            "save": "Save Workspace Settings",
            "open_drawer": "Open Inspector Drawer",
            "toast_saved": "Saved workspace configuration under locale ({lang})!",
        },
        "drawer": {
            "title": "Node Inspector Drawer",
            "subtitle": "Live verification of localized built-in overlays and controls",
            "body": "DatePicker headers, ColorPicker buttons, CodeBlock Copy pill, and SystemTray menus all localized.",
            "close": "Close Inspector",
        },
        "status": {
            "left": "Ready · Active services: {count}",
            "right": "Active Locale: English (en-US)",
        },
    },
    "ja-JP": {
        "app": {
            "title": "ModernFltk 多言語クラウドコンソール",
            "subtitle": "再構築なしの即時言語切替 · 日中英フォント自動最適化 · 動的レイアウト再計算",
            "badge": "本番稼働中",
        },
        "tray": {
            "tooltip": "ModernFltk 多言語ワークベンチ",
            "show": "メインウィンドウを表示 / 非表示",
            "quit": "アプリケーションを終了",
        },
        "nav": {
            "group_main": "ワークスペース",
            "overview": "クラスター概要",
            "services": "サービスメッシュ",
            "preferences": "環境設定",
        },
        "kpi": {
            "throughput": "ピークスループット",
            "throughput_sub": "前日比 +14.2% 向上",
            "latency": "P99 レイテンシ",
            "latency_sub": "東京・上海・バージニア平均",
            "chart_title": "リージョン間トラフィック推移 (RPS)",
            "gauge_label": "稼働健全性",
        },
        "tabs": {
            "services": "サービス一覧",
            "config": "フォームとピッカー",
            "code": "デプロイ構成",
        },
        "grid": {
            "service": "サービス名",
            "region": "リージョン",
            "status": "ステータス",
            "replicas": "レプリカ数",
        },
        "form": {
            "alert_title": "多言語レイアウトエンジン",
            "alert_desc": "言語切替時にボタン・バッジ・表ヘッダーの文字幅を再計測し自動整列します。",
            "search_ph": "マイクロサービス・ノード・タグを検索...",
            "auto_heal": "マルチAZ自動フェイルオーバーを有効化",
            "telemetry": "リアルタイム監査テレメトリを送信",
            "section_sched": "メンテナンス日程とアクセントカラー",
            "save": "ワークスペース設定を保存",
            "open_drawer": "詳細ドロワーを開く",
            "toast_saved": "現在のロケール ({lang}) で設定を保存しました！",
        },
        "drawer": {
            "title": "ノード詳細インスペクター",
            "subtitle": "組み込みコンポーネントのローカライズ動作をリアルタイム確認",
            "body": "カレンダー曜日・カラーピッカー・コードコピーボタン・システムトレイが日本語化されています。",
            "close": "ドロワーを閉じる",
        },
        "status": {
            "left": "準備完了 · 稼働サービス数: {count}",
            "right": "表示言語: 日本語 (ja-JP)",
        },
    },
}

LOCALE_OPTIONS: list[tuple[str, str]] = [
    ("中文", "zh-CN"),
    ("English", "en-US"),
    ("日本語", "ja-JP"),
]

SAMPLE_TOML = """[cluster]
name = "ap-northeast-prod"
locales = ["zh-CN", "en-US", "ja-JP"]
auto_failover = true
max_replicas = 24
"""


def build_i18n_demo(initial_locale: str = "zh-CN") -> tuple[App, Window, SystemTray]:
    I18n.load(CATALOGS)
    app = App(theme="zinc-dark", locale=initial_locale)

    with Window(width=1100, height=720, frameless=True) as win:
        win.i18n_title("app.title")

        with TitleBar(height=42, padding=(14, 0, 8, 0), gap=10):
            Text("").i18n("app.title").size(13).weight("bold")
            Badge("").i18n("app.badge").variant("success")
            Spacer()

            init_lbl = next(
                (lbl for lbl, code in LOCALE_OPTIONS if code == app.locale),
                "中文",
            )
            lang_seg = SegmentedControl(
                [lbl for lbl, _ in LOCALE_OPTIONS],
                value=init_lbl,
            ).width(228).height(28)

            theme_btn = SecondaryButton("Light", icon="sun").height(28)

        drawer = Drawer(side="right", size=380).i18n("drawer.title", "drawer.subtitle")
        with drawer:
            Text("").i18n("drawer.body").muted()
            DatePicker(value="2026-04-15")
            ColorPicker(value="#3B82F6")
            FilePicker(filter="*.toml\t*.json")
            FolderPicker()
            ProgressBar(value=72.0)
            Spacer()
            SecondaryButton("", icon="close").i18n("drawer.close").on_click(
                lambda _e: drawer.close()
            )

        with Flex.row(fill=True):
            sidebar = (
                Sidebar(width=220, collapsed_width=56)
                .section("", i18n_key="nav.group_main")
                .item("overview", "", icon="home", badge="3", i18n_key="nav.overview")
                .item("services", "", icon="layers", i18n_key="nav.services")
                .footer_item("prefs", "", icon="settings", i18n_key="nav.preferences")
            )

            with Scroll(padding=20, gap=16, fill=True):
                with Flex.row(gap=12, align="center", fill=False):
                    with Flex.column(gap=4, fill=False).flex(1.0):
                        Text("").i18n("app.title").size(22).weight("bold")
                        Text("").i18n("app.subtitle").size(13).muted()
                    SecondaryButton("", icon="panel-left").i18n("form.open_drawer").on_click(
                        lambda _e: drawer.open()
                    )
                    PrimaryButton("", icon="check").i18n("form.save").on_click(
                        lambda _e: Toast.show(
                            win,
                            I18n.t("form.toast_saved", lang=I18n.locale()),
                            variant="success",
                        )
                    )

                with Grid(columns=3, gap=14, column_weights=[1.0, 1.0, 1.1]):
                    StatCard(
                        "",
                        "48,920",
                        delta="+14.2%",
                        trend="up",
                        icon="activity",
                        sparkline=[28.0, 32.0, 35.0, 33.0, 41.0, 45.0, 48.9],
                    ).i18n("kpi.throughput", "kpi.throughput_sub")

                    StatCard(
                        "",
                        "11.4 ms",
                        delta="-1.8 ms",
                        trend="up",
                        icon="zap",
                        sparkline=[15.2, 14.8, 13.9, 13.1, 12.4, 11.9, 11.4],
                    ).i18n("kpi.latency", "kpi.latency_sub")

                    Gauge(
                        value=98.4,
                        min=0.0,
                        max=100.0,
                        unit="%",
                        thresholds=(75.0, 90.0),
                        color="success",
                    ).i18n("kpi.gauge_label").height(168)

                LineChart(
                    labels=["00:00", "04:00", "08:00", "12:00", "16:00", "20:00"],
                    series=[
                        ("ap-east", [320.0, 290.0, 460.0, 610.0, 580.0, 640.0], "primary"),
                        ("us-east", [210.0, 240.0, 310.0, 390.0, 430.0, 410.0], "success"),
                    ],
                ).i18n("kpi.chart_title").height(195)

                tabs = Tabs(fill=False, height=430)
                with tabs:
                    with Tab("").i18n("tabs.services"):
                        DataGrid(
                            headers=["Service", "Region", "Status", "Replicas"],
                            rows=[
                                ["auth-gateway", "ap-northeast-1", "Healthy", "8"],
                                ["billing-ledger", "cn-shanghai-2", "Healthy", "6"],
                                ["vector-indexer", "us-east-1", "Scaling", "12"],
                                ["audit-collector", "ap-northeast-1", "Healthy", "4"],
                            ],
                            editable_columns=[2, 3],
                        ).i18n_headers(
                            [
                                "grid.service",
                                "grid.region",
                                "grid.status",
                                "grid.replicas",
                            ]
                        ).height(355)

                    with Tab("", gap=10).i18n("tabs.config"):
                        Alert("", variant="info").i18n("form.alert_title", "form.alert_desc")
                        Input().i18n_placeholder("form.search_ph")
                        with Flex.row(gap=12, fill=False):
                            FilePicker(
                                value="D:/configs/cluster-prod.toml",
                                filter="*.toml\t*.yaml",
                            ).flex(1.0)
                            FolderPicker(value="D:/logs/ap-northeast-1").flex(1.0)
                        with Flex.row(gap=20, align="center", fill=False):
                            Checkbox(checked=True).i18n("form.auto_heal")
                            Switch(checked=True).i18n("form.telemetry")
                            ProgressBar(value=68.0).width(160)
                        with Collapsible("", open=True).i18n("form.section_sched"):
                            with Flex.row(gap=12, align="center", fill=False):
                                DatePicker(value="2026-04-20").width(180)
                                ColorPicker(value="#10B981").width(150)

                    with Tab("").i18n("tabs.code"):
                        CodeBlock(SAMPLE_TOML, language="toml").height(355)

        status_bar = StatusBar().i18n("status.left", "status.right", count=4)

    def on_sidebar_nav(ev: Event) -> None:
        key = str(ev.value or "")
        if key == "services":
            tabs.set_active(0)
        elif key == "prefs":
            tabs.set_active(1)

    sidebar.on_change(on_sidebar_nav)

    def on_lang_switch(ev: Event) -> None:
        picked_lbl = str(ev.value or "")
        for lbl, code in LOCALE_OPTIONS:
            if lbl == picked_lbl:
                app.set_locale(code)
                break

    lang_seg.on_change(on_lang_switch)

    def on_locale_changed(new_locale: str) -> None:
        for lbl, code in LOCALE_OPTIONS:
            if code == new_locale and lang_seg.value != lbl:
                lang_seg.set_value(lbl)
                break
        status_bar.i18n("status.left", "status.right", count=4)

    I18n.on_change(on_locale_changed)

    def on_toggle_theme(_ev: Event) -> None:
        is_dark = app.theme_name.endswith("dark")
        app.set_theme("zinc-light" if is_dark else "zinc-dark")
        theme_btn.set_text("Dark" if is_dark else "Light")
        theme_btn.icon("moon" if is_dark else "sun")

    theme_btn.on_click(on_toggle_theme)

    tray = (
        SystemTray(icon="globe", tooltip="ModernFltk")
        .i18n_tooltip("tray.tooltip")
        .bind_window(win)
        .add("", lambda _e: win.toggle_visible(), i18n_key="tray.show")
        .add_separator()
        .add("", lambda _e: app.quit(), i18n_key="tray.quit")
    )

    return app, win, tray


if __name__ == "__main__":
    demo_app, _win, _tray = build_i18n_demo()
    demo_app.run()
