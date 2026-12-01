# Switch 开关

全圆角胶囊轨道拨动开关，提供即时生效的状态切换语义。

---

## 何时使用

- 系统偏好设置面板中的功能启停开关。

---

## 运行效果预览

![Switch 开关](../../assets/screenshots/components/switch.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.switch`
- **独立源码**：[`examples/components/switch.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/switch.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Separator, Spacer, Switch, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Switch 开关组件", width=560, height=280) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Switch 胶囊拨动开关").size(18).weight("bold")
                Spacer()
                state_badge = Badge("自动守护: 开启", variant="success")

            with Card(padding=18, gap=12, fill=True):
                s1 = Switch("进程异常退出后自动守护拉起", checked=True)
                Separator()
                s2 = Switch("空闲时段自动执行增量快照压缩", checked=False)
                Separator()
                Switch("内核级内存安全隔离（强制开启，不可关闭）", checked=True).disabled(True)

    s1.on_change(
        lambda ev: state_badge.variant("success" if ev.checked else "secondary").set_text(
            f"自动守护: {'开启' if ev.checked else '关闭'}"
        )
    )
    s2.on_change(lambda ev: state_badge.set_text(f"增量压缩: {'开启' if ev.checked else '关闭'}"))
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
Switch(label: str = '', checked: bool = False)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `label` | `str` | `''` | 显示的标签或按钮文字 |
| `checked` | `bool` | `False` | 初始布尔勾选状态 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_checked` | `.set_checked(checked: bool)` | `Switch` | 动态设置布尔勾选状态 |
| `.toggle` | `.toggle()` | `Switch` | 切换开关、折叠面板、侧边栏或命令面板显隐状态 |
| `.label` | `.label(label: str)` | `Switch` | 链式修改标签文字 |
| `.set_label` | `.set_label(label: str)` | `Switch` | 动态修改标签文字 |
| `.i18n` | `.i18n(key: str, **params)` | `Switch` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.radius` | `.radius(radius: int)` | `Switch` | 自定义圆角逻辑像素半径 |
| `.disabled` | `.disabled(disabled: bool = True)` | `Switch` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.width` | `.width(width: int)` | `Switch` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Switch` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `Switch` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Switch` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `Switch` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Switch` | 设置在父级 `Grid` 网格中横向跨越的列数 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `Switch` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.checked` | `bool` | 当前布尔勾选状态 |
| `.is_disabled` | `bool` | 当前是否处于禁用状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

