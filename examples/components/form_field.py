"""FormField 表单项与校验容器示例：展示必填红星、辅助说明与 .invalid(True) 红框错误联动。

运行方式：
  python -m examples.components.form_field
"""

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
