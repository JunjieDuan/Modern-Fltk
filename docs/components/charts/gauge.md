# Gauge 仪表盘

240° 马蹄形圆弧进度仪表盘，支持配置 `(warn, danger)` 阈值实现绿/黄/红三段自动变色。

---

## 何时使用

- 展示 CPU 利用率、显存水位、温度或健康度百分比。

---

## 运行效果预览

![Gauge 仪表盘](../../assets/screenshots/components/gauge.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.gauge`
- **独立源码**：[`examples/components/gauge.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/gauge.py)

```python
from __future__ import annotations

from modernfltk import App, Flex, Gauge, Grid, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Gauge 仪表盘组件", width=680, height=280) as win:
        with Flex.column(padding=18, gap=10, fill=True):
            Text("Gauge 240° 阈值变色仪表盘").size(18).weight("bold")
            with Grid(columns=3, gap=12, fill=True):
                Gauge(value=42.0, min=0.0, max=100.0, unit="%", label="正常水位 (<70%)", thresholds=(70.0, 88.0))
                Gauge(value=78.5, min=0.0, max=100.0, unit="%", label="预警水位 (70%~88%)", thresholds=(70.0, 88.0))
                Gauge(value=93.2, min=0.0, max=100.0, unit="%", label="危险水位 (>88%)", thresholds=(70.0, 88.0))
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
Gauge(value: float = 0.0, min: float = 0.0, max: float = 100.0, unit: str = '%', label: str = '', thresholds: tuple[float, float] | None = None, color: ColorInput | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `value` | `float` | `0.0` | 当前初始值 |
| `min` | `float` | `0.0` | 允许的最小数值 |
| `max` | `float` | `100.0` | 允许的最大数值 |
| `unit` | `str` | `'%'` | 仪表盘数值单位后缀（如 `'%'`、`'°C'`） |
| `label` | `str` | `''` | 显示的标签或按钮文字 |
| `thresholds` | `tuple[float, float] \| None` | `None` | 仪表盘 `(警告阈值, 危险阈值)` 自动变色二元组 |
| `color` | `ColorInput \| None` | `None` | 指定语义色彩名或 `#RRGGBB` 颜色 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_value` | `.set_value(value: float)` | `Gauge` | 动态更新当前控件数值或选中项 |
| `.label` | `.label(label: str)` | `Gauge` | 链式修改标签文字 |
| `.set_label` | `.set_label(label: str)` | `Gauge` | 动态修改标签文字 |
| `.set_title` | `.set_title(label: str)` | `Gauge` | 动态修改标题文字 |
| `.i18n` | `.i18n(key: str, **params)` | `Gauge` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.color` | `.color(color: ColorInput)` | `Gauge` | 设置前景语义色名（如 `'primary'` / `'danger'`）或 `#RRGGBB` |
| `.width` | `.width(width: int)` | `Gauge` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Gauge` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `Gauge` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Gauge` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `Gauge` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Gauge` | 设置在父级 `Grid` 网格中横向跨越的列数 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `float` | 当前组件核心值 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

