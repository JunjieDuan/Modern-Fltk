# TitleBar 无边框标题栏

专为 `Window(frameless=True)` 打造的可组合自定义标题栏，内置混合 DPI 跨屏拖拽与最大化还原。

---

## 何时使用

- 需要在窗口顶栏自由嵌入品牌图标、分段切换器、搜索框或头像，实现现代一体化视觉时。

---

## 运行效果预览

![TitleBar 无边框标题栏](../../assets/screenshots/components/title_bar.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.title_bar`
- **独立源码**：[`examples/components/title_bar.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/title_bar.py)

```python
from __future__ import annotations

from modernfltk import (
    App,
    Badge,
    Button,
    Card,
    Flex,
    Icon,
    SegmentedControl,
    Spacer,
    Text,
    TitleBar,
    Window,
)

def build_demo(app: App) -> Window:
    with Window(
        title="TitleBar 无边框标题栏",
        width=680,
        height=280,
        frameless=True,
        corner_radius=10,
    ) as win:
        with TitleBar(height=42, gap=8):
            Icon("layers", size=16, color="primary")
            Text("ModernFltk Studio").size(13).weight("bold")
            Badge("Frameless", variant="secondary")
            Spacer()
            mode_seg = SegmentedControl(["代码", "设计", "预览"], value="设计")
            Spacer()
            theme_btn = Button("明暗", variant="ghost", icon="sun").padding((8, 4))

        with Flex.column(padding=20, gap=10, fill=True):
            with Card(padding=16, gap=8, fill=True):
                state_txt = Text("当前工作区模式：设计视图").size(15).weight("bold")
                Text(
                    "TitleBar 空白区域自动支持跨混合 DPI 多显示器平滑拖拽与双击最大化还原，右上角自动绘制最小化、最大化与红色关闭按钮。"
                ).size(12).muted()

    mode_seg.on_change(lambda _e: state_txt.set_text(f"当前工作区模式：{mode_seg.value}视图"))
    theme_btn.on_click(
        lambda _e: app.set_theme("zinc-light" if app.theme_name.endswith("dark") else "zinc-dark")
    )
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
```

---

## API 参考

!!! tip "支持 `with` 上下文管理器"
    `TitleBar` 是容器组件，可使用 `with TitleBar(...):` 自动挂载内部声明的所有子组件。

### 构造函数

```python
TitleBar(height: int = 38, controls: bool = True, padding: PaddingValue | None = None, gap: int = 8)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `height` | `int` | `38` | 显式固定逻辑像素高度 |
| `controls` | `bool` | `True` | 是否在标题栏最右侧渲染最小化/最大化/关闭三联按钮 |
| `padding` | `PaddingValue \| None` | `None` | 内边距（支持单值 `int`、`(水平, 垂直)` 或 `(左, 上, 右, 下)`） |
| `gap` | `int` | `8` | 相邻可见子项之间的逻辑像素间距 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

