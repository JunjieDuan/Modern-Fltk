# 状态管理与多线程并发

本节介绍如何在保持单主线程安全铁律的前提下，优雅实现跨组件数据同步、定时轮询与后台多线程重负载任务。

---

## 1. `State[T]` 响应式状态订阅

`State` 用于在互不直接引用的多个 UI 组件之间共享状态并自动广播更新：

```python
from __future__ import annotations
from modernfltk import App, Badge, Flex, PrimaryButton, State, Window

app = App(theme="zinc-dark")
count: State[int] = State(0)

with Window("State Demo", width=400, height=200):
    with Flex.column(padding=20, gap=12, align="center"):
        badge = Badge("计数: 0")
        PrimaryButton("+1 递增").on_click(lambda _e: count.update(lambda v: v + 1))

count.subscribe(lambda val: badge.set_text(f"计数: {val}"))
app.run()
```

---

## 2. 延时与周期定时器（`app.after` / `app.every`）

```python
# 2 秒后在主线程执行一次回调
app.after(2000, lambda: status.set_text("初始化完成"))

# 每 1 秒执行一次遥测刷新，返回可随时停止的 Timer 句柄
timer = app.every(1000, lambda: gauge.set_value(read_cpu_percent()))
# 停止定时器：timer.stop()
```

---

## 3. `app.spawn` 后台多线程任务执行器

执行耗时网络请求、文件解析或 AI 推理时，使用 `app.spawn` 将函数放到后台线程执行，并通过 [`TaskContext`](../api/tasks.md) 将进度与结果安全投递回主线程：

```python
import time
from modernfltk import TaskContext

def heavy_job(ctx: TaskContext, rows: int) -> str:
    """运行在后台工作线程：切勿直接触碰任何 GUI 控件！"""
    for step in range(1, 11):
        if ctx.is_cancelled:
            return "任务已取消"
        time.sleep(0.15)
        ctx.report(step * 10.0, f"已处理 {step * 10}%...")
    return f"全部 {rows:,} 条数据处理完毕"

handle = app.spawn(
    heavy_job,
    50_000,
    window=win,  # 若窗口提前关闭，后续回调自动安全丢弃
    on_progress=lambda pct, msg: (progress_bar.set_value(pct), status_lbl.set_text(msg)),
    on_done=lambda result: status_lbl.set_text(result),
    on_error=lambda err: status_lbl.set_text(f"失败: {err}").color("danger"),
)

# 用户点击取消按钮时协作中断后台任务：
# handle.cancel()
```

---

## 4. 外部线程投递：`App.post`

若使用第三方库自带的后台回调线程（如串口监听、WebSocket 推送），使用 `App.post` 将 UI 更新闭包排入主线程队列执行：

```python
App.post(lambda: log_block.append_line("[WS] 收到新消息帧"))
```
