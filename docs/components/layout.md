# 02. 布局与分栏容器

本专题讲解 `ModernFltk` 的声明式容器组件：`Flex`、`Card`、`Grid`、`Scroll`、`SplitPane`、`Separator`、`Spacer` 与 `Spacing`。

![声明式布局容器运行截图](../assets/screenshots/02_layout_containers.png)

- **交互示例运行**：`python -m examples.components.layout_containers`
- **完整源码**：[`examples/components/layout_containers.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/layout_containers.py)

---

## `Flex` — 一维行/列弹性容器

通过静态工厂方法 `Flex.row(...)` 或 `Flex.column(...)` 创建。

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `padding` | `int \| tuple[int, int] \| tuple[int, int, int, int] \| None` | `None` | 容器内边距（支持单值、`(水平, 垂直)` 或 `(左, 上, 右, 下)`） |
| `gap` | `int` | `0` | 可见子项之间的间距像素 |
| `align` | `"stretch" \| "start" \| "center" \| "end"` | `"stretch"` | 交叉轴对齐方式 |
| `justify` | `"start" \| "center" \| "end" \| "space-between"` | `"start"` | 主轴对齐方式 |
| `fill` | `bool` | `True` | 在父容器中是否自动占据剩余空间（工具栏行建议设为 `False`） |
| `width` / `height` | `int \| None` | `None` | 显式固定宽高 |
| `card` | `bool` | `False` | 若为 `True`，直接以圆角卡片背景渲染该 `Flex` 容器 |

**常用链式方法**：`.flex(weight)`、`.col_span(n)`、`.visible(bool)`、`.clear()`。

---

## `Card` — 圆角表面卡片容器

默认带 `8px` 超采样圆角、`card` 语义背景色与 `border` 细描边，内部内置 `Flex` 布局能力：

```python
with Card(padding=16, gap=10, direction="column", fill=False) as card:
    card.radius(10)  # 可按需覆盖圆角大小
    Text("服务节点概览").size(15).weight("bold")
    Text("运行健康 · 零丢包").size(12).muted()
```

---

## `Grid` — 二维多列网格容器

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `columns` | `int` | `2` | 总列数 |
| `gap` | `int` | `12` | 默认行列统一间距 |
| `row_gap` / `col_gap` | `int \| None` | `None` | 单独覆盖行间距或列间距 |
| `column_weights` | `Sequence[float] \| None` | `None` | 各列不等宽权重数组（如 `[1.0, 1.0, 2.0]`） |
| `fill` | `bool` | `False` | 是否纵向填满父容器剩余高度 |

子控件调用 `.col_span(n)` 即可横向跨越 `n` 列！

---

## `SplitPane` — 可拖拽与可折叠分栏工作台

用于包裹**恰好两个**子容器（水平左右分栏或垂直上下分栏），中间自动绘制带胶囊抓手的分隔条。

| 参数 / 方法 | 说明 |
| :--- | :--- |
| `direction` | `"horizontal"`（左右分栏，默认）或 `"vertical"`（上下分栏） |
| `ratio` | 初始分栏比例 `0.05..=0.95`（默认 `0.35`）；**双击分隔条把手自动复位至此初始比例！** |
| `min_pane_size` | 两侧面板最小保留像素（默认 `80`） |
| `collapsible=True` | 开启边缘吸附折叠：将把手拖过最小阈值时自动吸附收起，再次拖拽或双击自动展开 |
| `.collapse(side)` / `.expand()` / `.reset()` | 编程式折叠指定侧（`"first"` / `"second"`）、展开或复位初始比例 |
| `.is_collapsed` / `.ratio` | 查询当前是否处于折叠状态及当前精确比例 |
| `.on_change(cb)` | 用户拖拽分栏或折叠状态变更时触发 |

---

## `Scroll` — 锚点滚动视口容器

当子内容超出窗口高度或宽度时提供平滑滚动与现代无端帽胶囊细滚动条：

- `Scroll(direction="vertical" | "horizontal" | "both", padding=..., gap=12, fill=True)`
- 方法：`.scroll_to(x, y)`、`.scroll_to_top()`、`.scroll_to_bottom()`、`.clear()`。

---

## `Separator`、`Spacer` 与 `Spacing`

- `Separator()` / `Separator.horizontal()` / `Separator.vertical()`：绘制 1px 主题边框分割线。
- `Spacer()`：不带参数时作为弹性弹簧撑开两端；传入 `Spacer(size=12)` 时作为固定像素空白块。
- `Spacing`：`XS=4`, `SM=8`, `MD=12`, `LG=16`, `XL=20`, `XXL=24`, `XXXL=32`, `Spacing.scale(n)`。
