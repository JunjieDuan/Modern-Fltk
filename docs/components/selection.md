# 06. 布尔开关、单选与可搜索单选/多选下拉

本专题涵盖 `Checkbox`、`Switch`、`RadioGroup`、`Select`、`ComboBox` 与企业级 `MultiSelect`。所有下拉弹出层均由窗口级 `WindowOverlayHost` 承载，突破子容器裁剪边界且具备圆角阴影与丝滑滚动。

=== "常规闭合态总览"

    ![选择控件总览截图](../assets/screenshots/06_selection_controls.png)

=== "`MultiSelect` 展开检索与批量操作态"

    ![MultiSelect 展开态截图](../assets/screenshots/06_multiselect_open.png)

- **交互示例运行**：`python -m examples.components.selection_controls`
- **完整源码**：[`examples/components/selection_controls.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/selection_controls.py)

---

## `Checkbox` & `Switch` — 复选框与胶囊拨动开关

两者 API 完全对称，均通过 `.checked` 读取布尔值，并在 `on_change` 事件中通过 `ev.checked` 返回最新状态：

```python
cb = Checkbox("启用自动备份", checked=True).on_change(lambda ev: print(ev.checked))
sw = Switch("开启硬件加速", checked=False).on_change(lambda ev: print(ev.checked))

cb.toggle()
sw.set_checked(True)
```

---

## `RadioGroup` — 互斥单选按钮组

使用 4×4 MSAA 双同心圆环自绘，跨 Windows / macOS / Linux 视觉完全统一：

```python
rg = RadioGroup(
    options=["开发环境", "预发布环境", "生产环境"],
    value="生产环境",
    direction="row",  # "row" 水平排列 | "column" 垂直排列
    gap=16,
).on_change(lambda ev: print("选中:", ev.value, "索引:", ev.index))
```

---

## `Select` — 标准圆角下拉选择框

适用于选项固定且数量适中（3～15 项）的单选场景：

```python
sel = Select(
    options=["上海一区", "北京二区", "东京边缘"],
    value="上海一区",
    placeholder="请选择可用区...",
).on_change(lambda ev: print("选中:", sel.value))
```

---

## `ComboBox` — 可搜索自动补全下拉框

适用于成百上千个选项的检索单选（内置 $O(1)$ 视口虚拟列表与匹配子串高亮），或允许用户自由输入不在列表中的值（`allow_custom=True`）：

```python
cb = ComboBox(
    options=["deepseek-r1-32b", "qwen-2.5-coder", "claude-4-sonnet"],
    value="deepseek-r1-32b",
    allow_custom=True,  # 允许输入自定义模型名
    clearable=True,     # 右侧显示一键 × 清空图标
    max_visible=8,
).on_change(lambda ev: print("当前值:", cb.value))
```

---

## `MultiSelect` — 可搜索多选标签下拉框

专为角色权限、多维筛选器与资源标签绑定打造的高阶复合组件：

- **触发器内嵌胶囊芯片**：直接在输入框内显示已选标签胶囊，点击胶囊上的 `×` 无需展开下拉层即可快速移除单项；
- **`+N` 溢出智能折叠**：超过 `max_tags_shown`（默认 `3`）时自动聚合显示 `+N` 徽章，保持触发器单行整洁不撑破工具栏；
- **弹出层检索与批量动作**：顶部实时关键字过滤，底部内置三语本地化「已选 N 项 · 全选 · 清空」操作栏。

```python
ms = MultiSelect(
    options=["cluster:read", "cluster:deploy", "metrics:export", "audit:viewer"],
    values=["cluster:read", "cluster:deploy"],
    max_tags_shown=3,
    max_selections=None,  # 可选限制最多勾选数量
    clearable=True,
).on_change(lambda ev: print("当前多选列表:", ms.values))

# 常用批量方法
ms.select_all()
ms.clear()
ms.set_values(["cluster:read"])
```
