# Drawer 抽屉面板

从窗口四边滑出的浮层工作面板，采用双层浮层栈设计确保内部展开下拉框绝不误关抽屉。

---

## 何时使用

- 在不离开主列表上下文的前提下查看记录详情或编辑多字段复杂表单。

---

## 运行效果预览

![Drawer 抽屉面板](../../assets/screenshots/components/drawer.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.drawer`
- **独立源码**：[`examples/components/drawer.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/drawer.py)

```python
from __future__ import annotations

from modernfltk import (
    App,
    Card,
    Drawer,
    Flex,
    FormField,
    Input,
    PrimaryButton,
    SecondaryButton,
    Select,
    Spacer,
    Text,
    Window,
)

def build_demo(app: App) -> Window:
    _ = app

    with Window(title="Drawer 抽屉面板组件", width=700, height=400) as win:
        with Drawer(
            title="编辑节点配置",
            subtitle="修改后点击保存立即热更新",
            side="right",
            size=330,
            padding=16,
            gap=12,
        ) as panel:
            with FormField(label="节点名称", required=True):
                Input(value="edge-shanghai-01")
            with FormField(label="调度优先级"):
                Select(["高优先级 High", "标准 Normal", "低优后台 Low"], value="高优先级 High")
            Spacer()
            with Flex.row(gap=8, justify="end", fill=False):
                SecondaryButton("取消").on_click(lambda _e: panel.close())
                PrimaryButton("保存", icon="check").on_click(lambda _e: panel.close())

        with Flex.column(padding=20, gap=12, fill=True):
            Text("Drawer 四向贴边抽屉").size(18).weight("bold")
            with Card(padding=18, gap=10, width=310):
                Text("支持 right / left / top / bottom 四个方向滑出，抽屉内展开下拉框绝不误关抽屉。").size(12).muted()
                PrimaryButton("打开右侧配置抽屉", icon="panel-left").on_click(lambda _e: panel.open())

    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
```

---

## API 参考

!!! tip "支持 `with` 上下文管理器"
    `Drawer` 是容器组件，可使用 `with Drawer(...):` 自动挂载内部声明的所有子组件。

### 构造函数

```python
Drawer(title: str | None = None, subtitle: str | None = None, side: DrawerSideValue | str = 'right', size: int = 360, padding: PaddingValue | None = None, gap: int = 12, closable: bool = True, cover_titlebar: bool = False)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `title` | `str \| None` | `None` | 标题文本 |
| `subtitle` | `str \| None` | `None` | 副标题说明文字 |
| `side` | `DrawerSideValue \| str` | `'right'` | 抽屉滑出边缘（`'right'` | `'left'` | `'top'` | `'bottom'`） |
| `size` | `int` | `360` | 逻辑像素尺寸、抽屉宽高或字号大小 |
| `padding` | `PaddingValue \| None` | `None` | 内边距（支持单值 `int`、`(水平, 垂直)` 或 `(左, 上, 右, 下)`） |
| `gap` | `int` | `12` | 相邻可见子项之间的逻辑像素间距 |
| `closable` | `bool` | `True` | 是否在抽屉右上角显示 `×` 关闭按钮 |
| `cover_titlebar` | `bool` | `False` | 无边框窗口下抽屉是否覆盖顶部 `TitleBar` 高度 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.open` | `.open()` | `Drawer` | 展开下拉框、抽屉或命令面板 |
| `.close` | `.close()` | `Drawer` | 关闭窗口、模态框、抽屉、气泡或下拉浮层 |
| `.toggle` | `.toggle()` | `Drawer` | 切换开关、折叠面板、侧边栏或命令面板显隐状态 |
| `.set_title` | `.set_title(title: str \| None = None)` | `Drawer` | 动态修改标题文字 |
| `.set_subtitle` | `.set_subtitle(subtitle: str \| None = None)` | `Drawer` | 动态修改副标题说明文字 |
| `.i18n` | `.i18n(title_key: str, subtitle_key: str \| None = None, **params)` | `Drawer` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.set_size` | `.set_size(size: int)` | `Drawer` | 动态调整抽屉滑出面板的宽/高像素尺寸 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_open(callback)` | `Drawer` | 抽屉滑出打开时触发 |
| `.on_close(callback)` | `Drawer` | 抽屉收起关闭，或窗口请求关闭时触发（窗口回调返回 `False` 可阻止关闭） |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.is_open` | `bool` | 弹出层、折叠面板、抽屉或命令面板是否处于展开状态 |
| `.side` | `str` | 抽屉停靠滑出方向 |
| `.size` | `int` | 抽屉面板像素尺寸 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

