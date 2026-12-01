# Separator 分割线

1px 语义边框色的水平或垂直视觉分隔线。

---

## 何时使用

- 切分卡片上下区块（`Separator.horizontal()`）或工具栏按钮组（`Separator.vertical()`）。

---

## 运行效果预览

![Separator 分割线](../../assets/screenshots/components/separator.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.separator`
- **独立源码**：[`examples/components/separator.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/separator.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Button, Card, Flex, Separator, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Separator 分割线组件", width=580, height=260) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Card(padding=18, gap=12, fill=True):
                Text("ModernFltk 渲染引擎").size(16).weight("bold")
                Text("基于 Rust 安全封装与 4×4 超采样抗锯齿自绘管线。").size(13).muted()

                # 水平 1px 分割线
                Separator.horizontal()

                # 行内垂直 1px 分割线
                with Flex.row(align="center", gap=12, height=28, fill=False):
                    Badge("Rust 1.80+", variant="secondary")
                    Separator.vertical()
                    Badge("Python 3.10+", variant="secondary")
                    Separator.vertical()
                    Button("查看文档", variant="ghost").padding((8, 3)).height(26)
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
Separator(orientation: SeparatorOrientationValue = 'horizontal')
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `orientation` | `SeparatorOrientationValue` | `'horizontal'` | 朝向（`'horizontal'` 水平 | `'vertical'` 垂直） |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `Separator.horizontal` | `Separator.horizontal()` | `Separator` | 构造 1px 水平分割线 |
| `Separator.vertical` | `Separator.vertical()` | `Separator` | 构造 1px 垂直分割线 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

