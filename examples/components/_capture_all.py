"""一键运行全部 75 个单组件示例并生成对应的 MkDocs 高清无损截图。

输出目录：
  - 单组件预览图：`docs/assets/screenshots/components/<name>.png`
  - 主题明暗/三语对比图：`docs/assets/screenshots/theme_dark_zh.png`, `theme_light_ja.png`
  - 四大旗舰项目图：`docs/assets/screenshots/showcase_*.png`

运行方式：
  python -m examples.components._capture_all
"""

from __future__ import annotations

import importlib
from pathlib import Path
from types import ModuleType

from PIL import Image as PilImage

from examples.ai_chat_client import build_ai_chat_client
from examples.crud_manager import build_crud_manager
from examples.node_editor import build_node_editor
from examples.task_manager import build_task_manager
from modernfltk import App, DatePicker, FilePicker, Flex, I18n, PrimaryButton, SegmentedControl, Text, TimePicker, Window

ROOT_SHOTS = Path(__file__).resolve().parents[2] / "docs" / "assets" / "screenshots"
COMP_SHOTS = ROOT_SHOTS / "components"

COMPONENT_MODULES: list[str] = [
    # General (4)
    "button", "icon", "text", "kbd",
    # Layout (7)
    "flex", "grid", "card", "split_pane", "scroll", "separator", "spacer",
    # Shell (6)
    "window", "title_bar", "menu_bar", "status_bar", "system_tray", "global_hotkey",
    # Navigation (7)
    "sidebar", "tabs", "segmented_control", "breadcrumb", "pagination", "steps", "command_palette",
    # Data Entry (20)
    "form_field", "input", "textarea", "number_input", "tag_input",
    "checkbox", "switch", "radio_group", "select_box", "combo_box",
    "multi_select", "transfer", "slider", "range_slider", "date_picker",
    "calendar_panel", "time_picker", "color_picker", "file_picker", "folder_picker",
    # Data Display (12)
    "data_grid", "table", "list_view", "tree_view", "timeline",
    "accordion", "badge", "avatar", "image", "empty_state",
    "code_block", "markdown_view",
    # Charts & Canvas (7)
    "stat_card", "sparkline", "line_chart", "bar_chart", "donut_chart", "gauge", "canvas",
    # Feedback & Overlays (12)
    "alert", "toast", "tooltip", "notification", "modal",
    "dialog", "drawer", "popover", "context_menu", "progress_bar",
    "spinner", "skeleton",
]


def _save_png(app: App, win: Window, out_path: Path) -> None:
    app.flush()
    w, h, rgb = win.capture_rgb()
    out_path.parent.mkdir(parents=True, exist_ok=True)
    PilImage.frombytes("RGB", (w, h), rgb).save(out_path, format="PNG", optimize=True)


def _capture_theme_i18n_pair(app: App) -> None:
    I18n.load({
        "zh-CN": {"demo.h": "主题换肤与中英日实时热切换", "demo.btn": "立即部署集群"},
        "ja-JP": {"demo.h": "テーマ切替と日中英リアルタイム翻訳", "demo.btn": "クラスターを即時配備"},
    })
    for theme_name, loc, lang_label, filename in [
        ("zinc-dark", "zh-CN", "中文", "theme_dark_zh.png"),
        ("blue-light", "ja-JP", "日本語", "theme_light_ja.png"),
    ]:
        app.set_theme(theme_name).set_locale(loc)
        with Window(title="Theme & I18n", width=660, height=230) as win:
            with Flex.column(padding=20, gap=12, fill=True):
                with Flex.row(align="center", gap=10, fill=False):
                    Text(I18n.t("demo.h")).i18n("demo.h").size(18).weight("bold").flex(1.0)
                    SegmentedControl(["中文", "EN", "日本語"], value=lang_label)
                with Flex.row(gap=10, align="center", fill=False):
                    FilePicker(value="D:/models/weights.gguf").flex(1.3)
                    DatePicker(value="2026-12-01").flex(1.0)
                    TimePicker(value="14:30").flex(0.8)
                PrimaryButton(I18n.t("demo.btn"), icon="zap").i18n("demo.btn").width(180)
        _save_png(app, win, ROOT_SHOTS / filename)
        win.force_close()
        app.flush()
    app.set_theme("zinc-dark").set_locale("zh-CN")


def main() -> None:
    COMP_SHOTS.mkdir(parents=True, exist_ok=True)
    app = App(theme="zinc-dark", locale="zh-CN")

    print(f"Capturing {len(COMPONENT_MODULES)} single-component screenshots...")
    for mod_name in COMPONENT_MODULES:
        app.set_theme("zinc-dark").set_locale("zh-CN")
        mod: ModuleType = importlib.import_module(f"examples.components.{mod_name}")
        build_fn = getattr(mod, "build_demo")
        win: Window = build_fn(app)
        app.flush()
        prep_fn = getattr(mod, "prepare_screenshot", None)
        if callable(prep_fn):
            prep_fn(app, win)
        out = COMP_SHOTS / f"{mod_name}.png"
        _save_png(app, win, out)
        win.force_close()
        app.flush()

    print("Capturing theme/i18n comparison & 4 flagship showcase screenshots...")
    _capture_theme_i18n_pair(app)

    crud = build_crud_manager(app)
    _save_png(app, crud.window, ROOT_SHOTS / "showcase_crud_manager.png")
    crud.window.force_close()

    tm = build_task_manager(app, enable_tray=False, live_os=False, enable_timer=False)
    _save_png(app, tm.window, ROOT_SHOTS / "showcase_task_manager.png")
    tm.window.force_close()

    ne = build_node_editor(app)
    _save_png(app, ne.window, ROOT_SHOTS / "showcase_node_editor.png")
    ne.window.force_close()

    ai = build_ai_chat_client(app, storage_path=None, dispatch_os_notifications=False)
    _save_png(app, ai.window, ROOT_SHOTS / "showcase_ai_chat.png")
    ai.window.force_close()
    app.flush()

    print(f"All {len(COMPONENT_MODULES)} component screenshots + 6 showcase/theme screenshots saved!")


if __name__ == "__main__":
    main()
