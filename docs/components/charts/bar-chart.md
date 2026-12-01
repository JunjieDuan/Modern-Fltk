# BarChart 柱状条形图

支持纵向分类对比（`vertical`）与横向 Top-N 排行榜（`horizontal`）的圆角柱状图。

---

## 何时使用

- 对比不同分类、季度或区域之间的离散数值大小。

---

## 运行效果预览

![BarChart 柱状条形图](../../assets/screenshots/components/bar_chart.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.bar_chart`
- **独立源码**：[`examples/components/bar_chart.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/bar_chart.py)

```python
from __future__ import annotations

from modernfltk import App, BarChart, Flex, Grid, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="BarChart 柱状与条形图", width=720, height=340) as win:
        with Flex.column(padding=18, gap=10, fill=True):
            Text("BarChart 纵向柱状图 & 横向排行榜").size(18).weight("bold")
            with Grid(columns=2, gap=14, fill=True):
                BarChart(
                    categories=["Q1", "Q2", "Q3", "Q4"],
                    values=[420.0, 580.0, 690.0, 840.0],
                    title="季度交付吞吐量 (vertical)",
                    orientation="vertical",
                    color="#3B82F6",
                )
                BarChart(
                    categories=["上海", "北京", "东京", "法兰克福"],
                    values=[96.0, 91.0, 82.0, 74.0],
                    title="节点健康度评分 (horizontal)",
                    orientation="horizontal",
                    color="#10B981",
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
BarChart(categories: Sequence[str], values: Sequence[float], title: str = '', orientation: BarOrientationValue = 'vertical', color: ColorInput | None = None, show_values: bool = True, y_max: float | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `categories` | `Sequence[str]` | *必填* | 柱状图分类名称序列 |
| `values` | `Sequence[float]` | *必填* | 多选选中值列表或数值序列 |
| `title` | `str` | `''` | 标题文本 |
| `orientation` | `BarOrientationValue` | `'vertical'` | 朝向（`'horizontal'` 水平 | `'vertical'` 垂直） |
| `color` | `ColorInput \| None` | `None` | 指定语义色彩名或 `#RRGGBB` 颜色 |
| `show_values` | `bool` | `True` | 是否在柱体末端标注具体数值 |
| `y_max` | `float \| None` | `None` | 显式固定 Y 轴最大值（`None` 时自动缩放） |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_title` | `.set_title(title: str)` | `BarChart` | 动态修改标题文字 |
| `.i18n` | `.i18n(key: str, **params)` | `BarChart` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.set_data` | `.set_data(categories: Sequence[str], values: Sequence[float])` | `BarChart` | 整体更新图表横轴分类与数值数据 |
| `.width` | `.width(width: int)` | `BarChart` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `BarChart` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `BarChart` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `BarChart` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `BarChart` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `BarChart` | 设置在父级 `Grid` 网格中横向跨越的列数 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

