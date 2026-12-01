# 响应式状态与多线程并发

桌面应用最常见的痛点是：**耗时 I/O 或大模型推理卡死界面假死**，或者**子线程直接改控件引发内存崩溃**。`ModernFltk` 内置了主线程响应式容器 `State[T]` 与跨线程安全桥接执行器 `App.spawn`，开箱解决这两大难题。

---

## 1. `State[T]` 轻量响应式状态容器

`State` 让你在多个互不耦合的组件（如顶部徽章、中部图表与底部状态栏）之间共享单一事实数据源：

```python
from __future__ import annotations
from modernfltk import App, Badge, Flex, PrimaryButton, State, Text, Window

app = App(theme="zinc-dark")

# 注意：Python 运行时直接调用 State(0)，类型注解写成 State[int]
count: State[int] = State(0)

with Window("Reactive State", width=420, height=220) as win:
    with Flex.column(padding=20, gap=12, align="center"):
        badge = Badge("当前计数: 0", variant="default")
        label = Text("尚未点击").muted()
        PrimaryButton("+1 递增", icon="plus").on_click(
            lambda _e: count.update(lambda v: v + 1)
        )

# 注册多个订阅者（immediate=True 表示注册瞬间立即执行一次同步初始值）
sub_id = count.subscribe(lambda val: badge.set_text(f"当前计数: {val}"), immediate=True)
count.subscribe(lambda val: label.set_text(f"状态已更新 {val} 次"))

# 不再需要时可随时取消订阅：count.unsubscribe(sub_id)
app.run()
```

---

## 2. 延时与周期定时器：`app.after` 与 `app.every`

无需启动额外线程即可在主线程安全执行定时刷新（回调在主线程执行，可直接读写任意 Widget）：

```python
# 1. 单次延时执行（例如 1500ms 后自动收起提示横幅）
app.after(1500, lambda: banner.visible(False))

# 2. 周期循环定时器（例如每 1000ms 刷新一次系统监控折线图）
timer = app.every(1000, lambda: chart.push_point("now", sample_cpu()))

# 随时停止定时器并检查状态
if timer.is_active:
    timer.stop()
```

---

## 3. 多线程后台任务：`app.spawn`、`TaskContext` 与 `TaskHandle`

当需要执行网络请求、大文件解析、SQL 查询或本地 AI 流式推理时，使用 `app.spawn(...)`：

1. `func` 在独立后台工作线程运行，但**切勿在 `func` 内部直接访问任何 GUI 控件**；
2. 若 `func` 第一个参数接收 `ctx: TaskContext`（框架会自动检测签名注入），工作线程可随时调用 `ctx.report(progress, message)` 汇报进度，并检查 `ctx.is_cancelled` 响应取消请求；
3. `on_progress`、`on_done`、`on_error` 回调由框架**自动投递回 GUI 主线程**执行，并自带 `window` 关闭生命周期保护（窗口已关闭时自动丢弃晚到的回调，绝不报错！）。

```python
import time
from modernfltk import App, Button, Flex, PrimaryButton, ProgressBar, TaskContext, TaskHandle, Text, Window

app = App(theme="zinc-dark")
current_task: TaskHandle | None = None

def export_large_report(ctx: TaskContext, total_rows: int) -> str:
    """运行在后台工作线程 —— 纯业务逻辑，不触碰任何 GUI 对象！"""
    for i in range(1, 21):
        if ctx.is_cancelled:
            return "导出已取消"
        time.sleep(0.1)  # 模拟耗时 I/O 或数据处理
        pct = i * 5.0
        ctx.report(pct, f"正在导出第 {i * (total_rows // 20):,} / {total_rows:,} 行...")
    return f"成功导出 {total_rows:,} 行报表！"

with Window("Async Worker Demo", width=520, height=240) as win:
    with Flex.column(padding=20, gap=12):
        status_txt = Text("点击开始在后台线程生成十万行报表")
        bar = ProgressBar(value=0.0, max=100.0).height(10)
        with Flex.row(gap=10, fill=False):
            start_btn = PrimaryButton("开始导出", icon="download")
            cancel_btn = Button("取消", variant="danger").disabled(True)

def on_start() -> None:
    global current_task
    start_btn.disabled(True)
    cancel_btn.disabled(False)
    current_task = app.spawn(
        export_large_report,
        100_000,
        window=win,  # 绑定窗口守卫：若用户中途关窗，后续回调安全静默忽略
        on_progress=lambda pct, msg: (bar.set_value(pct), status_txt.set_text(msg)),
        on_done=lambda res: (
            status_txt.set_text(res),
            start_btn.disabled(False),
            cancel_btn.disabled(True),
        ),
        on_error=lambda err: status_txt.set_text(f"任务异常：{err}").color("danger"),
    )

start_btn.on_click(lambda _e: on_start())
cancel_btn.on_click(lambda _e: current_task.cancel() if current_task else None)

app.run()
```

---

## 4. 底层自由线程投递：`App.post(callback)`

如果你使用第三方自带后台线程池的库（例如 WebSocket 客户端、OPC-UA 订阅或硬件串口回调），只需在回调里调用静态方法 `App.post(fn)` 即可将 UI 更新闭包安全派发回 GUI 主线程：

```python
def on_websocket_message_from_bg_thread(token_text: str) -> None:
    # 任意外部线程均可安全调用 App.post
    App.post(lambda: markdown_view.stream_chunk(token_text))
```
