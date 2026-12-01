"""Comprehensive API, thread-safety, lifecycle, layout, callback, and theme tests.

Pure logic / subprocess lifecycle tests are separated from live GUI display tests (`@pytest.mark.gui`).
On headless Linux without X11/Wayland, run under `xvfb-run -a pytest` to execute `@pytest.mark.gui` tests.
"""

from __future__ import annotations

import os
import subprocess
import sys
import threading
import pytest

from modernfltk import (
    Alert,
    App,
    Badge,
    Button,
    Card,
    Checkbox,
    Color,
    ContextMenu,
    Dialog,
    Event,
    Flex,
    Grid,
    Icon,
    Image,
    Input,
    ListView,
    MenuBar,
    Modal,
    ModernFltkCallbackError,
    ModernFltkError,
    ModernFltkLayoutError,
    ModernFltkLifecycleError,
    ModernFltkThreadError,
    NumberInput,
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

HAS_DISPLAY = (
    sys.platform in ("win32", "darwin")
    or bool(os.environ.get("DISPLAY"))
    or bool(os.environ.get("WAYLAND_DISPLAY"))
)

gui_test = pytest.mark.skipif(
    not HAS_DISPLAY,
    reason="GUI display server unavailable; on headless Linux run with `xvfb-run -a pytest`.",
)


def _run_python_snippet(code: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, "-c", code],
        capture_output=True,
        text=True,
        check=False,
        timeout=30,
    )


# ---------------------------------------------------------------------------
# 1. Pure Logic & Isolated Subprocess Lifecycle Tests (No Display Required)
# ---------------------------------------------------------------------------


def test_design_tokens_theme_presets_and_spacing() -> None:
    dark = Theme.zinc_dark()
    light = Theme.zinc_light()

    assert dark.name == "zinc-dark"
    assert light.name == "zinc-light"
    assert dark.background.to_hex() == "#09090B"
    assert light.background.to_hex() == "#FFFFFF"
    assert dark.radius_small == 6
    assert dark.radius_medium == 8
    assert dark.spacing_unit == 4

    assert Spacing.UNIT == 4
    assert (
        Spacing.XS,
        Spacing.SM,
        Spacing.MD,
        Spacing.LG,
        Spacing.XL,
        Spacing.XXL,
        Spacing.XXXL,
    ) == (4, 8, 12, 16, 20, 24, 32)
    assert Spacing.scale(3) == 12

    presets = Theme.available_themes()
    assert len(presets) == 10
    for preset_name in presets:
        t = Theme(preset_name)
        assert t.name == preset_name
        assert t.success.to_hex().startswith("#")
        assert t.warning.to_hex().startswith("#")

    assert Theme.blue_dark().name == "blue-dark"
    assert Theme.slate_light().name == "slate-light"
    assert Theme.emerald_dark().name == "emerald-dark"
    assert Theme.rose_light().name == "rose-light"

    brand = Theme.custom(
        name="indigo-brand",
        base="zinc-dark",
        primary="#6366F1",
        radius_small=8,
        radius_medium=12,
    )
    assert brand.name == "indigo-brand"
    assert brand.primary.to_hex() == "#6366F1"
    assert brand.radius_small == 8
    assert brand.radius_medium == 12

    assert "save" in Icon.available_icons()
    assert len(Icon.available_icons()) >= 20

    with pytest.raises(ModernFltkLayoutError):
        Spacing.scale(-1)


def test_invalid_theme_and_color_raise_explicit_errors() -> None:
    with pytest.raises(ModernFltkError, match="Invalid theme"):
        Theme("solarized-neon")

    with pytest.raises(ModernFltkError, match="Invalid color"):
        Color("not-a-valid-token")

    with pytest.raises(ModernFltkError, match="Invalid hex"):
        Color.hex("#12345")

    c = Color.rgb(24, 24, 27)
    assert (c.r, c.g, c.b) == (24, 24, 27)
    assert c.to_hex() == "#18181B"


def test_widget_before_app_initialization_raises_lifecycle_error() -> None:
    proc = _run_python_snippet(
        """
import sys
from modernfltk import Window, ModernFltkLifecycleError
try:
    Window(title="Uninitialized")
except ModernFltkLifecycleError as exc:
    assert "App must be initialized" in str(exc)
    sys.exit(0)
sys.exit(1)
"""
    )
    assert proc.returncode == 0, f"stderr: {proc.stderr}"


