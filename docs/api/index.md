# 公开导出符号总表（98 项）

`modernfltk` 顶层包共导出 **98 个公开符号**，完整静态类型声明位于 [`python/modernfltk/__init__.pyi`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/python/modernfltk/__init__.pyi)。

---

## 1. 运行时与核心服务类（13 个 + `__version__`）

| 符号 | 类别 | 详细文档 |
| :--- | :--- | :--- |
| `__version__` | 版本字符串常量（如 `"0.1.0"`） | — |
| `App` | 应用单例、主事件循环、字体、剪贴板与后台线程派发 | [App 应用运行时](app.md) |
| `Theme` · `Color` · `Spacing` | 10 套明暗预设、`Theme.custom()`、语义色彩与 4px 间距栅格 | [Theme / Color / Spacing](theme.md) |
| `State` · `Timer` | 主线程泛型响应式状态容器与周期定时器控制句柄 | [State 与 Timer](state-and-timer.md) |
| `TaskContext` · `TaskHandle` | `App.spawn` 后台线程进度回传与协作取消句柄 | [TaskContext 与 TaskHandle](tasks.md) |
| `I18n` | 内置中/英/日系统词表、JSON 词库加载与运行期热切换中心 | [I18n 多国语中心](i18n.md) |
| `AppStorage` | 跨平台原子落盘键值配置与窗口状态记忆 | [AppStorage 本地存储](storage.md) |
| `Event` | 所有控件回调统一的强类型事件载荷对象 | [Event 与异常体系](events-and-errors.md) |
| `DrawContext` | `Canvas.on_draw` 栈帧受控 2D 矢量绘图上下文 | [Canvas 2D 矢量画布](../components/charts/canvas.md) |
| `Notification` | 跨平台非阻塞系统通知静态发送器 | [Notification 系统通知](../components/feedback/notification.md) |

---

## 2. 可视化与桌面壳组件（79 个类 -> 76 篇独立组件文档）

> 其中 `Button` 页面涵盖 `Button` / `PrimaryButton` / `SecondaryButton`（3 个类），`Tabs` 页面涵盖 `Tabs` / `Tab`（2 个类），`Accordion` 页面涵盖 `Accordion` / `Collapsible`（2 个类）。请前往 **[组件总览](../components/index.md)** 按分类查阅每个组件的独立文档。

---

## 3. 异常类（5 个）

- `ModernFltkError`（公共基类）
- `ModernFltkThreadError`
- `ModernFltkLifecycleError`
- `ModernFltkLayoutError`
- `ModernFltkCallbackError`

详见 [Event 与异常体系](events-and-errors.md)。
