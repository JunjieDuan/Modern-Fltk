"""ModernFltk v1.1 Enterprise Cloud Workbench Example.

Demonstrates Phases K-O desktop workbench & enterprise components:
- Sidebar: collapsible navigation rail (220px expanded <-> 56px Icon Rail with badges & tooltips)
- Drawer: right-side slide-out configuration sheet hosting Select, TagInput & CodeBlock (dual-layer overlay stack)
- Breadcrumb & Pagination: hierarchical path bar & 7-slot smart ellipsis page navigator
- DataGrid: inline double-click text editing & enum dropdown column editing
- CodeBlock & MarkdownView: syntax-highlighted config/log viewer & native Markdown runbook
- Spinner & Skeleton: zero-background-CPU loading states
- SystemTray & GlobalHotkey: resident background tray + Ctrl+Alt+Shift+M global toggle shortcut
"""

from __future__ import annotations

from modernfltk import (
    App,
    Badge,
    Breadcrumb,
    Button,
    Card,
    CodeBlock,
    DataGrid,
    Drawer,
    Event,
    Flex,
    GlobalHotkey,
    Icon,
    Input,
    MarkdownView,
    ModernFltkError,
    Pagination,
    PrimaryButton,
    SecondaryButton,
    Select,
    Sidebar,
    Skeleton,
    Spacer,
    Spacing,
    Spinner,
    StatusBar,
    SystemTray,
    Tab,
    Tabs,
    TagInput,
    Text,
    Theme,
    TitleBar,
    Toast,
    Window,
)

app = App(theme="zinc-dark")

INITIAL_CONFIG_ROWS: list[list[str]] = [
    ["gateway.max_conns", "4096", "prod", "us-east-1"],
    ["gateway.idle_timeout_ms", "15000", "prod", "us-east-1"],
    ["auth.jwt_ttl_sec", "3600", "staging", "eu-central"],
    ["cache.redis_pool", "128", "prod", "ap-east-1"],
    ["telemetry.sample_rate", "0.25", "dev", "ap-east-1"],
    ["worker.retry_limit", "5", "prod", "us-west-2"],
]

SAMPLE_TOML = """# ModernFltk Cluster Edge Configuration (UTF-8 生产网关配置)
[gateway]
listen = "0.0.0.0:8443"
max_connections = 4096
tls_verify = true

[telemetry]
endpoint = "https://otel.internal:4317"
sample_rate = 0.25
"""

RUNBOOK_MD = """# 集群配置中心运维手册 (Runbook)

双击表格中的 **当前值** 或 **环境** 列即可原地编辑参数，或选中任意行点击右上角 **打开配置抽屉**。

## 常用变更规范
- 生产环境参数修改会自动记录审计日志并校验 `max_connections` 上限。
- 侧边栏支持点击顶部图标一键折叠为 **56px 紧凑图标轨 (Icon Rail)**。
- 主窗口关闭时自动最小化驻留至系统托盘，支持 `Ctrl+Alt+Shift+M` 全局唤醒。

> 提示：在抽屉内部展开 `Select` 下拉框时，分层浮层栈会自动保持底层抽屉开启。

```python
# 动态向日志视图追加审计记录
audit_log.append_line("2026-11-28T11:45:00Z INFO Applied gateway.max_conns=4096")
```
"""

