# `Event` 事件对象与异常体系

---

## `Event` 属性全集

所有组件回调参数 `event: Event` 提供以下只读属性：

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `widget_id` | `str` | 触发控件唯一标识符（与控件 `.id` 属性一致） |
| `event_type` | `str` | 事件类型，如 `"click"`、`"double_click"`、`"right_click"`、`"change"`、`"select"`、`"submit"`、`"check"`、`"action"`、`"cell_edit"`、`"close"`、`"shortcut"`、`"drop"` |
| `timestamp` | `float` | 事件触发时的 Unix 秒级浮点时间戳 |
| `value` | `str \| bool \| float \| int \| tuple[float, float] \| list[str] \| None` | 事件携带的主数据值 |
| `checked` | `bool \| None` | `Checkbox`、`Switch`、托盘勾选项的最新布尔状态 |
| `index` | `int \| None` | 选中行号、步骤索引、标签页索引或面包屑层级索引 |
| `column` | `int \| None` | `DataGrid` 当前交互的 0 基列索引 |
| `row` | `list[str] \| None` | `DataGrid` 当前交互行的完整单元格字符串列表 |
| `mouse_x` / `mouse_y` | `int \| None` | 触发时的鼠标逻辑像素 X / Y 坐标 |

---

## 分层异常继承树

```text
Exception
 └── ModernFltkError              # 所有框架异常根类（含非法参数、未知主题/颜色/图标名等校验错误）
      ├── ModernFltkThreadError     # 从非创建 App 的线程违规操作 GUI 控件
      ├── ModernFltkLifecycleError  # App 未初始化、重复启动事件循环或访问已关闭窗口下的控件
      ├── ModernFltkLayoutError     # 无打开父容器时创建控件、容器嵌套违规或跨列数越界
      └── ModernFltkCallbackError   # 传入了不可调用对象作为事件回调
```
