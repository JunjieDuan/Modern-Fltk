# StatusBar 底部状态栏

固定于窗口底部的 28px 左右双栏状态条。

---

## 何时使用

- 持续展示后台连接状态、同步进度、光标行列号或编码格式。

---

## 运行效果预览

![StatusBar 底部状态栏](../../assets/screenshots/components/status_bar.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.status_bar`
- **独立源码**：[`examples/components/status_bar.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/status_bar.py)

```python
from __future__ import annotations

from modernfltk import App, Card, Flex, PrimaryButton, SecondaryButton, StatusBar, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="StatusBar 底部状态栏", width=620, height=240) as win:
        with Flex.column(padding=0, gap=0, fill=True):
            with Flex.column(padding=20, gap=12, fill=True):
                with Card(padding=16, gap=10, fill=True):
                    Text("StatusBar 固定 28px 底部状态栏").size(15).weight("bold")
                    with Flex.row(gap=10, fill=False):
                        sync_btn = PrimaryButton("模拟同步完成", icon="check")
                        err_btn = SecondaryButton("模拟网络重连", icon="refresh")

            bar = StatusBar(
                text="就绪 · 已连接本地语言服务器",
                right_text="Ln 42, Col 18 | UTF-8 | Rust + Python",
            )

    sync_btn.on_click(lambda _e: bar.set_text("同步成功 · 全部 12 个工作区已最新").set_right_text("耗时 18ms | UTF-8"))
    err_btn.on_click(lambda _e: bar.set_text("正在尝试重新连接节点...").set_right_text("重试 #1 | UTF-8"))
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
StatusBar(text: str = 'Ready', right_text: str = '')
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `text` | `str` | `'Ready'` | 显示的文本内容 |
| `right_text` | `str` | `''` | 底部状态栏右侧辅助说明文字 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_text` | `.set_text(text: str)` | `StatusBar` | 动态更新显示的文本内容 |
| `.set_right_text` | `.set_right_text(right_text: str)` | `StatusBar` | 更新底部状态栏右侧辅助文案 |
| `.i18n` | `.i18n(left_key: str, right_key: str \| None = None, **params)` | `StatusBar` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.visible` | `.visible(visible: bool = True)` | `StatusBar` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `StatusBar` | 绑定鼠标悬停圆角气泡提示文案 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.text` | `str` | 当前显示的文本内容 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

