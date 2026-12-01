# 05. 文本、数值与多标签胶囊输入

本专题涵盖表单中最常用的四类编辑输入控件：`Input`、`Textarea`、`NumberInput` 与 `TagInput`。所有输入控件均支持 `.invalid(True)` 校验报错红框态与原生系统输入法（IME）。

![文本与多标签输入运行截图](../assets/screenshots/05_text_and_tag_inputs.png)

- **交互示例运行**：`python -m examples.components.text_and_tag_inputs`
- **完整源码**：[`examples/components/text_and_tag_inputs.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/text_and_tag_inputs.py)

---

## `Input` — 单行文本与密码输入框

| 构造参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `value` | `str` | `""` | 初始文本值 |
| `placeholder` | `str` | `""` | 为空且未聚焦时的浅灰提示语 |
| `password` | `bool` | `False` | 是否开启圆点掩码密码模式 |
| `readonly` | `bool` | `False` | 只读模式（允许选中复制，禁止编辑修改） |
| `mono` | `bool` | `False` | 使用等宽代码字体渲染（适合输入 URL、正则表达式、API Key） |

**核心方法与事件**：

- `.value` / `.set_value(str)`：读取或更新当前输入内容。
- `.on_change(cb)`：每次字符变更时实时触发（`ev.value` 为最新字符串）。
- `.on_submit(cb)`：用户在输入框内按下 `Enter` 回车键时触发（非常适合搜索框或聊天发送框！）。
- `.invalid(bool)` / `.radius(px)` / `.i18n_placeholder(key)`。

---

## `Textarea` — 多行自动折行滚动编辑域

```python
editor = Textarea(
    value="初始多行备注...",
    placeholder="请输入详细说明...",
    readonly=False,
    wrap=True,
    mono=False,
).height(140).on_change(lambda ev: print("当前字数:", len(str(ev.value or ""))))
```

---

## `NumberInput` — 步进数值输入框

右侧集成抗锯齿 `-` / `+` 步进按钮，同时支持直接键盘输入与上下方向键调节，失焦自动执行范围钳制与小数位数格式化：

```python
# 整数步进（1 ~ 64）
workers = NumberInput(value=8, min=1, max=64, step=1, precision=0).width(130)

# 两位小数步进（0.00 ~ 2.00）
temperature = NumberInput(value=0.70, min=0.0, max=2.0, step=0.05, precision=2).width(130)
```

读取当前数值直接访问 `workers.value`（返回 `float`）。

---

## `TagInput` — 多标签胶囊输入框

用于关键词、技术栈标签、收件人列表等多值录入场景，胶囊超出单行宽度时**自动流式折行撑高容器**：

- 用户输入文字后按 **`Enter`** 或半角逗号 **`,`** 自动去重生成圆角胶囊；
- 输入框为空时按 **`Backspace`** 自动弹出末尾胶囊；
- 点击任意胶囊右侧 **`×`** 单独移除该标签。

```python
tags = TagInput(
    tags=["Rust", "PyO3", "Desktop"],
    placeholder="输入标签按回车追加...",
    max_tags=10,
).on_change(lambda ev: print("最新标签列表:", ev.value))

# 编程式增删查
tags.add_tag("MSAA").remove_tag("Desktop")
print(tags.tags)  # ['Rust', 'PyO3', 'MSAA']
```
