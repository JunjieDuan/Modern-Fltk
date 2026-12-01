# ColorPicker 颜色选择器

集成实时色块预览、16 色精选预设色板、RGB 滑块与系统原生调色盘兜底的取色器。

---

## 何时使用

- 自定义主题色、图表序列颜色或画布节点高亮色。

---

## 运行效果预览

![ColorPicker 颜色选择器](../../assets/screenshots/components/color_picker.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.color_picker`
- **独立源码**：[`examples/components/color_picker.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/color_picker.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, ColorPicker, Flex, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app

    with Window(title="ColorPicker 颜色选择器", width=560, height=400) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("ColorPicker 颜色选择器").size(18).weight("bold")
                Spacer()
                hex_badge = Badge("#3B82F6", variant="default")

            with Card(padding=18, gap=10, fill=True):
                Text("自定义图表序列与品牌强调色：").size(13)
                with Flex.row(align="center", gap=12, fill=False):
                    cp = ColorPicker(value="#3B82F6").width(180)
                    sample = Text("色彩实时联动预览文字").size(14).weight("bold").color("#3B82F6")
                Spacer()

    cp.on_change(
        lambda ev: (
            hex_badge.set_text(str(ev.value)),
            sample.color(str(ev.value)),
        )
    )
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
ColorPicker(value: str = '#3B82F6', presets: Sequence[str] | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `value` | `str` | `'#3B82F6'` | 当前初始值 |
| `presets` | `Sequence[str] \| None` | `None` | 自定义预设 HEX 颜色字符串序列 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_value` | `.set_value(value: str)` | `ColorPicker` | 动态更新当前控件数值或选中项 |
| `.width` | `.width(width: int)` | `ColorPicker` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `ColorPicker` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.disabled` | `.disabled(disabled: bool = True)` | `ColorPicker` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.visible` | `.visible(visible: bool = True)` | `ColorPicker` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `ColorPicker` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `ColorPicker` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `ColorPicker` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `ColorPicker` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `ColorPicker` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `str` | 当前组件核心值 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

