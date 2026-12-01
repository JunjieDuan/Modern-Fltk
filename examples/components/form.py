"""Form 表单聚合控制器组件示例：展示多字段键值字典读写、批量校验规则与一键重置。

运行方式：
  python -m examples.components.form
"""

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
