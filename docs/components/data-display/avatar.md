# Avatar 头像

支持姓名首字自动提取、本地图片加载、圆/方造型与四种在线状态圆点的头像组件。

---

## 何时使用

- 展示登录用户身份、团队成员列表或 AI 对话角色头像。

---

## 运行效果预览

![Avatar 头像](../../assets/screenshots/components/avatar.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.avatar`
- **独立源码**：[`examples/components/avatar.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/avatar.py)

```python
from __future__ import annotations

from modernfltk import App, Avatar, Card, Flex, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    users = [
        ("张伟", "circle", "online", "#3B82F6", "在线 Online"),
        ("Alice", "circle", "busy", "#EF4444", "忙碌 Busy"),
        ("佐藤", "square", "away", "#F59E0B", "离开 Away"),
        ("Bot", "square", "offline", "#64748B", "离线 Offline"),
    ]

    with Window(title="Avatar 头像组件", width=580, height=250) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("Avatar 用户与智能体头像").size(18).weight("bold")
            with Card(padding=20, justify="center", fill=True):
                with Flex.row(gap=28, align="center", justify="center", fill=False):
                    for name, shape, status, color, label in users:
                        with Flex.column(align="center", gap=6, fill=False):
                            Avatar(text=name, size=46, shape=shape, status=status, color=color)
                            Text(label).size(12).muted()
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
Avatar(text: str = '', image: str | None = None, size: int = 36, shape: AvatarShapeValue | str = 'circle', status: AvatarStatusValue | str | None = None, color: ColorInput | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `text` | `str` | `''` | 显示的文本内容 |
| `image` | `str \| None` | `None` | 本地头像图片文件路径（可选） |
| `size` | `int` | `36` | 逻辑像素尺寸、抽屉宽高或字号大小 |
| `shape` | `AvatarShapeValue \| str` | `'circle'` | 头像形状（`'circle'` 圆形 | `'square'` 圆角方形） |
| `status` | `AvatarStatusValue \| str \| None` | `None` | 状态标识（步骤状态或头像在线状态） |
| `color` | `ColorInput \| None` | `None` | 指定语义色彩名或 `#RRGGBB` 颜色 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_text` | `.set_text(text: str)` | `Avatar` | 动态更新显示的文本内容 |
| `.set_status` | `.set_status(status: AvatarStatusValue \| str \| None = None)` | `Avatar` | 动态更新在线状态点或步骤状态 |
| `.visible` | `.visible(visible: bool = True)` | `Avatar` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Avatar` | 绑定鼠标悬停圆角气泡提示文案 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