def test_invalid_theme_on_app_init_raises_error() -> None:
    proc = _run_python_snippet(
        """
import sys
from modernfltk import App, ModernFltkError
try:
    App(theme="nonexistent-theme")
except ModernFltkError as exc:
    assert "Invalid theme" in str(exc)
    sys.exit(0)
sys.exit(1)
"""
    )
    assert proc.returncode == 0, f"stderr: {proc.stderr}"


# ---------------------------------------------------------------------------
# 2. GUI Runtime, Threading, Contexts, Callbacks & Lifecycle Tests
# ---------------------------------------------------------------------------


@pytest.mark.gui
@gui_test
def test_app_singleton_initialized_only_once(gui_app: App) -> None:
    gui_app.set_theme("zinc-dark")
    assert gui_app.theme_name == "zinc-dark"
    with pytest.raises(ModernFltkLifecycleError, match="only be initialized once"):
        App(theme="zinc-light")


@pytest.mark.gui
@gui_test
def test_light_and_dark_theme_switching(gui_app: App) -> None:
    same = gui_app.set_theme("zinc-light")
    assert same is gui_app
    assert gui_app.theme_name == "zinc-light"
    assert gui_app.theme.background.to_hex() == "#FFFFFF"

    gui_app.set_theme(Theme.zinc_dark())
    assert gui_app.theme_name == "zinc-dark"
    assert gui_app.theme.background.to_hex() == "#09090B"

    with pytest.raises(ModernFltkError, match="Invalid theme"):
        gui_app.set_theme("unknown-theme")


@pytest.mark.gui
@gui_test
def test_gui_operations_from_background_thread_raise_thread_error(gui_app: App) -> None:
    _ = gui_app
    errors: list[BaseException] = []

    def worker() -> None:
        try:
            Window(title="Illegal Thread Window", width=200, height=120)
        except BaseException as exc:  # noqa: BLE001
            errors.append(exc)

    thread = threading.Thread(target=worker)
    thread.start()
    thread.join(timeout=5)

    assert len(errors) == 1
    assert isinstance(errors[0], ModernFltkThreadError)
    assert "thread that created App" in str(errors[0])


@pytest.mark.gui
@gui_test
def test_context_managers_nesting_and_orphan_errors(gui_app: App) -> None:
    _ = gui_app

    # Creating a widget outside `with Window(...)` must fail with ModernFltkLayoutError.
    with pytest.raises(ModernFltkLayoutError):
        Text("Orphan text")

    with pytest.raises(ModernFltkLayoutError):
        Flex.column(padding=8)

    # Normal nested Window -> Flex.column -> Flex.row context enter & exit.
    with Window(title="Context Test", width=400, height=300) as win:
        # Nesting another Window inside an active Window context must fail.
        with pytest.raises(ModernFltkLayoutError, match="cannot be nested"):
            with Window(title="Nested Window", width=200, height=200):
                pass

        with Flex.column(padding=16, gap=8, align="center") as col:
            Text("Header").size(20).weight("bold")
            with Flex.row(gap=8, justify="center") as row:
                PrimaryButton("Yes")
                SecondaryButton("No")
            assert row.id.startswith("flex-")
        assert col.id.startswith("flex-")

    win.close()
    assert win.is_closed

    # Exception inside a `with Window(...)` / `with Flex(...)` block must propagate cleanly
    # AND leave the container stack balanced for subsequent windows.
    class CustomBusinessError(RuntimeError):
        pass

    with pytest.raises(CustomBusinessError, match="abort build"):
        with Window(title="Broken Build", width=300, height=200):
            with Flex.column(padding=12):
                Text("Before failure")
                raise CustomBusinessError("abort build")

    # Subsequent Window creation succeeds cleanly because container stack recovered.
    with Window(title="Recovered Window", width=300, height=200) as recovered:
        with Flex.column(padding=12):
            Text("Recovered OK")
    recovered.close()


