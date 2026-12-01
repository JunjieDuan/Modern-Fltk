# Sparkline 迷你趋势图

无坐标轴紧凑折线面积图或柱状趋势图，支持 `.push()` 滑动窗口实时推流。

---

## 何时使用

- 嵌入小卡片或侧栏底部展示近期指标波动形态。

---

## 运行效果预览

![Sparkline 迷你趋势图](../../assets/screenshots/components/sparkline.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.sparkline`
- **独立源码**：[`examples/components/sparkline.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/sparkline.py)

```python
from __future__ import annotations

from modernfltk import App, Card, Flex, Grid, Sparkline, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Sparkline 迷你趋势图", width=640, height=240) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("Sparkline 紧凑迷你趋势图").size(18).weight("bold")
            with Grid(columns=2, gap=14, fill=True):
                with Card(padding=14, gap=8):
                    Text("1. 折线面积模式 (variant='line')").size(13).weight("bold")
                    Sparkline(
                        values=[14, 18, 16, 24, 22, 30, 28, 35, 39],
                        variant="line",
                        color="#3B82F6",
                    ).flex(1.0)

                with Card(padding=14, gap=8):
                    Text("2. 紧凑柱状模式 (variant='bar')").size(13).weight("bold")
                    Sparkline(
                        values=[12, 19, 15, 25, 29, 21, 32, 28, 36, 33],
                        variant="bar",
                        color="#8B5CF6",
                    ).flex(1.0)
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
Sparkline(values: Sequence[float] | None = None, variant: SparklineVariantValue = 'line', color: ColorInput | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `values` | `Sequence[float] \| None` | `None` | 多选选中值列表或数值序列 |
| `variant` | `SparklineVariantValue` | `'line'` | 语义视觉变体风格 |
| `color` | `ColorInput \| None` | `None` | 指定语义色彩名或 `#RRGGBB` 颜色 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_values` | `.set_values(values: Sequence[float])` | `Sparkline` | 动态批量更新多选值或趋势图序列 |
| `.push` | `.push(value: float, max_points: int = 32)` | `Sparkline` | 向迷你趋势图末尾推入新数据点并按窗口上限淘汰旧点 |
| `.variant` | `.variant(variant: SparklineVariantValue)` | `Sparkline` | 动态切换语义视觉变体 |
| `.color` | `.color(color: ColorInput)` | `Sparkline` | 设置前景语义色名（如 `'primary'` / `'danger'`）或 `#RRGGBB` |
| `.width` | `.width(width: int)` | `Sparkline` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Sparkline` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `Sparkline` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Sparkline` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `Sparkline` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Sparkline` | 设置在父级 `Grid` 网格中横向跨越的列数 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.values` | `list[float]` | 当前多选选中项列表或序列数值列表 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

