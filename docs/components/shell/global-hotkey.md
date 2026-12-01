# GlobalHotkey 全局热键

跨进程系统级快捷键监听器，窗口隐藏或失焦时仍可即时唤醒主线程回调。

---

## 何时使用

- 实现类似 `Ctrl+Alt+M` 一键呼出悬浮窗或主工作台。

---

## 运行效果预览

![GlobalHotkey 全局热键](../../assets/screenshots/components/global_hotkey.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.global_hotkey`
- **独立源码**：[`examples/components/global_hotkey.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/global_hotkey.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, GlobalHotkey, Kbd, PrimaryButton, Spacer, Text, Window

def build_demo(app: App, *, register_os: bool = False) -> Window:
    _ = app
    triggers = 0
    hk: GlobalHotkey | None = None

    with Window(title="GlobalHotkey 全局热键", width=600, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("GlobalHotkey 跨进程全局热键").size(18).weight("bold")
                Spacer()
                count_badge = Badge("触发次数: 0", variant="secondary")

            with Card(padding=16, gap=12, fill=True):
                with Flex.row(align="center", gap=10, fill=False):
                    Text("绑定全局热键组合：").size(13)
                    Kbd("Ctrl+Alt+Shift+M")
                    Spacer()
                    sim_btn = PrimaryButton("模拟触发热键回调", icon="zap")
                Text("即使主窗口隐藏在系统托盘且当前焦点位于浏览器或其他应用中，按下热键仍可安全唤醒主线程回调。").size(12).muted()

    def on_hotkey() -> None:
        nonlocal triggers
        triggers += 1
        count_badge.variant("success").set_text(f"触发次数: {triggers}")
        win.present()

    if register_os:
        hk = GlobalHotkey("Ctrl+Alt+Shift+M", lambda _e: on_hotkey())

    sim_btn.on_click(lambda _e: hk.simulate_trigger() if hk is not None else on_hotkey())
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app, register_os=True)
    app.run()
```

---

## API 参考

### 构造函数

```python
GlobalHotkey(accelerator: str, callback: EventCallback)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `accelerator` | `str` | *必填* | 全局快捷键组合字符串（如 `'Ctrl+Alt+M'`） |
| `callback` | `EventCallback` | *必填* | 事件触发时执行的 Python 回调函数 `Callable[[Event], Any]` |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.unregister` | `.unregister()` | `None` | 注销并释放操作系统全局热键 |
| `.simulate_trigger` | `.simulate_trigger()` | `bool` | 测试注入：模拟触发一次全局热键回调 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.accelerator` | `str` | 已注册的全局快捷键字符串 |
| `.is_registered` | `bool` | 全局热键当前是否处于有效注册状态 |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

