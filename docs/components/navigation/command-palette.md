# CommandPalette 命令面板

`Ctrl+K` 全局模糊检索命令中心，支持分组、图标、关键字权重匹配与键帽提示。

---

## 何时使用

- 为重度键盘用户提供快速跳转模块或执行全局动作的统一入口。

---

## 运行效果预览

![CommandPalette 命令面板](../../assets/screenshots/components/command_palette.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.command_palette`
- **独立源码**：[`examples/components/command_palette.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/command_palette.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, CommandPalette, Flex, Kbd, PrimaryButton, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app

    with Window(title="CommandPalette 命令面板", width=680, height=380) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("CommandPalette 全局命令面板").size(18).weight("bold")
                Spacer()
                Kbd("Ctrl+K")
                open_btn = PrimaryButton("唤起命令面板", icon="search")

            with Card(padding=16, gap=8, fill=True):
                chosen = Badge("最近执行命令: 无", variant="secondary")
                Text("支持按命令标题、分组或隐藏 keywords 拼音/英文别名实时加权检索。").size(12).muted()

    palette = (
        CommandPalette(placeholder="输入命令名称或关键字搜索...", width=480)
        .add("new_file", "新建 Python 脚本文件", lambda _e: chosen.set_text("已执行: 新建文件"), group="文件操作", icon="plus", shortcut="Ctrl+N", keywords="create file")
        .add("run_test", "运行全量 pytest 测试套件", lambda _e: chosen.set_text("已执行: 运行测试"), group="开发构建", icon="play", shortcut="Ctrl+Shift+T", keywords="pytest test")
        .add("sync_db", "同步远端生产数据库架构", lambda _e: chosen.set_text("已执行: 同步数据库"), group="开发构建", icon="database", keywords="schema migrate")
        .add("switch_theme", "切换明暗主题配色", lambda _e: chosen.set_text("已执行: 切换主题"), group="界面偏好", icon="sun", shortcut="Ctrl+T")
        .bind_shortcut(win, "Ctrl+K")
    )
    open_btn.on_click(lambda _e: palette.open(win))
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
CommandPalette(placeholder: str | None = None, width: int = 520, max_visible: int = 8)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `placeholder` | `str \| None` | `None` | 为空或未选择时的占位提示语 |
| `width` | `int` | `520` | 显式固定逻辑像素宽度 |
| `max_visible` | `int` | `8` | 弹出列表单屏最大可见行数 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.add` | `.add(id: str, label: str, callback: EventCallback, group: str = '', icon: str \| None = None, shortcut: str \| None = None, keywords: str = '', i18n_key: str \| None = None)` | `CommandPalette` | 追加菜单项、命令项、时间轴节点或树形路径节点 |
| `.remove` | `.remove(id: str)` | `CommandPalette` | 按标识或树路径移除条目 |
| `.clear` | `.clear()` | `CommandPalette` | 清空全部子元素、列表项、标签或通知 |
| `.bind_shortcut` | `.bind_shortcut(window: Window, shortcut: str = 'Ctrl+K')` | `CommandPalette` | 绑定窗口唤起快捷键（默认 `'Ctrl+K'`） |
| `.open` | `.open(window: Window)` | `CommandPalette` | 展开下拉框、抽屉或命令面板 |
| `.toggle` | `.toggle(window: Window)` | `CommandPalette` | 切换开关、折叠面板、侧边栏或命令面板显隐状态 |
| `.close` | `.close()` | `CommandPalette` | 关闭窗口、模态框、抽屉、气泡或下拉浮层 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.is_open` | `bool` | 弹出层、折叠面板、抽屉或命令面板是否处于展开状态 |
| `.command_count` | `int` | 命令面板中已注册的命令总数 |

