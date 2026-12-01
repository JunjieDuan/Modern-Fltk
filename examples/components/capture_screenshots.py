"""批量渲染并导出 MkDocs 文档站所需的全部组件教学与旗舰应用高清无损截图。

输出目录：`docs/assets/screenshots/`
运行方式：
  python -m examples.components.capture_screenshots
"""

from __future__ import annotations

from pathlib import Path

from examples.ai_chat_client import build_ai_chat_client
from examples.components import (
    buttons_and_actions,
    charts_and_dashboard,
    code_markdown_canvas,
    form_and_transfer,
    layout_containers,
    navigation_and_steps,
    overlays_and_feedback,
    selection_controls,
    sliders_and_pickers,
    tables_and_trees,
    text_and_tag_inputs,
    themes_i18n_runtime,
    typography_and_media,
    window_and_shell,
)
from examples.components._runner import save_window_png
from examples.crud_manager import build_crud_manager
from examples.node_editor import build_node_editor
from examples.task_manager import build_task_manager
from modernfltk import App, Toast, Tooltip, Window

OUT_DIR = Path(__file__).resolve().parents[2] / "docs" / "assets" / "screenshots"


def _snap_and_close(app: App, win: Window, filename: str) -> None:
    path = save_window_png(app, win, OUT_DIR / filename)
    win.force_close()
    app.flush()
    print(f"  [OK] {path.name}")


def capture_all() -> list[Path]:
    """依次渲染并导出 22 张高清组件与实战项目截图。"""
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    app = App(theme="zinc-dark", locale="zh-CN")
    captured: list[Path] = []

    def record(filename: str) -> Path:
        p = OUT_DIR / filename
        captured.append(p)
        return p

    print("Generating ModernFltk documentation screenshots...")

    # 01 - 05 基础与输入组件
    _snap_and_close(app, window_and_shell.build_demo(app), record("01_window_and_shell.png").name)
    _snap_and_close(app, layout_containers.build_demo(app), record("02_layout_containers.png").name)
    _snap_and_close(app, typography_and_media.build_demo(app), record("03_typography_and_media.png").name)
    _snap_and_close(app, buttons_and_actions.build_demo(app), record("04_buttons_and_actions.png").name)
    _snap_and_close(app, text_and_tag_inputs.build_demo(app), record("05_text_and_tag_inputs.png").name)

    # 06 选择控件（闭合态 + MultiSelect 展开态）
    win06, role_ms, _model_cb = selection_controls.build_demo(app)
    save_window_png(app, win06, record("06_selection_controls.png"))
    print("  [OK] 06_selection_controls.png")
    role_ms.open()
    save_window_png(app, win06, record("06_multiselect_open.png"))
    print("  [OK] 06_multiselect_open.png")
    role_ms.close()
    win06.force_close()
    app.flush()

    # 07 - 09 选择器、表单穿梭框与导航步骤
    win07, _cp, _tp = sliders_and_pickers.build_demo(app)
    _snap_and_close(app, win07, record("07_sliders_and_pickers.png").name)
    _snap_and_close(app, form_and_transfer.build_demo(app), record("08_form_and_transfer.png").name)
    _snap_and_close(app, navigation_and_steps.build_demo(app), record("09_navigation_and_steps.png").name)

    # 10 浮层、命令面板、抽屉与堆叠 Toast + Tooltip
    ov = overlays_and_feedback.build_demo(app)
    Toast.show(ov.window, "备份任务 #104 已加入后台队列", variant="info", duration_ms=10000)
    Toast.show(ov.window, "节点 shanghai-02 延迟升高 (48ms)", variant="warning", duration_ms=10000)
    Toast.show(ov.window, "SSL 证书热更新已全量生效！", variant="success", duration_ms=10000)
    bx, by, bw, bh = ov.popover_btn.bounds
    Tooltip.show(ov.window, bx + bw // 2, by + bh, "在按钮正下方锚定弹出圆角卡片")
    save_window_png(app, ov.window, record("10_overlays_and_feedback.png"))
    print("  [OK] 10_overlays_and_feedback.png")
    Tooltip.hide(ov.window)
    Toast.clear(ov.window)

    ov.palette.open(ov.window)
    save_window_png(app, ov.window, record("10_command_palette.png"))
    print("  [OK] 10_command_palette.png")
    ov.palette.close()

    ov.drawer.open()
    save_window_png(app, ov.window, record("10_drawer_open.png"))
    print("  [OK] 10_drawer_open.png")
    ov.drawer.close()
    ov.window.force_close()
    app.flush()

    # 11 - 13 数据网格、Dashboard 图表、代码高亮/Markdown/Canvas
    _snap_and_close(app, tables_and_trees.build_demo(app), record("11_tables_and_trees.png").name)
    _snap_and_close(app, charts_and_dashboard.build_demo(app), record("12_charts_and_dashboard.png").name)
    _snap_and_close(app, code_markdown_canvas.build_demo(app), record("13_code_markdown_canvas.png").name)

    # 14 主题与多国语热切换（暗色中文 vs 亮色日文）
    app.set_theme("zinc-dark").set_locale("zh-CN")
    _snap_and_close(app, themes_i18n_runtime.build_demo(app), record("14_themes_i18n_dark.png").name)

    app.set_theme("blue-light").set_locale("ja-JP")
    _snap_and_close(app, themes_i18n_runtime.build_demo(app), record("14_themes_i18n_light_ja.png").name)
    app.set_theme("zinc-dark").set_locale("zh-CN")

    # 四大旗舰实战项目截图
    crud = build_crud_manager(app)
    _snap_and_close(app, crud.window, record("showcase_crud_manager.png").name)

    tm = build_task_manager(app, enable_tray=False, live_os=False, enable_timer=False)
    _snap_and_close(app, tm.window, record("showcase_task_manager.png").name)

    ne = build_node_editor(app)
    _snap_and_close(app, ne.window, record("showcase_node_editor.png").name)

    ai = build_ai_chat_client(app, storage_path=None, dispatch_os_notifications=False)
    _snap_and_close(app, ai.window, record("showcase_ai_chat.png").name)
    app.set_theme("zinc-dark").set_locale("zh-CN")

    print(f"Done! Generated {len(captured)} PNG screenshots in {OUT_DIR}")
    return captured


if __name__ == "__main__":
    capture_all()
