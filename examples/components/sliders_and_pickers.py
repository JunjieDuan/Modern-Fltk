"""组件专题 07：滑块、双滑块区间、日历、日期/时间、颜色与文件/文件夹选择器
（Slider / RangeSlider / Calendar / DatePicker / TimePicker / ColorPicker / FilePicker / FolderPicker）

涵盖组件：
  - `Slider`：单值滑块（支持 `min`、`max`、`step` 与键盘方向键微调）。
  - `RangeSlider`：双滑块数值区间选择器，返回 `(low, high)` 元组并内置防交叉钳制。
  - `Calendar` & `DatePicker`：内嵌公历月视图日历与弹出式 ISO `'YYYY-MM-DD'` 日期选择器（支持 `min_date`/`max_date`）。
  - `TimePicker`：`'HH:MM'` / `'HH:MM:SS'` 多列滚动选时组件，内置本地化「此刻 / 确定」按钮。
  - `ColorPicker`：带色块预览、16 色预设色板、RGB 通道滑块与系统调色板兜底的取色器。
  - `FilePicker` & `FolderPicker`：桌面高频表单路径选择器，内置长路径智能居中省略、一键 `×` 清空与三语本地化浏览按钮。

运行方式：
  python -m examples.components.sliders_and_pickers
"""

from __future__ import annotations

from examples.components._runner import run_component_demo
from modernfltk import (
    App,
    Badge,
    Calendar,
    Card,
    ColorPicker,
    DatePicker,
    FilePicker,
    Flex,
    FolderPicker,
    Grid,
    Icon,
    RangeSlider,
    Spacer,
    Slider,
    Text,
    TimePicker,
    Window,
)


def build_demo(app: App) -> tuple[Window, ColorPicker, TimePicker]:
    """构建滑块与全系列日期/时间/颜色/路径选择器教学窗口。"""
    _ = app
    with Window(title="ModernFltk · 滑块与日期/时间/颜色/路径选择器教学", width=960, height=620) as win:
        with Flex.column(padding=18, gap=12, fill=True):
            with Flex.row(align="center", gap=10, fill=False):
                Icon("calendar", size=18, color="primary")
                Text("单/双滑块、日历、日期时间、颜色取色器与文件选择器").size(20).weight("bold")
                Spacer()
                picker_badge = Badge("选择值实时同步", variant="secondary")

            with Grid(columns=2, gap=14, fill=True):
                # 左栏：Slider + RangeSlider + 内联 Calendar
                with Card(padding=16, gap=10):
                    with Flex.row(align="center", gap=8, fill=False):
                        Text("1. Slider 单值滑块 & RangeSlider 双滑块区间").size(14).weight("bold")
                        Spacer()
                        vol_lbl = Badge("音量: 68%", variant="outline")
                    vol_slider = Slider(min=0.0, max=100.0, value=68.0, step=1.0)

                    with Flex.row(align="center", gap=8, fill=False):
                        Text("CPU 告警触发区间：").size(12).muted()
                        Spacer()
                        range_lbl = Badge("25% ~ 85%", variant="default")
                    cpu_range = RangeSlider(min=0.0, max=100.0, value=(25.0, 85.0), step=5.0)

                    Text("2. Calendar 内联公历月视图日历").size(14).weight("bold")
                    cal = Calendar(value="2026-12-01", min_date="2026-01-01", max_date="2027-12-31")

                # 右栏：DatePicker + TimePicker + ColorPicker + FilePicker + FolderPicker
                with Card(padding=16, gap=11):
                    Text("3. DatePicker & TimePicker 弹出式日期时间选择").size(14).weight("bold")
                    with Flex.row(gap=10, align="center", fill=False):
                        date_pk = DatePicker(value="2026-12-01").flex(1.0)
                        time_pk = TimePicker(value="14:30:00", seconds=True).flex(1.0)

                    Text("4. ColorPicker 主题强调色取色器").size(14).weight("bold")
                    with Flex.row(gap=10, align="center", fill=False):
                        color_pk = ColorPicker(value="#3B82F6").width(180)
                        color_preview = Text("当前选中色值: #3B82F6").size(13).mono().color("#3B82F6")

                    Text("5. FilePicker 文件选择 & FolderPicker 目录选择").size(14).weight("bold")
                    Text("自动处理超长路径首尾保留省略，右侧按钮随语言自动切换「浏览... / Browse... / 参照...」：").size(12).muted()
                    file_pk = FilePicker(
                        value="D:/workspace/models/deepseek-r1-q4_k_m.gguf",
                        filter="*.gguf\t*.safetensors",
                    )
                    folder_pk = FolderPicker(
                        value="D:/workspace/datasets/enterprise-knowledge-base",
                    )

    vol_slider.on_change(
        lambda _e: (
            vol_lbl.set_text(f"音量: {int(vol_slider.value)}%"),
            picker_badge.set_text(f"Slider = {int(vol_slider.value)}%"),
        )
    )

    def on_range_change() -> None:
        lo, hi = cpu_range.value
        range_lbl.set_text(f"{int(lo)}% ~ {int(hi)}%")
        picker_badge.set_text(f"Range = ({int(lo)}%, {int(hi)}%)")

    cpu_range.on_change(lambda _e: on_range_change())
    cal.on_change(lambda ev: (date_pk.set_value(str(ev.value)), picker_badge.set_text(f"Calendar = {ev.value}")))
    date_pk.on_change(lambda ev: (cal.set_value(str(ev.value)), picker_badge.set_text(f"DatePicker = {ev.value}")))
    time_pk.on_change(lambda ev: picker_badge.set_text(f"TimePicker = {ev.value}"))
    color_pk.on_change(
        lambda ev: (
            color_preview.set_text(f"当前选中色值: {ev.value}").color(str(ev.value)),
            picker_badge.set_text(f"Color = {ev.value}"),
        )
    )
    file_pk.on_change(lambda ev: picker_badge.set_text(f"文件: {ev.value or '已清空'}"))
    folder_pk.on_change(lambda ev: picker_badge.set_text(f"目录: {ev.value or '已清空'}"))
    return win, color_pk, time_pk


def main() -> None:
    app = App(theme="zinc-dark", locale="zh-CN")
    win, _cp, _tp = build_demo(app)
    run_component_demo(app, win)


if __name__ == "__main__":
    main()
