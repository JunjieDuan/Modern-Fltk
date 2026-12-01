# 04. 按钮与分段控制器

本专题介绍 `Button`、`PrimaryButton`、`SecondaryButton` 与 `SegmentedControl`。

![按钮与分段控制器运行截图](../assets/screenshots/04_buttons_and_actions.png)

- **交互示例运行**：`python -m examples.components.buttons_and_actions`
- **完整源码**：[`examples/components/buttons_and_actions.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/buttons_and_actions.py)

---

## `Button` / `PrimaryButton` / `SecondaryButton`

所有按钮均具备完整的五态交互反馈（`Normal` / `Hover` / `Pressed` / `Focus-Ring` / `Disabled`）与 4×4 超采样抗锯齿边缘。

### 五种视觉变体

```python
PrimaryButton("保存更改", icon="check")                 # 等价于 Button(..., variant="primary")
SecondaryButton("取消")                                 # 等价于 Button(..., variant="secondary")
Button("导出报表", variant="outline", icon="download")  # 细描边透明底按钮
Button("刷新", variant="ghost", icon="refresh")         # 工具栏无边框幽灵按钮
Button("彻底删除", variant="danger", icon="trash")      # 高危红色警示按钮
```

### 常用定制方法

| 方法 / 属性 | 说明 |
| :--- | :--- |
| `.icon(name: str \| None)` | 设置或移除前置矢量图标 |
| `.padding((pad_x, pad_y))` | 自定义按钮内部水平/垂直留白（如紧凑工具栏按钮 `.padding((10, 4))`） |
| `.radius(px: int)` | 自定义圆角半径（默认 `6px`；传入高度一半如 `.radius(18)` 即变为全胶囊按钮） |
| `.set_text(label)` / `.text` | 动态更新或读取按钮文本（自动重算固有宽度） |
| `.disabled(bool)` / `.is_disabled` | 启用或解除禁用状态 |
| `.on_click(cb)` / `.click()` | 绑定点击事件回调，或通过代码模拟触发一次点击 |

---

## `SegmentedControl` — 分段胶囊切换器

用于 2～6 个互斥视图/筛选维度之间的快速切换，支持鼠标点击与键盘左右方向键循环切换。

```python
seg = SegmentedControl(
    options=["实时 1m", "近 1 小时", "近 24 小时", "近 7 天"],
    value="近 1 小时",
).on_change(lambda ev: print("选中项:", ev.value, "索引:", ev.index))
```

| 方法 / 属性 | 说明 |
| :--- | :--- |
| `.value` -> `str` | 当前选中的选项文本 |
| `.selected_index` -> `int` | 当前选中的 0 基索引 |
| `.set_value(text)` / `.select(index)` | 编程式切换当前选中项 |
| `.padding(pad_x)` / `.radius(px)` | 调整每段水平内边距或胶囊圆角 |
| `.on_change(cb)` | 切换分段时触发（`ev.value` 为选中文本，`ev.index` 为索引） |
