# ProgressBar 进度条

圆润胶囊轨道线性进度条，支持任意高度定制与实时进度推流。

---

## 何时使用

- 直观显示文件传输、扫描任务或分步处理完成百分比。

---

## 运行效果预览

![ProgressBar 进度条](../../assets/screenshots/components/progress_bar.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.progress_bar`
- **独立源码**：[`examples/components/progress_bar.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/progress_bar.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Button, Card, Flex, PrimaryButton, ProgressBar, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="ProgressBar 进度条组件", width=580, height=270) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("ProgressBar 圆角进度条").size(18).weight("bold")
                Spacer()
                pct_badge = Badge("当前进度: 68%", variant="default")

            with Card(padding=18, gap=12, fill=True):
                Text("主分片上传进度（height=12）：").size(12).muted()
                bar = ProgressBar(value=68.0, max=100.0).height(12)

                Text("紧凑顶部细进度条（height=6）：").size(12).muted()
                thin = ProgressBar(value=68.0, max=100.0).height(6)

                with Flex.row(gap=8, fill=False):
                    PrimaryButton("+15% 推进").on_click(
                        lambda _e: (
                            bar.set_value(min(100.0, bar.value + 15.0)),
                            thin.set_value(bar.value),
                            pct_badge.set_text(f"当前进度: {int(bar.value)}%"),
                        )
                    )
                    Button("重置归零", variant="outline").on_click(
                        lambda _e: (bar.set_value(0.0), thin.set_value(0.0), pct_badge.set_text("当前进度: 0%"))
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
ProgressBar(value: float = 0.0, max: float = 100.0)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `value` | `float` | `0.0` | 当前初始值 |
| `max` | `float` | `100.0` | 允许的最大数值 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_value` | `.set_value(value: float)` | `ProgressBar` | 动态更新当前控件数值或选中项 |
| `.max` | `.max(max: float)` | `ProgressBar` | 修改进度条最大值上限 |
| `.radius` | `.radius(radius: int)` | `ProgressBar` | 自定义圆角逻辑像素半径 |
| `.width` | `.width(width: int)` | `ProgressBar` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `ProgressBar` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `ProgressBar` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `ProgressBar` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `ProgressBar` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `ProgressBar` | 设置在父级 `Grid` 网格中横向跨越的列数 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `float` | 当前组件核心值 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

