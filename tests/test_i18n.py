"""Comprehensive Phase P i18n & live zh-CN / en-US / ja-JP hot-swap tests."""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

import pytest

from modernfltk import (
    Alert,
    App,
    Badge,
    BarChart,
    Checkbox,
    CodeBlock,
    Collapsible,
    ColorPicker,
    DataGrid,
    DatePicker,
    DonutChart,
    Drawer,
    Flex,
    Gauge,
    I18n,
    Input,
    LineChart,
    Modal,
    PrimaryButton,
    SecondaryButton,
    Sidebar,
    StatCard,
    StatusBar,
    Switch,
    SystemTray,
    Tab,
    Table,
    Tabs,
    Text,
    Textarea,
    Window,
)


def test_i18n_catalog_flattening_interpolation_and_fallback(tmp_path: Path) -> None:
    I18n.clear_user_catalogs()
    I18n.set_fallback_locale("en")
    assert I18n.fallback_locale() == "en-US"

    # Built-in @mfltk.* catalogs for zh-CN, en-US, ja-JP are always present
    locales = I18n.available_locales()
    assert "zh-CN" in locales
    assert "en-US" in locales
    assert "ja-JP" in locales

    I18n.set_locale("zh")
    assert I18n.locale() == "zh-CN"
    assert I18n.t("@mfltk.codeblock.copy") == "复制"
    assert I18n.t("@mfltk.calendar.dow.0") == "一"

    I18n.set_locale("ja")
    assert I18n.locale() == "ja-JP"
    assert I18n.t("@mfltk.codeblock.copy") == "コピー"
    assert I18n.t("@mfltk.calendar.dow.0") == "月"

    I18n.set_locale("en")
    assert I18n.locale() == "en-US"
    assert I18n.t("@mfltk.codeblock.copy") == "Copy"

    # Nested dict loading + JSON file loading + {param} interpolation + 4-level fallback
    I18n.load(
        {
            "en-US": {
                "nav": {"home": "Home", "only_en": "Fallback Value"},
                "status": {"nodes": "Nodes online: {count} ({region})"},
            },
            "zh-CN": {
                "nav": {"home": "首页"},
                "status": {"nodes": "在线节点: {count} ({region})"},
            },
        }
    )
    ja_file = tmp_path / "ja.json"
    ja_file.write_text(
        json.dumps(
            {
                "nav": {"home": "ホーム"},
                "status": {"nodes": "稼働ノード: {count} ({region})"},
            },
            ensure_ascii=False,
        ),
        encoding="utf-8",
    )
    I18n.load_json(str(ja_file), locale="ja-JP")

    observed_locales: list[str] = []
    sub_id = I18n.on_change(lambda loc: observed_locales.append(loc))

    I18n.set_locale("zh-CN")
    assert I18n.t("nav.home") == "首页"
    assert I18n.t("status.nodes", count=12, region="ap-east") == "在线节点: 12 (ap-east)"
    # Level 2 fallback to en-US
    assert I18n.t("nav.only_en") == "Fallback Value"
    # Level 3 explicit default
    assert I18n.t("missing.key", default="Custom Default") == "Custom Default"
    # Level 4 raw key
    assert I18n.t("missing.key") == "missing.key"
    assert I18n.has_key("nav.home", "ja-JP")
    assert not I18n.has_key("nav.only_en", "ja-JP")

    I18n.set_locale("ja-JP")
    assert I18n.t("nav.home") == "ホーム"
    assert I18n.t("status.nodes", count=12, region="tokyo") == "稼働ノード: 12 (tokyo)"
    assert observed_locales == ["zh-CN", "ja-JP"]

    assert I18n.unsubscribe(sub_id) is True
    assert I18n.unsubscribe(sub_id) is False


