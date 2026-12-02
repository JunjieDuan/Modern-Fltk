# Terminal 原生终端仿真器

基于 FLTK 1.4 `Fl_Terminal` 深度定制的原生 ANSI/VT100/24-bit 真彩色终端仿真与非阻塞子进程执行组件，内置顶栏运行态指示灯、`停止 / 清屏 / 复制` 胶囊按钮、支持中文输入法与 `↑/↓` 历史回溯的交互式命令输入栏，以及零黑框闪烁（Windows `CREATE_NO_WINDOW`）的后台命令/持久 Shell 管道。

---

## 何时使用

- 在桌面工具内直接嵌入构建/打包/部署实时彩色输出台（如 `cargo build`、`pip install`、`ffmpeg`、`kubectl logs`、`docker compose`），无需弹出系统黑框控制台。
- 构建内置交互式命令行、设备串口/SSH 调试台、Python/SQL REPL 面板或 AI Agent 工具执行沙盒。
- 需要完整解析标准 ANSI/VT100 转义序列（16 色、256 色、`38;2;R;G;B` 24-bit 真彩色、粗体、清屏与光标定位）且保持数千行环形回滚缓冲区低内存占用时。

---

## 运行效果预览

![Terminal 原生终端仿真器](../../assets/screenshots/components/terminal.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.terminal`
- **独立源码**：[`examples/components/terminal.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/terminal.py)

```python
from __future__ import annotations

import sys

from modernfltk import App, Flex, PrimaryButton, SecondaryButton, Spacer, Terminal, Text, Window

BOOT_ANSI_LOG = (
    "\x1b[1;38;2;56;189;248m=== ModernFltk Native ANSI / VT100 Terminal ===\x1b[0m\n"
    "\x1b[38;2;52;211;153m[READY]\x1b[0m UTF-8 · 24-bit TrueColor · CREATE_NO_WINDOW Subprocess\n\n"
    "\x1b[1;38;2;52;211;153m[10:24:01] INFO \x1b[0m Compiling \x1b[1mmodernfltk v0.1.1\x1b[0m (release + fat LTO)\n"
    "\x1b[1;38;2;96;165;250m[10:24:03] STEP \x1b[0m Linking native wheel \x1b[38;2;147;197;253mmodernfltk._core.pyd\x1b[0m (2.98 MB)\n"
    "\x1b[1;38;2;251;191;36m[10:24:04] WARN \x1b[0m Cache miss on worker-eu-02, warming edge replica...\n"
    "\x1b[1;38;2;52;211;153m[10:24:05] PASS \x1b[0m \x1b[38;2;110;231;183m59/59 GUI & headless tests passed\x1b[0m in \x1b[1m24.7s\x1b[0m\n"
)


def build_demo(app: App) -> Window:
    _ = app
    py_exe = sys.executable

    with Window(title="Terminal 原生终端与命令执行器", width=740, height=400) as win:
        with Flex.column(padding=18, gap=10, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Terminal 原生 ANSI 终端仿真器").size(17).weight("bold")
                Spacer()
                run_btn = PrimaryButton("运行诊断脚本", icon="play")
                shell_btn = SecondaryButton("启动系统 Shell", icon="terminal")
                clear_btn = SecondaryButton("清屏")

            term = (
                Terminal(
                    BOOT_ANSI_LOG,
                    title="build-runner — bash / cmd",
                    prompt="mfltk$ ",
                    interactive=True,
                )
                .flex(1.0)
                .on_command(
                    lambda ev: (
                        term.run_command(str(ev.value))
                        if not term.is_running and str(ev.value or "").strip()
                        else None
                    )
                )
                .on_exit(
                    lambda ev: term.writeln(
                        f"\x1b[90m[process exited with code {ev.value}]\x1b[0m"
                    )
                )
            )

    run_btn.on_click(
        lambda _e: term.run_command(
            f'"{py_exe}" -c "import platform, sys; '
            "print('\\x1b[1;35m[DIAG]\\x1b[0m Python', sys.version.split()[0], 'on', platform.platform())\""
        )
    )
    shell_btn.on_click(lambda _e: term.start_shell())
    clear_btn.on_click(lambda _e: term.clear())
    return win


if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
```

---

## 键盘快捷键与交互细节

| 快捷键 / 操作 | 行为说明 |
| :--- | :--- |
| **`Enter`**（底部输入栏） | 将命令写入历史栈、回显至终端屏幕，若存在活跃持久 Shell 则自动写入子进程 `stdin`，并触发 `.on_command` 回调 |
| **`Up` / `Down`**（底部输入栏） | 在最近 200 条历史命令之间上下回溯，回到底部时自动恢复未发送草稿 |
| **`Ctrl + L`**（底部输入栏） | 快速清屏并将光标归位到左上角（保留历史命令栈） |
| **`Ctrl + C`** | 在终端输出区有鼠标划选文本时复制选区；在输入栏无选区且有后台子进程运行时立即终止进程树并输出 `^C [terminated]` |
| **输入 `"clear"` / `"cls"`** | 内置快捷清屏指令，清空屏幕与回滚缓冲区 |

---

## API 参考

### 构造函数

