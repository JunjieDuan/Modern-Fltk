# Checkbox 复选框

4×4 超采样圆角复选框与矢量对勾控件。

---

## 何时使用

- 独立布尔协议勾选，或多选策略集合开关。

---

## 运行效果预览

![Checkbox 复选框](../../assets/screenshots/components/checkbox.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.checkbox`
- **独立源码**：[`examples/components/checkbox.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/checkbox.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Checkbox, Flex, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Checkbox 复选框组件", width=560, height=270) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Checkbox 复选框").size(18).weight("bold")
                Spacer()
                summary = Badge("已启用 2 项安全策略", variant="default")

            with Card(padding=18, gap=12, fill=True):
                c1 = Checkbox("启用双向 TLS 1.3 传输加密", checked=True)
                c2 = Checkbox("开启敏感接口操作审计日志", checked=True)
                c3 = Checkbox("允许公网匿名调试访问", checked=False)
                Checkbox("只读锁定基线策略（Disabled 禁用态）", checked=True).disabled(True)

    def update_count() -> None:
        enabled = sum(1 for c in (c1, c2, c3) if c.checked)
        summary.set_text(f"已启用 {enabled} 项安全策略")

    for cb in (c1, c2, c3):
        cb.on_change(lambda _e: update_count())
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
Checkbox(label: str = '', checked: bool = False)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `label` | `str` | `''` | 显示的标签或按钮文字 |
| `checked` | `bool` | `False` | 初始布尔勾选状态 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_checked` | `.set_checked(checked: bool)` | `Checkbox` | 动态设置布尔勾选状态 |
| `.toggle` | `.toggle()` | `Checkbox` | 切换开关、折叠面板、侧边栏或命令面板显隐状态 |
| `.label` | `.label(label: str)` | `Checkbox` | 链式修改标签文字 |
| `.set_label` | `.set_label(label: str)` | `Checkbox` | 动态修改标签文字 |
| `.i18n` | `.i18n(key: str, **params)` | `Checkbox` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.disabled` | `.disabled(disabled: bool = True)` | `Checkbox` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.width` | `.width(width: int)` | `Checkbox` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Checkbox` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `Checkbox` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Checkbox` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `Checkbox` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Checkbox` | 设置在父级 `Grid` 网格中横向跨越的列数 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `Checkbox` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.checked` | `bool` | 当前布尔勾选状态 |
| `.is_disabled` | `bool` | 当前是否处于禁用状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

