# Toast 轻提示通知队列

在窗口右下角自下而上整齐堆叠的非阻塞浮动通知卡片，每条具备独立倒计时与 `×` 关闭钮。

---

## 何时使用

- 保存成功、复制完成或后台任务状态变更后的轻量即时反馈。

---

## 运行效果预览

![Toast 轻提示通知队列](../../assets/screenshots/components/toast.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.toast`
- **独立源码**：[`examples/components/toast.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/toast.py)

```python
from __future__ import annotations

from modernfltk import App, Button, Card, Flex, PrimaryButton, SecondaryButton, Text, Toast, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Toast 轻提示通知队列", width=680, height=340) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("Toast 多条垂直堆叠轻提示").size(18).weight("bold")
            with Card(padding=16, gap=10, width=330):
                Text("点击按钮向右下角队列推入通知卡片：").size(12).muted()
                PrimaryButton("推送 Success 提示", icon="check").on_click(
                    lambda _e: Toast.show(win, "配置保存已生效！", variant="success")
                )
                SecondaryButton("推送 Warning 提示", icon="warning").on_click(
                    lambda _e: Toast.show(win, "检测到高延迟抖动 (48ms)", variant="warning")
                )
                Button("清空全部通知", variant="outline", icon="trash").on_click(
                    lambda _e: Toast.clear(win)
                )
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
```

---

## API 参考

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `Toast.show` | `Toast.show(window: Window, message: str, variant: AlertVariantValue = 'default', duration_ms: int = 2500)` | `None` | 显示窗口或推送轻提示/悬浮气泡 |
| `Toast.clear` | `Toast.clear(window: Window)` | `None` | 清空全部子元素、列表项、标签或通知 |
| `Toast.active_count` | `Toast.active_count(window: Window)` | `int` | 读取指定窗口当前右下角活跃堆叠的 `Toast` 数量 |
| `Toast.set_max_visible` | `Toast.set_max_visible(window: Window, count: int)` | `None` | 设置窗口右下角最多同时展示的堆叠 `Toast` 条数 |

