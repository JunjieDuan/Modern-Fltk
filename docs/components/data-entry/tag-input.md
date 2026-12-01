# TagInput 标签输入框

回车或输入逗号自动生成可删除胶囊芯片、超宽自动折行的多标签输入控件。

---

## 何时使用

- 录入资源标签、关键词集合或多收件人标识。

---

## 运行效果预览

![TagInput 标签输入框](../../assets/screenshots/components/tag_input.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.tag_input`
- **独立源码**：[`examples/components/tag_input.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/tag_input.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, SecondaryButton, Spacer, TagInput, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="TagInput 标签输入框", width=600, height=270) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("TagInput 多标签胶囊输入").size(18).weight("bold")
                Spacer()
                count_badge = Badge("已录入 5 个标签", variant="secondary")
                add_btn = SecondaryButton("+ 追加标签").padding((10, 4)).height(28)

            with Card(padding=16, gap=10, fill=True):
                Text("输入文本后按 Enter 或逗号生成圆角胶囊，按 Backspace 或点击 × 删除：").size(12).muted()
                tags = TagInput(
                    tags=["Rust", "PyO3", "FLTK", "Cross-Platform", "4x4-MSAA"],
                    placeholder="输入新标签按回车...",
                    max_tags=12,
                )

    tags.on_change(lambda _e: count_badge.set_text(f"已录入 {len(tags.tags)} 个标签"))
    add_btn.on_click(
        lambda _e: (
            tags.add_tag(f"Tag-{len(tags.tags) + 1}"),
            count_badge.set_text(f"已录入 {len(tags.tags)} 个标签"),
        )
    )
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
TagInput(tags: Sequence[str] | None = None, placeholder: str = 'Add tag...', max_tags: int | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `tags` | `Sequence[str] \| None` | `None` | 初始标签字符串序列 |
| `placeholder` | `str` | `'Add tag...'` | 为空或未选择时的占位提示语 |
| `max_tags` | `int \| None` | `None` | 允许录入的最大标签数量上限 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.add_tag` | `.add_tag(tag: str)` | `TagInput` | 去重追加一个标签胶囊 |
| `.remove_tag` | `.remove_tag(tag: str)` | `TagInput` | 移除指定文本的标签胶囊 |
| `.set_tags` | `.set_tags(tags: Sequence[str])` | `TagInput` | 批量替换全部已录入标签 |
| `.clear` | `.clear()` | `TagInput` | 清空全部子元素、列表项、标签或通知 |
| `.invalid` | `.invalid(invalid: bool = True)` | `TagInput` | 手动开启或解除校验报错红框高亮态 |
| `.width` | `.width(width: int)` | `TagInput` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `TagInput` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float = 1.0)` | `TagInput` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `TagInput` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `TagInput` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.disabled` | `.disabled(disabled: bool = True)` | `TagInput` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.tooltip` | `.tooltip(text: str)` | `TagInput` | 绑定鼠标悬停圆角气泡提示文案 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `TagInput` | 为当前组件绑定右键上下文弹出菜单 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `TagInput` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.is_invalid` | `bool` | 当前是否处于表单报错红框高亮状态 |
| `.tags` | `list[str]` | 已录入的标签字符串列表 |
| `.draft` | `str` | 标签输入框内尚未回车提交的草稿文字 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

