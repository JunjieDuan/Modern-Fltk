# Tabs 标签页

分段胶囊式多视图容器，支持鼠标点击与键盘左右方向键切换。

---

## 何时使用

- 在同一视口内平级切换多个关联功能面板。

---

## 运行效果预览

![Tabs 标签页](../../assets/screenshots/components/tabs.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.tabs`
- **独立源码**：[`examples/components/tabs.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/tabs.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, SecondaryButton, Spacer, Tab, Tabs, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Tabs 标签页组件", width=640, height=320) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Tabs 分段胶囊标签栏").size(16).weight("bold")
                Spacer()
                active_badge = Badge("当前激活: 概览 (#0)", variant="secondary")
                jump_btn = SecondaryButton("跳至安全策略").padding((10, 4)).height(28)

            with Tabs(active=0, fill=True) as tabs:
                with Tab("概览", padding=14, gap=8):
                    with Card(padding=16, gap=6, fill=True):
                        Text("实例基础概览").size(14).weight("bold")
                        Text("支持点击顶部胶囊切换面板，或在聚焦时按键盘左右方向键切换。").size(12).muted()
                with Tab("监控指标", padding=14, gap=8):
                    with Card(padding=16, gap=6, fill=True):
                        Text("实时性能采集").size(14).weight("bold")
                        Text("CPU 平均利用率 24.5%，内存水位健康。").size(12).muted()
                with Tab("安全策略", padding=14, gap=8):
                    with Card(padding=16, gap=6, fill=True):
                        Text("TLS 与访问控制白名单").size(14).weight("bold")
                        Text("所有入站流量均已启用双向 mTLS 认证。").size(12).muted()

    tabs.on_change(lambda ev: active_badge.set_text(f"当前激活: {ev.value} (#{ev.index})"))
    jump_btn.on_click(lambda _e: tabs.set_active(2))
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
```

---

## API 参考

### `Tabs`

!!! tip "支持 `with` 上下文管理器"
    `Tabs` 是容器组件，可使用 `with Tabs(...):` 自动挂载内部声明的所有子组件。

#### 构造函数

```python
Tabs(active: int = 0, fill: bool = True, width: int | None = None, height: int | None = None, full_width: bool = False)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `active` | `int` | `0` | 初始激活标签页的 0 基索引 |
| `fill` | `bool` | `True` | 在父容器中是否自动拉伸填满剩余空间 |
| `width` | `int \| None` | `None` | 显式固定逻辑像素宽度 |
| `height` | `int \| None` | `None` | 显式固定逻辑像素高度 |
| `full_width` | `bool` | `False` | 标签头是否等分铺满整行宽度 |

#### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_active` | `.set_active(index: int)` | `Tabs` | 按 0 基索引切换激活的标签页 |
| `.set_tab_title` | `.set_tab_title(index: int, title: str)` | `Tabs` | 修改指定索引标签页的标题文字 |
| `.full_width` | `.full_width(full_width: bool = True)` | `Tabs` | 设置标签栏按钮是否等宽铺满 |
| `.tab_padding` | `.tab_padding(pad_x: int)` | `Tabs` | 设置单个标签头水平留白 |
| `.tab_height` | `.tab_height(height: int)` | `Tabs` | 设置标签栏高度 |
| `.gap` | `.gap(gap: int)` | `Tabs` | 更新内部子元素之间的间距 |
| `.radius` | `.radius(radius: int)` | `Tabs` | 自定义圆角逻辑像素半径 |
| `.tab_bounds` | `.tab_bounds(index: int)` | `BoundsTuple` | 返回指定标签头按钮的窗口几何矩形 |
| `.width` | `.width(width: int)` | `Tabs` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Tabs` | 设置固定逻辑像素高度，返回自身支持链式调用 |

#### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `Tabs` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

#### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.active` | `int` | 当前激活标签页的 0 基索引 |
| `.active_title` | `str \| None` | 当前激活标签页的标题文本 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

### `Tab`

!!! tip "支持 `with` 上下文管理器"
    `Tab` 是容器组件，可使用 `with Tab(...):` 自动挂载内部声明的所有子组件。

#### 构造函数

```python
Tab(title: str, padding: PaddingValue | None = None, gap: int = 12, align: FlexAlignValue = 'stretch', justify: FlexJustifyValue = 'start')
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `title` | `str` | *必填* | 标题文本 |
| `padding` | `PaddingValue \| None` | `None` | 内边距（支持单值 `int`、`(水平, 垂直)` 或 `(左, 上, 右, 下)`） |
| `gap` | `int` | `12` | 相邻可见子项之间的逻辑像素间距 |
| `align` | `FlexAlignValue` | `'stretch'` | 对齐方式（`'stretch'` / `'start'` / `'center'` / `'end'` 或文本对齐） |
| `justify` | `FlexJustifyValue` | `'start'` | 主轴排布方式（`'start'` / `'center'` / `'end'` / `'space-between'`） |

#### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.title` | `.title(title: str)` | `Tab` | 链式设置标题文字 |
| `.set_title` | `.set_title(title: str)` | `Tab` | 动态修改标题文字 |
| `.i18n` | `.i18n(key: str, **params)` | `Tab` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.padding` | `.padding(value: PaddingValue)` | `Tab` | 更新组件或容器的内边距 |
| `.gap` | `.gap(gap: int)` | `Tab` | 更新内部子元素之间的间距 |

#### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

