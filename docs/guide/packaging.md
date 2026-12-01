# 桌面系统集成、自动化测试与独立 EXE 打包

---

## 1. 桌面系统级能力速览

- **无边框圆角窗口**：`Window(..., frameless=True, corner_radius=10)` 配合 [`TitleBar`](../components/shell/title-bar.md)，保留系统任务栏图标、8 方向边缘缩放与混合 DPI 跨屏拖拽。
- **系统托盘后台常驻**：`win.close_to_tray(True)` 配合 [`SystemTray`](../components/shell/system-tray.md) 与 [`GlobalHotkey`](../components/shell/global-hotkey.md)，实现点击关闭隐藏至托盘并支持全局热键秒级唤醒。
- **防丢窗状态持久化**：[`AppStorage`](../api/storage.md) 配合 `win.persist(storage)` 与 `app.persist_preferences(storage)`，原子保存窗口几何位置、明暗主题与语言偏好，拔除副屏重启时自动将越界窗口拉回主屏可见区域。

---

## 2. 离屏帧缓冲截图与 `pytest` 自动化测试

无需人工点按，直接通过控件 `.bounds` 与 `Window.simulate_*` 在单元测试中验证完整 GUI 交互链路：

```python
def test_button_updates_text() -> None:
    app = App(theme="zinc-dark")
    with Window("Test", width=360, height=180) as win:
        with Flex.column(padding=20, gap=10):
            lbl = Text("Idle")
            btn = PrimaryButton("Run").on_click(lambda _e: lbl.set_text("Success"))

    app.flush()
    bx, by, bw, bh = btn.bounds
    win.simulate_click(bx + bw // 2, by + bh // 2)
    assert lbl.value == "Success"

    # 同步截取离屏 RGB 像素帧缓冲区
    w, h, rgb = win.capture_rgb()
    assert len(rgb) == w * h * 3
    win.force_close()
```

在无显示器的 Linux CI 服务器上搭配 `xvfb-run -a python -m pytest -v` 即可全自动执行。

---

## 3. 使用 PyInstaller 打包免安装单文件程序

`ModernFltk` 全部主题、内置图标与系统语言包均静态内嵌于单个原生扩展模块中，一行命令即可打出清爽的单文件可执行程序：

```bash
pip install pyinstaller

# 打包为无控制台黑框的独立可执行文件（dist/CRUDManager.exe）
pyinstaller --noconsole --onefile --name "CRUDManager" examples/crud_manager.py
```

若项目附带外部资源目录（如自定义 `.ttf` 字体或 `locales/` JSON），可通过 `--add-data` 一并打入：

```bash
pyinstaller --noconsole --onefile \
  --add-data "locales:locales" \
  --icon "assets/app.ico" \
  main.py
```

---

## 4. 使用 Nuitka 原生编译发布

```bash
pip install nuitka
python -m nuitka \
  --standalone \
  --onefile \
  --windows-console-mode=disable \
  --include-package=modernfltk \
  examples/crud_manager.py
```
