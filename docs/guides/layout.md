# 声明式布局引擎详解

`ModernFltk` 彻底禁止普通业务代码手写 `(x, y, w, h)` 像素绝对坐标，而是通过 Rust 侧统一的 `ContainerNode` 两遍测量与排布协议（Measure + Layout），实现类似现代 Web Flexbox / Grid 但零浏览器开销的桌面响应式布局。

![声明式布局容器运行截图](../assets/screenshots/02_layout_containers.png)

> 完整交互示例源码：[`examples/components/layout_containers.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/layout_containers.py)

---

## 1. `Flex.row` 与 `Flex.column` 线性布局

### 核心参数

- `padding`: 支持单整数 `16`、二元组 `(水平, 垂直)` 如 `(16, 10)`，或四元组 `(左, 上, 右, 下)`。
- `gap`: 相邻可见子控件之间的间距像素（隐藏子控件 `.visible(False)` 不占任何 `gap`！）。
- `align`: 交叉轴对齐方式：`"stretch"`（默认）、`"start"`、`"center"`、`"end"`。
- `justify`: 主轴排布方式：`"start"`（默认）、`"center"`、`"end"`、`"space-between"`。
- `fill`: 是否填满父容器分配的空间（顶层布局默认 `True`；工具栏行通常设为 `fill=False` 以保持紧凑高度）。

### 单行控件自然高度保护（防拉扁/拉高机制）

在传统 FLTK `Flex` 中，若把 `Button` 或 `Input` 放进一个高 `120px` 的 `Flex.row(align="stretch")` 中，按钮会被难看地纵向拉高成 `120px` 大方块。

`ModernFltk` 在布局引擎内置了 `stretch_in_row` 智能保护：**单行交互控件（`Button`、`Input`、`Select`、`ComboBox`、`MultiSelect`、`DatePicker`、`TimePicker`、`FilePicker`、`Pagination`）在 `Flex.row` 中默认保持其自然黄金高度（`36px`）并自动垂直居中**；只有当你显式调用 `.height(80)` 时才会按指定高度渲染。

### 使用 `.flex(weight)` 与 `Spacer()` 分配弹性空间

```python
from modernfltk import Flex, Input, PrimaryButton, SecondaryButton, Spacer, Text

# 场景 1：标题栏左右两端推开对齐
with Flex.row(align="center", gap=8, fill=False):
    Text("服务实例列表").size(18).weight("bold")
    Spacer()  # 自动吃掉中间所有剩余水平宽度
    SecondaryButton("刷新")
    PrimaryButton("新建实例", icon="plus")

# 场景 2：搜索框占满剩余宽度，左右控件保持固有宽度
with Flex.row(gap=8, align="center", fill=False):
    Input(placeholder="输入关键字搜索...").flex(1.0)
    PrimaryButton("搜索", icon="search")
```

---

## 2. `Grid` 二维多列网格与跨列排布

当需要仪表盘 KPI 卡片矩阵或双列表单时，使用 `Grid`：

```python
from modernfltk import Card, Grid, StatCard, Text

# 3 列网格，列宽比例为 1 : 1 : 2
with Grid(columns=3, gap=12, column_weights=[1.0, 1.0, 2.0], fill=False):
    StatCard("CPU", "32%").height(110)
    StatCard("内存", "12.4 GB").height(110)
    StatCard("网络吞吐（双倍宽列）", "1.4 Gbps").height(110)

    # 使用 .col_span(3) 让底部卡片横跨全部 3 列
    with Card(padding=14).col_span(3):
        Text("横跨整行的汇总说明面板")
```

---

## 3. 动态隐藏重排（`.visible()`）与容器清空重建（`.clear()`）

### 条件显隐：`.visible(bool)`

切换任意控件或子容器的 `.visible(False)` 时，布局引擎会立即将其尺寸与间距归零，并向上级联重排整棵窗口布局树：

```python
error_banner.visible(has_error)  # False 时下方内容自动平滑上移填补空白
```

### 动态列表重建：容器 `.clear()`

对于需要根据后端返回数组动态增删子卡片的容器（`Flex`、`Card`、`Grid`、`Scroll`），先调用 `container.clear()` 清空旧子节点，再重新进入 `with container:` 挂载新控件即可：

```python
def render_items(names: list[str]) -> None:
    list_box.clear()
    with list_box:
        for name in names:
            Text(f"• {name}").size(13)
```

---

## 4. 经典桌面三栏工作台骨架模板

```python
with Window("IDE Workbench", width=1180, height=740, frameless=True) as win:
    with TitleBar(height=40):
        Text("My Workbench").weight("bold")
        Spacer()

    with Flex.column(padding=0, gap=0, fill=True):
        with Flex.row(padding=0, gap=0, fill=True).flex(1.0):
            sidebar = Sidebar(width=210, collapsed_width=56).item("home", "概览", icon="home")
            with SplitPane(direction="horizontal", ratio=0.68, collapsible=True, fill=True):
                main_editor = CodeBlock(language="python").flex(1.0)
                right_inspector = Scroll(padding=14, gap=10, fill=True)

        StatusBar(text="Ready", right_text="UTF-8")
```
