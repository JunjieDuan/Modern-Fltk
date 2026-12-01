# Accordion 手风琴折叠面板

支持单开互斥（`Accordion`）或独立收展（`Collapsible`）并自动触发父容器高度重算的折叠卡片。

---

## 何时使用

- 收纳低频高级配置参数、FAQ 常见问题解答或分组属性检查器。

---

## 运行效果预览

![Accordion 手风琴折叠面板](../../assets/screenshots/components/accordion.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.accordion`
- **独立源码**：[`examples/components/accordion.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/accordion.py)

```python
from __future__ import annotations

from modernfltk import Accordion, App, Collapsible, Flex, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Accordion 手风琴组件", width=620, height=340) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("Accordion 互斥手风琴 & Collapsible 折叠面板").size(18).weight("bold")

            with Accordion(multiple=False, gap=8):
                with Collapsible("1. 为什么选择 Rust + PyO3 构建桌面框架？", open=True, icon="zap"):
                    Text(
                        "单扩展文件仅数 MB，无需打包百兆浏览器内核，同时通过 #![forbid(unsafe_code)] 从根源杜绝悬垂指针。"
                    ).size(13).muted()

                with Collapsible("2. 是否支持高分屏与暗色/浅色实时换肤？", open=False, icon="palette"):
                    Text(
                        "内置 10 套明暗预设与 Theme.custom() 自定义品牌令牌，搭配 4×4 超采样抗锯齿绘制圆润边缘。"
                    ).size(13).muted()

                with Collapsible("3. 如何打包分发给没有安装 Python 的最终用户？", open=False, icon="download"):
                    Text(
                        "直接使用 pyinstaller --noconsole --onefile main.py 即可生成独立免安装可执行文件。"
                    ).size(13).muted()
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
```

---

## API 参考

### `Accordion`

!!! tip "支持 `with` 上下文管理器"
    `Accordion` 是容器组件，可使用 `with Accordion(...):` 自动挂载内部声明的所有子组件。

#### 构造函数

```python
Accordion(multiple: bool = False, gap: int = 8, width: int | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `multiple` | `bool` | `False` | 手风琴是否允许同时展开多个折叠面板 |
| `gap` | `int` | `8` | 相邻可见子项之间的逻辑像素间距 |
| `width` | `int \| None` | `None` | 显式固定逻辑像素宽度 |

#### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.width` | `.width(width: int)` | `Accordion` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `Accordion` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.flex` | `.flex(weight: float)` | `Accordion` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Accordion` | 设置在父级 `Grid` 网格中横向跨越的列数 |

#### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

### `Collapsible`

!!! tip "支持 `with` 上下文管理器"
    `Collapsible` 是容器组件，可使用 `with Collapsible(...):` 自动挂载内部声明的所有子组件。

#### 构造函数

```python
Collapsible(title: str, open: bool = False, icon: str | None = None, padding: PaddingValue | None = None, gap: int = 10)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `title` | `str` | *必填* | 标题文本 |
| `open` | `bool` | `False` | 折叠面板初始是否处于展开状态 |
| `icon` | `str \| None` | `None` | 内置矢量图标名（如 `'check'`、`'search'`）或内联 `'<svg>'` |
| `padding` | `PaddingValue \| None` | `None` | 内边距（支持单值 `int`、`(水平, 垂直)` 或 `(左, 上, 右, 下)`） |
| `gap` | `int` | `10` | 相邻可见子项之间的逻辑像素间距 |

#### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_open` | `.set_open(open: bool = True)` | `Collapsible` | 显式展开或收起折叠面板 |
| `.toggle` | `.toggle()` | `Collapsible` | 切换开关、折叠面板、侧边栏或命令面板显隐状态 |
| `.title` | `.title(title: str)` | `Collapsible` | 链式设置标题文字 |
| `.set_title` | `.set_title(title: str)` | `Collapsible` | 动态修改标题文字 |
| `.i18n` | `.i18n(key: str, **params)` | `Collapsible` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.width` | `.width(width: int)` | `Collapsible` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `Collapsible` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Collapsible` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float)` | `Collapsible` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Collapsible` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `Collapsible` | 为当前组件绑定右键上下文弹出菜单 |

#### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_change(callback)` | `Collapsible` | 值、选中项、页码、分栏比例或勾选状态发生变更时触发 |

#### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.is_open` | `bool` | 弹出层、折叠面板、抽屉或命令面板是否处于展开状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

