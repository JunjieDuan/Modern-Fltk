# `State` 与 `Timer`

---

## `State[T]` — 主线程泛型响应式状态容器

> **注意**：在运行期直接调用 `State(initial_value)` 实例化；配合 `from __future__ import annotations` 可写成 `counter: State[int] = State(0)` 获得完整泛型类型推导。

| 方法 / 属性 | 签名与返回类型 | 说明 |
| :--- | :--- | :--- |
| `__init__` | `State(initial: T)` | 使用初始值创建状态容器 |
| `.value` *(只读属性)* | `T` | 读取当前最新状态值 |
| `.get()` | `() -> T` | 读取当前状态值 |
| `.set(new_value)` | `(T) -> State[T]` | 更新状态并按注册顺序通知所有订阅者 |
| `.update(updater)` | `(Callable[[T], T]) -> State[T]` | 基于旧值计算新值并触发订阅通知 |
| `.subscribe(callback, immediate=False)` | `(Callable[[T], Any], bool) -> int` | 注册监听回调并返回订阅 ID；若 `immediate=True` 则立即调用一次 |
| `.unsubscribe(subscription_id)` | `(int) -> bool` | 按订阅 ID 移除单个监听者 |
| `.clear_subscribers()` | `() -> None` | 清空全部订阅回调 |

---

## `Timer` — 周期循环定时器控制句柄

由 `app.every(interval_ms, callback)` 返回：

| 方法 / 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.stop()` | `() -> None` | 停止并注销该周期定时器 |
| `.is_active` *(只读属性)* | `bool` | 查询定时器当前是否仍处于激活循环中 |
