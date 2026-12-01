# ComboBox 可搜索下拉框

内置实时关键字搜索过滤、匹配高亮、虚拟列表与 `allow_custom` 自定义输入的增强单选框。

---

## 何时使用

- 可选项数量较多需要打字检索，或允许用户自由输入新值时。

---

## 运行效果预览

![ComboBox 可搜索下拉框](../../assets/screenshots/components/combo_box.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.combo_box`
- **独立源码**：[`examples/components/combo_box.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/combo_box.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, ComboBox, Flex, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app

    with Window(title="ComboBox 可搜索下拉框", width=600, height=380) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("ComboBox 可搜索自动补全").size(18).weight("bold")
                Spacer()
                model_badge = Badge("deepseek-r1-32b", variant="default")

            with Card(padding=18, gap=10, fill=True):
                Text("选择预设推理模型或输入自定义名称（allow_custom=True）：").size(13)
                combo = ComboBox(
                    options=[
                        "deepseek-r1-32b",
                        "deepseek-v3-0324",
                        "qwen-2.5-coder-32b",
                        "claude-4-sonnet",
                        "gpt-5-mini",
                        "llama-3.3-70b-instruct",
                    ],
                    value="deepseek-r1-32b",
                    allow_custom=True,
                )
                Spacer()

    combo.on_change(lambda ev: model_badge.set_text(str(ev.value or "未选择")))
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
ComboBox(options: Sequence[str], value: str | None = None, placeholder: str | None = None, allow_custom: bool = False, clearable: bool = True, max_visible: int = 8)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `options` | `Sequence[str]` | *必填* | 可选项字符串列表 |
| `value` | `str \| None` | `None` | 当前初始值 |
| `placeholder` | `str \| None` | `None` | 为空或未选择时的占位提示语 |
| `allow_custom` | `bool` | `False` | 是否允许用户输入不在预设列表中的自定义文本 |
| `clearable` | `bool` | `True` | 右侧是否显示一键 `×` 清空图标 |
| `max_visible` | `int` | `8` | 弹出列表单屏最大可见行数 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_value` | `.set_value(value: str \| None = None)` | `ComboBox` | 动态更新当前控件数值或选中项 |
| `.set_options` | `.set_options(options: Sequence[str])` | `ComboBox` | 动态替换下拉框或穿梭框的可选项列表 |
| `.placeholder` | `.placeholder(placeholder: str \| None = None)` | `ComboBox` | 链式修改占位提示语 |
| `.i18n_placeholder` | `.i18n_placeholder(key: str, **params)` | `ComboBox` | 将输入/选择器的占位提示语绑定至多国语词条键 |
| `.open` | `.open()` | `ComboBox` | 展开下拉框、抽屉或命令面板 |
| `.close` | `.close()` | `ComboBox` | 关闭窗口、模态框、抽屉、气泡或下拉浮层 |
| `.radius` | `.radius(radius: int)` | `ComboBox` | 自定义圆角逻辑像素半径 |
| `.invalid` | `.invalid(invalid: bool = True)` | `ComboBox` | 手动开启或解除校验报错红框高亮态 |
| `.disabled` | `.disabled(disabled: bool = True)` | `ComboBox` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.width` | `.width(width: int)` | `ComboBox` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `ComboBox` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float)` | `ComboBox` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `ComboBox` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `ComboBox` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `ComboBox` | 绑定鼠标悬停圆角气泡提示文案 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `ComboBox` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `ComboBox` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `str \| None` | 当前组件核心值 |
| `.selected_index` | `int \| None` | 当前选中项的 0 基索引（未选中时为 `None`） |
| `.is_invalid` | `bool` | 当前是否处于表单报错红框高亮状态 |
| `.is_open` | `bool` | 弹出层、折叠面板、抽屉或命令面板是否处于展开状态 |
| `.is_disabled` | `bool` | 当前是否处于禁用状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

