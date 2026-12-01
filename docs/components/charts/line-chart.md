# LineChart 折线面积图

支持多序列渐变面积填充、自适应刻度、图例、鼠标悬停十字准星浮窗与实时推点的时序图表。

---

## 何时使用

- 展示 CPU/网络吞吐等多维时序曲线随时间的变化趋势。

---

## 运行效果预览

![LineChart 折线面积图](../../assets/screenshots/components/line_chart.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.line_chart`
- **独立源码**：[`examples/components/line_chart.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/line_chart.py)

```python
from __future__ import annotations

import math

from modernfltk import App, Flex, LineChart, PrimaryButton, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    tick = 8
    with Window(title="LineChart 折线面积图", width=700, height=380) as win:
        with Flex.column(padding=18, gap=10, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("LineChart 多序列面积折线图").size(18).weight("bold")
                Spacer()
                push_btn = PrimaryButton("+ 推入新采样点", icon="refresh").padding((10, 4)).height(28)

            chart = LineChart(
                labels=["10:01", "10:02", "10:03", "10:04", "10:05", "10:06", "10:07", "10:08"],
                series=[
                    ("入站流量 (Gbps)", [32.0, 36.5, 34.2, 41.0, 45.8, 43.2, 49.5, 52.1], "#3B82F6"),
                    ("出站回包 (Gbps)", [24.0, 27.1, 26.8, 30.5, 33.4, 32.0, 36.8, 39.4], "#10B981"),
                ],
                title="核心网关实时吞吐（鼠标悬停可查看垂直十字准星数值卡片）",
                area=True,
            ).flex(1.0)

    def add_point() -> None:
        nonlocal tick
        tick += 1
        chart.push_point(
            f"10:{tick:02d}",
            [round(45 + 9 * math.sin(tick * 0.7), 1), round(33 + 6 * math.cos(tick * 0.6), 1)],
            max_points=10,
        )

    push_btn.on_click(lambda _e: add_point())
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
LineChart(labels: Sequence[str] | None = None, series: Sequence[LineSeriesInput] | None = None, title: str = '', y_min: float | None = None, y_max: float | None = None, area: bool = True, show_points: bool = True, show_legend: bool = True)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `labels` | `Sequence[str] \| None` | `None` | X 轴刻度标签序列 |
| `series` | `Sequence[LineSeriesInput] \| None` | `None` | 折线图多序列数据 `[(名称, 数值序列, 可选颜色), ...]` |
| `title` | `str` | `''` | 标题文本 |
| `y_min` | `float \| None` | `None` | 显式固定 Y 轴最小值（`None` 时自动缩放） |
| `y_max` | `float \| None` | `None` | 显式固定 Y 轴最大值（`None` 时自动缩放） |
| `area` | `bool` | `True` | 折线下方是否绘制半透明面积填充 |
| `show_points` | `bool` | `True` | 是否在折线拐点绘制圆点标记 |
| `show_legend` | `bool` | `True` | 是否显示图例说明 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.add_series` | `.add_series(name: str, values: Sequence[float], color: ColorInput \| None = None)` | `LineChart` | 向折线图新增一条数据序列 |
| `.set_title` | `.set_title(title: str)` | `LineChart` | 动态修改标题文字 |
| `.i18n` | `.i18n(key: str, **params)` | `LineChart` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.set_data` | `.set_data(labels: Sequence[str], series: Sequence[LineSeriesInput])` | `LineChart` | 整体更新图表横轴分类与数值数据 |
| `.push_point` | `.push_point(label: str, values: float \| Sequence[float], max_points: int = 60)` | `LineChart` | 向折线图流式追加一个新时刻采样点 |
| `.width` | `.width(width: int)` | `LineChart` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `LineChart` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `LineChart` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `LineChart` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `LineChart` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `LineChart` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `LineChart` | 为当前组件绑定右键上下文弹出菜单 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

