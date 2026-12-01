# 核心理念与通用协议

在深入使用全部 78 个 UI 组件前，理解 `ModernFltk` 的五条核心设计准则，能让你写出零坑、高性能且高度可维护的桌面程序。

---

## 1. 容器栈与控件所有权模型

- **必须在父容器上下文中创建普通控件**：除顶层类（`App`、`Window`、`Modal`、`SystemTray`、`GlobalHotkey`、`CommandPalette`、`ContextMenu`、`AppStorage`、`State`）外，普通控件必须在 `with Window(...)` 或其内部子容器（`Flex`、`Card`、`Grid`、`Scroll`、`SplitPane`、`Tab`、`Collapsible`、`Drawer`、`Popover`、`FormField`）的 `with` 块中实例化。
- 若在没有任何打开容器的情况下直接实例化 `Button("孤儿按钮")`，框架会立即抛出清晰的 `ModernFltkLayoutError`，避免控件游离丢失。
- **窗口关闭后的安全守卫**：当用户关闭某个 `Window` 后，其底层原生子控件树由容器统一安全回收；若 Python 侧仍持有旧按钮变量并尝试调用方法，框架会拦截并抛出 `ModernFltkLifecycleError`，绝不发生悬垂指针崩溃（Use-After-Free）。

---

## 2. 单 GUI 主线程规则

遵循主流桌面操作系统（Win32 / macOS Cocoa / X11）的原生窗口规范，**所有 GUI 控件的创建与属性修改必须在创建 `App` 的主线程上执行**。

- 所有 GUI 类均标记为 `#[pyclass(unsendable)]`。
- 若从 `threading.Thread` 后台线程直接调用 `label.set_text(...)`，框架会立即抛出异常：
  ```text
  ModernFltkThreadError: GUI operations must be executed on the thread that created App.
  ```
- **跨线程更新 UI 的标准做法**：使用内置的 [`app.spawn(...)`](../guides/state-and-async.md) 或 `App.post(lambda: label.set_text("完成"))`，Rust 侧通过无锁通道唤醒主线程事件循环安全执行。

---

## 3. 跨组件统一链式修饰协议

几乎所有可视化控件都遵循完全一致的链式修饰 API（全部返回当前控件自身 `Self`）：

| 方法签名 | 作用说明 |
| :--- | :--- |
| `.width(px: int)` | 显式固定控件逻辑像素宽度 |
| `.height(px: int)` | 显式固定控件逻辑像素高度 |
| `.flex(weight: float)` | 在 `Flex.row` / `Flex.column` 中按比例瓜分剩余主轴空间（如 `.flex(1.0)`） |
| `.col_span(n: int)` | 在 `Grid(columns=...)` 网格中横向跨越 `n` 列（默认 `1`） |
| `.visible(enabled: bool = True)` | 动态显示或隐藏控件；隐藏时**自动触发父容器收拢空白并重新排版** |
| `.disabled(enabled: bool = True)` | 切换禁用态（自动切换灰阶语义色并屏蔽点击/键盘输入） |
| `.tooltip(text: str)` | 绑定鼠标悬停提示，自动以 4×4 MSAA 圆角主题气泡呈现 |
| `.context_menu(menu: ContextMenu)` | 为该控件单独绑定右键上下文弹出菜单 |
| `.i18n(key: str, **params)` | 绑定多国语词条键，切换 `app.set_locale(...)` 时自动原地更新文案并重算宽高 |

!!! warning "严格参数校验：拒绝静默吞错"
    `ModernFltk` 绝不静默忽略拼写错误的参数！例如传入不存在的图标名、负数宽高、非法颜色格式或未注册的主题名时，会立即抛出带有可选枚举提示的 `ModernFltkError`。

---

## 4. 统一 `Event` 事件载荷

所有 `on_click`、`on_change`、`on_select`、`on_action`、`on_cell_edit` 等回调均接收同一个 `Event` 类型对象：

```python
from modernfltk import Event

def handle_any_event(ev: Event) -> None:
    print(
        ev.widget_id,   # 触发控件唯一 ID（如 "button_3"）
        ev.event_type,  # 事件名（如 "click", "change", "select", "cell_edit", "action"）
        ev.value,       # 当前值（str / float / tuple / list[str] / None）
        ev.checked,     # Checkbox / Switch 布尔状态
        ev.index,       # 选中行号 / 步骤索引 / 分段索引
        ev.column,      # DataGrid 点击或编辑的列索引
        ev.row,         # DataGrid 当前行完整字符串数组
        ev.mouse_x,     # 局部或窗口鼠标 X 坐标
        ev.mouse_y,     # 局部或窗口鼠标 Y 坐标
    )
```

---

## 5. 逻辑像素与 4×4 超采样高分屏渲染

- **4px 基准栅格**：所有 `padding`、`gap`、`width`、`height` 参数均为**逻辑像素（Logical Pixels）**。在 Windows 125% / 150% / 200% DPI 或 macOS Retina 屏幕下，底层自动按系统缩放因子进行物理像素映射。
- **16-Tap MSAA 抗锯齿**：按钮圆角、徽章胶囊、`Switch` 拨杆、`RadioGroup` 同心圆、聚焦外环与下拉箭头均通过 `src/drawing/primitives.rs` 中的 4×4 超采样覆盖率混合算法绘制，边缘平滑无毛刺。
