# Skeleton 骨架屏

模拟头像、标题与卡片段落结构的明暗呼吸占位块，同样具备不可见自动休眠机制。

---

## 何时使用

- 页面或抽屉首屏数据尚未返回前提供平滑无跳动的布局占位。

---

## 运行效果预览

![Skeleton 骨架屏](../../assets/screenshots/components/skeleton.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.skeleton`
- **独立源码**：[`examples/components/skeleton.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/skeleton.py)

```python
from __future__ import annotations

from modernfltk import App, Card, Flex, SecondaryButton, Skeleton, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Skeleton 骨架屏组件", width=580, height=270) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Skeleton 呼吸加载骨架屏").size(18).weight("bold")
                Spacer()
                anim_btn = SecondaryButton("切换呼吸动画").padding((10, 4)).height(28)

            with Card(padding=18, gap=12, fill=True):
                with Flex.row(align="center", gap=12, fill=False):
                    s_avatar = Skeleton(width=44, height=44, radius=22)
                    with Flex.column(gap=8, fill=False).flex(1.0):
                        Skeleton(width=180, height=16, radius=6)
                        Skeleton(width=280, height=14, radius=6)
                Skeleton(height=16, radius=6)
                Skeleton(height=48, radius=8)

    anim_btn.on_click(lambda _e: s_avatar.set_animated(not s_avatar.is_animated))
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
Skeleton(width: int | None = None, height: int = 20, radius: int = 6, animated: bool = True)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `width` | `int \| None` | `None` | 显式固定逻辑像素宽度 |
| `height` | `int` | `20` | 显式固定逻辑像素高度 |
| `radius` | `int` | `6` | 圆角逻辑像素半径 |
| `animated` | `bool` | `True` | 是否启用骨架屏明暗呼吸动画 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_animated` | `.set_animated(animated: bool = True)` | `Skeleton` | 开启或暂停骨架屏呼吸动画 |
| `.width` | `.width(width: int)` | `Skeleton` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Skeleton` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float = 1.0)` | `Skeleton` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Skeleton` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `Skeleton` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.is_animated` | `bool` | 骨架屏当前是否开启呼吸动画 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

