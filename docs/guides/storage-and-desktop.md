# 桌面壳深度集成与状态持久化

作为真正的原生桌面 GUI 框架，`ModernFltk` 提供了一整套 Web 页面无法企及的操作系统级集成能力：**无边框圆角窗口、常驻系统托盘、全局跨进程唤醒热键、原生桌面通知与防丢窗状态持久化**。

![窗口与桌面壳运行截图](../assets/screenshots/01_window_and_shell.png)

---

## 1. 无边框圆角窗口与可组合 `TitleBar`

开启 `Window(..., frameless=True, corner_radius=10)` 后，系统丑陋的传统白色标题栏会被移除，同时框架在底层自动完成：

- **Win11 DWM 原生硬件圆角裁剪**与阴影边框同步；
- **系统任务栏图标、最小化/还原动画及 `Alt+Tab` 缩略图保留**；
- **窗口四周 8 方向鼠标拖拽缩放**；
- **跨混合 DPI 多显示器拖拽 `TitleBar` 平滑移动、双击最大化还原与最大化撕离拖拽**。

```python
from modernfltk import App, Badge, Button, Flex, Icon, SegmentedControl, Spacer, Text, TitleBar, Window

app = App(theme="zinc-dark")

with Window("My Studio", width=960, height=620, frameless=True, corner_radius=10) as win:
    win.min_size(720, 480).icon("layers")

    # TitleBar 作为 Window 的第一个直接子容器
    with TitleBar(height=42, gap=8):
        Icon("layers", size=16, color="primary")
        Text("ModernFltk Studio").size(13).weight("bold")
        Badge("v1.3", variant="secondary")
        Spacer()
        # 标题栏中间或右侧可自由嵌入分段切换器、搜索按钮、头像等任意交互控件！
        SegmentedControl(["编辑", "预览", "调试"], value="编辑")
        Spacer()
        Button("设置", variant="ghost", icon="settings").padding((8, 4))

    with Flex.column(padding=20, fill=True):
        Text("主工作区内容")

app.run()
```

---

## 2. `SystemTray` 系统托盘后台常驻与 `close_to_tray`

制作类似微信、Clash、Docker Desktop 或监控助手这类点击右上角 `×` 隐藏到右下角托盘继续运行的程序，仅需两行绑定：

```python
from modernfltk import App, GlobalHotkey, SystemTray, Text, Flex, Window

app = App(theme="zinc-dark")

with Window("后台守护助手", width=480, height=300) as win:
    # 点击窗口关闭按钮时仅隐藏到托盘，不销毁窗口也不退出进程
    win.close_to_tray(True)
    with Flex.column(padding=24):
        Text("点击右上角关闭按钮将最小化至系统托盘，按 Ctrl+Alt+M 可随时全局唤醒。")

# 创建系统托盘图标并绑定主窗口（左键单击托盘自动切换窗口显隐）
tray = (
    SystemTray(icon="activity", tooltip="守护助手运行中")
    .bind_window(win, toggle_on_click=True)
    .add("显示主面板", lambda _e: win.present())
    .add_check("开机自启监控", True, lambda ev: print("勾选状态:", ev.checked))
    .add_separator()
    .add("彻底退出程序", lambda _e: app.quit())
)

# 注册跨进程全局快捷键：即使窗口隐藏且焦点在浏览器/IDE 中也能立即唤醒主窗口！
hotkey = GlobalHotkey("Ctrl+Alt+M", lambda _e: win.present())

app.run()
```

---

## 3. `AppStorage` 原子持久化与拔副屏防丢窗保护

`AppStorage` 会自动将配置以临时文件原子替换（Atomic Write-Rename）的方式写入各平台标准用户配置目录（Windows `%APPDATA%`、macOS `~/Library/Application Support`、Linux `$XDG_CONFIG_HOME`），即使断电也绝不损坏 JSON 配置文件。

```python
from modernfltk import App, AppStorage, Window

storage = AppStorage("com.mycompany.my_desktop_app")

app = App()
# 自动持久化并恢复用户上次选择的明暗主题（theme）与界面语言（locale）！
app.persist_preferences(storage)

with Window("支持记忆位置与大小的窗口", width=900, height=600) as win:
    # 自动记忆窗口坐标 (x, y)、宽高 (w, h) 与最大化状态；
    # 内置多显示器边界检测：若上次窗口位于外接副屏且本次启动已拔掉副屏，会自动拉回主屏幕可见区！
    win.persist(storage, key="main_window")

# 也可随时读写业务键值配置
storage.set("recent_projects", ["D:/proj_a", "D:/proj_b"])
recent: list[str] = storage.get("recent_projects", default=[])
```

---

## 4. `Notification` 原生桌面通知

```python
from modernfltk import Notification

Notification.send(
    title="模型微调已完成",
    body="验证集准确率达到 98.4%，点击返回工作台查看曲线。",
    level="info",  # "info" | "warning" | "error"
    app_name="ModernFltk AI Studio",
)
```