@pytest.mark.gui
@gui_test
def test_chaining_returns_identical_python_object_and_validates_args(gui_app: App) -> None:
    _ = gui_app
    with Window(title="Chaining Test", width=420, height=300) as win:
        assert win.title("Updated Title") is win
        assert win.width(440) is win
        assert win.height(310) is win

        with Flex.column(padding=12, gap=8) as flex:
            assert flex.padding(16) is flex
            assert flex.gap(12) is flex
            assert flex.align("center") is flex
            assert flex.justify("start") is flex
            assert flex.fill(True) is flex

            txt = Text("Hello")
            assert txt.text("ModernFltk") is txt
            assert txt.size(24) is txt
            assert txt.weight("bold") is txt
            assert txt.color("foreground") is txt
            assert txt.muted() is txt
            assert txt.align("center") is txt
            assert txt.width(220) is txt
            assert txt.height(36) is txt

            pbtn = PrimaryButton("Save")
            assert pbtn.label("Confirm") is pbtn
            assert pbtn.width(140) is pbtn
            assert pbtn.height(40) is pbtn
            assert pbtn.disabled(True) is pbtn
            disabled_after_enable: bool = pbtn.is_disabled
            assert disabled_after_enable is True
            assert pbtn.disabled(False) is pbtn
            disabled_after_disable: bool = pbtn.is_disabled
            assert disabled_after_disable is False
            assert pbtn.on_click(lambda e: None) is pbtn

            gbtn = Button("Delete", variant="danger")
            assert gbtn.width(120) is gbtn

            # Invalid parameters must raise explicit exceptions, never silently ignored.
            with pytest.raises(ModernFltkLayoutError):
                flex.gap(-4)
            with pytest.raises(ModernFltkLayoutError):
                flex.align("invalid")  # type: ignore[arg-type]
            with pytest.raises(ModernFltkError):
                txt.weight("ultra-black")  # type: ignore[arg-type]
            with pytest.raises(ModernFltkError):
                txt.color("nonexistent-color")
            with pytest.raises(ModernFltkCallbackError):
                pbtn.on_click("not-callable")  # type: ignore[arg-type]

    win.close()


@pytest.mark.gui
@gui_test
def test_accessing_widgets_after_window_close_raises_lifecycle_error(gui_app: App) -> None:
    _ = gui_app
    with Window(title="Lifecycle Close Test", width=360, height=240) as win:
        with Flex.column(padding=16, gap=8) as col:
            txt = Text("Ephemeral")
            btn = PrimaryButton("Action")

    win.close()
    assert win.is_closed is True

    with pytest.raises(ModernFltkLifecycleError):
        win.title("After Close")
    with pytest.raises(ModernFltkLifecycleError):
        win.close()
    with pytest.raises(ModernFltkLifecycleError):
        col.gap(16)
    with pytest.raises(ModernFltkLifecycleError):
        txt.size(18)
    with pytest.raises(ModernFltkLifecycleError):
        btn.label("Nope")
    with pytest.raises(ModernFltkLifecycleError):
        btn.click()


@pytest.mark.gui
@gui_test
def test_containers_card_grid_scroll_tabs_separator_spacer(gui_app: App) -> None:
    _ = gui_app
    with Window(title="Expanded Containers Test", width=640, height=480) as win:
        assert win.min_size(320, 240) is win

        # Tab outside Tabs must raise ModernFltkLayoutError.
        with pytest.raises(ModernFltkLayoutError, match="inside an active 'with Tabs"):
            Tab("Orphan Tab")

        with Tabs(active=0) as tabs:
            # Direct widget inside Tabs without Tab must raise ModernFltkLayoutError.
            with pytest.raises(ModernFltkLayoutError, match="wrap each tab"):
                Text("Illegal direct child")

            with Tab("First", gap=8):
                with Scroll(padding=8, gap=8) as sc:
                    with Grid(columns=2, gap=12) as grid:
                        with Card(gap=8) as card1:
                            Text("Card 1")
                            Separator()
                        with Card(gap=8) as card2:
                            with Flex.row(gap=8, fill=False):
                                Text("Left")
                                Spacer()
                                Separator.vertical()
                                Text("Right")
                    assert grid.columns(2) is grid
                    assert card1.padding(16) is card1
                    assert card2.gap(10) is card2
                assert sc.scroll_to_top() is sc

            with Tab("Second", gap=8):
                Text("Second page")

        assert tabs.active == 0
        assert tabs.active_title == "First"
        assert tabs.set_active(1) is tabs
        assert tabs.active == 1
        assert tabs.active_title == "Second"

    win.close()


