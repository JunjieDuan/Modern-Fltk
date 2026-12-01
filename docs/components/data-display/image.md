# Image 图像与 SVG

支持本地位图、内存 PNG/JPEG 字节流及内联 SVG 矢量标记渲染的图像展示组件。

---

## 何时使用

- 展示产品 Logo、预览缩略图或动态生成的矢量图形。

---

## 运行效果预览

![Image 图像与 SVG](../../assets/screenshots/components/image.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.image`
- **独立源码**：[`examples/components/image.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/image.py)

```python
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
```

---

## API 参考

### 构造函数

```python
Image(path: str, fit: ImageFitValue = 'contain')
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `path` | `str` | *必填* | 图片文件或菜单层级路径 |
| `fit` | `ImageFitValue` | `'contain'` | 图像缩放填充模式（`'contain'` 等比完整包含 | `'fill'` 拉伸铺满 | `'none'` 原始尺寸） |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `Image.from_svg` | `Image.from_svg(svg_markup: str, width: int = 64, height: int = 64, fit: ImageFitValue = 'contain')` | `Image` | 直接从内联 SVG 标记光栅化构造高清 `Image` 实例 |
| `Image.from_bytes` | `Image.from_bytes(data: bytes, format: Literal['png', 'jpeg', 'jpg'] = 'png', fit: ImageFitValue = 'contain')` | `Image` | 从内存 PNG/JPEG 字节流构造 `Image` 实例 |
| `.width` | `.width(width: int)` | `Image` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Image` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `Image` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Image` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `Image` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Image` | 设置在父级 `Grid` 网格中横向跨越的列数 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_click(callback)` | `Image` | 鼠标左键点击时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

