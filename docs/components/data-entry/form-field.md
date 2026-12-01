# FormField 表单项与校验

统一封装必填星号标签、输入控件、辅助说明与动态错误提示的自适应测高容器。

---

## 何时使用

- 构建需要字段说明与提交红框校验反馈的标准业务表单。

---

## 运行效果预览

![FormField 表单项与校验](../../assets/screenshots/components/form_field.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.form_field`
- **独立源码**：[`examples/components/form_field.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/form_field.py)

```python
from __future__ import annotations

from modernfltk import App, Card, Flex, FormField, Input, PrimaryButton, SecondaryButton, Spacer, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="FormField 表单校验组件", width=580, height=350) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Card(padding=18, gap=12, fill=True):
                with FormField(
                    label="服务集群标识",
                    description="仅允许小写字母、数字与短横线（至少 4 个字符）",
                    error="格式错误：不能包含空格或大写字母",
                    required=True,
                ) as slug_field:
                    slug_in = Input(value="Prod Cluster 01")

                with FormField(
                    label="告警接收邮箱",
                    description="用于接收 P0 级故障实时推送",
                    required=True,
                ) as mail_field:
                    mail_in = Input(value="oncall@modernfltk.dev")

                Spacer()
                with Flex.row(gap=8, justify="end", fill=False):
                    fix_btn = SecondaryButton("填入合法示例")
                    check_btn = PrimaryButton("执行表单校验", icon="check")

    def validate() -> None:
        val = slug_in.value.strip()
        if len(val) < 4 or " " in val or val.lower() != val:
            slug_field.set_error("格式错误：不能包含空格或大写字母")
        else:
            slug_field.clear_error()

        if "@" not in mail_in.value:
            mail_field.set_error("请输入合法的企业邮箱地址")
        else:
            mail_field.clear_error()

    def autofill() -> None:
        slug_in.set_value("prod-cluster-01")
        validate()

    fix_btn.on_click(lambda _e: autofill())
    check_btn.on_click(lambda _e: validate())
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
```

---

## API 参考

!!! tip "支持 `with` 上下文管理器"
    `FormField` 是容器组件，可使用 `with FormField(...):` 自动挂载内部声明的所有子组件。

### 构造函数

```python
FormField(label: str = '', description: str = '', error: str | None = None, required: bool = False)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `label` | `str` | `''` | 显示的标签或按钮文字 |
| `description` | `str` | `''` | 辅助说明或描述文案 |
| `error` | `str \| None` | `None` | 初始校验错误提示（传入字符串时自动标红） |
| `required` | `bool` | `False` | 是否为必填字段（自动在标题旁渲染红色星号 `*`） |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.set_label` | `.set_label(label: str)` | `FormField` | 动态修改标签文字 |
| `.set_description` | `.set_description(description: str)` | `FormField` | 动态修改详细描述文案 |
| `.set_error` | `.set_error(error: str \| None = None)` | `FormField` | 设置字段校验报错文案并自动联动子控件 `.invalid(True)` 红框 |
| `.clear_error` | `.clear_error()` | `FormField` | 清除校验错误提示并恢复子控件正常边框 |
| `.i18n` | `.i18n(label_key: str, desc_key: str \| None = None, **params)` | `FormField` | 声明式绑定多国语词条键，切换语言时自动原地刷新文案并重算宽高 |
| `.i18n_error` | `.i18n_error(error_key: str, **params)` | `FormField` | 将表单校验错误文案绑定至多国语词条键 |
| `.width` | `.width(width: int)` | `FormField` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.flex` | `.flex(weight: float)` | `FormField` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `FormField` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.visible` | `.visible(visible: bool = True)` | `FormField` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.error` | `str \| None` | 表单项当前显示的报错文案（无错误时为 `None`） |
| `.has_error` | `bool` | 表单项当前是否存在校验错误 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

