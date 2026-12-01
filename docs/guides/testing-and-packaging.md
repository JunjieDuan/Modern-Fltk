# 自动化 GUI 测试与独立 EXE 打包发布

`ModernFltk` 不仅适合快速开发，还内置了完整的**无头/离屏像素级自动化测试 API**，并天然适配 **PyInstaller / Nuitka** 打包出仅十余 MB 的免安装原生桌面程序。

---

## 1. 坐标级交互注入与像素快照测试（`pytest`）

传统 GUI 框架很难做 CI 自动化测试。`ModernFltk` 在每个控件上暴露了精确的窗口坐标矩形 `.bounds -> (x, y, w, h)`，并在 `Window` 上提供了同步事件注入器与 `capture_rgb()` 帧缓冲截图能力：

```python
from modernfltk import App, Flex, Input, PrimaryButton, Text, Window

def test_login_form_interaction() -> None:
    app = App(theme="zinc-dark")

    with Window("Test Window", width=400, height=240) as win:
        with Flex.column(padding=20, gap=10):
            user_in = Input(placeholder="Username")
            submit_btn = PrimaryButton("Submit")
            result_lbl = Text("Idle")

    submit_btn.on_click(lambda _e: result_lbl.set_text(f"Hello, {user_in.value}!"))
    app.flush()

    # 1. 获取输入框与按钮的真实几何中心坐标并注入点击/键盘事件
    ix, iy, iw, ih = user_in.bounds
    win.simulate_click(ix + iw // 2, iy + ih // 2)
    for ch in ("A", "l", "i", "c", "e"):
        win.simulate_key(ch)

    bx, by, bw, bh = submit_btn.bounds
    win.simulate_click(bx + bw // 2, by + bh // 2)

    # 2. 断言业务状态已精确更新
    assert result_lbl.value == "Hello, Alice!"

    # 3. 捕获窗口真实 RGB 像素帧缓冲区（可用于保存 PNG 或像素断言）
    w, h, rgb_bytes = win.capture_rgb()
    assert (w, h) == (400, 240)
    assert len(rgb_bytes) == w * h * 3

    win.force_close()
    app.flush()
```

### Linux 无界面服务器（GitHub Actions）运行测试

在没有物理显示器的 Linux CI 容器中，只需搭配 `xvfb-run` 虚拟帧缓冲即可 100% 跑通所有窗口渲染与截图测试：

```bash
xvfb-run -a python -m pytest -v
```

---

## 2. 使用 PyInstaller 打包独立免安装 `.exe` / `.app`

由于 `ModernFltk` 的所有矢量图标、三语系统词包、10 套主题与渲染引擎全部静态编译在单一原生模块 `modernfltk._core` 中（无散碎外部 CSS/HTML/DLL 依赖），使用 PyInstaller 打包极其干净简单！

### 单文件免安装打包命令（Windows / macOS / Linux 通用）

```bash
pip install pyinstaller

# --noconsole（或 -w）：隐藏黑色命令行黑框
# --onefile（或 -F）：打包为单个独立可执行文件
pyinstaller --noconsole --onefile --name "CRUDManager" examples/crud_manager.py
```

生成的独立可执行文件位于 `dist/CRUDManager.exe`（或 macOS `dist/CRUDManager.app`），可直接拷贝到任何没有安装 Python 或 Rust 的电脑上双击秒开运行！

### 附带自定义语言包或图标资源的 `.spec` 示例

如果你的项目包含外部 `locales/*.json` 或窗口图标 `assets/logo.png`，可使用 `sys._MEIPASS` 兼容路径辅助函数：

```python
from pathlib import Path
import sys

def resource_path(relative: str) -> str:
    base = Path(getattr(sys, "_MEIPASS", Path(__file__).resolve().parent))
    return str(base / relative)
```

打包时附带资源目录：

```bash
pyinstaller --noconsole --onefile \
  --add-data "locales:locales" \
  --add-data "assets:assets" \
  --icon "assets/app.ico" \
  main.py
```

---

## 3. 使用 Nuitka 编译为全原生机器码

若对源码保护与启动速度有极致要求，可使用 Nuitka 将 Python 业务代码也编译为 C 二进制：

```bash
pip install nuitka
python -m nuitka \
  --standalone \
  --onefile \
  --windows-console-mode=disable \
  --include-package=modernfltk \
  examples/crud_manager.py
```
