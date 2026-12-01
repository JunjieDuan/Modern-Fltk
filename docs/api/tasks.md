# `TaskContext` 与 `TaskHandle`

配合 `app.spawn(func, ...)` 实现工作线程与 GUI 主线程之间的零锁安全通信与协作式取消。

---

## `TaskContext`（注入至后台工作函数首参）

当 `func` 的第一个位置参数用于接收上下文（或显式指定 `pass_context=True`）时，框架自动传入 `TaskContext` 实例。该对象是 `Send + Sync` 线程安全的，专门供后台工作线程调用：

| 方法 / 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.is_cancelled` *(只读属性)* | `bool` | 原子读取主线程是否已调用 `handle.cancel()` 请求取消任务 |
| `.report(progress: float, message: str = "")` | `None` | 将进度数值与说明消息异步投递回 GUI 主线程，触发 `on_progress(progress, message)` |

---

## `TaskHandle`（由 `app.spawn(...)` 返回给主线程）

供 GUI 主线程追踪任务运行状态或主动发起中断：

| 方法 / 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.cancel()` | `() -> None` | 将任务原子取消标志置为 `True`（工作线程检查 `ctx.is_cancelled` 后即可优雅提前退出） |
| `.is_running` *(只读属性)* | `bool` | 查询后台线程任务是否仍在执行中 |
| `.is_cancelled` *(只读属性)* | `bool` | 查询该任务是否已被标记为取消 |
