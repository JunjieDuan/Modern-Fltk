# DonutChart 环形占比图

带中心汇总主副文案、百分比图例与极坐标扇区悬停高亮的环形/饼图组件。

---

## 何时使用

- 直观展示资源配额构成或各分类占比分布。

---

## 运行效果预览

![DonutChart 环形占比图](../../assets/screenshots/components/donut_chart.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.donut_chart`
- **独立源码**：[`examples/components/donut_chart.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/donut_chart.py)

```python
from __future__ import annotations

from modernfltk import App, DonutChart, Flex, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="DonutChart 环形占比图", width=560, height=320) as win:
        with Flex.column(padding=18, gap=10, fill=True):
            Text("DonutChart 环形占比图").size(18).weight("bold")
            DonutChart(
                slices=[
                    ("大模型推理", 46.0, "#3B82F6"),
                    ("向量检索库", 28.0, "#10B981"),
                    ("网关鉴权", 16.0, "#F59E0B"),
                    ("冷备归档", 10.0, "#8B5CF6"),
                ],
                title="集群算力分配占比（鼠标悬停扇区自动高亮放大）",
                center_text="100%",
                center_subtext="4 类核心负载",
                thickness_ratio=0.38,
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
DonutChart(slices: Sequence[DonutSliceInput], title: str = '', center_text: str | None = None, center_subtext: str | None = None, thickness_ratio: float = 0.38, show_legend: bool = True)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `slices` | `Sequence[DonutSliceInput]` | *必填* | 环形图扇区序列 `[(名称, 数值, 可选颜色), ...]` |
| `title` | `str` | `''` | 标题文本 |
| `center_text` | `str \| None` | `None` | 环形图中心大字汇总文案 |
| `center_subtext` | `str \| None` | `None` | 环形图中心下方副标题文案 |
| `thickness_ratio` | `float` | `0.38` | 环形厚度比例（`0.0 ~ 1.0`，为 `1.0` 时变为实心饼图） |
| `show_legend` | `bool` | `True` | 是否显示图例说明 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_title` | `.set_title(title: str)` | `DonutChart` | 动态修改标题文字 |
| `.i18n` | `.i18n(key: str, **params)` | `DonutChart` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.set_slices` | `.set_slices(slices: Sequence[DonutSliceInput])` | `DonutChart` | 更新环形图扇区数据序列 |
| `.set_center_text` | `.set_center_text(center_text: str \| None = None, center_subtext: str \| None = None)` | `DonutChart` | 更新环形图中心主副汇总文本 |
| `.width` | `.width(width: int)` | `DonutChart` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `DonutChart` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `DonutChart` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `DonutChart` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `DonutChart` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `DonutChart` | 设置在父级 `Grid` 网格中横向跨越的列数 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

