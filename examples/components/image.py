"""Image 图像与 SVG 渲染组件示例：展示内联 SVG 光栅化、多尺寸缩放与点击回调。

运行方式：
  python -m examples.components.image
"""

from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Image, Spacer, Text, Window

SVG_LOGO = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 96">
  <rect x="6" y="6" width="84" height="84" rx="20" fill="#3B82F6"/>
  <polygon points="48,22 72,68 24,68" fill="#FFFFFF" opacity="0.95"/>
  <circle cx="48" cy="54" r="8" fill="#1D4ED8"/>
</svg>"""

SVG_CHART = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 96 96">
  <rect x="6" y="6" width="84" height="84" rx="20" fill="#10B981"/>
  <rect x="24" y="50" width="12" height="24" rx="4" fill="#FFFFFF"/>
  <rect x="42" y="36" width="12" height="38" rx="4" fill="#FFFFFF"/>
  <rect x="60" y="24" width="12" height="50" rx="4" fill="#FFFFFF"/>
</svg>"""


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Image 图像与 SVG 组件", width=560, height=270) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Image 位图与内联 SVG 矢量图").size(18).weight("bold")
                Spacer()
                click_badge = Badge("支持本地文件 / 内存字节 / SVG", variant="secondary")

            with Card(padding=20, justify="center", fill=True):
                with Flex.row(gap=28, align="center", justify="center", fill=False):
                    img1 = Image.from_svg(SVG_LOGO, width=76, height=76)
                    img2 = Image.from_svg(SVG_CHART, width=76, height=76)
                    Text("无需附带外部 PNG 资源即可直接渲染清晰矢量图形，\n同时支持点击事件监听 (.on_click)。").size(12).muted()

    img1.on_click(lambda _e: click_badge.set_text("点击了蓝色几何徽标"))
    img2.on_click(lambda _e: click_badge.set_text("点击了绿色统计徽标"))
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
