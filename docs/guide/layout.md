# 声明式布局指南

`ModernFltk` 采用两遍测量与排布引擎（Measure + Layout），让开发者无需计算任何绝对坐标即可拼装自适应缩放的复杂桌面界面。

![Flex 弹性布局预览](../assets/screenshots/components/flex.png)

---

## 1. 布局容器选型对照

| 容器组件 | 适用场景 | 核心配置能力 |
| :--- | :--- | :--- |
| [`Flex`](../components/layout/flex.md) | 绝大多数水平工具栏与垂直表单流 | `Flex.row` / `Flex.column`、`padding`、`gap`、`align`、`justify`、子项 `.flex(weight)` |
| [`Grid`](../components/layout/grid.md) | KPI 卡片矩阵、双列对齐设置表单 | `columns`、`column_weights` 不等宽列权重、子项 `.col_span(n)` 跨列 |
| [`Card`](../components/layout/card.md) | 具备视觉边界与圆角底色的业务分组块 | 自带圆角背景与边框，内部具备完整 `Flex` 排布参数 |
| [`SplitPane`](../components/layout/split-pane.md) | IDE 左树右码、上下编辑器与终端分栏 | 支持鼠标拖拽、双击把手恢复初始比例与 `collapsible=True` 吸附折叠 |
| [`Scroll`](../components/layout/scroll.md) | 超长设置页、卡片瀑布流 | 垂直/水平滚动视口、无箭头胶囊滚动条、`scroll_to_top()` / `scroll_to_bottom()` |

---

## 2. 单行交互控件自然高度保护

在 `Flex.row(align="stretch")` 行布局中，`Button`、`Input`、`Select`、`ComboBox`、`MultiSelect`、`DatePicker`、`TimePicker`、`FilePicker`、`Pagination` 等单行控件**默认锁定自然 `36px` 高度并在行内自动垂直居中**，不会被同行高卡片强行拉成畸形高方块；仅当显式调用 `.height(px)` 时才按指定高度拉伸。

---

## 3. 两端对齐与弹性填充黄金范式

```python
from modernfltk import Flex, Input, PrimaryButton, SecondaryButton, Spacer, Text

# 范式 A：左标题 + 右操作按钮组（中间用 Spacer() 弹簧推开）
with Flex.row(align="center", gap=8, fill=False):
    Text("节点列表").size(18).weight("bold")
    Spacer()
    SecondaryButton("导出")
    PrimaryButton("新增节点", icon="plus")

# 范式 B：搜索框自适应占满剩余水平宽度
with Flex.row(align="center", gap=8, fill=False):
    Input(placeholder="输入主机名过滤...").flex(1.0)
    PrimaryButton("查询", icon="search")
```

---

## 4. 动态局部显隐与容器清空重绘

- **隐藏自动收拢**：调用 `widget.visible(False)` 会立即将其宽高与 `gap` 归零并重排整棵窗口布局树。
- **动态重建子项**：对 `Flex`、`Card`、`Grid`、`Scroll` 调用 `.clear()` 后重新进入 `with container:` 即可安全替换动态列表内容。
