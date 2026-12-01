"""组件专题 03：文本排版、矢量图标、图像、头像、徽章与快捷键（Text / Icon / Image / Avatar / Badge / Kbd）

涵盖组件：
  - `Text`：支持字号 `.size()`、字重 `.weight("normal"|"medium"|"bold")`、`.muted()` 弱化色、
    `.mono()` 等宽代码体、语义颜色 `.color("primary"|"success"|...)` 以及随父容器宽度自动折行。
  - `Icon`：内置 23 种 Lucide 风格矢量图标，自动适配明暗主题色或指定语义着色。
  - `Image`：支持本地图片路径、`Image.from_svg(...)` 内联矢量渲染与 `Image.from_bytes(...)`。
  - `Avatar`：支持圆形 `"circle"` / 圆角方形 `"square"` 首字母头像及在线状态指示点（`online`/`busy`/`away`/`offline`）。
  - `Badge`：4x4 MSAA 超采样圆角状态胶囊（`default` / `secondary` / `outline` / `success` / `warning` / `danger`）。
  - `Kbd`：扁平现代快捷键键帽组（如 `"Ctrl+Shift+P"` 自动拆分为组合键胶囊）。

运行方式：
  python -m examples.components.typography_and_media
"""

from __future__ import annotations

from examples.components._runner import run_component_demo
from modernfltk import (
    App,
    Avatar,
    Badge,
    Card,
    Flex,
    Grid,
    Icon,
    Image,
    Kbd,
    Separator,
    Spacer,
    Text,
    Window,
)

SAMPLE_SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect x="4" y="4" width="56" height="56" rx="14" fill="#3B82F6"/>
  <path d="M20 42 L32 18 L44 42 Z" fill="#FFFFFF" opacity="0.92"/>
  <circle cx="32" cy="36" r="5" fill="#1D4ED8"/>
</svg>"""


def build_demo(app: App) -> Window:
    """构建排版与视觉媒体微组件教学窗口。"""
    _ = app
    with Window(title="ModernFltk · 文本排版与媒体微组件教学", width=920, height=580) as win:
        with Flex.column(padding=18, gap=14, fill=True):
            with Flex.row(align="center", gap=10, fill=False):
                Icon("eye", size=18, color="primary")
                Text("排版、矢量图标、头像、徽章与键帽组件").size(20).weight("bold")
                Spacer()
                Kbd("Ctrl+K")
                Kbd("Shift+Alt+F")

            with Grid(columns=2, gap=14, fill=True):
                # 1. Text 多层级排版规范
                with Card(padding=16, gap=10):
                    Text("1. Text 语义排版层级").size(15).weight("bold")
                    Separator()
                    Text("24px Bold 大标题 (Heading)").size(24).weight("bold")
                    Text("15px Medium 章节副标题").size(15).weight("medium")
                    Text("13px 默认正文：支持中日英混排与容器宽度改变时自动折行测高。").size(13)
                    Text("12px Muted 次要说明文案（自动映射 muted_foreground）").size(12).muted()
                    Text("mono=True: fn render_aa_pill(radius: u32) -> Result<()>").size(12).mono().color("primary")

                # 2. Badge 语义变体 + Kbd 快捷键展示
                with Card(padding=16, gap=12):
                    Text("2. Badge 六种语义胶囊 & Kbd 组合键帽").size(15).weight("bold")
                    Separator()
                    with Flex.row(gap=8, align="center", fill=False):
                        Badge("Default", variant="default")
                        Badge("Secondary", variant="secondary")
                        Badge("Outline", variant="outline")
                        Badge("Success", variant="success")
                        Badge("Warning", variant="warning")
                        Badge("Danger", variant="danger")
                    Text("Kbd 自动解析 '+' 号并绘制等宽现代扁平键帽：").size(12).muted()
                    with Flex.row(gap=12, align="center", fill=False):
                        Kbd("Ctrl+S")
                        Kbd("Ctrl+Shift+P")
                        Kbd("Alt+Enter")
                        Kbd("Esc")

                # 3. Icon 内置矢量图标库
                with Card(padding=16, gap=10):
                    Text("3. Icon 内置主题自适应矢量图标（精选展示）").size(15).weight("bold")
                    Separator()
                    featured_icons = [
                        ("search", "primary"),
                        ("settings", "foreground"),
                        ("check", "success"),
                        ("warning", "warning"),
                        ("trash", "danger"),
                        ("folder", "primary"),
                        ("file", "foreground"),
                        ("database", "primary"),
                        ("terminal", "success"),
                        ("activity", "warning"),
                        ("globe", "primary"),
                        ("bell", "foreground"),
                    ]
                    with Grid(columns=6, gap=10):
                        for icon_name, color_token in featured_icons:
                            with Flex.column(align="center", gap=4, fill=False):
                                Icon(icon_name, size=20, color=color_token).tooltip(f"Icon('{icon_name}')")
                                Text(icon_name).size(11).muted().align("center")

                # 4. Avatar 头像状态点 + Image.from_svg 矢量图
                with Card(padding=16, gap=12):
                    Text("4. Avatar 状态头像 & Image.from_svg 矢量渲染").size(15).weight("bold")
                    Separator()
                    with Flex.row(gap=16, align="center", fill=False):
                        Avatar(text="张伟", size=42, shape="circle", status="online", color="#3B82F6").tooltip("在线 Online")
                        Avatar(text="AI", size=42, shape="square", status="busy", color="#8B5CF6").tooltip("忙碌 Busy")
                        Avatar(text="佐藤", size=42, shape="circle", status="away", color="#F59E0B").tooltip("离开 Away")
                        Avatar(text="QA", size=42, shape="square", status="offline", color="#64748B").tooltip("离线 Offline")
                        Spacer()
                        Image.from_svg(SAMPLE_SVG, width=54, height=54).tooltip("内联 SVG 直接光栅化渲染")

                    Text(
                        "Avatar 支持自动提取中英文首字/首字母并绘制带抗锯齿白边环的状态圆点；Image.from_svg 无需外部文件即可渲染高清矢量徽标。"
                    ).size(12).muted()

    return win


def main() -> None:
    app = App(theme="zinc-dark", locale="zh-CN")
    win = build_demo(app)
    run_component_demo(app, win)


if __name__ == "__main__":
    main()
