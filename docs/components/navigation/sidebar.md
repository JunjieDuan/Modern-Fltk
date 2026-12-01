# Sidebar 侧边导航栏

支持在完整展开态（220px）与紧凑图标轨态（56px Icon Rail）之间切换的应用级主导航。

---

## 何时使用

- 包含多个一级功能模块与消息计数徽章的桌面工作台左导航骨架。

---

## 运行效果预览

![Sidebar 侧边导航栏](../../assets/screenshots/components/sidebar.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.sidebar`
- **独立源码**：[`examples/components/sidebar.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/sidebar.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, SecondaryButton, Sidebar, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Sidebar 侧边导航栏", width=680, height=360) as win:
        with Flex.row(padding=0, gap=0, fill=True):
            nav = (
                Sidebar(width=204, collapsed_width=56, collapsible=True)
                .section("工作台")
                .item("overview", "集群概览", icon="home")
                .item("nodes", "计算节点", icon="server", badge="12")
                .item("alerts", "实时告警", icon="bell", badge="3")
                .section("治理")
                .item("settings", "系统设置", icon="settings")
                .footer_item("toggle_rail", "折叠为图标轨", icon="panel-left")
            )

            with Flex.column(padding=20, gap=12, fill=True).flex(1.0):
                with Flex.row(align="center", gap=8, fill=False):
                    active_txt = Text("当前导航页：集群概览").size(16).weight("bold")
                    Spacer()
                    rail_btn = SecondaryButton("切换展开 / 56px 图标轨").padding((10, 4)).height(28)

                with Card(padding=16, gap=8, fill=True):
                    Badge("展开态 204px <-> 折叠态 56px", variant="secondary")
                    Text("折叠为紧凑图标轨后，文字胶囊徽章会自动变为右上角状态圆点，鼠标悬停自动显示圆角 Tooltip。").size(12).muted()

    nav.on_change(
        lambda ev: nav.toggle()
        if ev.value == "toggle_rail"
        else active_txt.set_text(f"当前导航页：{ev.value}")
    )
    rail_btn.on_click(lambda _e: nav.toggle())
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
Sidebar(width: int = 220, collapsed_width: int = 56, collapsed: bool = False, collapsible: bool = True, animate: bool = False)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `width` | `int` | `220` | 显式固定逻辑像素宽度 |
| `collapsed_width` | `int` | `56` | 折叠为紧凑图标轨时的像素宽度 |
| `collapsed` | `bool` | `False` | 初始是否处于折叠状态 |
| `collapsible` | `bool` | `True` | 是否允许折叠收起 |
| `animate` | `bool` | `False` | 切换展开/折叠时是否启用平滑过渡动画 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.section` | `.section(title: str, i18n_key: str \| None = None)` | `Sidebar` | 添加侧边栏分组标题 |
| `.item` | `.item(key: str, label: str, icon: str \| None = None, badge: str \| None = None, disabled: bool = False, i18n_key: str \| None = None)` | `Sidebar` | 添加侧边栏导航项（支持图标、徽章与国际化键） |
| `.footer_item` | `.footer_item(key: str, label: str, icon: str \| None = None, badge: str \| None = None, disabled: bool = False, i18n_key: str \| None = None)` | `Sidebar` | 在侧边栏底部固定槽位添加操作项 |
| `.set_item_label` | `.set_item_label(key: str, label: str)` | `Sidebar` | 动态更新指定菜单项或侧栏项的文本 |
| `.set_section_title` | `.set_section_title(index: int, title: str)` | `Sidebar` | 按索引更新侧边栏分组标题 |
| `.set_badge` | `.set_badge(key: str, badge: str \| None = None)` | `Sidebar` | 动态设置或清除导航项右侧徽章 |
| `.select` | `.select(key: str)` | `Sidebar` | 按标识、路径或索引选中指定项 |
| `.set_value` | `.set_value(key: str)` | `Sidebar` | 动态更新当前控件数值或选中项 |
| `.toggle` | `.toggle()` | `Sidebar` | 切换开关、折叠面板、侧边栏或命令面板显隐状态 |
| `.set_collapsed` | `.set_collapsed(collapsed: bool)` | `Sidebar` | 显式折叠或展开侧边栏 |
| `.animate` | `.animate(enabled: bool = True)` | `Sidebar` | 开启或关闭侧边栏过渡动画 |
| `.clear` | `.clear()` | `Sidebar` | 清空全部子元素、列表项、标签或通知 |
| `.width` | `.width(width: int)` | `Sidebar` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Sidebar` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float = 1.0)` | `Sidebar` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Sidebar` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `Sidebar` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.disabled` | `.disabled(disabled: bool = True)` | `Sidebar` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.tooltip` | `.tooltip(text: str)` | `Sidebar` | 绑定鼠标悬停圆角气泡提示文案 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `Sidebar` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `Sidebar` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |
| `.on_toggle(callback)` | `Sidebar` | 侧边栏折叠状态切换时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `str \| None` | 当前组件核心值 |
| `.is_collapsed` | `bool` | 分栏或侧边栏当前是否处于折叠状态 |
| `.item_count` | `int` | 当前包含的菜单或导航条目总数 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