@pytest.mark.gui
@gui_test
def test_form_controls_and_data_widgets(gui_app: App) -> None:
    _ = gui_app
    toggle_events: list[tuple[bool | None, object]] = []

    with Window(title="Form & Data Controls Test", width=720, height=560) as win:
        with Scroll(padding=16, gap=12):
            inp = Input(value="initial", placeholder="Enter text...")
            assert inp.value == "initial"
            assert inp.set_value("updated") is inp
            assert inp.value == "updated"

            secret = Input(value="s3cr3t", password=True)
            assert secret.value == "s3cr3t"

            area = Textarea(value="line1\nline2", placeholder="Notes...")
            assert area.value == "line1\nline2"
            assert area.set_value("edited") is area
            assert area.value == "edited"

            chk = Checkbox("Agree", checked=False).on_change(
                lambda ev: toggle_events.append((ev.checked, ev.value))
            )
            assert chk.checked is False
            assert chk.toggle() is chk
            assert chk.checked is True

            sw = Switch("Notifications", checked=True).on_change(
                lambda ev: toggle_events.append((ev.checked, ev.value))
            )
            assert sw.checked is True
            assert sw.toggle() is sw
            assert sw.checked is False

            rg = RadioGroup(["Alpha", "Beta", "Gamma"], value="Beta", direction="row")
            assert rg.value == "Beta"
            assert rg.selected_index == 1
            assert rg.set_value("Gamma") is rg
            assert rg.selected_index == 2

            sel = Select(["zinc-dark", "blue-light", "emerald-dark"], value="blue-light")
            assert sel.value == "blue-light"
            assert sel.selected_index == 1
            assert sel.set_value("emerald-dark") is sel
            assert sel.value == "emerald-dark"

            sld = Slider(min=0.0, max=100.0, value=33.0, step=5.0)
            assert sld.value == 35.0  # Snapped to nearest step=5.0
            assert sld.set_value(72.0) is sld
            assert sld.value == 70.0

            num = NumberInput(value=10.0, min=0.0, max=20.0, step=2.0, precision=0)
            assert num.value == 10.0
            assert num.set_value(25.0) is num
            assert num.value == 20.0  # Clamped to max

            prog = ProgressBar(value=25.0, max=100.0)
            assert prog.value == 25.0
            assert prog.set_value(150.0) is prog
            assert prog.value == 100.0

            bdg = Badge("Ready", variant="success")
            assert bdg.text("Running") is bdg
            assert bdg.variant("warning") is bdg

            alt = Alert("Notice", "System nominal", variant="info")
            assert alt.title("Updated") is alt
            assert alt.variant("success") is alt

            lv = ListView(items=["One", "Two"], selected=0)
            assert lv.items == ["One", "Two"]
            assert lv.selected_value == "One"
            assert lv.append("Three") is lv
            assert lv.select(2) is lv
            assert lv.selected_value == "Three"

            tbl = Table(
                columns=["ID", "Status"],
                rows=[["1", "OK"], ["2", "Pending"]],
            )
            assert tbl.columns == ["ID", "Status"]
            assert tbl.row_count == 2
            assert tbl.append_row(["3", "Done"]) is tbl
            assert tbl.row_count == 3
            assert tbl.select_row(1) is tbl
            assert tbl.selected_data == ["2", "Pending"]

            Button("Outline", variant="outline")
            Button("Ghost", variant="ghost")
            assert Dialog is not None

    assert toggle_events == [(True, True), (False, False)]
    win.close()

    # Post-close lifecycle checks on new widgets as well.
    with pytest.raises(ModernFltkLifecycleError):
        _ = inp.value
    with pytest.raises(ModernFltkLifecycleError):
        _ = tbl.row_count


