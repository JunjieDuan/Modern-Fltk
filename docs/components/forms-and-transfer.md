# 08. 声明式表单校验与双栏穿梭框

本专题介绍企业后台表单的核心组件：`FormField` 与 `Transfer`。

![表单校验与双栏穿梭框运行截图](../assets/screenshots/08_form_and_transfer.png)

- **交互示例运行**：`python -m examples.components.form_and_transfer`
- **完整源码**：[`examples/components/form_and_transfer.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/form_and_transfer.py)

---

## `FormField` — 声明式表单校验容器

`FormField` 将**标题标签（含必填红星 `*`）+ 输入控件槽位 + 辅助说明文案 + 动态红色错误提示**封装为一个自适应测高容器。

### 自动联动 `.invalid(True)` 红框机制

当你对字段调用 `field.set_error("格式不正确")` 时，`FormField` 会自动遍历其直接包含的输入控件并设置 `.invalid(True)` 红框高亮，同时撑开红色错误行并触发父卡片自动重排高度；调用 `field.clear_error()` 则自动恢复正常边框并收拢高度！

支持自动红框联动的 11 类表单控件：`Input`、`Textarea`、`NumberInput`、`Select`、`ComboBox`、`MultiSelect`、`TagInput`、`DatePicker`、`TimePicker`、`FilePicker` / `FolderPicker`、`Transfer`。

```python
with FormField(
    label="服务集群标识",
    description="仅允许小写字母、数字与短横线",
    required=True,
) as slug_field:
    slug_in = Input(placeholder="如 prod-shanghai-01")

# 提交时执行校验
if " " in slug_in.value or not slug_in.value.strip():
    slug_field.set_error("集群标识不能为空且不能包含空格")
else:
    slug_field.clear_error()
```

### 多国语支持

- `field.i18n(label_key, desc_key=None, **params)`：绑定标题与辅助说明词条。
- `field.i18n_error(error_key, **params)`：绑定本地化错误文案（切换语种时报错提示同样实时翻译！）。

---

## `Transfer` — 可搜索双列表穿梭框

适用于 RBAC 角色授权、导出报表列挑选、集群节点分组编排等「从源集合挑选子集到目标集合」的场景。

| 参数 / 方法 / 属性 | 说明 |
| :--- | :--- |
| `options: Sequence[str]` | 全量可选项池 |
| `selected: Sequence[str] \| None` | 初始已归入右侧目标列表的项 |
| `titles: tuple[str, str] \| None` | 左右面板顶部标题（默认自动跟随当前语言包显示「可选列表 / 已选列表」） |
| `searchable: bool = True` | 是否在左右两侧面板顶部显示实时关键字搜索框 |
| `.selected` / `.value` -> `list[str]` | 读取当前右侧已选列表 |
| `.set_value(seq)` / `.set_options(seq)` | 动态重置已选集合或全量池 |
| `.move_all_right()` / `.move_all_left()` | 编程式一键全部移入右侧或清空回左侧 |
| `.on_change(cb)` | 穿梭发生变更时触发（`ev.value` 为最新右侧 `list[str]`） |
