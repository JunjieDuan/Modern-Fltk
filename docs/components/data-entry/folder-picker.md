# FolderPicker 文件夹选择器

一体化本地目录路径选择表单控件，自动适配中/英/日系统浏览按钮。

---

## 何时使用

- 配置工作区根目录、数据集目录或备份输出文件夹。

---

## 运行效果预览

![FolderPicker 文件夹选择器](../../assets/screenshots/components/folder_picker.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.folder_picker`
- **独立源码**：[`examples/components/folder_picker.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/folder_picker.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, FolderPicker, SegmentedControl, Spacer, Text, Window

def build_demo(app: App) -> Window:
    with Window(title="FolderPicker 文件夹选择器", width=620, height=250) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("FolderPicker 文件夹选择器").size(18).weight("bold")
                Spacer()
                lang_seg = SegmentedControl(["中文", "EN", "日本語"], value="中文")

            with Card(padding=18, gap=10, fill=True):
                Text("本地知识库索引目录（切换右上角语言观察按钮文案自动本地化）：").size(13)
                fp = FolderPicker(
                    value="D:/workspace/datasets/enterprise-rag-documents",
                )
                path_badge = Badge("状态: 路径有效", variant="success")

    lang_seg.on_change(
        lambda _e: app.set_locale(
            {"中文": "zh-CN", "EN": "en-US", "日本語": "ja-JP"}[lang_seg.value]
        )
    )
    fp.on_change(lambda ev: path_badge.set_text(f"当前目录: {ev.value or '已清空'}"))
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
FolderPicker(value: str = '', placeholder: str | None = None, directory: str | None = None, clearable: bool = True, title: str | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `value` | `str` | `''` | 当前初始值 |
| `placeholder` | `str \| None` | `None` | 为空或未选择时的占位提示语 |
| `directory` | `str \| None` | `None` | 文件/目录对话框初始打开目录 |
| `clearable` | `bool` | `True` | 右侧是否显示一键 `×` 清空图标 |
| `title` | `str \| None` | `None` | 标题文本 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_value` | `.set_value(value: str)` | `FolderPicker` | 动态更新当前控件数值或选中项 |
| `.clear` | `.clear()` | `FolderPicker` | 清空全部子元素、列表项、标签或通知 |
| `.placeholder` | `.placeholder(placeholder: str \| None = None)` | `FolderPicker` | 链式修改占位提示语 |
| `.set_placeholder` | `.set_placeholder(placeholder: str \| None = None)` | `FolderPicker` | 动态修改占位提示语 |
| `.i18n_placeholder` | `.i18n_placeholder(key: str, **params)` | `FolderPicker` | 将输入/选择器的占位提示语绑定至多国语词条键 |
| `.button_label` | `.button_label(label: str \| None = None)` | `FolderPicker` | 自定义文件选择器右侧浏览按钮文本 |
| `.i18n_button` | `.i18n_button(key: str, **params)` | `FolderPicker` | 将文件选择器右侧浏览按钮文案绑定至多国语词条键 |
| `.directory` | `.directory(directory: str \| None = None)` | `FolderPicker` | 动态设置默认打开的起始文件夹目录 |
| `.browse` | `.browse()` | `str \| None` | 通过代码主动唤起原生文件/目录选择框并返回路径 |
| `.radius` | `.radius(radius: int)` | `FolderPicker` | 自定义圆角逻辑像素半径 |
| `.invalid` | `.invalid(invalid: bool = True)` | `FolderPicker` | 手动开启或解除校验报错红框高亮态 |
| `.disabled` | `.disabled(disabled: bool = True)` | `FolderPicker` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.width` | `.width(width: int)` | `FolderPicker` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `FolderPicker` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float)` | `FolderPicker` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `FolderPicker` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `FolderPicker` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `FolderPicker` | 绑定鼠标悬停圆角气泡提示文案 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `FolderPicker` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `FolderPicker` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `str` | 当前组件核心值 |
| `.is_invalid` | `bool` | 当前是否处于表单报错红框高亮状态 |
| `.is_disabled` | `bool` | 当前是否处于禁用状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