@pytest.mark.gui
@gui_test
def test_production_desktop_features_state_modal_split_tree_icons_and_table_sort(
    gui_app: App,
) -> None:
    # 1. Reactive State[int] signal subscription & unsubscription
    counter = State(10)
    seen: list[int] = []
    sub_id = counter.subscribe(lambda val: seen.append(val), immediate=True)
    assert seen == [10]
    counter.set(20)
    counter.update(lambda v: v + 5)
    assert counter.value == 25
    assert seen == [10, 20, 25]
    assert counter.unsubscribe(sub_id) is True
    counter.set(99)
    assert seen == [10, 20, 25]

    # 2. Clipboard roundtrip & custom brand Theme
    App.clipboard_set("ModernFltk Clipboard Payload")
    assert App.clipboard_get() == "ModernFltk Clipboard Payload"

    custom_theme = Theme.custom(name="indigo-pro", base="zinc-dark", primary="#6366F1")
    gui_app.set_theme(custom_theme)
    assert gui_app.theme_name == "indigo-pro"
    gui_app.set_theme("zinc-dark")

    # 3. Window on_close veto, icon, shortcuts, MenuBar, ContextMenu, SplitPane, TreeView, Image/Icon, StatusBar, Toast, dynamic clear/mount, and Table sort
    allow_close = False

    with Window(title="Production Workbench Test", width=800, height=560) as win:
        win.icon("settings")
        win.on_close(lambda _ev: allow_close)
        win.shortcut("Ctrl+S", lambda _ev: None)

        ctx = ContextMenu().add("Copy", lambda _ev: None, shortcut="Ctrl+C").separator().add(
            "Delete", lambda _ev: None
        )
        assert ctx.item_count == 2
        win.context_menu(ctx)

        MenuBar().add("File/Save\tCtrl+S", lambda _ev: None).add(
            "File/Close", lambda _ev: None, shortcut="Ctrl+W"
        )

        with SplitPane(direction="horizontal", ratio=0.3) as split:
            with Card(gap=8) as left_pane:
                Icon("folder", size=20, color="primary").tooltip("Project Explorer")
                tree = TreeView(items=["src/lib.rs", "src/runtime.rs", "examples/demo.py"])
                assert tree.select("src/lib.rs") is tree
                assert tree.selected_path == "src/lib.rs"
                assert tree.expand("src") is tree
                assert tree.remove("examples/demo.py") is tree

            with Flex.column(gap=8) as right_pane:
                with Grid(columns=2, gap=8, column_weights=[1.0, 2.0]):
                    PrimaryButton("Save", icon="save").tooltip("Save project").context_menu(ctx)
                    Image.from_svg(
                        '<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 24 24" fill="none" stroke="#3B82F6" stroke-width="2"><circle cx="12" cy="12" r="9"/></svg>',
                        width=32,
                        height=32,
                    ).col_span(1)

                sortable_tbl = (
                    Table(
                        columns=["Task", "Score"],
                        rows=[["Beta", "30"], ["Alpha", "5"], ["Gamma", "100"]],
                        sortable=True,
                        multi_select=True,
                    )
                    .column_weights([2.0, 1.0])
                    .column_aligns(["left", "right"])
                )
                sortable_tbl.sort_by(1, ascending=True)
                sortable_tbl.select_row(0)
                assert sortable_tbl.selected_data == ["Alpha", "5"]
                sortable_tbl.sort_by(1, ascending=False)
                sortable_tbl.select_row(0)
                assert sortable_tbl.selected_data == ["Gamma", "100"]

                dynamic_box = Flex.row(gap=8, fill=False)
                with dynamic_box:
                    t_item = Text("Initial Child").visible(False)
                    assert t_item.is_visible is False
                    t_item.visible(True).min_width(40).max_width(300)
                    assert t_item.is_visible is True

        status = StatusBar(text="Workspace Ready", right_text="UTF-8")
        assert status.set_text("Saved") is status
        assert status.text == "Saved"

        assert split.set_ratio(0.4) is split
        assert abs(split.ratio - 0.4) < 1e-6
        _ = (left_pane, right_pane)

    # Dynamic clear + re-enter container at runtime
    dynamic_box.clear()
    with dynamic_box:
        Text("Rebuilt Child 1")
        Badge("Live", variant="success")

    Toast.show(win, "Saved workspace", variant="success", duration_ms=100)

    # Verify offscreen client-area capture & light-mode TreeView re-coloring regression
    gui_app.set_theme("zinc-light")
    cap_w, cap_h, cap_bytes = win.capture_rgb()
    assert cap_w > 0 and cap_h > 0
    assert len(cap_bytes) == cap_w * cap_h * 3
    gui_app.set_theme("zinc-dark")

    # Regression test: multi-step live Window resize + paint cycles with Scroll(padding>0)
    # must NEVER accumulate coordinate drift (widgets running off in one direction).
    with Window(title="Resize Drift Regression", width=560, height=420, resizable=True) as rwin:
        with Tabs(active=0):
            with Tab("Scroll Tab", gap=12):
                with Scroll(padding=16, gap=12):
                    with Grid(columns=2, gap=12):
                        with Card(gap=8):
                            Text("Title A").size(16).weight("bold")
                            Input(value="Alpha")
                        with Card(gap=8):
                            Checkbox("Option B", checked=True)
                            PrimaryButton("Apply", icon="check")

    base_w, base_h, baseline_pixels = rwin.capture_rgb()
    for step_w, step_h in (
        (620, 460),
        (700, 510),
        (500, 360),
        (760, 540),
        (480, 340),
        (660, 490),
        (520, 390),
        (base_w, base_h),
    ):
        rwin.width(step_w).height(step_h)
        # Force a real FLTK draw pass (including Fl_Scroll::draw -> recalc_scrollbars) on every step!
        _ = rwin.capture_rgb()

    after_w, after_h, after_pixels = rwin.capture_rgb()
    assert (after_w, after_h) == (base_w, base_h)
    assert after_pixels == baseline_pixels
    rwin.force_close()

    # Modal child window test
    with Modal(title="Confirm Modal", width=320, height=180) as modal:
        with Flex.column(padding=16, gap=8):
            Text("Modal Dialog Body")
    assert modal.close() is True
    assert modal.is_closed is True

    # Vetoed close returns False and keeps window alive!
    assert win.close() is False
    assert win.is_closed is False

    # Allowing close (or force_close) closes the window cleanly.
    allow_close = True
    assert win.close() is True
    assert win.is_closed is True