with Window(
    title="ModernFltk Enterprise Workbench",
    width=1140,
    height=740,
    resizable=True,
    frameless=True,
) as window:
    window.min_size(880, 580).icon("layers")

    with TitleBar(height=44, gap=10):
        Icon("layers", size=19, color="primary")
        Text("Enterprise Cloud Workbench").size(15).weight("bold")
        Badge("v1.1", variant="success")
        Spacer()
        Select(Theme.available_themes(), value="zinc-dark").width(142).on_change(
            lambda ev: app.set_theme(str(ev.value))
        )

    # Slide-out right Drawer (hosted in WindowOverlayHost sheet layer)
    with Drawer(
        title="配置项详情与标签治理",
        subtitle="gateway.max_conns · Production",
        side="right",
        size=400,
        gap=12,
    ) as detail_drawer:
        Text("负责人别名 (Owner)").size(12).muted()
        owner_input = Input(value="platform-sre", placeholder="输入团队标识...")

        Text("发布环境 (Environment)").size(12).muted()
        drawer_env_select = Select(["dev", "staging", "prod"], value="prod")

        Text("治理标签 (Governance Tags - 回车或逗号添加)").size(12).muted()
        drawer_tags = TagInput(
            tags=["core-gateway", "pci-dss", "auto-reload"],
            placeholder="输入标签后按 Enter...",
        )

        Text("配置快照预览 (TOML)").size(12).muted()
        drawer_toml = CodeBlock(
            code=SAMPLE_TOML, language="toml", line_numbers=True, wrap=True
        ).height(168)

        Spacer()
        with Flex.row(gap=8, justify="end"):
            SecondaryButton("关闭").width(88).on_click(lambda _ev: detail_drawer.close())
            PrimaryButton("应用变更", icon="check").width(116).on_click(
                lambda _ev: (
                    detail_drawer.close(),
                    Toast.show(
                        window,
                        f"已保存配置 ({drawer_env_select.value}, {len(drawer_tags.tags)} 个标签)",
                        variant="success",
                    ),
                )
            )

    with Flex.row(gap=0).flex(1):
        sidebar = (
            Sidebar(width=216, collapsed_width=56, collapsed=False, collapsible=True, animate=True)
            .section("核心工作台")
            .item("configs", "配置矩阵", icon="layers", badge="6")
            .item("logs", "审计日志", icon="terminal", badge="Live")
            .item("docs", "运维手册", icon="file")
            .section("加载态演示")
            .item("loading", "同步任务", icon="refresh")
            .footer_item("drawer", "打开抽屉", icon="settings")
        )

        with Flex.column(padding=Spacing.LG, gap=Spacing.MD).flex(1):
            with Flex.row(gap=10, align="center").height(34):
                crumb = Breadcrumb(["云平台控制台", "华东生产集群", "配置矩阵"])
                Spacer()
                Button("展开配置抽屉", variant="outline", icon="edit").width(136).on_click(
                    lambda _ev: detail_drawer.open()
                )

            with Tabs(fill=True) as main_tabs:
                with Tab("配置矩阵 (DataGrid)"):
                    with Flex.column(padding=Spacing.SM, gap=Spacing.SM):
                        grid = (
                            DataGrid(
                                headers=["配置键 (Key)", "当前值 (双击编辑)", "环境 (双击下拉)", "可用区"],
                                rows=[list(r) for r in INITIAL_CONFIG_ROWS],
                                editable_columns=[1, 2],
                                sortable=True,
                            )
                            .column_weights([2.2, 1.3, 1.1, 1.2])
                            .column_editors({2: ["dev", "staging", "prod"]})
                            .flex(1)
                        )

                        with Flex.row(gap=8, align="center").height(38):
                            Text("共 240 条配置记录 · 双击第 2/3 列可原地编辑").size(12).muted()
                            Spacer()
                            pager = Pagination(total=240, page_size=20, page=1)

                with Tab("语法高亮与审计流 (CodeBlock)"):
                    with Flex.column(padding=Spacing.SM, gap=Spacing.SM):
                        audit_code = CodeBlock(
                            code=(
                                "2026-11-28T11:30:01Z INFO  Cluster config controller initialized\n"
                                "2026-11-28T11:31:14Z WARN  High connection watermark on us-east-1 (82%)\n"
                                "2026-11-28T11:32:05Z INFO  Synced 6 active runtime keys\n"
                            ),
                            language="log",
                            line_numbers=True,
                        ).flex(1)

                with Tab("运维文档 (MarkdownView)"):
                    with Flex.column(padding=Spacing.SM, gap=Spacing.SM):
                        MarkdownView(markdown=RUNBOOK_MD, scrollable=True).flex(1)

                with Tab("加载状态 (Spinner & Skeleton)"):
                    with Card(padding=20, gap=14):
                        Spinner(size=24, label="正在从远端 Etcd 集群同步增量快照...")
                        Skeleton(height=22, radius=6)
                        Skeleton(width=420, height=18, radius=6)
                        Skeleton(width=320, height=18, radius=6)

    status = StatusBar(
        text="双击单元格原地编辑 | 点击左上角折叠侧边栏",
        right_text="Page 1 / 12  |  Hotkey: Ctrl+Alt+Shift+M",
    )

    def on_nav_changed(ev: Event) -> None:
        key = str(ev.value)
        mapping = {
            "configs": (0, "配置矩阵"),
            "logs": (1, "审计日志"),
            "docs": (2, "运维手册"),
            "loading": (3, "同步任务"),
        }
        if key == "drawer":
            detail_drawer.toggle()
        elif key in mapping:
            tab_idx, label = mapping[key]
            main_tabs.set_active(tab_idx)
            crumb.set_items(["云平台控制台", "华东生产集群", label])

    sidebar.on_change(on_nav_changed)

    def on_cell_edited(ev: Event) -> None:
        parts = ev.value
        if isinstance(parts, list) and len(parts) == 4:
            r_str, c_str, old_v, new_v = parts
            key_name = grid.get_cell(int(r_str), 0)
            audit_code.append_line(
                f'2026-11-28T11:45:00Z INFO  Updated {key_name} (col {c_str}): "{old_v}" -> "{new_v}"'
            )
            Toast.show(window, f"已更新 {key_name} = {new_v}", variant="info")

    grid.on_cell_edit(on_cell_edited)

    def on_row_selected(ev: Event) -> None:
        if isinstance(ev.value, list) and len(ev.value) >= 3:
            detail_drawer.set_subtitle(f"{ev.value[0]} · {ev.value[2]}")

    def _page_config_rows(page_num: int) -> list[list[str]]:
        envs = ["prod", "staging", "dev"]
        regions = ["us-east-1", "eu-central", "ap-east-1", "us-west-2"]
        start_idx = (page_num - 1) * 6
        out: list[list[str]] = []
        for offset in range(6):
            gidx = start_idx + offset
            if gidx < len(INITIAL_CONFIG_ROWS):
                out.append(list(INITIAL_CONFIG_ROWS[gidx]))
            else:
                out.append(
                    [
                        f"cluster.shard_{gidx + 1:03d}.max_qps",
                        str(1000 + (gidx * 125) % 8000),
                        envs[gidx % len(envs)],
                        regions[gidx % len(regions)],
                    ]
                )
        return out

    def _on_pager_changed(ev: Event) -> None:
        p = ev.index or pager.page
        grid.row_numbers(True, start=(p - 1) * 6 + 1)
        grid.set_rows(_page_config_rows(p))
        status.set_right_text(
            f"Page {p} / {pager.page_count}  |  Hotkey: Ctrl+Alt+Shift+M"
        )

    grid.row_numbers(True, start=1)
    grid.on_select(on_row_selected)
    pager.on_change(_on_pager_changed)

tray = (
    SystemTray(icon="layers", tooltip="ModernFltk Enterprise Workbench")
    .bind_window(window, toggle_on_click=True)
    .add("显示工作台 (Show)", lambda _ev: window.present())
    .add("打开配置抽屉 (Drawer)", lambda _ev: (window.present(), detail_drawer.open()))
    .add("最小化到托盘 (Hide)", lambda _ev: window.hide())
    .add_separator()
    .add("退出程序 (Quit)", lambda _ev: app.quit())
)

_hotkey: GlobalHotkey | None = None
try:
    _hotkey = GlobalHotkey("Ctrl+Alt+Shift+M", lambda _ev: window.toggle_visible())
except ModernFltkError:
    _hotkey = None

if __name__ == "__main__":
    app.run()
