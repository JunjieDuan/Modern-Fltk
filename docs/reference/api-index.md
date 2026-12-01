# 97 项公开导出符号、统一 `Event` 与异常字典

本文档汇总 `modernfltk` 顶级命名空间导出的全部 **97 个公开符号**（100% 静态类型定义见 [`python/modernfltk/__init__.pyi`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/python/modernfltk/__init__.pyi)）。

---

## 1. 按字母序全量导出索引

```python
from modernfltk import (
    # 版本常量 (1)
    __version__,

    # 运行时、状态、并发、国际化、持久化与主题类 (13)
    App, AppStorage, Color, DrawContext, Event, I18n, Notification,
    Spacing, State, TaskContext, TaskHandle, Theme, Timer,

    # 窗口与桌面系统壳组件 (8)
    Dialog, GlobalHotkey, MenuBar, Modal, StatusBar, SystemTray, TitleBar, Window,

    # 声明式布局与导航容器 (18)
    Accordion, Breadcrumb, Card, Collapsible, Drawer, Flex, FormField, Grid,
    Pagination, Popover, Scroll, Separator, Sidebar, Spacer, SplitPane, Steps,
    Tab, Tabs,

    # 文本、媒体、按钮、通知与状态展示组件 (16)
    Alert, Avatar, Badge, Button, EmptyState, Icon, Image, Kbd, PrimaryButton,
    ProgressBar, SecondaryButton, Skeleton, Spinner, Text, Toast, Tooltip,

    # 表单输入、选择器与穿梭框组件 (20)
    Calendar, Checkbox, ColorPicker, ComboBox, ContextMenu, CommandPalette,
    DatePicker, FilePicker, FolderPicker, Input, MultiSelect, NumberInput,
    RadioGroup, RangeSlider, Select, SegmentedControl, Slider, Switch,
    TagInput, Textarea, TimePicker, Transfer,

    # 大数据表格、树视图、代码/文档与画布/图表组件 (16 - 注：上组 22 + 本组 14 = 78 UI 类)
    BarChart, Canvas, CodeBlock, DataGrid, DonutChart, Gauge, LineChart,
    ListView, MarkdownView, Sparkline, StatCard, Table, Timeline, TreeView,

    # 分层异常体系 (5)
    ModernFltkCallbackError, ModernFltkError, ModernFltkLayoutError,
    ModernFltkLifecycleError, ModernFltkThreadError,
)
```

---

## 2. `Event` 统一事件对象完整属性表 {#event}

所有控件的事件回调签名统一为 `Callable[[Event], Any]`：

| 属性名 | Python 类型 | 填充规则与典型控件 |
| :--- | :--- | :--- |
| `event.widget_id` | `str` | 触发事件的控件全局唯一标识符（如 `"button_12"`、`"datagrid_1"`） |
| `event.event_type` | `str` | 事件类型名称：`"click"`、`"double_click"`、`"right_click"`、`"change"`、`"select"`、`"submit"`、`"action"`、`"cell_edit"`、`"check"`、`"close"`、`"shortcut"`、`"drop"` 等 |
| `event.timestamp` | `float` | 事件触发时的 Unix 秒级高精度浮点时间戳 |
| `event.value` | `str \| bool \| float \| int \| tuple[float, float] \| list[str] \| None` | 控件当前核心值：输入框/下拉框返回 `str`；`RangeSlider` 返回 `(low, high)`；`MultiSelect`/`TagInput`/`Transfer` 返回 `list[str]`；`DataGrid.on_cell_edit` 返回 `[row, col, old, new]`；`DataGrid.on_action` 返回动作按钮文案 |
| `event.checked` | `bool \| None` | `Checkbox`、`Switch`、`SystemTray.add_check` 的最新布尔勾选值 |
| `event.index` | `int \| None` | 列表/表格选中行号、`Tabs`/`SegmentedControl`/`Steps`/`Breadcrumb` 的 0 基索引 |
| `event.column` | `int \| None` | `DataGrid` 点击、双击、右键或编辑时的 0 基业务列索引 |
| `event.row` | `list[str] \| None` | `DataGrid` 当前交互行的完整字符串列表快照 |
| `event.mouse_x` / `event.mouse_y` | `int \| None` | 鼠标事件局部或窗口逻辑像素坐标（键盘或编程触发时可能为 `None`） |

---

## 3. 异常类型继承树与排查指南

```text
Exception
 └── ModernFltkError              # 所有框架异常的公共基类（支持一网打尽捕获）
      ├── ModernFltkThreadError     # 从非 GUI 主线程直接创建或修改控件（请改用 App.spawn / App.post）
      ├── ModernFltkLifecycleError  # App 尚未初始化、重复调用 run() 或操作已关闭销毁窗口下的旧控件
      ├── ModernFltkLayoutError     # 在没有打开父容器的上下文外创建普通控件，或 SplitPane 子项数量不为 2、Grid col_span 越界
      └── ModernFltkCallbackError   # 传入了不可调用（non-callable）的回调参数
```

!!! info "Python 回调内部业务异常处理策略"
    如果在你的 `on_click` 回调函数内部发生了诸如 `ZeroDivisionError` 或 `KeyError` 等业务异常，Rust 事件分发器会使用 `PyErr::print(py)` 将完整 Python Traceback 打印到标准错误流，同时递增 `app.callback_error_count` 并记录 `app.last_callback_error`，**绝不会导致底层 C++/Rust 进程崩溃退出**。