@pytest.mark.gui
@gui_test
def test_event_loop_callbacks_and_callback_exception_isolation(gui_app: App) -> None:
    received: list[Event] = []
    timer_ticks = 0
    worker_posted_values: list[float] = []

    with Window(title="Event Loop Test", width=480, height=320) as win:
        with Flex.column(padding=24, gap=12, align="center"):
            Text("Callback & Error Isolation").size(20).weight("bold")
            progress = ProgressBar(value=0.0, max=100.0)

            ok_btn = (
                PrimaryButton("Continue")
                .width(140)
                .height(40)
                .on_click(lambda ev: received.append(ev))
            )

            def broken_handler(_ev: Event) -> None:
                raise RuntimeError("intentional python callback failure")

            bad_btn = (
                Button("Trigger Error", variant="danger")
                .width(140)
                .height(40)
                .on_click(broken_handler)
            )

            cancel_btn = (
                SecondaryButton("Cancel")
                .width(140)
                .height(40)
                .on_click(lambda _ev: win.close())
            )

    def on_tick() -> None:
        nonlocal timer_ticks
        timer_ticks += 1
        if timer_ticks >= 2:
            repeating.stop()

    repeating = gui_app.every(15, on_tick)
    assert repeating.is_active is True

    def background_worker() -> None:
        def apply_on_gui() -> None:
            progress.set_value(88.0)
            worker_posted_values.append(progress.value)

        App.post(apply_on_gui)

    worker_thread = threading.Thread(target=background_worker)
    worker_thread.start()

    gui_app.after(20, lambda: ok_btn.click())
    gui_app.after(60, lambda: bad_btn.click())
    gui_app.after(110, lambda: ok_btn.click())
    gui_app.after(240, lambda: cancel_btn.click())

    gui_app.run()
    worker_thread.join(timeout=5)

    # Both normal clicks before and after the raising callback succeeded,
    # repeating timer ticked and stopped, and background worker updated UI via App.post!
    assert len(received) == 2
    assert received[0].widget_id.startswith("primary-button-")
    assert received[0].event_type == "click"
    assert received[0].timestamp > 0.0
    assert received[0].mouse_x is None
    assert received[0].mouse_y is None

    assert timer_ticks >= 2
    assert worker_posted_values == [88.0]

    assert gui_app.callback_error_count == 1
    assert gui_app.last_callback_error is not None
    assert "intentional python callback failure" in gui_app.last_callback_error
    assert win.is_closed is True

    # Running App.run() a second time without allow_restart must raise ModernFltkLifecycleError.
    with pytest.raises(ModernFltkLifecycleError, match="only be executed once"):
        gui_app.run()

    # With allow_restart=True, a sequential stage window can run cleanly!
    with Window(title="Stage 2 Window", width=300, height=180) as win2:
        with Flex.column(padding=16):
            Text("Sequential Stage 2")
    gui_app.after(20, lambda: win2.force_close())
    gui_app.run(allow_restart=True)
    assert win2.is_closed is True
