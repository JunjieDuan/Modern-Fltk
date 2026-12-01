# 01. 窗口与桌面系统壳

本专题涵盖顶层窗口、无边框自定义标题栏、模态对话框、顶部菜单栏、底部状态栏、原生系统对话框以及系统托盘与全局热键。

![窗口与桌面壳运行截图](../assets/screenshots/01_window_and_shell.png)

- **交互示例运行**：`python -m examples.components.window_and_shell`
- **完整源码**：[`examples/components/window_and_shell.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/window_and_shell.py)

---

## `Window` — 顶层双缓冲应用窗口

### 构造参数

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `title` | `str` | `"ModernFltk"` | 窗口标题（可配合 `.i18n_title(key)` 实现多语热切换） |
| `width` / `height` | `int` | `640` / `480` | 初始逻辑像素宽高 |
| `resizable` | `bool` | `True` | 是否允许用户拖拽缩放（无边框模式下同样支持 8 方向边缘缩放） |
| `frameless` | `bool` | `False` | 开启无边框现代模式，配合 `TitleBar` 自定义顶栏 |
| `corner_radius` | `int \| None` | `None` | 窗口圆角半径（Win11 自动联动 DWM 硬件圆角裁剪，如 `8` 或 `10`） |
| `close_policy` | `"auto" \| "hide" \| "destroy" \| "quit"` | `"auto"` | 关闭窗口时的行为策略 |
| `skip_taskbar` | `bool` | `False` | 是否不在系统任务栏显示图标（适用于悬浮工具条） |

### 核心方法与回调

| 方法 / 属性 | 说明 |
| :--- | :--- |
| `.min_size(min_w, min_h)` | 限制窗口最小可缩小尺寸 |
| `.icon(name_or_path)` | 设置窗口任务栏图标（支持内置矢量图标名如 `"layers"` 或本地图片路径） |
| `.center()` | 将窗口移至当前所在显示器正中央 |
| `.close_to_tray(True)` | 用户点击关闭时自动隐藏至托盘而非退出 |
| `.persist(storage, key="main_window")` | 持久化窗口坐标、尺寸与最大化状态（含拔副屏防丢窗保护） |
| `.shortcut("Ctrl+S", cb)` | 注册窗口级键盘快捷键 |
| `.on_close(cb)` | 关闭拦截钩子；若回调返回 `False` 则阻止关闭（可用于未保存提醒） |
| `.on_file_drop(cb)` | 接收操作系统文件拖入窗口事件（`ev.value` 为拖入文件路径字符串） |
| `.present()` / `.toggle_visible()` | 唤醒置顶窗口或切换显隐状态 |

---

## `TitleBar` — 无边框可组合标题栏

必须作为 `Window(..., frameless=True)` 的**第一个直接子容器**使用。空白区域自动支持跨屏 DPI 拖拽窗口、双击最大化/还原，最右侧默认绘制最小化、最大化与变红关闭三联按钮。

```python
with Window("Studio", width=900, height=560, frameless=True, corner_radius=10) as win:
    with TitleBar(height=42, gap=8):
        Icon("layers", size=16, color="primary")
        Text("ModernFltk Studio").size(13).weight("bold")
        Spacer()
        Button("切换主题", variant="ghost", icon="sun").padding((10, 4))
```

---

## `Modal` — 自定义模态子窗口

与 `Window` 用法完全一致，打开期间自动锁定底层父窗口交互：

```python
with Modal(title="确认发布", width=400, height=220, corner_radius=8) as modal:
    with Flex.column(padding=20, gap=12):
        Text("确认将当前配置推送到生产集群？").size(15).weight("bold")
        Spacer()
        with Flex.row(gap=8, justify="end", fill=False):
            SecondaryButton("取消").on_click(lambda _e: modal.close())
            PrimaryButton("立即发布").on_click(lambda _e: modal.close())
```

---

## `MenuBar` & `StatusBar` — 菜单栏与底部状态栏

```python
menubar = MenuBar()
menubar.add("文件/新建工作区", on_new, shortcut="Ctrl+N")
menubar.add("文件/保存配置", on_save, shortcut="Ctrl+S", divider=True)
menubar.add("文件/退出", lambda _e: win.close(), shortcut="Ctrl+Q")

status = StatusBar(text="就绪", right_text="第 12 行，第 4 列 | UTF-8")
status.set_text("已保存配置").set_right_text("100% 同步")
```

---

## `Dialog` — 系统原生模态对话框

静态工具类，用于快速调用操作系统原生提示框或文件对话框：

- `Dialog.info(message, title="Information") -> None`
- `Dialog.alert(message, title="Alert") -> None`
- `Dialog.confirm(message, title="Confirm") -> bool`
- `Dialog.open_file(title="Open File", filter="*.json", directory=None) -> str | None`
- `Dialog.save_file(title="Save File", filter="*.csv", directory=None) -> str | None`
- `Dialog.choose_folder(title="Choose Folder", directory=None) -> str | None`

---

## `SystemTray` & `GlobalHotkey` — 托盘与全局热键

- `SystemTray(icon="activity", tooltip="...")`：支持 `.bind_window(win, toggle_on_click=True)`、`.add(label, cb, i18n_key=...)`、`.add_check(label, checked, cb)`、`.add_separator()`、`.destroy()`。
- `GlobalHotkey("Ctrl+Alt+M", cb)`：注册操作系统级全局快捷键，调用 `.unregister()` 释放。
