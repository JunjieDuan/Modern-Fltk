"""组件教学示例公共运行器与高清窗口截图工具。"""

from __future__ import annotations

import argparse
from collections.abc import Callable
from pathlib import Path

from PIL import Image as PilImage

from modernfltk import App, Window


def save_window_png(app: App, window: Window, out_path: str | Path) -> Path:
    """刷新事件队列并将指定 Window 当前帧缓冲区保存为无损 PNG 截图。"""
    app.flush()
    width, height, raw_rgb = window.capture_rgb()
    target = Path(out_path)
    target.parent.mkdir(parents=True, exist_ok=True)
    img = PilImage.frombytes("RGB", (width, height), raw_rgb)
    img.save(target, format="PNG", optimize=True)
    return target


def run_component_demo(
    app: App,
    window: Window,
    prepare_screenshot: Callable[[Window], None] | None = None,
) -> None:
    """支持交互式运行或 `--screenshot <out.png>` 自动化截图导出。"""
    parser = argparse.ArgumentParser(description="ModernFltk 组件教学示例")
    parser.add_argument(
        "--screenshot",
        type=str,
        default="",
        help="若指定 PNG 路径，则在完成首帧渲染后自动保存窗口截图并退出。",
    )
    args = parser.parse_args()

    if args.screenshot:
        app.flush()
        if prepare_screenshot is not None:
            prepare_screenshot(window)
            app.flush()
        saved = save_window_png(app, window, args.screenshot)
        window.force_close()
        app.flush()
        print(f"[screenshot] saved -> {saved}")
        return

    app.run()
