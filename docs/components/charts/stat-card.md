# StatCard 统计指标卡

集标题、着色图标徽章、大号核心数值、语义涨跌胶囊与内嵌迷你趋势线于一体的 KPI 卡片。

---

## 何时使用

- 监控大屏顶部核心业务指标概览行。

---

## 运行效果预览

![StatCard 统计指标卡](../../assets/screenshots/components/stat_card.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.stat_card`
- **独立源码**：[`examples/components/stat_card.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/stat_card.py)

```python
from __future__ import annotations

from modernfltk import App, Flex, Grid, StatCard, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="StatCard 统计指标卡", width=740, height=240) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("StatCard 核心 KPI 指标卡片").size(18).weight("bold")
            with Grid(columns=3, gap=12, fill=True):
                StatCard(
                    title="实时网关吞吐",
                    value="28,450",
                    delta="+14.2% 环比",
                    trend="up",
                    subtitle="双活集群健康",
                    icon="zap",
                    sparkline=[18, 21, 19, 23, 25, 27, 28.4],
                )
                StatCard(
                    title="P99 响应延迟",
                    value="1.82 ms",
                    delta="-0.34 ms",
                    trend="up",
                    subtitle="零拷贝通道已开启",
                    icon="activity",
                    sparkline=[2.6, 2.4, 2.2, 2.0, 1.9, 1.85, 1.82],
                )
                StatCard(
                    title="错误重试队列",
                    value="23",
                    delta="+5 峰值波动",
                    trend="down",
                    subtitle="正在自动重放",
                    icon="warning",
                    sparkline=[8, 9, 12, 11, 16, 19, 23],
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
StatCard(title: str, value: str, delta: str = '', trend: MetricTrendValue = 'neutral', subtitle: str = '', icon: str | None = None, sparkline: Sequence[float] | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `title` | `str` | *必填* | 标题文本 |
| `value` | `str` | *必填* | 当前初始值 |
| `delta` | `str` | `''` | 涨跌变化幅度文本（如 `'+14.2%'`） |
| `trend` | `MetricTrendValue` | `'neutral'` | 涨跌趋势方向（`'up'` 绿涨 | `'down'` 红跌 | `'neutral'` 中性） |
| `subtitle` | `str` | `''` | 副标题说明文字 |
| `icon` | `str \| None` | `None` | 内置矢量图标名（如 `'check'`、`'search'`）或内联 `'<svg>'` |
| `sparkline` | `Sequence[float] \| None` | `None` | 卡片底部迷你趋势线数据序列 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_title` | `.set_title(title: str)` | `StatCard` | 动态修改标题文字 |
| `.i18n` | `.i18n(title_key: str, subtitle_key: str \| None = None, **params)` | `StatCard` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.set_value` | `.set_value(value: str)` | `StatCard` | 动态更新当前控件数值或选中项 |
| `.set_delta` | `.set_delta(delta: str, trend: MetricTrendValue \| None = None)` | `StatCard` | 更新指标卡涨跌文本与趋势方向 |
| `.set_subtitle` | `.set_subtitle(subtitle: str)` | `StatCard` | 动态修改副标题说明文字 |
| `.set_sparkline` | `.set_sparkline(values: Sequence[float])` | `StatCard` | 替换指标卡底部迷你趋势线序列 |
| `.push_sparkline` | `.push_sparkline(value: float, max_points: int = 24)` | `StatCard` | 向指标卡底部趋势线流式推入新数值点 |
| `.width` | `.width(width: int)` | `StatCard` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `StatCard` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `StatCard` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `StatCard` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `StatCard` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `StatCard` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `StatCard` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_click(callback)` | `StatCard` | 鼠标左键点击时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `str` | 当前组件核心值 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

