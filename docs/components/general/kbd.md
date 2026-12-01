# Kbd 键盘按键

将快捷键字符串渲染为现代扁平键帽胶囊组的展示微组件。

---

## 何时使用

- 在功能入口旁、设置列表或帮助面板中直观提示如 `Ctrl+K`、`Shift+Alt+F` 等快捷键。

---

## 运行效果预览

![Kbd 键盘按键](../../assets/screenshots/components/kbd.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.kbd`
- **独立源码**：[`examples/components/kbd.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/kbd.py)

```python
from __future__ import annotations

from modernfltk import App, Card, Flex, Kbd, Separator, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    shortcuts = [
        ("打开全局命令面板", "Ctrl+K"),
        ("格式化当前代码文档", "Shift+Alt+F"),
        ("保存所有工作区更改", "Ctrl+S"),
        ("关闭当前模态浮层", "Esc"),
    ]

    with Window(title="Kbd 键盘按键组件", width=540, height=300) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("Kbd 快捷键键帽").size(18).weight("bold")
            with Card(padding=16, gap=10, fill=True):
                for idx, (desc, keys) in enumerate(shortcuts):
                    if idx > 0:
                        Separator()
                    with Flex.row(align="center", gap=10, fill=False):
                        Text(desc).size(13)
                        Spacer()
                        Kbd(keys)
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
Kbd(keys: str)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `keys` | `str` | *必填* | 快捷键组合字符串（如 `'Ctrl+K'`、`'Shift+Alt+F'`） |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_keys` | `.set_keys(keys: str)` | `Kbd` | 动态修改快捷键键帽组合文本 |
| `.visible` | `.visible(visible: bool = True)` | `Kbd` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Kbd` | 绑定鼠标悬停圆角气泡提示文案 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.keys` | `str` | 当前显示的组合键文本 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

