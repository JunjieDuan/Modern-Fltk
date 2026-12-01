# ContextMenu 右键上下文菜单

支持图标、快捷键提示、禁用项与分割线的自绘圆角右键弹出菜单。

---

## 何时使用

- 为表格数据行、画布节点或列表项提供快捷上下文操作菜单。

---

## 运行效果预览

![ContextMenu 右键上下文菜单](../../assets/screenshots/components/context_menu.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.context_menu`
- **独立源码**：[`examples/components/context_menu.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/context_menu.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, ContextMenu, Flex, SecondaryButton, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app

    with Window(title="ContextMenu 右键上下文菜单", width=600, height=340) as win:
        menu = ContextMenu()

        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("ContextMenu 右键上下文菜单").size(18).weight("bold")
                Spacer()
                picked = Badge("右键点击下方按钮唤起菜单", variant="secondary")

            with Card(padding=18, gap=10, fill=True):
                target = SecondaryButton("在此按钮上点击鼠标右键", icon="menu").width(240).context_menu(menu)
                Spacer()

    menu.add("复制节点配置", lambda _e: picked.set_text("已执行: 复制"), shortcut="Ctrl+C", icon="copy")
    menu.add("重命名实例", lambda _e: picked.set_text("已执行: 重命名"), shortcut="F2", icon="edit")
    menu.separator()
    menu.add("重启服务进程", lambda _e: picked.set_text("已执行: 重启"), icon="refresh")
    menu.add("删除节点（已锁定）", lambda _e: None, icon="trash", disabled=True)
    _ = target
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
ContextMenu()
```

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.add` | `.add(label: str, callback: EventCallback, shortcut: str \| None = None, divider: bool = False, icon: str \| None = None, disabled: bool = False)` | `ContextMenu` | 追加菜单项、命令项、时间轴节点或树形路径节点 |
| `.separator` | `.separator()` | `ContextMenu` | 追加右键菜单分割线 |
| `.add_separator` | `.add_separator()` | `ContextMenu` | 追加菜单分割线 |
| `.popup` | `.popup(x: int \| None = None, y: int \| None = None)` | `None` | 在指定坐标或当前鼠标位置弹出右键上下文菜单 |
| `.clear` | `.clear()` | `ContextMenu` | 清空全部子元素、列表项、标签或通知 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.item_count` | `int` | 当前包含的菜单或导航条目总数 |

