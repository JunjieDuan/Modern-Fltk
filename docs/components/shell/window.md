# Window 应用窗口

顶层原生桌面窗口，支持无边框圆角、最小尺寸限制、文件拖放、快捷键与跨会话几何位置持久化。

---

## 何时使用

- 作为桌面程序主窗口或多窗口工作区载体。

---

## 运行效果预览

![Window 应用窗口](../../assets/screenshots/components/window.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.window`
- **独立源码**：[`examples/components/window.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/window.py)

```python
from __future__ import annotations

from modernfltk import App, Badge, Card, Flex, Kbd, PrimaryButton, SecondaryButton, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    with Window(title="Window 应用窗口示例", width=620, height=300, resizable=True) as win:
        win.min_size(480, 240).icon("layers")

        with Flex.column(padding=20, gap=14, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Window 顶层双缓冲窗口").size(18).weight("bold")
                Spacer()
                info_badge = Badge(f"尺寸: {win.bounds[2]}×{win.bounds[3]}", variant="secondary")

            with Card(padding=16, gap=10, fill=True):
                Text("支持特性：最小尺寸约束 min_size(480, 240)、窗口级快捷键、文件拖入与位置记忆。").size(13).muted()
                with Flex.row(align="center", gap=10, fill=False):
                    center_btn = PrimaryButton("窗口屏幕居中")
                    title_btn = SecondaryButton("更新窗口标题")
                    Spacer()
                    Kbd("Ctrl+J")

    center_btn.on_click(lambda _e: (win.center(), info_badge.set_text("已居中")))
    title_btn.on_click(lambda _e: (win.set_title("Window · 标题已动态更新"), info_badge.set_text("标题已更新")))
    win.shortcut("Ctrl+J", lambda _e: info_badge.set_text("捕获快捷键 Ctrl+J"))
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
```

---

## API 参考

!!! tip "支持 `with` 上下文管理器"
    `Window` 是容器组件，可使用 `with Window(...):` 自动挂载内部声明的所有子组件。

### 构造函数

