# 核心概念与通用控件方法

理解以下四项全局设计契约，即可触类旁通掌握 `ModernFltk` 全部 75 个组件的使用方式。

---

## 1. 上下文容器栈与生命周期所有权

- 普通可视化控件必须在打开的容器 `with` 上下文（如 `Window`、`Flex`、`Card`、`Grid`、`Scroll`、`SplitPane`、`Tab`、`Collapsible`、`Drawer`、`Popover`、`FormField`）内部创建；若在无父容器处创建，会立即抛出 `ModernFltkLayoutError`。
- 子控件的原生生命周期归属其所在的顶层 `Window` 管理。窗口销毁后若继续访问旧控件句柄，框架会安全拦截并抛出 `ModernFltkLifecycleError`，杜绝内存访问违例。

---

## 2. 单 GUI 主线程规则

所有控件创建与属性更新必须在初始化 `App` 的主线程上执行。若在工作线程直接调用控件方法，会立即抛出 `ModernFltkThreadError`。后台耗时逻辑请统一通过 [`app.spawn(...)`](state-and-tasks.md) 或 `App.post(callback)` 派发回主线程更新界面。

---

## 3. 通用链式修饰方法（Common Modifiers）

绝大多数可视化控件均支持以下链式配置方法（返回值均为控件自身 `Self`）：

| 方法签名 | 说明 |
| :--- | :--- |
| `.width(px: int)` | 显式设置固定逻辑像素宽度 |
| `.height(px: int)` | 显式设置固定逻辑像素高度 |
| `.flex(weight: float)` | 在 `Flex` 容器中按权重比例分配剩余主轴空间 |
| `.col_span(span: int)` | 在 `Grid` 容器中横向跨越指定列数 |
| `.visible(enabled: bool = True)` | 控制显示或隐藏；设为 `False` 时自动从布局流中收拢空白并触发父容器重排 |
| `.disabled(enabled: bool = True)` | 控制禁用态，自动应用禁用色令牌并屏蔽鼠标键盘交互 |
| `.tooltip(text: str)` | 绑定鼠标悬停文字提示（自动使用 4×4 MSAA 圆角主题气泡渲染） |
| `.context_menu(menu: ContextMenu)` | 为该控件绑定独立右键上下文菜单 |
| `.bounds` *(只读属性)* | 返回控件相对于窗口左上角的真实几何矩形 `(x, y, width, height)` |
| `.id` *(只读属性)* | 返回控件全局唯一字符串标识符（对应 `event.widget_id`） |

---

## 4. 统一事件回调签名

所有事件注册方法（如 `.on_click`、`.on_change`、`.on_select`、`.on_submit`、`.on_action`、`.on_cell_edit`）均接收单一强类型 [`Event`](../api/events-and-errors.md) 参数：

```python
from modernfltk import Event

def on_any_change(ev: Event) -> None:
    print(ev.widget_id, ev.event_type, ev.value, ev.checked, ev.index)
```
