# 10. 抽屉、全局命令面板与通知/加载反馈

本专题涵盖窗口级双层浮层容器与反馈组件：`Drawer`、`Popover`、`ContextMenu`、`CommandPalette`、`Alert`、`Toast`、`Tooltip`、`ProgressBar`、`Spinner`、`Skeleton` 与 `EmptyState`。

=== "堆叠 Toast + 圆角 Tooltip + 骨架屏与空状态"

    ![浮层与反馈组件总览截图](../assets/screenshots/10_overlays_and_feedback.png)

=== "`Ctrl+K` 全局命令面板展开态"

    ![CommandPalette 展开态截图](../assets/screenshots/10_command_palette.png)

=== "右侧 `Drawer` 抽屉滑出态"

    ![Drawer 展开态截图](../assets/screenshots/10_drawer_open.png)

- **交互示例运行**：`python -m examples.components.overlays_and_feedback`
- **完整源码**：[`examples/components/overlays_and_feedback.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/overlays_and_feedback.py)

---

## `Drawer` — 四向滑出抽屉（双层浮层防误关架构）

支持 `side="right" | "left" | "top" | "bottom"`。得益于底层 `WindowOverlayHost` 双层浮层栈设计，**在 `Drawer` 内部打开 `Select`、`ComboBox`、`MultiSelect`、`DatePicker` 等下拉弹窗时，绝不会误关闭底层抽屉**！

```python
with Drawer(
    title="编辑员工档案",
    subtitle="修改后点击保存立即同步列表",
    side="right",
    size=380,
    padding=16,
    gap=12,
) as drawer:
    with FormField(label="姓名", required=True):
        name_in = Input()
    PrimaryButton("保存").on_click(lambda _e: drawer.close())

# 在按钮回调中随时呼出抽屉
edit_btn.on_click(lambda _e: drawer.open())
```

---

## `CommandPalette` — `Ctrl+K` 模糊搜索命令面板

媲美 VS Code / Linear / Raycast 的全局快捷键命令中心，支持分组、前置图标、拼音/英文关键字加权匹配、上下方向键选择回车执行与扁平键帽提示：

```python
palette = (
    CommandPalette(placeholder="输入命令或功能名称...")
    .add("new_item", "新建客户记录", on_create, group="数据操作", icon="plus", shortcut="Ctrl+N", keywords="create add")
    .add("toggle_theme", "切换深色/浅色主题", on_theme, group="外观", icon="sun")
    .bind_shortcut(win, "Ctrl+K")
)
```

---

## `Popover` & `ContextMenu` — 锚定气泡与右键菜单

```python
# 1. 锚定气泡：自动贴合在目标按钮下方/上方弹出
with Popover(width=260, padding=14, gap=8) as pop:
    Text("筛选条件说明").weight("bold")
    Text("支持正则表达式匹配。")

help_btn.on_click(lambda _e: pop.toggle_at(help_btn))

# 2. 右键上下文菜单：可绑定到任意控件或整个窗口
menu = (
    ContextMenu()
    .add("复制单元格", on_copy, shortcut="Ctrl+C", icon="copy")
    .separator()
    .add("删除记录", on_delete, icon="trash")
)
grid.context_menu(menu)
```

---

## `Toast`、`Tooltip` 与 `Alert` — 轻提示与横幅

- **多条堆叠 `Toast` 队列**：连续调用 `Toast.show(win, msg, variant="success" | "info" | "warning" | "danger", duration_ms=2500)` 时，卡片会在窗口右下角自下而上整齐堆叠（默认最多同屏展示 4 条），每条均配有独立倒计时与右上角 `×` 手动关闭按钮！支持 `Toast.clear(win)` 与 `Toast.set_max_visible(win, n)`。
- **圆角主题 `Tooltip`**：任何控件调用 `.tooltip("提示文案")` 后，鼠标悬停即弹出 4×4 MSAA 抗锯齿圆角气泡（自动避让窗口边缘防裁剪）；可通过 `Tooltip.set_delay(250)` 或 `Tooltip.enable(False)` 全局控制。
- **`Alert(title, description="", variant="info" | "success" | "warning" | "danger")`**：带语义强调左色条的内联提示横幅。

---

## `ProgressBar`、`Spinner`、`Skeleton` 与 `EmptyState`

- `ProgressBar(value=65.0, max=100.0)`：圆角胶囊进度条，支持 `.set_value(v)`。
- `Spinner(size=22, label="加载中...")` & `Skeleton(height=18, radius=6)`：**内置可见性感知休眠机制**——当所在标签页切走或窗口最小化隐藏时自动停止动画定时器（后台 0% CPU 占用），重新可见时无缝恢复动画！
- `EmptyState(title, description="", icon="inbox", action_label="新建记录")`：空列表/无检索结果居中占位引导面板，通过 `.on_action(cb)` 响应引导按钮点击。
