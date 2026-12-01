# SystemTray 系统托盘

跨平台系统托盘图标与右键菜单，支持绑定主窗口单击切换显隐与关闭最小化至后台常驻。

---

## 何时使用

- 开发系统监控助手、同步守护进程或效率工具，需要隐藏窗口后台常驻运行时。

---

## 运行效果预览

![SystemTray 系统托盘](../../assets/screenshots/components/system_tray.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.system_tray`
- **独立源码**：[`examples/components/system_tray.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/system_tray.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, PrimaryButton, Spacer, SystemTray, Text, Window

def build_demo(app: App, *, create_os_tray: bool = False) -> Window:
    with Window(title="SystemTray 系统托盘", width=600, height=270) as win:
        win.close_to_tray(create_os_tray)
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("SystemTray 后台常驻托盘").size(18).weight("bold")
                Spacer()
                status_badge = Badge("close_to_tray 已配置", variant="success")

            with Card(padding=16, gap=10, fill=True):
                Text("支持左键单击托盘图标一键切换主窗口显隐、勾选菜单项及三语菜单热切换：").size(13).muted()
                Text(
                    "tray = SystemTray(icon='activity', tooltip='守护助手')\n"
                    "    .bind_window(win, toggle_on_click=True)\n"
                    "    .add_check('开机自动监控', True, on_toggle)\n"
                    "    .add('彻底退出', lambda _e: app.quit())"
                ).size(12).mono().color("primary")

    if create_os_tray:
        (
            SystemTray(icon="activity", tooltip="ModernFltk 守护助手")
            .bind_window(win, toggle_on_click=True)
            .add("显示主窗口", lambda _e: win.present())
            .add_check("开启静默守护", True, lambda ev: status_badge.set_text(f"静默守护: {ev.checked}"))
            .add_separator()
            .add("彻底退出程序", lambda _e: app.quit())
        )
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app, create_os_tray=True)
    app.run()
```

---

## API 参考

### 构造函数

```python
SystemTray(icon: str = 'activity', tooltip: str = 'ModernFltk', menu_on_left_click: bool = False)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `icon` | `str` | `'activity'` | 内置矢量图标名（如 `'check'`、`'search'`）或内联 `'<svg>'` |
| `tooltip` | `str` | `'ModernFltk'` | 鼠标悬停时显示的提示文字 |
| `menu_on_left_click` | `bool` | `False` | 左键单击托盘图标是否也弹出菜单 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.add` | `.add(label: str, callback: EventCallback, enabled: bool = True, i18n_key: str \| None = None)` | `SystemTray` | 追加菜单项、命令项、时间轴节点或树形路径节点 |
| `.add_check` | `.add_check(label: str, checked: bool, callback: EventCallback, enabled: bool = True, i18n_key: str \| None = None)` | `SystemTray` | 追加带勾选状态切换的系统托盘菜单项 |
| `.add_separator` | `.add_separator()` | `SystemTray` | 追加菜单分割线 |
| `.bind_window` | `.bind_window(window: Window, toggle_on_click: bool = True)` | `SystemTray` | 绑定主窗口，支持单击托盘图标切换窗口显隐 |
| `.set_item_label` | `.set_item_label(key_or_label: str, new_label: str)` | `SystemTray` | 动态更新指定菜单项或侧栏项的文本 |
| `.i18n_tooltip` | `.i18n_tooltip(key: str, **params)` | `SystemTray` | 将系统托盘提示绑定至多国语词条键 |
| `.set_tooltip` | `.set_tooltip(tooltip: str)` | `SystemTray` | 动态更新系统托盘悬停提示 |
| `.set_icon` | `.set_icon(icon: str)` | `SystemTray` | 动态更换系统托盘图标 |
| `.set_visible` | `.set_visible(visible: bool = True)` | `SystemTray` | 显示或隐藏系统托盘图标 |
| `.destroy` | `.destroy()` | `None` | 销毁并移除系统托盘图标 |
| `.simulate_click` | `.simulate_click()` | `bool` | 测试注入：模拟点击指定坐标或系统托盘 |
| `.simulate_menu` | `.simulate_menu(label: str)` | `bool` | 测试注入：按标签模拟点击系统托盘菜单项 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_click(callback)` | `SystemTray` | 鼠标左键点击时触发 |
| `.on_double_click(callback)` | `SystemTray` | 鼠标左键双击时触发 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.is_destroyed` | `bool` | 系统托盘是否已被销毁 |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