```python
Window(title: str = 'ModernFltk', width: int = 640, height: int = 480, resizable: bool = True, frameless: bool = False, close_policy: ClosePolicyValue | str = 'auto', skip_taskbar: bool = False, corner_radius: int | None = None)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `title` | `str` | `'ModernFltk'` | 标题文本 |
| `width` | `int` | `640` | 显式固定逻辑像素宽度 |
| `height` | `int` | `480` | 显式固定逻辑像素高度 |
| `resizable` | `bool` | `True` | 是否允许用户拖拽窗口边缘缩放尺寸 |
| `frameless` | `bool` | `False` | 是否启用无系统边框现代模式（配合 `TitleBar` 使用） |
| `close_policy` | `ClosePolicyValue \| str` | `'auto'` | 关闭窗口策略（`'auto'` / `'hide'` / `'destroy'` / `'quit'`） |
| `skip_taskbar` | `bool` | `False` | 是否不在操作系统任务栏显示窗口按钮 |
| `corner_radius` | `int \| None` | `None` | 窗口圆角逻辑像素半径（Win11 自动联动 DWM 原生圆角裁剪） |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.title` | `.title(value: str)` | `Window` | 链式设置标题文字 |
| `.set_title` | `.set_title(value: str)` | `Window` | 动态修改标题文字 |
| `.i18n_title` | `.i18n_title(key: str, **params)` | `Window` | 将窗口或对话框标题绑定至多国语词条键 |
| `.width` | `.width(width: int)` | `Window` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Window` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.min_size` | `.min_size(min_width: int, min_height: int)` | `Window` | 限制窗口最小可缩小宽高 `(min_w, min_h)` |
| `.skip_taskbar` | `.skip_taskbar(skip: bool = True)` | `Window` | 设置是否在系统任务栏隐藏窗口按钮 |
| `.close_policy` | `.close_policy(policy: ClosePolicyValue \| str)` | `Window` | 设置窗口关闭策略 |
| `.close_to_tray` | `.close_to_tray(enabled: bool = True)` | `Window` | 设置点击关闭时隐藏到系统托盘而不退出 |
| `.show` | `.show()` | `Window` | 显示窗口或推送轻提示/悬浮气泡 |
| `.present` | `.present()` | `Window` | 唤醒窗口并将其置顶至前台焦点 |
| `.toggle_visible` | `.toggle_visible()` | `bool` | 切换窗口显隐（若被其他窗口遮挡则优先置顶唤醒） |
| `.hide` | `.hide()` | `Window` | 隐藏窗口或隐藏当前悬浮气泡 |
| `.minimize` | `.minimize()` | `Window` | 最小化窗口 |
| `.maximize` | `.maximize()` | `Window` | 最大化窗口 |
| `.restore` | `.restore()` | `Window` | 还原最小化或最大化的窗口 |
| `.close` | `.close()` | `bool` | 关闭窗口、模态框、抽屉、气泡或下拉浮层 |
| `.force_close` | `.force_close()` | `None` | 跳过拦截回调立即强制销毁窗口或模态框 |
| `.shortcut` | `.shortcut(spec: str, callback: EventCallback)` | `Window` | 绑定窗口级键盘快捷键（如 `'Ctrl+S'`） |
| `.icon` | `.icon(source: str)` | `Window` | 设置或更换前置矢量图标 |
| `.fullscreen` | `.fullscreen(fullscreen: bool = True)` | `Window` | 切换全屏模式 |
| `.corner_radius` | `.corner_radius(radius: int)` | `Window` | 动态调整窗口或模态框圆角半径 |
| `.persist` | `.persist(storage: AppStorage, key: str = 'main_window')` | `Window` | 绑定 `AppStorage` 自动记忆窗口位置、尺寸与最大化状态（含拔副屏防丢窗） |
| `.center` | `.center()` | `Window` | 将窗口移动至当前所在屏幕正中央 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `Window` | 为当前组件绑定右键上下文弹出菜单 |
| `.capture_rgb` | `.capture_rgb()` | `tuple[int, int, bytes]` | 离屏光栅化截取窗口图像，返回 `(width, height, rgb_bytes)` |
| `.save_png` | `.save_png(path: str)` | `Window` | 零第三方依赖（无需安装 Pillow）直接将当前窗口离屏帧缓冲区编码保存为无损 PNG 文件 |
| `.simulate_move` | `.simulate_move(x: int, y: int)` | `bool` | 测试注入：模拟鼠标移动至窗口坐标 `(x, y)` |
| `.simulate_click` | `.simulate_click(x: int, y: int, button: MouseButtonName \| str = 'left')` | `bool` | 测试注入：模拟点击指定坐标或系统托盘 |
| `.simulate_double_click` | `.simulate_double_click(x: int, y: int)` | `bool` | 测试注入：模拟双击窗口坐标 `(x, y)` |
| `.simulate_drag` | `.simulate_drag(x1: int, y1: int, x2: int, y2: int, steps: int = 5)` | `bool` | 测试注入：模拟从 `(x1, y1)` 拖拽至 `(x2, y2)` |
| `.simulate_scroll` | `.simulate_scroll(x: int, y: int, dy: int)` | `bool` | 测试注入：模拟滚轮滚动事件 |
| `.simulate_key` | `.simulate_key(key: str)` | `bool` | 测试注入：向聚焦控件发送按键或组合键 |

### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_close(callback)` | `Window` | 抽屉收起关闭，或窗口请求关闭时触发（窗口回调返回 `False` 可阻止关闭） |
| `.on_file_drop(callback)` | `Window` | 外部文件拖入窗口释放时触发（`ev.value` 为文件路径） |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.corner_radius_value` | `int` | 当前窗口圆角逻辑像素半径 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.is_shown` | `bool` | 窗口当前是否已映射显示 |
| `.is_minimized` | `bool` | 窗口当前是否处于最小化状态 |
| `.is_maximized` | `bool` | 窗口当前是否处于最大化状态 |
| `.is_frameless` | `bool` | 是否为无边框窗口 |
| `.skips_taskbar` | `bool` | 是否隐藏了任务栏图标 |
| `.close_policy_value` | `str` | 当前生效的窗口关闭策略名称 |
| `.is_overlay_open` | `bool` | 窗口顶层是否有正在打开的下拉、抽屉或气泡浮层 |
| `.native_handle` | `int` | 平台底层原生窗口句柄整数 |
| `.is_closed` | `bool` | 窗口或模态框是否已被关闭销毁 |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

