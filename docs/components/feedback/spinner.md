# Spinner 加载旋转器

带可选说明文字的平滑旋转圆弧指示器，窗口隐藏或切走标签页时自动 0% CPU 休眠。

---

## 何时使用

- 局部按钮提交等待或不确定耗时的异步请求加载状态提示。

---

## 运行效果预览

![Spinner 加载旋转器](../../assets/screenshots/components/spinner.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.spinner`
- **独立源码**：[`examples/components/spinner.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/spinner.py)

```python
from __future__ import annotations

from modernfltk import App, Card, Flex, SecondaryButton, Spacer, Spinner, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Spinner 加载旋转器", width=580, height=240) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Spinner 旋转加载指示器").size(18).weight("bold")
                Spacer()
                toggle_btn = SecondaryButton("暂停 / 恢复旋转").padding((10, 4)).height(28)

            with Card(padding=20, gap=14, justify="center", fill=True):
                with Flex.row(gap=24, align="center", fill=False):
                    sp_main = Spinner(size=24, label="正在拉取远端镜像层...").width(220)
                    Spinner(size=20, label="校验中", color="success").width(120)
                    Spinner(size=18, color="warning").width(40)
                Text("当所在标签页被切走或窗口最小化时自动停表休眠（后台 0% CPU 占用）。").size(12).muted()

    toggle_btn.on_click(lambda _e: sp_main.set_spinning(not sp_main.is_spinning))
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
Spinner(size: int = 22, label: str | None = None, spinning: bool = True, color: ColorInput | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `size` | `int` | `22` | 逻辑像素尺寸、抽屉宽高或字号大小 |
| `label` | `str \| None` | `None` | 显示的标签或按钮文字 |
| `spinning` | `bool` | `True` | 初始是否处于旋转加载动画状态 |
| `color` | `ColorInput \| None` | `None` | 指定语义色彩名或 `#RRGGBB` 颜色 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_spinning` | `.set_spinning(spinning: bool = True)` | `Spinner` | 启动或停止旋转动画 |
| `.set_label` | `.set_label(label: str \| None = None)` | `Spinner` | 动态修改标签文字 |
| `.width` | `.width(width: int)` | `Spinner` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Spinner` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float = 1.0)` | `Spinner` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Spinner` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `Spinner` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Spinner` | 绑定鼠标悬停圆角气泡提示文案 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.is_spinning` | `bool` | 旋转指示器当前是否正在旋转 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

