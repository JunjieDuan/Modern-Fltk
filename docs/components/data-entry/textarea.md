# Textarea 多行文本域

支持自动折行与现代胶囊细滚动条的多行文本编辑域。

---

## 何时使用

- 录入长段备注描述、Prompt 提示词或配置片段。

---

## 运行效果预览

![Textarea 多行文本域](../../assets/screenshots/components/textarea.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.textarea`
- **独立源码**：[`examples/components/textarea.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/textarea.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, SecondaryButton, Spacer, Text, Textarea, Window

def build_demo(app: App) -> Window:
    _ = app
    initial = (
        "ModernFltk 多行文本编辑域（Textarea）：\n"
        "1. 原生支持中文/日文输入法光标候选窗跟随与系统剪贴板快捷键；\n"
        "2. 内容超出可视高度时自动浮现无箭头现代胶囊细滚动条；\n"
        "3. 支持 mono=True 等宽模式、readonly 只读模式与表单 .invalid() 校验红框。"
    )

    with Window(title="Textarea 多行文本域", width=600, height=320) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Textarea 多行文本域").size(18).weight("bold")
                Spacer()
                counter = Badge(f"共 {len(initial)} 字符", variant="secondary")
                clear_btn = SecondaryButton("清空").padding((10, 4)).height(28)

            with Card(padding=12, fill=True):
                area = Textarea(value=initial, placeholder="请输入备注说明...").flex(1.0)

    area.on_change(lambda _e: counter.set_text(f"共 {len(area.value)} 字符"))
    clear_btn.on_click(lambda _e: (area.set_value(""), counter.set_text("共 0 字符")))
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
Textarea(value: str = '', placeholder: str = '', readonly: bool = False, wrap: bool = True, mono: bool = False)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `value` | `str` | `''` | 当前初始值 |
| `placeholder` | `str` | `''` | 为空或未选择时的占位提示语 |
| `readonly` | `bool` | `False` | 是否为只读不可编辑模式 |
| `wrap` | `bool` | `True` | 超长单行是否自动折行显示 |
| `mono` | `bool` | `False` | 是否启用等宽代码字体渲染 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_value` | `.set_value(value: str)` | `Textarea` | 动态更新当前控件数值或选中项 |
| `.placeholder` | `.placeholder(placeholder: str)` | `Textarea` | 链式修改占位提示语 |
| `.set_placeholder` | `.set_placeholder(placeholder: str)` | `Textarea` | 动态修改占位提示语 |
| `.i18n_placeholder` | `.i18n_placeholder(key: str, **params)` | `Textarea` | 将输入/选择器的占位提示语绑定至多国语词条键 |
| `.readonly` | `.readonly(readonly: bool = True)` | `Textarea` | 切换输入框或文本域的只读状态 |
| `.invalid` | `.invalid(invalid: bool = True)` | `Textarea` | 手动开启或解除校验报错红框高亮态 |
| `.disabled` | `.disabled(disabled: bool = True)` | `Textarea` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.mono` | `.mono(enabled: bool = True)` | `Textarea` | 切换等宽代码字体模式 |
| `.width` | `.width(width: int)` | `Textarea` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Textarea` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `Textarea` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Textarea` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `Textarea` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Textarea` | 设置在父级 `Grid` 网格中横向跨越的列数 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `Textarea` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `str` | 当前组件核心值 |
| `.is_invalid` | `bool` | 当前是否处于表单报错红框高亮状态 |
| `.is_disabled` | `bool` | 当前是否处于禁用状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

