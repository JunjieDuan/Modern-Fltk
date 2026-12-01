"""组件专题 05：文本输入、多行编辑、数值步进与多标签胶囊输入（Input / Textarea / NumberInput / TagInput）

涵盖组件：
  - `Input`：单行输入框，支持 `placeholder`、`password=True` 密码掩码、`readonly=True` 只读态、
    `mono=True` 等宽字体、实时 `on_change` 与回车 `on_submit` 回调。
  - `Textarea`：多行自动折行滚动文本编辑域，内置现代无箭头细滚动条。
  - `NumberInput`：带右侧 `-` / `+` 步进按钮的数值输入框，支持 `min` / `max` 范围钳制与 `precision` 小数精度。
  - `TagInput`：流式折行多标签胶囊输入框，支持输入回车/逗号追加标签、`Backspace` 删除末标签与点击 `×` 移除。

运行方式：
  python -m examples.components.text_and_tag_inputs
"""

from __future__ import annotations

from examples.components._runner import run_component_demo
from modernfltk import (
    App,
    Badge,
    Card,
    Flex,
    Grid,
    Icon,
    Input,
    NumberInput,
    SecondaryButton,
    Spacer,
    TagInput,
    Text,
    Textarea,
    Window,
)


def build_demo(app: App) -> Window:
    """构建文本、数值与多标签输入组件教学窗口。"""
    _ = app
    with Window(title="ModernFltk · 文本与多标签输入组件教学", width=920, height=580) as win:
        with Flex.column(padding=20, gap=14, fill=True):
            with Flex.row(align="center", gap=10, fill=False):
                Icon("edit", size=18, color="primary")
                Text("单行输入、密码框、多行文本域、数值步进与标签胶囊").size(20).weight("bold")
                Spacer()
                live_badge = Badge("实时监听已开启", variant="success")

            with Grid(columns=2, gap=14, fill=True):
                # 左栏：Input 各种模式 + NumberInput
                with Card(padding=16, gap=10):
                    Text("1. Input 单行输入框（常规 / 密码 / 等宽只读）").size(14).weight("bold")
                    Text("用户名（实时触发 on_change，按 Enter 触发 on_submit）：").size(12).muted()
                    user_in = Input(value="junjie.duan", placeholder="输入开发者账号...")

                    Text("访问密钥（password=True 掩码保护）：").size(12).muted()
                    pwd_in = Input(value="mfltk-secret-2026", placeholder="输入密码...", password=True)

                    Text("服务端点（mono=True + readonly=True）：").size(12).muted()
                    Input(value="https://api.internal.example.com/v1", readonly=True, mono=True)

                    Text("2. NumberInput 步进数值框（整数并发数 & 浮点采样率）").size(14).weight("bold")
                    with Flex.row(gap=12, align="center", fill=False):
                        Text("最大工作线程:").size(12).muted()
                        workers_num = NumberInput(value=8, min=1, max=64, step=1, precision=0).width(126)
                        Spacer()
                        Text("温度系数:").size(12).muted()
                        temp_num = NumberInput(value=0.70, min=0.0, max=2.0, step=0.05, precision=2).width(126)

                # 右栏：TagInput 多标签胶囊 + Textarea 多行编辑
                with Card(padding=16, gap=10):
                    with Flex.row(align="center", gap=8, fill=False):
                        Text("3. TagInput 多标签胶囊输入框").size(14).weight("bold")
                        Spacer()
                        add_tag_btn = SecondaryButton("+ 追加示例标签").padding((8, 4)).height(28)

                    Text("输入文字按 Enter 或半角逗号生成胶囊，点击胶囊右侧 × 可单独删除：").size(12).muted()
                    tag_in = TagInput(
                        tags=["Rust", "PyO3", "FLTK", "Cross-Platform", "4x4-MSAA"],
                        placeholder="输入新标签后按回车...",
                        max_tags=10,
                    )

                    Text("4. Textarea 多行可滚动文本编辑域").size(14).weight("bold")
                    notes_area = (
                        Textarea(
                            value=(
                                "ModernFltk 输入组件支持完整的系统剪贴板（Ctrl+C / Ctrl+V）、\n"
                                "中日韩原生输入法（IME）光标候选窗跟随，以及统一 .invalid(True) 表单红框校验态。"
                            ),
                            placeholder="在此输入多行项目备注...",
                        )
                        .flex(1.0)
                    )

    user_in.on_change(lambda ev: live_badge.set_text(f"账号变更: {ev.value}"))
    user_in.on_submit(lambda ev: live_badge.set_text(f"回车提交: {ev.value}"))
    pwd_in.on_change(lambda ev: live_badge.set_text(f"密钥长度: {len(str(ev.value or ''))} 字符"))
    workers_num.on_change(lambda _e: live_badge.set_text(f"线程数 = {int(workers_num.value)}"))
    temp_num.on_change(lambda _e: live_badge.set_text(f"温度系数 = {temp_num.value:.2f}"))
    tag_in.on_change(lambda _e: live_badge.set_text(f"当前标签数: {len(tag_in.tags)} 个"))
    add_tag_btn.on_click(
        lambda _e: (
            tag_in.add_tag(f"Tag-{len(tag_in.tags) + 1}"),
            live_badge.set_text(f"当前标签数: {len(tag_in.tags)} 个"),
        )
    )
    notes_area.on_change(lambda ev: live_badge.set_text(f"备注字数: {len(str(ev.value or ''))}"))
    return win


def main() -> None:
    app = App(theme="zinc-dark", locale="zh-CN")
    win = build_demo(app)
    run_component_demo(app, win)


if __name__ == "__main__":
    main()
