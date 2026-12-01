# Notification 系统桌面通知

跨平台操作系统级通知中心消息发送器。

---

## 何时使用

- 当窗口最小化在后台执行长耗时任务完成或发生严重告警时提醒用户。

---

## 运行效果预览

![Notification 系统桌面通知](../../assets/screenshots/components/notification.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.notification`
- **独立源码**：[`examples/components/notification.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/notification.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Notification, PrimaryButton, SecondaryButton, Spacer, Text, Window

def build_demo(app: App, *, dispatch_os: bool = False) -> Window:
    _ = app
    with Window(title="Notification 系统桌面通知", width=600, height=250) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Notification 系统级原生通知").size(18).weight("bold")
                Spacer()
                sent_badge = Badge("尚未发送系统通知", variant="secondary")

            with Card(padding=18, gap=12, fill=True):
                Text("向操作系统通知中心（Windows 操作中心 / macOS Notification Center / Linux notify-send）投递非阻塞通知：").size(12).muted()
                with Flex.row(gap=10, fill=False):
                    info_btn = PrimaryButton("发送完成通知 (info)", icon="bell")
                    warn_btn = SecondaryButton("发送告警通知 (warning)", icon="warning")

    def send(level: str, title: str, body: str) -> None:
        Notification.send(title, body, level=level, dispatch_os=dispatch_os)
        sent_badge.variant("success").set_text(f"已投递 [{level}]: {title}")

    info_btn.on_click(lambda _e: send("info", "训练作业已完成", "验证集准确率达到 98.6%。"))
    warn_btn.on_click(lambda _e: send("warning", "GPU 显存高水位", "显存占用已超过 90% 阈值。"))
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app, dispatch_os=True)
    app.run()
```

---

## API 参考

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `Notification.send` | `Notification.send(title: str, body: str = '', level: NotificationLevelValue \| str = 'info', app_name: str = 'ModernFltk', dispatch_os: bool = True)` | `bool` | 向操作系统发送非阻塞原生桌面通知 |
| `Notification.last_sent` | `Notification.last_sent()` | `tuple[str, str, str] \| None` | 返回最近一次发送的通知三元组 `(title, body, level)`（便于测试断言） |