```python
Terminal(
    text: str = "",
    title: str | None = "Terminal",
    prompt: str = "$ ",
    interactive: bool = True,
    header: bool = True,
    ansi: bool = True,
    history_rows: int = 2000,
    font_size: int = 13,
)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `text` | `str` | `""` | 初始写入终端缓冲区的 UTF-8 / ANSI 文本 |
| `title` | `str \| None` | `"Terminal"` | 顶栏左侧显示的终端会话标题 |
| `prompt` | `str` | `"$ "` | 底部交互输入栏左侧显示的命令提示符前缀 |
| `interactive` | `bool` | `True` | 是否显示底部交互式命令输入栏（纯日志流监控场景可设为 `False`） |
| `header` | `bool` | `True` | 是否显示顶部状态操作栏（含标题、运行指示灯、停止/清屏/复制胶囊按钮） |
| `ansi` | `bool` | `True` | 是否启用 ANSI / VT100 颜色与光标控制转义序列解析 |
| `history_rows` | `int` | `2000` | 环形回滚历史缓冲区最大保留行数 |
| `font_size` | `int` | `13` | 终端等宽字体逻辑像素字号（`8` ～ `48`） |

### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.write` | `.write(text: str)` | `Terminal` | 向终端流式追加 UTF-8 / ANSI 字符串（不自动补换行） |
| `.writeln` | `.writeln(line: str = "")` | `Terminal` | 向终端追加一行文本并自动附带 `"\n"` |
| `.write_bytes` | `.write_bytes(data: bytes)` | `Terminal` | 直接追加原始字节流（自动处理跨分块多字节 UTF-8 序列） |
| `.clear` | `.clear(clear_history: bool = False)` | `Terminal` | 清空当前可见屏幕并归位光标；`clear_history=True` 时一并清空回滚区与历史命令栈 |
| `.reset` | `.reset()` | `Terminal` | 完全重置终端属性、光标、屏幕、回滚历史与命令历史 |
| `.set_ansi` | `.set_ansi(enabled: bool = True)` | `Terminal` | 动态开启或关闭 ANSI 转义序列解析 |
| `.set_title` | `.set_title(title: str \| None = None)` | `Terminal` | 更新顶栏左侧显示的终端标题文案 |
| `.i18n_title` | `.i18n_title(key: str, **params: Any)` | `Terminal` | 为顶栏标题绑定多语言词条键，切换 `locale` 时自动刷新 |
| `.set_prompt` | `.set_prompt(prompt: str)` | `Terminal` | 更新底部命令栏前缀提示符并自动重算输入框布局宽度 |
| `.set_interactive` | `.set_interactive(enabled: bool = True)` | `Terminal` | 动态显隐底部交互式命令输入栏 |
| `.submit_command` | `.submit_command(command: str)` | `Terminal` | 以编程方式提交一条交互命令（等同用户在底部输入栏按回车） |
| `.run_command` | `.run_command(command: str, cwd: str \| None = None, env: Mapping[str, str] \| None = None, echo: bool = True)` | `Terminal` | 在后台非阻塞启动单次子进程（Windows 自动启用 `CREATE_NO_WINDOW` 隐藏黑框），实时将 `stdout`/`stderr` 流式推入终端 |
| `.start_shell` | `.start_shell(shell: str \| None = None, cwd: str \| None = None, env: Mapping[str, str] \| None = None)` | `Terminal` | 启动持久交互式 Shell（默认 Windows 为 `cmd.exe`，Unix/macOS 为 `$SHELL`），底部输入栏回车直连子进程 `stdin` |
| `.send_input` | `.send_input(data: str)` | `bool` | 向当前运行中的子进程 `stdin` 发送原始字符串（无活跃进程时返回 `False`） |
| `.terminate` | `.terminate()` | `bool` | 立即终止当前运行中的子进程及其子进程树（Windows 自动执行进程树清理），成功终止返回 `True` |
| `.copy_selection` | `.copy_selection()` | `str` | 复制当前鼠标选区文本至系统剪贴板（无选区时自动复制全部终端文本）并返回该字符串 |
| `.width` / `.height` | `.width(width: int)` / `.height(height: int)` | `Terminal` | 设置固定逻辑像素宽高，支持链式调用 |
| `.flex` / `.col_span` | `.flex(weight: float = 1.0)` / `.col_span(span: int)` | `Terminal` | 设置在父级 `Flex` / `Grid` 容器中的弹性权重或跨列数 |
| `.visible` / `.disabled` | `.visible(visible: bool = True)` / `.disabled(disabled: bool = True)` | `Terminal` | 切换组件可见性（自动收拢布局空白）或禁用交互输入状态 |
| `.tooltip` / `.context_menu` | `.tooltip(text: str)` / `.context_menu(menu: ContextMenu)` | `Terminal` | 绑定悬停气泡提示或自定义右键上下文菜单 |

### 事件回调 (Events)

| 回调注册方法 | `Event.event_type` | `Event.value` 载荷说明 |
| :--- | :--- | :--- |
| `.on_command(callback)` | `"command"` | `str`：用户在底部交互输入栏回车提交（或调用 `.submit_command`）的命令字符串 |
| `.on_output(callback)` | `"output"` | `str`：后台子进程 `stdout` / `stderr` 实时到达的增量文本块 |
| `.on_exit(callback)` | `"exit"` | `int`：后台子进程退出码（正常结束为 `0`，强制终止为 `-1`；执行的命令字符串附带在 `Event.row[0]`） |

### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.text` | `str` | 当前终端缓冲区完整纯文本内容（含回滚历史行，已剥离 ANSI 控制码） |
| `.selection_text` | `str` | 当前鼠标拖拽选中的终端文本（无选区时为 `""`） |
| `.is_running` | `bool` | 当前是否有通过 `.run_command` 或 `.start_shell` 启动的活跃后台进程 |
| `.last_exit_code` | `int \| None` | 最近一次结束的后台子进程退出状态码（尚未运行过进程时为 `None`） |
| `.command_history` | `list[str]` | 已提交的交互式历史命令列表副本 |
| `.cursor_pos` | `tuple[int, int]` | 当前终端光标所在的 `(row, col)` 网格坐标 |
| `.display_size` | `tuple[int, int]` | 当前终端可视区域的 `(rows, cols)` 字符网格尺寸 |
| `.is_disabled` | `bool` | 当前组件是否处于禁用状态 |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |
