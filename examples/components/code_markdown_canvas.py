"""组件专题 13：多语言语法高亮代码框、流式 Markdown 渲染器与 2D 矢量画布
（CodeBlock / MarkdownView / Canvas / DrawContext）

涵盖组件：
  - `CodeBlock`：支持 `python` / `rust` / `json` / `toml` / `sql` / `bash` / `log` 语法着色、
    行号槽、右上角一键 `Copy` 复制按钮与 `.append_line(...)` 实时日志流滚动追加。
  - `MarkdownView`：纯 Rust 轻量 Markdown 渲染器，支持三级标题、粗体、行内代码胶囊、引用竖条、
    无序/有序列表、围栏语法高亮代码块，以及 AI 对话场景必备的 `.stream_chunk(delta)` 增量流式推流！
  - `Canvas` & `DrawContext`：受控栈帧安全的自定义 2D 绘图表面，支持线条、折线、矩形、圆角矩形、
    圆形、圆弧、扇形、文本与 `push_clip`/`pop_clip` 局部裁剪，以及完整鼠标坐标拖拽与滚轮事件。

运行方式：
  python -m examples.components.code_markdown_canvas
"""

from __future__ import annotations

import math

from examples.components._runner import run_component_demo
from modernfltk import (
    App,
    Badge,
    Canvas,
    Card,
    CodeBlock,
    DrawContext,
    Flex,
    Grid,
    Icon,
    MarkdownView,
    PrimaryButton,
    SecondaryButton,
    SegmentedControl,
    Spacer,
    Text,
    Window,
)

SAMPLE_PYTHON = '''from modernfltk import App, Window, Flex, PrimaryButton, Toast

app = App(theme="zinc-dark")
with Window("Quick Demo", width=420, height=220) as win:
    with Flex.column(padding=24, gap=12, align="center"):
        PrimaryButton("Run Task", icon="zap").on_click(
            lambda _e: Toast.show(win, "Done!", variant="success")
        )
app.run()'''

SAMPLE_RUST = '''#[pymethods]
impl DataGrid {
    pub fn set_virtual_source(&self, row_count: usize, provider: Py<PyAny>) -> PyResult<Self> {
        ensure_main_thread()?;
        self.apply_virtual_rows(row_count, provider);
        Ok(self.clone())
    }
}'''

SAMPLE_MARKDOWN = """## ModernFltk 流式富文本渲染

`MarkdownView` 由 **Rust 原生排版引擎** 直接绘制，无需嵌入任何重型 WebView：

- 支持 **粗体强调** 与行内代码胶囊如 `window.capture_rgb()`
- 支持引用说明块、列表缩进与语法着色围栏代码块
- 支持 `stream_chunk(delta)` 毫秒级 AI Token 增量流式输出

> 提示：点击右上方「追加流式片段」按钮可实时观察增量流式追加与自动滚底效果。
"""


