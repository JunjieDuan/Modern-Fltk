"""组件专题 08：声明式表单校验与双列表穿梭框（FormField / Transfer）

涵盖组件：
  - `FormField`：表单字段包装容器，自动排版必填红星标签（`required=True`）、输入控件槽位、
    灰色辅助说明（`description`）与动态红色报错提示（`set_error` / `clear_error`）。
    调用 `field.set_error("...")` 时，会自动联动内部子控件进入 `.invalid(True)` 红框高亮态，并动态重排父容器高度！
  - `Transfer`：企业级双列表穿梭框（如 RBAC 权限分配、数据集列筛选），左右面板均内置实时搜索过滤、
    勾选计数徽章与中部 `>` / `>>` / `<` / `<<` 双向穿梭按钮。

运行方式：
  python -m examples.components.form_and_transfer
"""

from __future__ import annotations

from examples.components._runner import run_component_demo
from modernfltk import (
    App,
    Badge,
    Card,
    ComboBox,
    Flex,
    FormField,
    Grid,
    Icon,
    Input,
    MultiSelect,
    PrimaryButton,
    SecondaryButton,
    Spacer,
    Text,
    Toast,
    Transfer,
    Window,
)


def build_demo(app: App) -> Window:
    """构建表单红框校验联动与双栏穿梭框教学窗口。"""
    _ = app
    with Window(title="ModernFltk · 表单校验与双栏穿梭框教学", width=980, height=610) as win:
        with Flex.column(padding=18, gap=14, fill=True):
            with Flex.row(align="center", gap=10, fill=False):
                Icon("check", size=18, color="primary")
                Text("FormField 声明式表单校验 & Transfer 双列表权限穿梭框").size(20).weight("bold")
                Spacer()
                status_badge = Badge("演示：包含 2 项待修复校验错误", variant="danger")

            with Grid(columns=2, gap=14, fill=True):
                # 左卡：FormField 校验反馈与动态高度重排
                with Card(padding=16, gap=12):
                    Text("1. FormField 必填红星、说明文案与 .invalid() 红框联动").size(14).weight("bold")

                    with FormField(
                        label="服务集群标识 (Cluster Slug)",
                        description="仅允许小写字母、数字与短横线（至少 4 个字符）",
                        error="格式非法：不能包含空格或大写字母，请修改后点击校验",
                        required=True,
                    ) as slug_field:
                        slug_in = Input(value="Prod Cluster 01")

                    with FormField(
                        label="主负责人企业邮箱",
                        description="用于接收 P0 级告警通知与证书到期提醒",
                        required=True,
                    ) as email_field:
                        email_in = Input(value="sre-lead@modernfltk.dev")

                    with FormField(
                        label="部署目标区域",
                        description="支持可搜索自动补全选择",
                        required=True,
                    ) as region_field:
                        region_cb = ComboBox(
                            options=["cn-shanghai-prod", "cn-beijing-dr", "ap-tokyo-edge", "eu-frankfurt-core"],
                            value="cn-shanghai-prod",
                        )

                    with FormField(
                        label="必选合规审计标签",
                        description="生产环境至少绑定 1 项安全合规标准",
                        error="请至少选择 1 项安全合规基线标签",
                        required=True,
                    ) as tag_field:
                        compliance_ms = MultiSelect(
                            options=["ISO-27001", "SOC2-TypeII", "GDPR", "等保三级", "PCI-DSS"],
                            values=[],
                        )

                    Spacer()
                    with Flex.row(gap=8, justify="end", fill=False):
                        fill_valid_btn = SecondaryButton("一键填入合法数据")
                        validate_btn = PrimaryButton("执行表单校验", icon="check")

                # 右卡：Transfer 双列表可搜索穿梭框
                with Card(padding=16, gap=10):
                    with Flex.row(align="center", gap=8, fill=False):
                        Text("2. Transfer 可搜索双列表穿梭框").size(14).weight("bold")
                        Spacer()
                        transfer_badge = Badge("已授权: 3 项", variant="default")

                    Text("支持左右独立关键字过滤、批量全选穿梭以及与 FormField 红框校验联动：").size(12).muted()

                    with FormField(
                        label="RBAC 细粒度策略分配",
                        description="从左栏勾选待分配权限后点击 `>` 移入右栏已生效列表",
                        required=True,
                    ) as transfer_field:
                        rbac_transfer = Transfer(
                            options=[
                                "nodes:view",
                                "nodes:drain",
                                "pods:exec",
                                "pods:logs",
                                "secrets:rotate",
                                "ingress:publish",
                                "metrics:export",
                                "audit:download",
                            ],
                            selected=["nodes:view", "pods:logs", "metrics:export"],
                            titles=("可选策略池", "已生效策略"),
                            searchable=True,
                        ).height(340)

    def run_validation() -> None:
        errors = 0
        slug = slug_in.value.strip()
        if len(slug) < 4 or " " in slug or slug.lower() != slug:
            slug_field.set_error("格式非法：不能包含空格或大写字母，且长度需 >= 4")
            errors += 1
        else:
            slug_field.clear_error()

        if "@" not in email_in.value:
            email_field.set_error("请输入包含 @ 的有效企业邮箱")
            errors += 1
        else:
            email_field.clear_error()

        if not region_cb.value:
            region_field.set_error("请选择目标部署区域")
            errors += 1
        else:
            region_field.clear_error()

        if not compliance_ms.values:
            tag_field.set_error("请至少选择 1 项安全合规基线标签")
            errors += 1
        else:
            tag_field.clear_error()

        if not rbac_transfer.selected:
            transfer_field.set_error("至少需要授予 1 项 RBAC 策略")
            errors += 1
        else:
            transfer_field.clear_error()

        if errors == 0:
            status_badge.variant("success").set_text("校验通过 · 所有字段合法")
            Toast.show(win, "表单校验全部通过！配置已就绪。", variant="success")
        else:
            status_badge.variant("danger").set_text(f"校验未通过 · 共 {errors} 处错误")

    def autofill_valid() -> None:
        slug_in.set_value("prod-cluster-01")
        email_in.set_value("sre-lead@modernfltk.dev")
        compliance_ms.set_values(["ISO-27001", "等保三级"])
        if not rbac_transfer.selected:
            rbac_transfer.set_value(["nodes:view", "pods:logs"])
        run_validation()

    rbac_transfer.on_change(
        lambda _e: transfer_badge.set_text(f"已授权: {len(rbac_transfer.selected)} 项")
    )
    validate_btn.on_click(lambda _e: run_validation())
    fill_valid_btn.on_click(lambda _e: autofill_valid())
    return win


def main() -> None:
    app = App(theme="zinc-dark", locale="zh-CN")
    win = build_demo(app)
    run_component_demo(app, win)


if __name__ == "__main__":
    main()
