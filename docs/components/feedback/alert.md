# Alert 警告提示横幅

带左侧语义强调色条的页面内静态提示横幅（支持 `info` / `success` / `warning` / `danger`）。

---

## 何时使用

- 在表单顶部或模块上方醒目展示持久性的风险提示或操作指引。

---

## 运行效果预览

![Alert 警告提示横幅](../../assets/screenshots/components/alert.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.alert`
- **独立源码**：[`examples/components/alert.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/alert.py)

```python
from __future__ import annotations

from modernfltk import Alert, App, Flex, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Alert 警告提示横幅", width=620, height=340) as win:
        with Flex.column(padding=20, gap=10, fill=True):
            Alert("版本更新提示 (info)", "系统将于今晚 02:00 进行无感滚动升级。", variant="info")
            Alert("备份校验完成 (success)", "全部 128 个增量数据分片哈希值比对一致。", variant="success")
            Alert("磁盘容量预警 (warning)", "日志挂载点剩余空间不足 18%，建议清理归档。", variant="warning")
            Alert("连接中断告警 (danger)", "无法连接从库节点 10.0.8.14:5432，已切换只读保护。", variant="danger")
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
Alert(title: str, description: str = '', variant: AlertVariantValue = 'default')
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `title` | `str` | *必填* | 标题文本 |
| `description` | `str` | `''` | 辅助说明或描述文案 |
| `variant` | `AlertVariantValue` | `'default'` | 语义视觉变体风格 |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.title` | `.title(title: str)` | `Alert` | 链式设置标题文字 |
| `.set_title` | `.set_title(title: str)` | `Alert` | 动态修改标题文字 |
| `.description` | `.description(description: str)` | `Alert` | 链式设置详细描述文案 |
| `.set_description` | `.set_description(description: str)` | `Alert` | 动态修改详细描述文案 |
| `.i18n` | `.i18n(title_key: str, desc_key: str \| None = None, **params)` | `Alert` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.variant` | `.variant(variant: AlertVariantValue)` | `Alert` | 动态切换语义视觉变体 |
| `.width` | `.width(width: int)` | `Alert` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Alert` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.visible` | `.visible(visible: bool = True)` | `Alert` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Alert` | 绑定鼠标悬停圆角气泡提示文案 |
| `.col_span` | `.col_span(span: int)` | `Alert` | 设置在父级 `Grid` 网格中横向跨越的列数 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

