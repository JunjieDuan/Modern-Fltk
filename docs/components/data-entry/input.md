# Input 单行输入框

支持常规文本、密码掩码、只读等宽模式与回车提交回调的单行输入框。

---

## 何时使用

- 录入账号、名称、搜索关键字或密钥字符串。

---

## 运行效果预览

![Input 单行输入框](../../assets/screenshots/components/input.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.input`
- **独立源码**：[`examples/components/input.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/input.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Input, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Input 单行输入框", width=580, height=330) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Input 单行输入框").size(18).weight("bold")
                Spacer()
                echo = Badge("实时监听中", variant="secondary")

            with Card(padding=16, gap=10, fill=True):
                Text("1. 标准输入（支持 placeholder 与回车 on_submit）：").size(12).muted()
                user_in = Input(value="junjie.duan", placeholder="请输入用户名...")

                Text("2. 密码掩码模式（password=True）：").size(12).muted()
                pwd_in = Input(value="mfltk-2026", password=True, placeholder="请输入访问密码...")

                Text("3. 等宽只读模式（mono=True, readonly=True）：").size(12).muted()
                Input(value="https://api.modernfltk.dev/v1/health", readonly=True, mono=True)

    user_in.on_change(lambda ev: echo.set_text(f"输入中: {ev.value}"))
    user_in.on_submit(lambda ev: echo.variant("success").set_text(f"回车提交: {ev.value}"))
    pwd_in.on_change(lambda ev: echo.set_text(f"密码长度: {len(str(ev.value or ''))} 位"))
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
Input(value: str = '', placeholder: str = '', password: bool = False, readonly: bool = False, mono: bool = False)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `value` | `str` | `''` | 当前初始值 |
| `placeholder` | `str` | `''` | 为空或未选择时的占位提示语 |
| `password` | `bool` | `False` | 是否开启密码圆点掩码输入模式 |
| `readonly` | `bool` | `False` | 是否为只读不可编辑模式 |
| `mono` | `bool` | `False` | 是否启用等宽代码字体渲染 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_value` | `.set_value(value: str)` | `Input` | 动态更新当前控件数值或选中项 |
| `.placeholder` | `.placeholder(placeholder: str)` | `Input` | 链式修改占位提示语 |
| `.set_placeholder` | `.set_placeholder(placeholder: str)` | `Input` | 动态修改占位提示语 |
| `.i18n_placeholder` | `.i18n_placeholder(key: str, **params)` | `Input` | 将输入/选择器的占位提示语绑定至多国语词条键 |
| `.readonly` | `.readonly(readonly: bool = True)` | `Input` | 切换输入框或文本域的只读状态 |
| `.disabled` | `.disabled(disabled: bool = True)` | `Input` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.mono` | `.mono(enabled: bool = True)` | `Input` | 切换等宽代码字体模式 |
| `.radius` | `.radius(radius: int)` | `Input` | 自定义圆角逻辑像素半径 |
| `.invalid` | `.invalid(invalid: bool = True)` | `Input` | 手动开启或解除校验报错红框高亮态 |
| `.width` | `.width(width: int)` | `Input` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Input` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `Input` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Input` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `Input` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Input` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `Input` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `Input` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |
| `.on_submit(callback)` | `Input` | 在单行输入框内按下 `Enter` 回车键时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `str` | 当前组件核心值 |
| `.is_invalid` | `bool` | 当前是否处于表单报错红框高亮状态 |
| `.is_disabled` | `bool` | 当前是否处于禁用状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