def test_live_three_language_hotswap_and_intrinsic_relayout(gui_app: App) -> None:
    app = gui_app
    baseline_errs = app.callback_error_count
    I18n.clear_user_catalogs()
    I18n.load(
        {
            "zh-CN": {
                "win.title": "中文控制台",
                "btn.save": "保存",
                "btn.cancel": "取消",
                "badge.state": "正常",
                "txt.greeting": "你好，{user}",
                "chk.auto": "自动同步",
                "sw.dark": "深色模式",
                "inp.ph": "输入关键字...",
                "ta.ph": "输入多行备注...",
                "alert.t": "提示",
                "alert.d": "配置已就绪",
                "tab.one": "概览",
                "col.hdr": "高级选项",
                "nav.sec": "主菜单",
                "nav.item": "仪表盘",
                "drawer.t": "详情",
                "drawer.s": "节点属性",
                "kpi.t": "吞吐量",
                "kpi.s": "最近一小时",
                "chart.t": "请求趋势",
                "gauge.l": "负载",
                "tbl.c1": "名称",
                "tbl.c2": "状态",
                "sb.l": "就绪 ({n})",
                "sb.r": "简体中文",
                "tray.tip": "中文托盘",
                "tray.open": "打开窗口",
            },
            "en-US": {
                "win.title": "English Cloud Console",
                "btn.save": "Save Workspace Configuration",
                "btn.cancel": "Discard Changes",
                "badge.state": "Operational Ready",
                "txt.greeting": "Welcome, {user}",
                "chk.auto": "Enable automatic background synchronization",
                "sw.dark": "Use high-contrast dark appearance",
                "inp.ph": "Type keyword to filter...",
                "ta.ph": "Enter multiline notes...",
                "alert.t": "Notice",
                "alert.d": "All services are healthy",
                "tab.one": "Overview",
                "col.hdr": "Advanced Options",
                "nav.sec": "NAVIGATION",
                "nav.item": "Dashboard",
                "drawer.t": "Inspector",
                "drawer.s": "Node Properties",
                "kpi.t": "Throughput",
                "kpi.s": "Last 60 minutes",
                "chart.t": "Request Trend",
                "gauge.l": "CPU Load",
                "tbl.c1": "Service Name",
                "tbl.c2": "Health Status",
                "sb.l": "Ready ({n})",
                "sb.r": "English",
                "tray.tip": "English Tray",
                "tray.open": "Open Window",
            },
            "ja-JP": {
                "win.title": "日本語クラウドコンソール",
                "btn.save": "ワークスペース設定を保存する",
                "btn.cancel": "変更を破棄",
                "badge.state": "正常稼働中",
                "txt.greeting": "こんにちは、{user}",
                "chk.auto": "バックグラウンド自動同期を有効にする",
                "sw.dark": "ダークモードを使用する",
                "inp.ph": "キーワードを入力...",
                "ta.ph": "複数行のメモを入力...",
                "alert.t": "お知らせ",
                "alert.d": "すべてのサービスが正常です",
                "tab.one": "概要",
                "col.hdr": "詳細オプション",
                "nav.sec": "ナビゲーション",
                "nav.item": "ダッシュボード",
                "drawer.t": "インスペクター",
                "drawer.s": "ノード詳細",
                "kpi.t": "スループット",
                "kpi.s": "直近1時間",
                "chart.t": "リクエスト推移",
                "gauge.l": "CPU負荷",
                "tbl.c1": "サービス名",
                "tbl.c2": "稼働状態",
                "sb.l": "準備完了 ({n})",
                "sb.r": "日本語",
                "tray.tip": "日本語トレイ",
                "tray.open": "ウィンドウを開く",
            },
        }
    )

    app.set_locale("zh-CN")
    assert app.locale == "zh-CN"

    with Window(width=980, height=680, frameless=True) as win:
        win.i18n_title("win.title")
        drawer = Drawer().i18n("drawer.t", "drawer.s")
        with drawer:
            Text("Drawer Content")

        with Flex.row(fill=True):
            sidebar = (
                Sidebar(width=200)
                .section("", i18n_key="nav.sec")
                .item("dash", "", icon="home", i18n_key="nav.item")
            )
            with Flex.column(padding=16, gap=10, fill=True):
                # Non-filling horizontal toolbar to prove intrinsic_width expansion relayout!
                with Flex.row(gap=10, align="center", fill=False):
                    save_btn = PrimaryButton("").i18n("btn.save")
                    cancel_btn = SecondaryButton("").i18n("btn.cancel")
                    badge = Badge("").i18n("badge.state")

                greeting = Text("").i18n("txt.greeting", user="Alice")
                chk = Checkbox().i18n("chk.auto")
                sw = Switch().i18n("sw.dark")
                inp = Input().i18n_placeholder("inp.ph")
                ta = Textarea().i18n_placeholder("ta.ph").height(56)
                alert = Alert("").i18n("alert.t", "alert.d")

                with Flex.row(gap=10, fill=False):
                    kpi = StatCard("", "99.9%").i18n("kpi.t", "kpi.s").width(200)
                    lc = LineChart(labels=["A", "B"], series=[("s", [1.0, 2.0])]).i18n("chart.t").width(220).height(120)
                    bc = BarChart(["A", "B"], [3.0, 5.0]).i18n("chart.t").width(200).height(120)
                    dc = DonutChart([("A", 60.0), ("B", 40.0)]).i18n("chart.t").width(200).height(120)
                    gg = Gauge(value=42.0).i18n("gauge.l").width(150).height(120)

                tabs = Tabs(fill=False, height=160)
                with tabs:
                    with Tab("").i18n("tab.one"):
                        tbl = Table(["C1", "C2"], [["svc-a", "ok"]]).i18n_headers(["tbl.c1", "tbl.c2"]).height(95)
                    with Tab("Grid"):
                        dg = DataGrid(["C1", "C2"], [["svc-b", "ok"]]).i18n_headers(["tbl.c1", "tbl.c2"]).height(95)

                with Collapsible("", open=False).i18n("col.hdr") as col_box:
                    DatePicker(value="2026-04-15")
                    ColorPicker(value="#3B82F6")
                    CodeBlock("print('hello')", language="python").height(70)

                sb = StatusBar().i18n("sb.l", "sb.r", n=8)

    tray_clicks: list[str] = []
    tray = (
        SystemTray(icon="globe")
        .i18n_tooltip("tray.tip")
        .add("", lambda _e: tray_clicks.append(I18n.locale()), i18n_key="tray.open")
    )

    app.flush()

    # 1. Verify initial zh-CN state & compact button width
    zh_save_w = save_btn.bounds[2]
    zh_cancel_x = cancel_btn.bounds[0]
    assert save_btn.text == "保存"
    assert greeting.value == "你好，Alice"
    assert tabs.active_title == "概览"
    assert tbl.columns == ["名称", "状态"]
    assert dg.headers == ["名称", "状态"]
    assert sb.text == "就绪 (8)"
    assert tray.simulate_menu("打开窗口") is True
    assert tray_clicks == ["zh-CN"]

    w1, h1, rgb_zh = win.capture_rgb()
    assert (w1, h1) == (win.bounds[2], win.bounds[3]) and w1 == 980 and h1 >= 560 and len(rgb_zh) == w1 * h1 * 3

    # 2. Live hot-swap to en-US -> button intrinsic_width MUST expand and push cancel_btn right!
    app.set_locale("en-US")
    app.flush()

    en_save_w = save_btn.bounds[2]
    en_cancel_x = cancel_btn.bounds[0]
    assert app.locale == "en-US"
    assert save_btn.text == "Save Workspace Configuration"
    assert en_save_w > zh_save_w + 60, (
        f"Expected PrimaryButton width to expand from zh-CN ({zh_save_w}) to en-US ({en_save_w})"
    )
    assert en_cancel_x > zh_cancel_x + 60, (
        f"Expected sibling SecondaryButton x to shift right ({zh_cancel_x} -> {en_cancel_x})"
    )
    assert greeting.value == "Welcome, Alice"
    assert tabs.active_title == "Overview"
    assert tbl.columns == ["Service Name", "Health Status"]
    assert dg.headers == ["Service Name", "Health Status"]
    assert sb.text == "Ready (8)"
    assert tray.simulate_menu("Open Window") is True
    assert tray_clicks == ["zh-CN", "en-US"]

    _, _, rgb_en = win.capture_rgb()
    assert rgb_en != rgb_zh, "Expected rendered framebuffer pixels to update on locale hot-swap!"

    # 3. Live hot-swap to ja-JP -> Japanese strings + Yu Gothic UI font sync + clean render
    app.set_locale("ja-JP")
    app.flush()

    assert app.locale == "ja-JP"
    assert save_btn.text == "ワークスペース設定を保存する"
    assert greeting.value == "こんにちは、Alice"
    assert tabs.active_title == "概要"
    assert tbl.columns == ["サービス名", "稼働状態"]
    assert dg.headers == ["サービス名", "稼働状態"]
    assert sb.text == "準備完了 (8)"
    assert tray.simulate_menu("ウィンドウを開く") is True
    assert tray_clicks == ["zh-CN", "en-US", "ja-JP"]

    _, _, rgb_ja = win.capture_rgb()
    assert rgb_ja != rgb_en

    # 4. Re-binding .i18n with updated {param} & overriding with imperative setter
    greeting.i18n("txt.greeting", user="Kenji")
    assert greeting.value == "こんにちは、Kenji"
    app.set_locale("zh-CN")
    assert greeting.value == "你好，Kenji"

    # Imperative setter unbinds i18n slot cleanly
    save_btn.set_text("Manual Override")
    app.set_locale("en-US")
    assert save_btn.text == "Manual Override"

    # Exercise imperative setters on remaining widgets to ensure 0 errors
    sidebar.set_item_label("dash", "Custom Dash")
    sidebar.set_section_title(0, "CUSTOM SEC")
    chk.set_label("Manual Check")
    sw.set_label("Manual Switch")
    inp.set_placeholder("Manual Input")
    ta.set_placeholder("Manual Textarea")
    badge.set_text("Manual Badge")
    alert.set_title("Manual Alert").set_description("Manual Desc")
    col_box.set_title("Manual Collapsible")
    kpi.set_title("Manual KPI")
    lc.set_title("Manual Line")
    bc.set_title("Manual Bar")
    dc.set_title("Manual Donut")
    gg.set_label("Manual Gauge")
    tbl.set_columns(["Col A", "Col B"])
    dg.set_headers(["Hdr A", "Hdr B"])

    with Modal(title="Init") as modal:
        modal.i18n_title("win.title")
        Text("Modal body")
    modal.force_close()

    tray.destroy()
    win.force_close()
    # Switching locale after windows are closed must be a clean no-op with 0 new callback errors
    app.set_locale("ja-JP")
    app.set_locale("en-US")
    assert app.callback_error_count == baseline_errs


@pytest.mark.gui
def test_app_init_locale_parameter_in_fresh_process() -> None:
    code = (
        "from modernfltk import App, I18n; "
        "app = App(theme='zinc-dark', locale='ja'); "
        "assert app.locale == 'ja-JP'; "
        "assert I18n.locale() == 'ja-JP'; "
        "assert I18n.t('@mfltk.codeblock.copy') == 'コピー'"
    )
    proc = subprocess.run(
        [sys.executable, "-c", code],
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=False,
    )
    assert proc.returncode == 0, proc.stderr

