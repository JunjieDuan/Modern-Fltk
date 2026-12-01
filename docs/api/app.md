# `App` 应用运行时

管理全局 GUI 主线程绑定、主题、语种、字体加载、定时器、系统剪贴板、后台线程桥接与主事件循环。

---

## 构造函数

```python
App(
    theme: ThemeName | Theme | str | None = None,
    font: str | None = None,
    mono_font: str | None = None,
    locale: str | None = None,
)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `theme` | `str \| Theme \| None` | `"zinc-dark"` | 初始预设主题名称或自定义 `Theme` 实例 |
| `font` | `str \| None` | `None` | 覆盖系统默认 UI 字体族名称 |
| `mono_font` | `str \| None` | `None` | 覆盖默认等宽代码字体族名称 |
| `locale` | `str \| None` | `None` | 初始语言代码（如 `"zh-CN"`、`"en-US"`、`"ja-JP"`） |

---

## 实例与静态方法

| 方法签名 | 返回值 | 说明 |
| :--- | :--- | :--- |
| `run(allow_restart: bool = False)` | `None` | 进入原生事件循环（阻塞等待事件期间自动释放 Python GIL） |
| `quit()` | `None` | 请求关闭所有活动资源并退出事件循环 |
| `flush()` | `None` | 非阻塞排空当前挂起的重绘与主线程投递队列（常用于测试与截图前） |
| `set_theme(theme)` | `App` | 实时切换全应用明暗/自定义主题并重绘所有打开窗口 |
| `set_locale(locale: str)` | `App` | 实时切换界面语种、重选语种字体并原地刷新所有 `.i18n()` 组件 |
| `set_font(family=None, bold_family=None, mono_family=None)` | `App` | 动态重设全局字体族 |
| `App.load_font(path: str)` *(静态)* | `str` | 从本地 `.ttf` / `.otf` 加载字体并返回注册后的字体族名 |
| `App.available_fonts()` *(静态)* | `list[str]` | 枚举当前系统可用字体族列表 |
| `after(delay_ms: int, callback)` | `App` | 延迟 `delay_ms` 毫秒后在主线程执行单次回调 |
| `every(interval_ms: int, callback)` | `Timer` | 每隔 `interval_ms` 毫秒在主线程循环调用回调，返回 `Timer` 句柄 |
| `spawn(func, *args, window=None, on_progress=None, on_done=None, on_error=None, **kwargs)` | `TaskHandle` | 在独立工作线程执行 `func` 并安全回传进度与结果 |
| `App.post(callback)` *(静态)* | `None` | 任意后台线程均可调用，将零参闭包排入主线程执行 |
| `persist_preferences(storage: AppStorage, key="app_preferences")` | `App` | 自动恢复并在变更时持久化当前主题与语言设置 |
| `quit_on_last_window_closed(enabled: bool = True)` | `App` | 配置最后一个窗口关闭时是否退出应用 |
| `App.clipboard_set(text: str)` / `App.clipboard_get()` *(静态)* | `None` / `str` | 读写操作系统剪贴板纯文本 |

---

## 只读属性

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `theme` / `theme_name` | `Theme` / `str` | 当前激活的 `Theme` 对象及名称 |
| `locale` | `str` | 当前激活语言代码 |
| `font_family` / `mono_font_family` | `str` | 当前生效的 UI 与等宽字体族名称 |
| `open_window_count` | `int` | 当前打开的顶层窗口数量 |
| `has_active_trays` | `bool` | 是否存在活跃的 `SystemTray` 托盘实例 |
| `callback_error_count` / `last_callback_error` | `int` / `str \| None` | 被安全捕获隔离的 Python 回调异常计数与最近一次摘要 |
