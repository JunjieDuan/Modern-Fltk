"""组件专题 06：布尔开关、单选组、下拉框、可搜索自动补全与多选标签下拉（Checkbox / Switch / RadioGroup / Select / ComboBox / MultiSelect）

涵盖组件：
  - `Checkbox`：抗锯齿圆角复选框与矢量对勾，支持键盘 Space 切换。
  - `Switch`：全圆角胶囊拨动开关（内置流畅圆润轨道与滑块）。
  - `RadioGroup`：水平或垂直互斥单选按钮组（4×4 MSAA 双同心圆环绘制）。
  - `Select`：基于窗口顶层 `WindowOverlayHost` 的圆角阴影下拉选择框。
  - `ComboBox`：支持实时子串模糊检索、匹配高亮、虚拟视口滚动与 `allow_custom=True` 自定义输入的下拉框。
  - `MultiSelect`：企业级可搜索多选下拉框，触发器内直接渲染可移除胶囊芯片、超出上限自动折叠为 `+N` 徽章，
    弹出层内置实时搜索框与「全选 / 清空」批量操作栏。

运行方式：
  python -m examples.components.selection_controls
"""

from __future__ import annotations

from examples.components._runner import run_component_demo
from modernfltk import (
    App,
    Badge,
    Card,
    Checkbox,
    ComboBox,
    Flex,
    Grid,
    Icon,
    MultiSelect,
    RadioGroup,
    Select,
    Separator,
    Spacer,
    Switch,
    Text,
    Window,
)


def build_demo(app: App) -> tuple[Window, MultiSelect, ComboBox]:
    """构建全品类选择控件教学窗口，并返回下拉实例便于截图展开态。"""
    _ = app
    with Window(title="ModernFltk · 选择与可搜索多选控件教学", width=940, height=580) as win:
        with Flex.column(padding=20, gap=14, fill=True):
            with Flex.row(align="center", gap=10, fill=False):
                Icon("check", size=18, color="primary")
                Text("复选框、胶囊开关、单选组与可搜索单选/多选下拉框").size(20).weight("bold")
                Spacer()
                state_badge = Badge("交互状态就绪", variant="secondary")

            with Grid(columns=2, gap=14, fill=True):
                # 左卡：Checkbox / Switch / RadioGroup
                with Card(padding=16, gap=12):
                    Text("1. Checkbox 复选框 & Switch 胶囊拨动开关").size(14).weight("bold")
                    with Flex.row(gap=18, align="center", fill=False):
                        cb_tls = Checkbox("强制开启 TLS 1.3 加密", checked=True)
                        cb_audit = Checkbox("记录审计追踪日志", checked=True)
                    with Flex.row(gap=18, align="center", fill=False):
                        sw_auto = Switch("崩溃后自动守护重启", checked=True)
                        sw_dark = Switch("跟随高对比度渲染", checked=False)

                    Separator()
                    Text("2. RadioGroup 互斥单选按钮组（横向 & 纵向）").size(14).weight("bold")
                    Text("部署环境级别（direction='row'）：").size(12).muted()
                    env_radio = RadioGroup(
                        options=["开发环境 Dev", "预发布 Staging", "生产集群 Prod"],
                        value="生产集群 Prod",
                        direction="row",
                        gap=16,
                    )
                    Text("数据备份策略（direction='column'）：").size(12).muted()
                    backup_radio = RadioGroup(
                        options=["每小时增量快照（推荐）", "每日全量冷备归档", "仅手动触发快照"],
                        value="每小时增量快照（推荐）",
                        direction="column",
                        gap=8,
                    )

                # 右卡：Select / ComboBox / MultiSelect
                with Card(padding=16, gap=12):
                    Text("3. Select 标准圆角下拉选择框").size(14).weight("bold")
                    Text("目标可用区（WindowOverlayHost 自绘圆角弹出层）：").size(12).muted()
                    region_sel = Select(
                        options=["cn-east-shanghai (上海)", "cn-north-beijing (北京)", "ap-northeast-tokyo (东京)", "eu-central-frankfurt (法兰克福)"],
                        value="cn-east-shanghai (上海)",
                    )

                    Text("4. ComboBox 可搜索自动补全下拉框（allow_custom=True）").size(14).weight("bold")
                    Text("检索预设模型或直接输入自定义模型 ID：").size(12).muted()
                    model_combo = ComboBox(
                        options=[
                            "deepseek-r1-32b",
                            "deepseek-v3-0324",
                            "qwen-2.5-coder-32b",
                            "claude-4-sonnet",
                            "gpt-5-mini",
                            "llama-3.3-70b-instruct",
                        ],
                        value="deepseek-r1-32b",
                        allow_custom=True,
                    )

                    Text("5. MultiSelect 可搜索多选标签下拉框").size(14).weight("bold")
                    Text("支持多选勾选、胶囊 × 快速剔除、超出 3 项自动显示 +N 汇总徽章与一键全选/清空：").size(12).muted()
                    role_ms = MultiSelect(
                        options=[
                            "cluster:read",
                            "cluster:deploy",
                            "metrics:export",
                            "audit:viewer",
                            "billing:admin",
                            "secret:rotate",
                        ],
                        values=["cluster:read", "cluster:deploy", "metrics:export", "audit:viewer"],
                        max_tags_shown=3,
                    )

                    ms_summary = Text(f"已选权限 ({len(role_ms.values)}): {', '.join(role_ms.values)}").size(12).color("primary")

    cb_tls.on_change(lambda ev: state_badge.set_text(f"TLS 1.3 = {ev.checked}"))
    cb_audit.on_change(lambda ev: state_badge.set_text(f"审计日志 = {ev.checked}"))
    sw_auto.on_change(lambda ev: state_badge.set_text(f"自动重启 = {ev.checked}"))
    sw_dark.on_change(lambda ev: state_badge.set_text(f"高对比度 = {ev.checked}"))
    env_radio.on_change(lambda ev: state_badge.set_text(f"环境 = {ev.value}"))
    backup_radio.on_change(lambda ev: state_badge.set_text(f"备份 = {ev.value}"))
    region_sel.on_change(lambda ev: state_badge.set_text(f"可用区 = {ev.value}"))
    model_combo.on_change(lambda ev: state_badge.set_text(f"模型 = {ev.value}"))
    role_ms.on_change(
        lambda _e: (
            ms_summary.set_text(f"已选权限 ({len(role_ms.values)}): {', '.join(role_ms.values) or '无'}"),
            state_badge.set_text(f"多选权限: {len(role_ms.values)} 项"),
        )
    )
    return win, role_ms, model_combo


def main() -> None:
    app = App(theme="zinc-dark", locale="zh-CN")
    win, _ms, _cb = build_demo(app)
    run_component_demo(app, win)


if __name__ == "__main__":
    main()
