# Button 按钮

触发即时命令或业务操作的核心交互组件，内置 5 种语义变体、前置矢量图标与 4×4 超采样圆角绘制。

---

## 何时使用

- 区分页面唯一主动作（`PrimaryButton`）与次级辅助动作（`SecondaryButton` / `outline` / `ghost`）。
- 高危不可逆删除或停止操作使用 `variant='danger'`。
- 通过 `.radius(18)` 定制全胶囊按钮，或通过 `.padding((10, 4)).height(28)` 定制紧凑工具栏按钮。

---

## 运行效果预览

![Button 按钮](../../assets/screenshots/components/button.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.button`
- **独立源码**：[`examples/components/button.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/button.py)

```python
from __future__ import annotations

from modernfltk import (
    App,
    Badge,
    Button,
    Card,
    Flex,
    PrimaryButton,
    SecondaryButton,
    Spacer,
    Text,
    Window,
)

def build_demo(app: App) -> Window:
    _ = app
    clicks = 0

    with Window(title="Button 按钮组件", width=680, height=340) as win:
        with Flex.column(padding=20, gap=14, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Button 按钮").size(18).weight("bold")
                Spacer()
                log_badge = Badge("点击任意按钮查看反馈", variant="secondary")

            with Card(padding=16, gap=10):
                Text("标准语义变体 (Variants)").size(13).weight("bold")
                with Flex.row(gap=10, align="center", fill=False):
                    b1 = PrimaryButton("Primary", icon="check")
                    b2 = SecondaryButton("Secondary")
                    b3 = Button("Outline", variant="outline")
                    b4 = Button("Ghost", variant="ghost")
                    b5 = Button("Danger", variant="danger", icon="trash")
                    Button("Disabled", variant="primary").disabled(True)

            with Card(padding=16, gap=10):
                Text("图标按钮、胶囊圆角 (.radius) 与紧凑尺寸 (.padding)").size(13).weight("bold")
                with Flex.row(gap=10, align="center", fill=False):
                    pill = PrimaryButton("胶囊按钮", icon="zap").radius(18).padding((18, 8))
                    compact = Button("紧凑工具钮", variant="outline", icon="settings").padding((10, 4)).height(28)
                    Spacer()
                    counter_btn = SecondaryButton("点击计数: 0", icon="plus")

    b1.on_click(lambda _e: log_badge.set_text("已触发: Primary"))
    b2.on_click(lambda _e: log_badge.set_text("已触发: Secondary"))
    b3.on_click(lambda _e: log_badge.set_text("已触发: Outline"))
    b4.on_click(lambda _e: log_badge.set_text("已触发: Ghost"))
    b5.on_click(lambda _e: log_badge.set_text("已触发: Danger"))
    pill.on_click(lambda _e: log_badge.set_text("已触发: Pill"))
    compact.on_click(lambda _e: log_badge.set_text("已触发: Compact"))

    def on_count() -> None:
        nonlocal clicks
        clicks += 1
        counter_btn.set_text(f"点击计数: {clicks}")
        log_badge.set_text(f"累计点击 {clicks} 次")

    counter_btn.on_click(lambda _e: on_count())
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
```

---

## API 参考

### `Button`

#### 构造函数

```python
Button(label: str, variant: ButtonVariantValue = 'primary', icon: str | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `label` | `str` | *必填* | 显示的标签或按钮文字 |
| `variant` | `ButtonVariantValue` | `'primary'` | 语义视觉变体风格 |
| `icon` | `str \| None` | `None` | 内置矢量图标名（如 `'check'`、`'search'`）或内联 `'<svg>'` |

#### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.label` | `.label(label: str)` | `Button` | 链式修改标签文字 |
| `.set_text` | `.set_text(label: str)` | `Button` | 动态更新显示的文本内容 |
| `.i18n` | `.i18n(key: str, **params)` | `Button` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.icon` | `.icon(icon: str \| None = None)` | `Button` | 设置或更换前置矢量图标 |
| `.padding` | `.padding(value: PaddingValue)` | `Button` | 更新组件或容器的内边距 |
| `.radius` | `.radius(radius: int)` | `Button` | 自定义圆角逻辑像素半径 |
| `.width` | `.width(width: int)` | `Button` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Button` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.disabled` | `.disabled(disabled: bool = True)` | `Button` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.visible` | `.visible(visible: bool = True)` | `Button` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Button` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `Button` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Button` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `Button` | 为当前组件绑定右键上下文弹出菜单 |
| `.click` | `.click()` | `None` | 通过代码模拟触发一次点击动作 |

#### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_click(callback)` | `Button` | 鼠标左键点击时触发 |

#### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.text` | `str` | 当前显示的文本内容 |
| `.is_disabled` | `bool` | 当前是否处于禁用状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

### `PrimaryButton`

#### 构造函数

```python
PrimaryButton(label: str, icon: str | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `label` | `str` | *必填* | 显示的标签或按钮文字 |
| `icon` | `str \| None` | `None` | 内置矢量图标名（如 `'check'`、`'search'`）或内联 `'<svg>'` |

#### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.label` | `.label(label: str)` | `PrimaryButton` | 链式修改标签文字 |
| `.set_text` | `.set_text(label: str)` | `PrimaryButton` | 动态更新显示的文本内容 |
| `.i18n` | `.i18n(key: str, **params)` | `PrimaryButton` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.icon` | `.icon(icon: str \| None = None)` | `PrimaryButton` | 设置或更换前置矢量图标 |
| `.padding` | `.padding(value: PaddingValue)` | `PrimaryButton` | 更新组件或容器的内边距 |
| `.radius` | `.radius(radius: int)` | `PrimaryButton` | 自定义圆角逻辑像素半径 |
| `.width` | `.width(width: int)` | `PrimaryButton` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `PrimaryButton` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.disabled` | `.disabled(disabled: bool = True)` | `PrimaryButton` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.visible` | `.visible(visible: bool = True)` | `PrimaryButton` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `PrimaryButton` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `PrimaryButton` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `PrimaryButton` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `PrimaryButton` | 为当前组件绑定右键上下文弹出菜单 |
| `.click` | `.click()` | `None` | 通过代码模拟触发一次点击动作 |

#### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_click(callback)` | `PrimaryButton` | 鼠标左键点击时触发 |

#### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.text` | `str` | 当前显示的文本内容 |
| `.is_disabled` | `bool` | 当前是否处于禁用状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

### `SecondaryButton`

#### 构造函数

```python
SecondaryButton(label: str, icon: str | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `label` | `str` | *必填* | 显示的标签或按钮文字 |
| `icon` | `str \| None` | `None` | 内置矢量图标名（如 `'check'`、`'search'`）或内联 `'<svg>'` |

#### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.label` | `.label(label: str)` | `SecondaryButton` | 链式修改标签文字 |
| `.set_text` | `.set_text(label: str)` | `SecondaryButton` | 动态更新显示的文本内容 |
| `.i18n` | `.i18n(key: str, **params)` | `SecondaryButton` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.icon` | `.icon(icon: str \| None = None)` | `SecondaryButton` | 设置或更换前置矢量图标 |
| `.padding` | `.padding(value: PaddingValue)` | `SecondaryButton` | 更新组件或容器的内边距 |
| `.radius` | `.radius(radius: int)` | `SecondaryButton` | 自定义圆角逻辑像素半径 |
| `.width` | `.width(width: int)` | `SecondaryButton` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `SecondaryButton` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.disabled` | `.disabled(disabled: bool = True)` | `SecondaryButton` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.visible` | `.visible(visible: bool = True)` | `SecondaryButton` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `SecondaryButton` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `SecondaryButton` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `SecondaryButton` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `SecondaryButton` | 为当前组件绑定右键上下文弹出菜单 |
| `.click` | `.click()` | `None` | 通过代码模拟触发一次点击动作 |

#### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_click(callback)` | `SecondaryButton` | 鼠标左键点击时触发 |

#### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.text` | `str` | 当前显示的文本内容 |
| `.is_disabled` | `bool` | 当前是否处于禁用状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

