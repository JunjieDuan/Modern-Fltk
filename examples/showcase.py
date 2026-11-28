"""ModernFltk Production Workbench Showcase.

Demonstrates MenuBar, Shortcuts, Modal dialogs, SplitPane, TreeView, sortable Table,
Form controls, Icons/SVG Images, ContextMenu, reactive State[T], Toast notifications,
StatusBar, 10+ themes (including Theme.custom), and background thread updates via App.post.
"""

from __future__ import annotations

import threading
import time

from modernfltk import (
    Accordion,
    Alert,
    App,
    Badge,
    Button,
    Canvas,
    Card,
    Checkbox,
    Collapsible,
    ColorPicker,
    ContextMenu,
    DatePicker,
    DrawContext,
    Event,
    Flex,
    Grid,
    Icon,
    Input,
    ListView,
    MenuBar,
    Modal,
    NumberInput,
    Popover,
    PrimaryButton,
    ProgressBar,
    RadioGroup,
    Scroll,
    SecondaryButton,
    Select,
    Separator,
    Slider,
    Spacer,
    Spacing,
    SplitPane,
    State,
    StatusBar,
    Switch,
    Tab,
    Table,
    Tabs,
    Text,
    Textarea,
    Theme,
    Toast,
    TreeView,
    Window,
)

app = App(theme="zinc-dark")
custom_indigo = Theme.custom(
    name="indigo-pro",
    base="zinc-dark",
    primary="#6366F1",
    focus_ring="#818CF8",
    radius_small=7,
    radius_medium=10,
)
save_count = State(0)


def open_about_modal(_ev: Event) -> None:
    with Modal(title="About ModernFltk", width=400, height=220) as modal:
        with Flex.column(padding=20, gap=12, align="center"):
            Icon("star", size=28, color="primary")
            Text("ModernFltk Workbench").size(18).weight("bold")
            Text("Rust fltk-rs + PyO3 + Design Tokens").size(13).muted()
            Spacer()
            PrimaryButton("Close", icon="check").width(120).on_click(
                lambda _e: modal.force_close()
            )


