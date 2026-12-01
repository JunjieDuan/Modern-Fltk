# Tooltip 文字气泡提示

接管全框架 `.tooltip('...')` 的 4×4 MSAA 圆角悬浮气泡，自动避让窗口边缘防裁剪。

---

## 何时使用

- 为图标按钮、紧凑缩略项提供悬停补充解释或快捷键说明。

---

## 运行效果预览

![Tooltip 文字气泡提示](../../assets/screenshots/components/tooltip.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.tooltip`
- **独立源码**：[`examples/components/tooltip.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/tooltip.py)

```python
from __future__ import annotations

from modernfltk import App, Button, Card, Flex, PrimaryButton, SecondaryButton, Text, Tooltip, Window

def build_demo(app: App) -> Window:
    _ = app
    Tooltip.set_delay(200)

    with Window(title="Tooltip 悬浮气泡提示", width=600, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("Tooltip 4×4 超采样圆角提示气泡").size(18).weight("bold")
            with Card(padding=20, gap=12, fill=True):
                Text("将鼠标悬停在下方任意按钮上即可弹出自适应边界的圆角提示气泡：").size(12).muted()
                with Flex.row(gap=14, align="center", fill=False):
                    b1 = PrimaryButton("生产环境发布", icon="upload").tooltip("快捷键 Ctrl+Shift+P · 立即推送至生产集群")
                    SecondaryButton("导出审计报表", icon="download").tooltip("导出当前筛选条件下的 CSV 明细")
                    Button("重置缓存", variant="danger", icon="trash").tooltip("清空本地磁盘 LRU 缓存索引")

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
| `Tooltip.enable` | `Tooltip.enable(enabled: bool = True)` | `None` | 全局启用或禁用悬浮 `Tooltip` 气泡 |
| `Tooltip.is_enabled` | `Tooltip.is_enabled()` | `bool` | 查询全局 `Tooltip` 是否处于启用状态 |
| `Tooltip.set_delay` | `Tooltip.set_delay(delay_ms: int)` | `None` | 设置鼠标悬停触发 `Tooltip` 的延迟毫秒数 |
| `Tooltip.delay_ms` | `Tooltip.delay_ms()` | `int` | 读取当前悬停触发延迟毫秒数 |
| `Tooltip.show` | `Tooltip.show(window: Window, x: int, y: int, text: str)` | `None` | 显示窗口或推送轻提示/悬浮气泡 |
| `Tooltip.hide` | `Tooltip.hide(window: Window)` | `None` | 隐藏窗口或隐藏当前悬浮气泡 |
| `Tooltip.active_text` | `Tooltip.active_text(window: Window)` | `str \| None` | 读取指定窗口当前正在显示的 `Tooltip` 文本 |

