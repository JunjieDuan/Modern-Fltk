# FilePicker 文件选择器

一体化文件路径表单控件，内置前置图标、超长路径中间省略、一键清空与三语自适应浏览按钮。

---

## 何时使用

- 表单中选择待导入本地文件（`mode='open'`）或指定导出文件保存路径（`mode='save'`）。

---

## 运行效果预览

![FilePicker 文件选择器](../../assets/screenshots/components/file_picker.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.file_picker`
- **独立源码**：[`examples/components/file_picker.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/file_picker.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, FilePicker, Flex, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="FilePicker 文件选择器", width=620, height=280) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("FilePicker 文件路径选择器").size(18).weight("bold")
                Spacer()
                state_badge = Badge("支持 open / save 模式", variant="secondary")

            with Card(padding=18, gap=12, fill=True):
                Text("1. 打开模型权重文件（mode='open', filter='*.gguf'）：").size(12).muted()
                open_fp = FilePicker(
                    value="D:/workspace/models/deepseek-r1-distill-qwen-32b-q4_k_m.gguf",
                    mode="open",
                    filter="*.gguf\t*.safetensors",
                )

                Text("2. 选择导出报表保存位置（mode='save', filter='*.xlsx'）：").size(12).muted()
                save_fp = FilePicker(
                    value="",
                    placeholder="点击右侧浏览选择导出路径...",
                    mode="save",
                    filter="*.xlsx\t*.csv",
                )

    open_fp.on_change(lambda ev: state_badge.set_text(f"已选: {ev.value or '已清空'}"))
    save_fp.on_change(lambda ev: state_badge.set_text(f"导出至: {ev.value or '未指定'}"))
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
FilePicker(value: str = '', placeholder: str | None = None, mode: FilePickerModeValue | str = 'open', filter: str | None = None, directory: str | None = None, clearable: bool = True, title: str | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `value` | `str` | `''` | 当前初始值 |
| `placeholder` | `str \| None` | `None` | 为空或未选择时的占位提示语 |
| `mode` | `FilePickerModeValue \| str` | `'open'` | 文件选择器模式（`'open'` 打开文件 | `'save'` 保存路径） |
| `filter` | `str \| None` | `None` | 文件扩展名过滤规则（如 `'*.py\t*.json'`） |
| `directory` | `str \| None` | `None` | 文件/目录对话框初始打开目录 |
| `clearable` | `bool` | `True` | 右侧是否显示一键 `×` 清空图标 |
| `title` | `str \| None` | `None` | 标题文本 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_value` | `.set_value(value: str)` | `FilePicker` | 动态更新当前控件数值或选中项 |
| `.clear` | `.clear()` | `FilePicker` | 清空全部子元素、列表项、标签或通知 |
| `.placeholder` | `.placeholder(placeholder: str \| None = None)` | `FilePicker` | 链式修改占位提示语 |
| `.set_placeholder` | `.set_placeholder(placeholder: str \| None = None)` | `FilePicker` | 动态修改占位提示语 |
| `.i18n_placeholder` | `.i18n_placeholder(key: str, **params)` | `FilePicker` | 将输入/选择器的占位提示语绑定至多国语词条键 |
| `.button_label` | `.button_label(label: str \| None = None)` | `FilePicker` | 自定义文件选择器右侧浏览按钮文本 |
| `.i18n_button` | `.i18n_button(key: str, **params)` | `FilePicker` | 将文件选择器右侧浏览按钮文案绑定至多国语词条键 |
| `.filter` | `.filter(filter: str \| None = None)` | `FilePicker` | 动态修改文件选择器扩展名过滤规则 |
| `.directory` | `.directory(directory: str \| None = None)` | `FilePicker` | 动态设置默认打开的起始文件夹目录 |
| `.browse` | `.browse()` | `str \| None` | 通过代码主动唤起原生文件/目录选择框并返回路径 |
| `.radius` | `.radius(radius: int)` | `FilePicker` | 自定义圆角逻辑像素半径 |
| `.invalid` | `.invalid(invalid: bool = True)` | `FilePicker` | 手动开启或解除校验报错红框高亮态 |
| `.disabled` | `.disabled(disabled: bool = True)` | `FilePicker` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.width` | `.width(width: int)` | `FilePicker` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `FilePicker` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float)` | `FilePicker` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `FilePicker` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `FilePicker` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `FilePicker` | 绑定鼠标悬停圆角气泡提示文案 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `FilePicker` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `FilePicker` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `str` | 当前组件核心值 |
| `.is_invalid` | `bool` | 当前是否处于表单报错红框高亮状态 |
| `.is_disabled` | `bool` | 当前是否处于禁用状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