with Window(title="ModernFltk Studio Workbench", width=940, height=680, resizable=True) as window:
    window.min_size(740, 520).icon("settings")

    def handle_save(_ev: Event) -> None:
        save_count.update(lambda c: c + 1)
        Toast.show(window, f"Workspace saved (#{save_count.value})", variant="success")

    window.shortcut("Ctrl+S", handle_save)

    MenuBar().add("File/Save Workspace\tCtrl+S", handle_save).add(
        "File/About ModernFltk...", open_about_modal
    ).add("File/Exit\tCtrl+Q", lambda _ev: window.force_close(), divider=False)

    with Flex.column(padding=Spacing.LG, gap=Spacing.MD):
        # Top Toolbar
        with Flex.row(gap=Spacing.SM, align="center", fill=False, height=40):
            Icon("settings", size=22, color="primary")
            Text("ModernFltk Studio").size(20).weight("bold")
            saved_badge = Badge("Saves: 0", variant="secondary")
            save_count.subscribe(lambda n: saved_badge.text(f"Saves: {n}"))
            Spacer()
            Button("Indigo Brand", variant="outline", icon="star").on_click(
                lambda _ev: (
                    app.set_theme(custom_indigo),
                    Toast.show(window, "Applied custom Indigo theme", variant="info"),
                )
            )
            theme_options = Theme.available_themes()
            Select(theme_options, value="zinc-dark").width(150).on_change(
                lambda ev: app.set_theme(str(ev.value))
            )

        Separator()

        with Tabs(active=0):
            # Tab 1: Form Controls & Async Worker
            with Tab("Controls & State", gap=Spacing.MD):
                with Scroll(padding=4, gap=Spacing.MD):
                    with Grid(columns=2, gap=Spacing.MD):
                        with Card(gap=Spacing.SM):
                            Text("Account & Credentials").size(16).weight("bold")
                            Text("Right-click the name input for context actions.").size(13).muted()
                            name_input = Input(
                                value="Junjie", placeholder="Display name..."
                            ).tooltip("Workspace owner display name")
                            input_ctx = (
                                ContextMenu()
                                .add(
                                    "Copy Value",
                                    lambda _e: App.clipboard_set(name_input.value),
                                )
                                .add("Clear Input", lambda _e: name_input.set_value(""))
                            )
                            name_input.context_menu(input_ctx)
                            Input(placeholder="API Secret...", password=True)
                            Textarea(
                                value="Production-grade Python GUI powered by Rust.",
                                placeholder="Workspace notes...",
                            ).height(76)

                        with Card(gap=Spacing.SM):
                            Text("Preferences & Steppers").size(16).weight("bold")
                            Checkbox("Enable telemetry diagnostics", checked=True)
                            Switch("Auto-save workspace state", checked=True)
                            Separator()
                            RadioGroup(
                                ["Stable", "Beta", "Nightly"],
                                value="Stable",
                                direction="row",
                                gap=Spacing.MD,
                            )
                            with Flex.row(gap=Spacing.SM, align="center", fill=False):
                                Text("Worker Concurrency:").size(13).muted()
                                Spacer()
                                NumberInput(value=4, min=1, max=32, step=1)

                    with Card(gap=Spacing.SM):
                        with Flex.row(align="center", fill=False):
                            Text("Async Background Job (App.post)").size(16).weight("bold")
                            Spacer()
                            status_badge = Badge("Idle", variant="outline")

                        progress = ProgressBar(value=45, max=100)
                        Slider(min=0, max=100, value=45, step=5).on_change(
                            lambda ev: progress.set_value(
                                float(ev.value) if isinstance(ev.value, (int, float)) else 0.0
                            )
                        )

                        def start_background_job(_ev: Event) -> None:
                            status_badge.text("Running...").variant("warning")

                            def bg_worker() -> None:
                                for pct in (20.0, 50.0, 80.0, 100.0):
                                    time.sleep(0.08)

                                    def set_step(p: float = pct) -> None:
                                        progress.set_value(p)

                                    App.post(set_step)
                                App.post(
                                    lambda: (
                                        status_badge.text("Completed").variant("success"),
                                        Toast.show(
                                            window,
                                            "Background job finished!",
                                            variant="success",
                                        ),
                                    )
                                )

                            threading.Thread(target=bg_worker, daemon=True).start()

                        with Flex.row(gap=Spacing.SM, fill=False):
                            PrimaryButton("Run Async Task", icon="play").width(170).on_click(
                                start_background_job
                            )
                            Button("Save (Ctrl+S)", variant="secondary", icon="save").width(
                                150
                            ).on_click(handle_save)
                            Button("Reset", variant="outline", icon="refresh").width(110).on_click(
                                lambda _ev: (
                                    progress.set_value(0),
                                    status_badge.text("Idle").variant("outline"),
                                )
                            )

            # Tab 2: Sortable Data Table & Event Log
            with Tab("Sortable Data Table", gap=Spacing.MD):
                Alert(
                    "Click any column header to sort",
                    "Supports numeric & text sorting, column weight proportions, and row selection.",
                    variant="info",
                )
                with Grid(columns=2, gap=Spacing.MD, fill=True, column_weights=[1.5, 1.0]):
                    with Card(gap=Spacing.SM, fill=True):
                        Text("Cluster Nodes").size(16).weight("bold")
                        node_table = (
                            Table(
                                columns=["Node", "Latency (ms)", "Status"],
                                rows=[
                                    ["edge-tokyo-01", "18", "Healthy"],
                                    ["edge-frankfurt-02", "142", "Healthy"],
                                    ["worker-oregon-09", "64", "Syncing"],
                                ],
                                sortable=True,
                            )
                            .column_weights([1.6, 1.0, 1.0])
                            .column_aligns(["left", "right", "center"])
                        )
                        with Flex.row(gap=Spacing.SM, fill=False):
                            SecondaryButton("Add Node", icon="plus").width(130).on_click(
                                lambda _ev: node_table.append_row(
                                    [
                                        f"node-{node_table.row_count + 1:02d}",
                                        str((node_table.row_count + 1) * 15),
                                        "Ready",
                                    ]
                                )
                            )
                            Button("Clear", variant="ghost", icon="trash").width(100).on_click(
                                lambda _ev: node_table.clear()
                            )

                    with Card(gap=Spacing.SM, fill=True):
                        Text("Selection Audit Log").size(16).weight("bold")
                        event_list = ListView(
                            items=["Studio initialized", "Sortable Table ready"]
                        ).fill(True)
                        node_table.on_select(
                            lambda ev: event_list.append(f"Row #{ev.index}: {ev.value}")
                        )

            # Tab 3: Draggable SplitPane & Hierarchical TreeView
            with Tab("Explorer SplitPane", gap=Spacing.MD):
                with SplitPane(direction="horizontal", ratio=0.32):
                    with Card(gap=Spacing.SM, fill=True):
                        Text("Repository Tree").size(15).weight("bold")
                        inspector_title = Text("Select a file in the tree").size(14).muted()
                        repo_tree = TreeView(
                            items=[
                                "src/lib.rs",
                                "src/runtime.rs",
                                "src/state.rs",
                                "src/widgets/window.rs",
                                "src/widgets/table.rs",
                                "python/modernfltk/__init__.pyi",
                            ]
                        )

                    with Card(gap=Spacing.SM, fill=True):
                        Text("File Inspector").size(15).weight("bold")
                        inspector_body = Textarea(
                            value="// Click any node in the left TreeView to inspect its path...",
                            readonly=True,
                        ).flex(1.0)
                        repo_tree.on_select(
                            lambda ev: (
                                inspector_title.text(f"Active: {ev.value}"),
                                inspector_body.set_value(
                                    f"Selected Path: {ev.value}\nModule managed by ModernFltk Rust core."
                                ),
                            )
                        )

            # Tab 4: Advanced Controls, Popover, Date/Color Pickers & 2D Canvas
            with Tab("Advanced & Canvas", gap=Spacing.MD):
                with Popover(width=260, padding=16, gap=10) as filter_popover:
                    Text("Telemetry Filter").size(15).weight("bold")
                    Checkbox("Show peak markers", checked=True)
                    Checkbox("Smooth interpolation", checked=True)
                    PrimaryButton("Apply", icon="check").on_click(
                        lambda _e: filter_popover.close()
                    )

                with Scroll(padding=4, gap=Spacing.MD):
                    with Grid(columns=2, gap=Spacing.MD):
                        with Card(gap=Spacing.SM):
                            with Flex.row(gap=Spacing.SM, align="center", fill=False):
                                Text("Schedule & Accent Color").size(16).weight("bold")
                                Spacer()
                                filter_btn = Button(
                                    "Filters", variant="outline", icon="filter"
                                )
                                filter_btn.on_click(
                                    lambda _e: filter_popover.toggle_at(filter_btn)
                                )
                            Text("现代中英文排版 + Monospace + 圆角浮层日期与取色器").size(13).muted()
                            DatePicker(
                                value="2026-11-27", min_date="2026-01-01", max_date="2027-12-31"
                            ).on_change(
                                lambda ev: Toast.show(
                                    window, f"Date: {ev.value}", variant="info"
                                )
                            )
                            accent_state = State("#3B82F6")
                            ColorPicker(value="#3B82F6").on_change(
                                lambda ev: accent_state.set(str(ev.value))
                            )
                            Text("RUST_LOG=modernfltk=info  |  0x7FF8A4C0", mono=True).size(
                                12
                            ).muted()

                        with Card(gap=Spacing.SM):
                            Text("Live 2D Vector Canvas").size(16).weight("bold")

                            def draw_telemetry(ctx: DrawContext) -> None:
                                w, h = ctx.width, ctx.height
                                ctx.clear("card")
                                for gy in (40, 80, 120):
                                    ctx.line(12, gy, w - 12, gy, color="border", width=1)
                                samples = [
                                    (16, h - 32),
                                    (w // 5, h - 78),
                                    ((w * 2) // 5, h - 54),
                                    ((w * 3) // 5, h - 112),
                                    ((w * 4) // 5, h - 90),
                                    (w - 16, h - 134),
                                ]
                                accent = accent_state.value
                                ctx.polyline(samples, color=accent, width=2)
                                for px, py in samples:
                                    ctx.circle(px, py, 4, fill=accent, border="card", border_width=2)
                                ctx.text(
                                    "Throughput (req/s)",
                                    16,
                                    10,
                                    size=12,
                                    color="muted_foreground",
                                    mono=True,
                                )

                            chart = Canvas(width=380, height=168).on_draw(draw_telemetry)
                            accent_state.subscribe(lambda _hex: chart.redraw())

                    with Accordion(multiple=False, gap=8):
                        with Collapsible("Network & Proxy Configuration", open=True, icon="globe"):
                            Input(
                                value="http://127.0.0.1:7890",
                                placeholder="Proxy endpoint...",
                                mono=True,
                            )
                        with Collapsible("TLS & Security Policy", open=False, icon="lock"):
                            Checkbox("Verify server certificate chain", checked=True)

    StatusBar(text="ModernFltk Ready  |  Press Ctrl+S to Save", right_text="abi3-py310  |  Rust Safe")

app.run()
