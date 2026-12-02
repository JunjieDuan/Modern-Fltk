"""Terminal 原生 ANSI 终端仿真器组件示例：展示 24-bit ANSI 彩色流、历史命令栏与后台子进程执行。

运行方式：
  python -m examples.components.terminal
"""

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
