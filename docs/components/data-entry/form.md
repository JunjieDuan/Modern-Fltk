# Form 表单聚合控制器

聚合协调多字段表单数据的控制器组件，提供一键读取全表字典（`.values`）、字典批量回填（`.set_values`）、恢复初始快照（`.reset`）以及联动 `FormField` 红框提示的声明式批量校验（`.validate` / `.submit`）。

---

## 何时使用

- 当页面、模态框或抽屉中包含 3 个及以上表单控件（`Input`、`Select`、`ComboBox`、`MultiSelect`、`Checkbox`、`Switch`、`DatePicker`、`RangeSlider`、`Transfer` 等），希望通过一个 `dict[str, Any]` 统一获取或回填全部字段值，避免逐个手写读写样板代码时。
- 需要在点击提交按钮时一次性执行全表必填检查（`required=True`）与自定义规则校验（`validator`），并自动触发所有不合法字段的 `FormField` 错误提示与 `.invalid(True)` 红框高亮时。

---

## 运行效果预览

![Form 表单聚合控制器](../../assets/screenshots/components/form.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.form`
- **独立源码**：[`examples/components/form.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/form.py)

```python
from __future__ import annotations

from modernfltk import (
    App,
    Badge,
    Button,
    Card,
    Checkbox,
    Flex,
    Form,
    FormField,
    Input,
    MultiSelect,
    PrimaryButton,
    SecondaryButton,
    Spacer,
    Text,
    Toast,
    Window,
)


def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Form 表单聚合控制器", width=640, height=430) as win:
        with Flex.column(padding=20, gap=12, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Form 多字段聚合校验与字典序列化").size(18).weight("bold")
                Spacer()
                state_badge = Badge("支持 values / set_values / reset", variant="secondary")

            with Card(padding=18, gap=10, fill=True):
                with FormField(label="集群名称", required=True) as name_ff:
                    name_in = Input(value="prod-shanghai-01")

                with FormField(label="管理员邮箱", required=True) as email_ff:
                    email_in = Input(value="ops@modernfltk.dev")

                with FormField(label="授权角色组", required=True) as roles_ff:
                    roles_ms = MultiSelect(
                        options=["cluster:admin", "metrics:read", "logs:export", "audit:viewer"],
                        values=["cluster:admin", "metrics:read"],
                    )

                agree_cb = Checkbox("我已阅读并确认生产环境变更安全规范", checked=True)

                Spacer()
                with Flex.row(gap=8, justify="end", fill=False):
                    bad_btn = Button("填入非法测试值", variant="outline")
                    reset_btn = SecondaryButton("一键重置 (.reset)")
                    submit_btn = PrimaryButton("校验并提交 (.submit)", icon="check")

    form = (
        Form()
        .bind(
            "cluster",
            name_in,
            field=name_ff,
            required=True,
            validator=lambda v: None if len(str(v).strip()) >= 4 and " " not in str(v) else "至少 4 个字符且不含空格",
        )
        .bind(
            "email",
            email_in,
            field=email_ff,
            required=True,
            validator=lambda v: None if "@" in str(v) else "请输入合法的企业邮箱",
        )
        .bind("roles", roles_ms, field=roles_ff, required=True)
        .bind("agreed", agree_cb, required=True)
        .on_submit(
            lambda data: (
                state_badge.variant("success").set_text(f"提交成功: {data['cluster']}"),
                Toast.show(win, f"已提交表单字典：{len(data)} 个字段", variant="success"),
            )
        )
    )

    def inject_bad() -> None:
        form.set_values({"cluster": "a b", "email": "bad-mail", "roles": [], "agreed": False})
        form.validate()
        state_badge.variant("danger").set_text(f"发现 {len(form.errors)} 项校验错误")

    bad_btn.on_click(lambda _e: inject_bad())
    reset_btn.on_click(
        lambda _e: (form.reset(), state_badge.variant("secondary").set_text("已恢复初始快照"))
    )
    submit_btn.on_click(
        lambda _e: None
        if form.submit()
        else state_badge.variant("danger").set_text(f"校验未通过 ({len(form.errors)} 处错误)")
    )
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
Form()
```

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.bind` | `.bind(key: str, widget: Any, field: FormField \| None = None, required: bool = False, required_message: str \| None = None, validator: FormValidator \| None = None)` | `Form` | 将指定输入控件绑定到键名 `key`（同时记录当前值作为 `.reset()` 初始快照），可选关联外层 `FormField`、必填检查与自定义校验函数（返回 `None`/`True` 表示合法，返回错误字符串或 `False` 表示不合法） |
| `.unbind` | `.unbind(key: str)` | `Form` | 解除指定键名的字段绑定 |
| `.get_values` | `.get_values()` | `dict[str, Any]` | 读取所有已绑定控件的当前值字典 |
| `.get` | `.get(key: str, default: Any = None)` | `Any` | 读取单个字段的当前值 |
| `.set_values` | `.set_values(values: Mapping[str, Any], clear_errors: bool = True)` | `Form` | 使用字典批量回填更新已绑定控件的值，默认同时清除旧错误状态 |
| `.validate` | `.validate()` | `bool` | 依次校验所有字段并自动同步 `FormField` 红框提示与 `.errors` 字典，全部合法返回 `True` |
| `.clear_errors` | `.clear_errors()` | `Form` | 清除所有字段的错误提示与红框状态 |
| `.reset` | `.reset()` | `Form` | 将所有已绑定控件恢复至 `.bind()` 时的初始值并清空错误 |
| `.submit` | `.submit()` | `bool` | 先调用 `.validate()`，若全部合法则以当前全表字典调用 `.on_submit` 回调并返回 `True` |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_submit(callback)` | `Form` | 调用 `.submit()` 且全表校验通过时触发，参数为 `dict[str, Any]` |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.values` | `dict[str, Any]` | 等价于 `.get_values()`，返回当前全表键值字典 |
| `.errors` | `dict[str, str]` | 最近一次 `.validate()` 产生的 `{字段键名: 错误原因}` 字典 |
| `.is_valid` | `bool` | 当前是否存在未清除的校验错误 |
| `.keys` | `list[str]` | 按绑定顺序返回所有字段键名列表 |
