# MenuBar 顶部菜单栏

通过斜杠层级路径快速声明多级桌面下拉菜单的顶部菜单栏。

---

## 何时使用

- 工程软件、IDE 或编辑器需要承载数十项分类文件/编辑/视图命令时。

---

## 运行效果预览

![MenuBar 顶部菜单栏](../../assets/screenshots/components/menu_bar.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.menu_bar`
- **独立源码**：[`examples/components/menu_bar.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/menu_bar.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, MenuBar, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="MenuBar 顶部菜单栏", width=620, height=260) as win:
        with Flex.column(padding=0, gap=0, fill=True):
            menubar = MenuBar()

            with Flex.column(padding=20, gap=12, fill=True):
                with Card(padding=16, gap=8, fill=True):
                    with Flex.row(align="center", gap=8, fill=False):
                        Text("点击顶部菜单栏触发命令").size(15).weight("bold")
                        Spacer()
                        action_badge = Badge("最近命令: 无", variant="secondary")
                    Text("使用 '一级分组/菜单项' 斜杠语法即可快速声明多级桌面菜单结构。").size(12).muted()

    menubar.add("文件(File)/新建项目", lambda _e: action_badge.set_text("新建项目"), shortcut="Ctrl+N")
    menubar.add("文件(File)/保存配置", lambda _e: action_badge.set_text("保存配置"), shortcut="Ctrl+S", divider=True)
    menubar.add("文件(File)/退出", lambda _e: win.close(), shortcut="Ctrl+Q")
    menubar.add("编辑(Edit)/撤销", lambda _e: action_badge.set_text("撤销"), shortcut="Ctrl+Z")
    menubar.add("编辑(Edit)/查找替换", lambda _e: action_badge.set_text("查找替换"), shortcut="Ctrl+F")
    menubar.add("帮助(Help)/关于 ModernFltk", lambda _e: action_badge.set_text("关于 ModernFltk"))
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
MenuBar()
```

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.add` | `.add(path: str, callback: EventCallback, shortcut: str \| None = None, divider: bool = False)` | `MenuBar` | 追加菜单项、命令项、时间轴节点或树形路径节点 |
| `.clear` | `.clear()` | `MenuBar` | 清空全部子元素、列表项、标签或通知 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

