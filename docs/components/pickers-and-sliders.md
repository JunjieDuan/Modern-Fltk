# 07. 滑块与日期/时间/颜色/路径选择器

本专题涵盖 `Slider`、`RangeSlider`、`Calendar`、`DatePicker`、`TimePicker`、`ColorPicker`、`FilePicker` 与 `FolderPicker`。

![滑块与选择器运行截图](../assets/screenshots/07_sliders_and_pickers.png)

- **交互示例运行**：`python -m examples.components.sliders_and_pickers`
- **完整源码**：[`examples/components/sliders_and_pickers.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/sliders_and_pickers.py)

---

## `Slider` & `RangeSlider` — 单值与双端点区间滑块

```python
# 单值滑块：.value 返回 float
vol = Slider(min=0.0, max=100.0, value=68.0, step=1.0).on_change(
    lambda _e: print("当前音量:", vol.value)
)

# 双端点区间滑块：.value 返回 tuple[float, float]，内置防交叉钳制
cpu_range = RangeSlider(min=0.0, max=100.0, value=(25.0, 85.0), step=5.0).on_change(
    lambda _e: print("告警区间:", cpu_range.value)
)
```

---

## `Calendar` & `DatePicker` — 公历日历与弹出日期选择

统一使用 ISO 标准日期字符串 `'YYYY-MM-DD'`，内置闰年校验、前后翻月及 `min_date` / `max_date` 可选日期范围限制：

```python
# 内联月历面板
cal = Calendar(value="2026-12-01", min_date="2026-01-01", max_date="2027-12-31")

# 单行表单弹出式日期选择器（支持 FormField .invalid(True) 红框态）
dp = DatePicker(value="2026-12-01", placeholder="选择上线日期...")
```

---

## `TimePicker` — 滚动胶囊时间选择器

支持 `'HH:MM'` 二列模式或 `'HH:MM:SS'` 三列精确到秒模式（`seconds=True`），底部内置三语自适应的「此刻 / 确定」按钮：

```python
tp = TimePicker(value="14:30:00", seconds=True, step_minutes=5).on_change(
    lambda ev: print("选中时间:", ev.value)
)
```

---

## `ColorPicker` — 主题色板与 RGB 取色器

触发按钮左侧直接展示当前色块，点击弹出 **16 色精选预设色板 + R/G/B 三通道滑块 + 系统原生调色盘按钮**：

```python
cp = ColorPicker(
    value="#3B82F6",
    presets=["#3B82F6", "#10B981", "#F59E0B", "#EF4444", "#8B5CF6", "#EC4899"],
).on_change(lambda ev: print("HEX 色值:", ev.value))
```

---

## `FilePicker` & `FolderPicker` — 路径选择表单控件

无需自己手动拼凑「只读输入框 + 浏览按钮 + 清空图标」，开箱即享长路径中间省略（保留磁盘根与末尾文件名）、一键 `×` 清除与三语本地化浏览按钮：

```python
# mode 支持 "open"（打开已有文件）或 "save"（选择保存路径）
model_file = FilePicker(
    value="",
    mode="open",
    filter="*.gguf\t*.safetensors",
    directory="D:/models",
).on_change(lambda ev: print("文件路径:", ev.value))

output_dir = FolderPicker(
    value="D:/datasets/output",
).on_change(lambda ev: print("输出目录:", ev.value))
```
