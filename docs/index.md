# ModernFltk

**用 Python 的简洁声明式语法，驱动 Rust 内存安全与毫秒级原生桌面渲染。**

`ModernFltk` 是构建在 Rust [`fltk-rs`](https://github.com/fltk-rs/fltk-rs) 与 [`PyO3`](https://pyo3.rs/) 之上的新一代跨平台 Python 桌面 GUI 框架。它彻底隐藏了传统 C++ GUI 库繁琐的坐标计算、`begin()/end()` 容器生命周期与裸指针陷阱，向 Python 开发者提供一套**语义化、全类型安全（`100% mypy --strict`）、支持现代明暗主题与 4×4 超采样抗锯齿绘制**的生产级桌面组件库。

![企业级权限与用户 CRUD 管理工作台](assets/screenshots/showcase_crud_manager.png)

---

## 核心特性一览

| 核心优势 | 技术实现与工程价值 |
| :--- | :--- |
| **内存与线程绝对安全** | Rust 侧全局启用 `#![forbid(unsafe_code)]` 与零 `unwrap()`；所有 GUI 对象强制 `#[pyclass(unsendable)]` 单线程检查，Python 回调异常安全隔离不崩溃。 |
| **4×4 超采样现代视觉** | 自研 16-Tap MSAA 2D 圆角/胶囊/同心环/聚焦环与矢量图标引擎，支持 Win11 DWM 原生窗口圆角、10 套预设主题与 `Theme.custom()` 实时换肤。 |
| **99 个开箱即用导出项** | 覆盖无边框 `TitleBar`、`SystemTray`、`GlobalHotkey`、`CommandPalette`、十万行虚拟化可编辑 `DataGrid`、`Form`、原生 ANSI `Terminal`、`MultiSelect`、`Transfer`、`Steps`、`Timeline`、7 类原生图表、语法高亮 `CodeBlock` 与流式 `MarkdownView`。 |
| **超轻量体积与极速冷启动** | 单 `.pyd` / `.so` 原生扩展仅数 MB，无需捆绑上百 MB 浏览器或 Qt 运行时；视口虚拟化十万行表格首帧仅 `~0.25 ms`。 |
| **内置中/英/日实时热切换** | 内置 `zh-CN` / `en-US` / `ja-JP` 系统词包与语种感知字体优选，通过 `.i18n("key")` 实现零重建全界面原地换语种。 |
| **AI 与 IDE 极致友好** | 完整 2,900+ 行严格 `.pyi` 类型存根，零魔法隐式上下文，大模型一次生成即可通过编译与静态类型检查。 |

---

## 30 秒极速体验

```python
from modernfltk import (
    App,
    Flex,
    PrimaryButton,
    SecondaryButton,
    Text,
    Toast,
    Window,
)

app = App(theme="zinc-dark", locale="zh-CN")

with Window(title="ModernFltk Demo", width=460, height=280) as window:
    with Flex.column(padding=24, gap=12, align="center", justify="center"):
        Text("ModernFltk").size(28).weight("bold")
        Text("A modern Python GUI powered by Rust and FLTK.").size(14).muted()

        with Flex.row(gap=10, justify="center", fill=False):
            PrimaryButton("立即开始", icon="zap").width(140).height(40).on_click(
                lambda _e: Toast.show(window, "欢迎使用 ModernFltk！", variant="success")
            )
            SecondaryButton("关闭窗口").width(120).height(40).on_click(
                lambda _e: window.close()
            )

app.run()
```

---

## 技术选型对比

| 维度 | ModernFltk | Tkinter / CustomTkinter | PyQt6 / PySide6 | Electron / PyWebView |
| :--- | :--- | :--- | :--- | :--- |
| **分发体积** | **极小（单文件数 MB）** | 小（随标准库） | 较大（80MB ～ 180MB+） | 极大（120MB+ 或依赖系统 WebView） |
| **许可证** | **MIT 商业友好** | Python License | GPLv3 / LGPLv3 | MIT |
| **十万行数据表格** | **内置 $O(1)$ 虚拟化 + 原生输入法编辑** | 严重卡顿 | 需自行实现复杂 `QAbstractTableModel` | 依赖前端虚拟列表 + IPC 序列化开销 |
| **图表 / Markdown / 代码高亮** | **Rust 原生内置** | 无 | 需额外集成三方重型包 | 依赖 Web 前端生态 |
| **声明式上下文布局** | **`with Window / Flex / Card:` 原生支持** | 命令式 `pack/grid` | 命令式 `addWidget` / UI 文件 | HTML + CSS |
| **严格类型存根** | **`100% mypy --strict`** | 部分支持 | 较好 | 跨语言弱类型 JSON 桥接 |

---

## 文档阅读路线图

1. **新手入门**：阅读 [安装与环境配置](guide/installation.md) 与 [快速上手教程](guide/quickstart.md)，掌握声明式上下文树与事件回调写法。
2. **核心机制**：了解 [声明式布局指南](guide/layout.md)、[主题与色彩定制](guide/theming.md)、[状态管理与多线程并发](guide/state-and-tasks.md) 与 [多国语国际化](guide/i18n.md)。
3. **单组件查阅**：进入 [组件总览（77 个独立组件页面）](components/index.md)，按 **通用、布局、桌面壳、导航、数据录入、数据展示、图表、反馈** 八大分类独立查阅每个组件的实时预览图、完整可运行示例与 API 参数表。
4. **实战工程与打包**：查看 [实战案例库](examples/index.md) 与 [桌面集成、测试与打包](guide/packaging.md)。