def build_demo(app: App) -> Window:
    """构建 CodeBlock、MarkdownView 与交互式 2D Canvas 教学窗口。"""
    _ = app
    phase = 0.6
    marker_xy: list[int] = [210, 92]

    with Window(title="ModernFltk · 代码高亮、Markdown 与 2D 矢量画布教学", width=1100, height=640) as win:
        with Flex.column(padding=18, gap=12, fill=True):
            with Flex.row(align="center", gap=10, fill=False):
                Icon("code", size=18, color="primary")
                Text("CodeBlock 语法高亮 · MarkdownView 流式文档 · Canvas 2D 自定义矢量绘图").size(19).weight("bold")
                Spacer()
                canvas_badge = Badge("点击画布可移动探针坐标", variant="secondary")

            with Grid(columns=2, gap=14, fill=True):
                # 左栏：上方 CodeBlock（支持切换 Python / Rust 语法高亮），下方交互式 2D Canvas
                with Flex.column(gap=12, fill=True):
                    with Card(padding=12, gap=8).flex(1.05):
                        with Flex.row(align="center", gap=8, fill=False):
                            Text("1. CodeBlock 多语言语法高亮与一键复制").size(14).weight("bold")
                            Spacer()
                            lang_seg = SegmentedControl(["Python", "Rust"], value="Python")
                        code_box = CodeBlock(
                            code=SAMPLE_PYTHON,
                            language="python",
                            line_numbers=True,
                            copyable=True,
                            font_size=12,
                        ).flex(1.0)

                    with Card(padding=12, gap=8).flex(1.0):
                        with Flex.row(align="center", gap=8, fill=False):
                            Text("2. Canvas & DrawContext 自定义 2D 谐波示波器").size(14).weight("bold")
                            Spacer()
                            step_wave_btn = SecondaryButton("推进波形相位", icon="refresh").padding((8, 4)).height(28)

                        canvas = Canvas(border=True).radius(8).flex(1.0)

                # 右栏：MarkdownView 流式渲染展示
                with Card(padding=14, gap=10, fill=True):
                    with Flex.row(align="center", gap=8, fill=False):
                        Text("3. MarkdownView 纯 Rust 流式渲染器").size(14).weight("bold")
                        Spacer()
                        stream_btn = PrimaryButton("追加流式片段", icon="plus").padding((10, 4)).height(28)

                    md_view = MarkdownView(markdown=SAMPLE_MARKDOWN, scrollable=True).flex(1.0)

    def draw_oscilloscope(ctx: DrawContext) -> None:
        w, h = ctx.width, ctx.height
        ctx.clear("#09090B")
        # 绘制背景网格线
        for gx in range(40, w, 48):
            ctx.line(gx, 0, gx, h, color="#18181B", width=1)
        for gy in range(28, h, 36):
            ctx.line(0, gy, w, gy, color="#18181B", width=1)

        mid_y = h // 2
        pts_a: list[tuple[int, int]] = []
        pts_b: list[tuple[int, int]] = []
        for x in range(12, max(24, w - 12), 4):
            t = x * 0.032 + phase
            ya = int(mid_y - math.sin(t) * (h * 0.30))
            yb = int(mid_y - math.cos(t * 1.5) * (h * 0.18))
            pts_a.append((x, ya))
            pts_b.append((x, yb))

        ctx.polyline(pts_b, color="#10B981", width=2)
        ctx.polyline(pts_a, color="#3B82F6", width=2)

        # 绘制用户点击交互探针与顶部圆角读数胶囊
        mx = max(20, min(w - 20, marker_xy[0]))
        my = max(20, min(h - 20, marker_xy[1]))
        ctx.line(mx, 8, mx, h - 8, color="#F59E0B", width=1)
        ctx.circle(mx, my, 6, fill="#F59E0B", border="#FFFFFF", border_width=2)
        ctx.rounded_rect(12, 10, 210, 26, radius=6, fill="#1E293B", border="#334155")
        ctx.text(f"Probe @ ({mx}, {my}) | φ={phase:.1f} rad", 20, 14, size=11, color="#E2E8F0", mono=True)

    canvas.on_draw(draw_oscilloscope)
    canvas.on_click(
        lambda ev: (
            marker_xy.__setitem__(0, int(ev.mouse_x or 160)),
            marker_xy.__setitem__(1, int(ev.mouse_y or 80)),
            canvas.redraw(),
            canvas_badge.set_text(f"画布探针已移至 ({marker_xy[0]}, {marker_xy[1]})"),
        )
    )

    def advance_wave() -> None:
        nonlocal phase
        phase += 0.55
        canvas.redraw()

    step_wave_btn.on_click(lambda _e: advance_wave())
    lang_seg.on_change(
        lambda _e: code_box.set_code(
            SAMPLE_PYTHON if lang_seg.value == "Python" else SAMPLE_RUST,
            language="python" if lang_seg.value == "Python" else "rust",
        )
    )
    stream_btn.on_click(
        lambda _e: (
            md_view.stream_chunk(
                "\n\n### 新增流式输出块\n```python\nwindow.simulate_click(120, 80)\n```\n- 增量渲染完成并自动滚动到底部。"
            ),
            md_view.scroll_to_bottom(),
        )
    )
    return win


def main() -> None:
    app = App(theme="zinc-dark", locale="zh-CN")
    win = build_demo(app)
    run_component_demo(app, win)


if __name__ == "__main__":
    main()
