# Icon 图标

零外部图片资源依赖的自适应矢量图标组件，内置 47 种常用图标并支持内联 `<svg>`。

---

## 何时使用

- 在标题栏、按钮、通知与卡片头部增强功能辨识度。
- 结合语义色名（`'primary'` / `'success'` / `'warning'` / `'danger'`）自动跟随深浅主题切换对比度。

---

## 运行效果预览

![Icon 图标](../../assets/screenshots/components/icon.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.icon`
- **独立源码**：[`examples/components/icon.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/icon.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Grid, Icon, Spacer, Text, Window

INLINE_SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <polygon points="12,2 22,20 2,20" fill="#3B82F6"/>
</svg>"""

def build_demo(app: App) -> Window:
    _ = app
    icons = [
        ("search", "primary"), ("settings", "foreground"), ("check", "success"),
        ("warning", "warning"), ("trash", "danger"), ("folder", "primary"),
        ("file", "foreground"), ("database", "primary"), ("terminal", "success"),
        ("activity", "warning"), ("globe", "primary"), ("bell", "foreground"),
        ("layers", "primary"), ("cpu", "success"), ("server", "foreground"),
        ("zap", "warning"), ("lock", "danger"), ("calendar", "primary"),
    ]

    with Window(title="Icon 图标组件", width=660, height=360) as win:
        with Flex.column(padding=20, gap=14, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Icon 矢量图标").size(18).weight("bold")
                Spacer()
                Badge(f"内置 {len(Icon.available_icons())} 种矢量图标", variant="secondary")

            with Card(padding=16, gap=14, fill=True):
                with Grid(columns=6, gap=12):
                    for name, color in icons:
                        with Flex.column(align="center", gap=4, fill=False):
                            Icon(name, size=20, color=color).tooltip(name)
                            Text(name).size(11).muted().align("center")

                with Flex.row(align="center", gap=12, fill=False):
                    Text("多尺寸对比与内联 SVG：").size(12).muted()
                    Icon("zap", size=14, color="primary")
                    Icon("zap", size=20, color="primary")
                    Icon("zap", size=26, color="primary")
                    Icon(INLINE_SVG, size=22)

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
Icon(name: str, size: int = 18, color: SemanticColorName | Color | str | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `name` | `str` | *必填* | `name` 配置项 |
| `size` | `int` | `18` | 逻辑像素尺寸、抽屉宽高或字号大小 |
| `color` | `SemanticColorName \| Color \| str \| None` | `None` | 指定语义色彩名或 `#RRGGBB` 颜色 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `Icon.available_icons` | `Icon.available_icons()` | `list[str]` | 返回全部内置矢量图标名称列表 |
| `.name` | `.name(name: str)` | `Icon` | 动态更换内置图标名或内联 SVG |
| `.size` | `.size(size: int)` | `Icon` | 设置字号、图标尺寸或间距像素 |
| `.color` | `.color(color: SemanticColorName \| Color \| str)` | `Icon` | 设置前景语义色名（如 `'primary'` / `'danger'`）或 `#RRGGBB` |
| `.visible` | `.visible(visible: bool = True)` | `Icon` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Icon` | 绑定鼠标悬停圆角气泡提示文案 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

