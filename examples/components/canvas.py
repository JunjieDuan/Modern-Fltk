"""Canvas 2D 自定义矢量画布组件示例：展示 DrawContext 几何绘图原语与鼠标点击探针交互。

运行方式：
  python -m examples.components.canvas
"""

from __future__ import annotations

import math

from modernfltk import App, Badge, Canvas, DrawContext, Flex, SecondaryButton, Spacer, Text, Window


def build_demo(app: App) -> Window:
    _ = app
    phase = 0.6
    probe = [260, 110]

    with Window(title="Canvas 2D 矢量画布", width=660, height=340) as win:
        with Flex.column(padding=18, gap=10, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Canvas & DrawContext 2D 矢量绘图").size(18).weight("bold")
                Spacer()
                pos_badge = Badge("点击画布任意位置移动探针", variant="secondary")
                step_btn = SecondaryButton("推进相位", icon="refresh").padding((10, 4)).height(28)

            cv = Canvas(border=True).radius(8).flex(1.0)

    def render(ctx: DrawContext) -> None:
        w, h = ctx.width, ctx.height
        ctx.clear("#09090B")
        for gx in range(40, w, 48):
            ctx.line(gx, 0, gx, h, color="#18181B")
        for gy in range(32, h, 36):
            ctx.line(0, gy, w, gy, color="#18181B")

        mid = h // 2
        wave1 = [(x, int(mid - math.sin(x * 0.03 + phase) * (h * 0.30))) for x in range(12, max(24, w - 12), 4)]
        wave2 = [(x, int(mid - math.cos(x * 0.045 + phase) * (h * 0.18))) for x in range(12, max(24, w - 12), 4)]
        ctx.polyline(wave2, color="#10B981", width=2)
        ctx.polyline(wave1, color="#3B82F6", width=2)

        px, py = max(20, min(w - 20, probe[0])), max(20, min(h - 20, probe[1]))
        ctx.line(px, 8, px, h - 8, color="#F59E0B")
        ctx.circle(px, py, 6, fill="#F59E0B", border="#FFFFFF", border_width=2)
        ctx.rounded_rect(12, 10, 210, 26, radius=6, fill="#1E293B", border="#334155")
        ctx.text(f"Probe @ ({px}, {py}) | φ={phase:.1f}", 20, 14, size=11, color="#E2E8F0", mono=True)

    cv.on_draw(render)
    cv.on_click(
        lambda ev: (
            probe.__setitem__(0, int(ev.mouse_x or 200)),
            probe.__setitem__(1, int(ev.mouse_y or 100)),
            pos_badge.set_text(f"探针坐标: ({probe[0]}, {probe[1]})"),
            cv.redraw(),
        )
    )

    def advance() -> None:
        nonlocal phase
        phase += 0.5
        cv.redraw()

    step_btn.on_click(lambda _e: advance())
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
