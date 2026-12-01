# Select 下拉选择框

基于窗口顶层浮层渲染的标准圆角单选下拉菜单。

---

## 何时使用

- 从固定枚举列表（3～15 项）中选取单个值且节省表单垂直空间时。

---

## 运行效果预览

![Select 下拉选择框](../../assets/screenshots/components/select_box.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.select_box`
- **独立源码**：[`examples/components/select_box.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/select_box.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Select, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app

    with Window(title="Select 下拉选择框", width=580, height=340) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Select 标准圆角下拉框").size(18).weight("bold")
                Spacer()
                val_badge = Badge("上海一区", variant="secondary")

            with Card(padding=18, gap=12, fill=True):
                Text("部署目标可用区：").size(13)
                region_sel = Select(
                    options=[
                        "cn-east-shanghai (上海一区)",
                        "cn-north-beijing (北京二区)",
                        "ap-northeast-tokyo (东京边缘)",
                        "eu-central-frankfurt (法兰克福)",
                    ],
                    value="cn-east-shanghai (上海一区)",
                )
                Spacer()
                Text("基于窗口顶层浮层渲染，弹出列表自动突破父卡片裁剪边界。").size(12).muted()

    region_sel.on_change(lambda ev: val_badge.set_text(str(ev.value)))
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
Select(options: Sequence[str], value: str | None = None, placeholder: str = 'Select...')
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `options` | `Sequence[str]` | *必填* | 可选项字符串列表 |
| `value` | `str \| None` | `None` | 当前初始值 |
| `placeholder` | `str` | `'Select...'` | 为空或未选择时的占位提示语 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_value` | `.set_value(value: str)` | `Select` | 动态更新当前控件数值或选中项 |
| `.set_options` | `.set_options(options: Sequence[str])` | `Select` | 动态替换下拉框或穿梭框的可选项列表 |
| `.invalid` | `.invalid(invalid: bool = True)` | `Select` | 手动开启或解除校验报错红框高亮态 |
| `.disabled` | `.disabled(disabled: bool = True)` | `Select` | 切换禁用态（自动应用灰阶令牌并屏蔽鼠标与键盘输入） |
| `.width` | `.width(width: int)` | `Select` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Select` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `Select` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Select` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `Select` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Select` | 设置在父级 `Grid` 网格中横向跨越的列数 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `Select` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.value` | `str \| None` | 当前组件核心值 |
| `.selected_index` | `int \| None` | 当前选中项的 0 基索引（未选中时为 `None`） |
| `.is_invalid` | `bool` | 当前是否处于表单报错红框高亮状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

