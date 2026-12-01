# Badge 状态徽标

6 种语义配色的全圆角状态胶囊标签。

---

## 何时使用

- 标注实例运行状态、版本号、权限角色或数量统计。

---

## 运行效果预览

![Badge 状态徽标](../../assets/screenshots/components/badge.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.badge`
- **独立源码**：[`examples/components/badge.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/badge.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Badge 徽标胶囊组件", width=620, height=250) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            Text("Badge 状态徽标胶囊").size(18).weight("bold")
            with Card(padding=18, gap=14, fill=True):
                Text("6 种内置语义变体（4×4 超采样全圆角胶囊）：").size(12).muted()
                with Flex.row(gap=10, align="center", fill=False):
                    Badge("Default", variant="default")
                    Badge("Secondary", variant="secondary")
                    Badge("Outline", variant="outline")
                    Badge("Success 正常", variant="success")
                    Badge("Warning 预警", variant="warning")
                    Badge("Danger 故障", variant="danger")

                Text("自定义小圆角方形徽标（.radius(4)）：").size(12).muted()
                with Flex.row(gap=10, align="center", fill=False):
                    Badge("v1.3.0-RC", variant="outline").radius(4)
                    Badge("PRODUCTION", variant="default").radius(4)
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
Badge(text: str, variant: BadgeVariantValue = 'default')
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `text` | `str` | *必填* | 显示的文本内容 |
| `variant` | `BadgeVariantValue` | `'default'` | 语义视觉变体风格 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.text` | `.text(text: str)` | `Badge` | 链式设置文本内容 |
| `.set_text` | `.set_text(text: str)` | `Badge` | 动态更新显示的文本内容 |
| `.i18n` | `.i18n(key: str, **params)` | `Badge` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.variant` | `.variant(variant: BadgeVariantValue)` | `Badge` | 动态切换语义视觉变体 |
| `.radius` | `.radius(radius: int)` | `Badge` | 自定义圆角逻辑像素半径 |
| `.visible` | `.visible(visible: bool = True)` | `Badge` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Badge` | 绑定鼠标悬停圆角气泡提示文案 |
| `.col_span` | `.col_span(span: int)` | `Badge` | 设置在父级 `Grid` 网格中横向跨越的列数 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

