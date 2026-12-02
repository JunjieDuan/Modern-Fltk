# ModernFltk

[![PyPI](https://img.shields.io/pypi/v/modernfltk?color=blue)](https://pypi.org/project/modernfltk/)
[![CI & Wheels](https://github.com/JunjieDuan/Modern-Fltk/actions/workflows/ci.yml/badge.svg)](https://github.com/JunjieDuan/Modern-Fltk/actions/workflows/ci.yml)
[![Documentation](https://img.shields.io/badge/docs-GitHub%20Pages-indigo)](https://junjieduan.github.io/Modern-Fltk/)
[![Python 3.10+](https://img.shields.io/badge/python-3.10%2B%20(abi3)-blue)](https://pypi.org/project/modernfltk/)
[![License: MIT](https://img.shields.io/badge/license-MIT-emerald)](https://github.com/JunjieDuan/Modern-Fltk/blob/main/LICENSE)

**用简洁优雅的 Python 声明式语法，驱动 Rust 内存安全与毫秒级原生跨平台桌面渲染。**

`ModernFltk` 是构建在 Rust [`fltk-rs`](https://github.com/fltk-rs/fltk-rs) 与 [`PyO3`](https://pyo3.rs/)（`abi3-py310` Stable ABI）之上的新一代跨平台 Python 桌面 GUI 框架。框架彻底隐藏了传统 C++ GUI 库繁琐的像素坐标计算、`begin()/end()` 容器栈与裸指针管理，提供一套**全类型安全（`100% mypy --strict`）、支持 10 套明暗主题与 4×4 超采样抗锯齿绘制**的 77 组件现代桌面套件。

![ModernFltk Enterprise CRUD Workbench](https://raw.githubusercontent.com/JunjieDuan/Modern-Fltk/main/docs/assets/screenshots/showcase_crud_manager.png)

---

## 核心亮点

- **Rust 级内存与主线程安全**：全库启用 `#![forbid(unsafe_code)]` 与零 `unwrap()`；所有 GUI 对象强制单主线程边界检查（跨线程误调立即抛出 `ModernFltkThreadError`），Python 回调异常安全隔离不崩进程。
- **超轻量单文件分发（~3 MB）**：基于 `abi3-py310` 稳定 ABI 构建单文件原生扩展（`.pyd` / `.so` / `.dylib`），无百兆浏览器或 Qt 运行时依赖，天然兼容 Python `3.10`–`3.13+` 与 `PyInstaller --onefile`。
- **4×4 超采样（16-Tap MSAA）与解析 SDF 抗锯齿渲染**：圆角按钮/胶囊、同心单选环、聚焦环、环形占比图（`DonutChart`）、阈值仪表盘（`Gauge`）与渐变面积折线图（`LineChart`）边缘丝滑圆润，支持 Win11 DWM 原生圆角无边框窗口。
- **99 项公开导出（77 个独立组件）**：开箱内置可折叠 `Sidebar`、四向 `Drawer`、`Ctrl+K` `CommandPalette`、十万行 $O(1)$ 虚拟化且支持原生中文/日文输入法原地编辑与 `Ctrl+C` Excel 复制的 `DataGrid`、多选芯片下拉 `MultiSelect`、双栏穿梭框 `Transfer`、聚合校验 `Form`、原生 ANSI/VT100 交互终端 `Terminal`、7 类实时监控图表、语法高亮 `CodeBlock`、流式 `MarkdownView`、2D 矢量 `Canvas` 以及系统托盘 `SystemTray` 与全局热键 `GlobalHotkey`。
- **内置中 / 英 / 日实时零重建热切换**：内置 `zh-CN` / `en-US` / `ja-JP` 系统词包与语种感知字体自动优选，调用 `app.set_locale(...)` 即可原地刷新全界面文案与布局。

---

## 安装

```bash
pip install modernfltk
```

从源码本地构建开发版（需安装 Rust Stable 工具链）：

```bash
git clone https://github.com/JunjieDuan/Modern-Fltk.git
cd Modern-Fltk
pip install "maturin>=1.7,<2.0" -e ".[dev,docs]"
maturin develop --release
```

---

## 30 秒快速上手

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

with Window(title="ModernFltk Demo", width=460, height=280, resizable=True) as window:
    with Flex.column(padding=24, gap=12, align="center", justify="center"):
        Text("ModernFltk").size(28).weight("bold")
        Text("A modern Python GUI powered by Rust and FLTK.").size(14).muted()

        with Flex.row(gap=10, justify="center", fill=False):
            PrimaryButton("立即体验", icon="zap").width(140).height(40).on_click(
                lambda _e: Toast.show(window, "欢迎使用 ModernFltk！", variant="success")
            )
            SecondaryButton("关闭窗口").width(120).height(40).on_click(
                lambda _e: window.close()
            )

app.run()
```

---

## 官方图文文档与组件手册

完整开发指南、**77 篇带真实运行截图的单组件独立文档**、API 字典与四大实战工程拆解请访问在线文档站：

- **官方文档站首页**：<https://junjieduan.github.io/Modern-Fltk/>
- **77 个独立组件总览**：<https://junjieduan.github.io/Modern-Fltk/components/>
- **快速上手与布局/主题/并发/国际化指南**：<https://junjieduan.github.io/Modern-Fltk/guide/quickstart/>
- **77 个单组件可运行源码目录**：[`examples/components/`](https://github.com/JunjieDuan/Modern-Fltk/tree/main/examples/components)
- **底层 Rust/PyO3 架构与 17 条防坑铁律**：<https://junjieduan.github.io/Modern-Fltk/architecture/>

---

## 8 大组件分类全景（99 项公开导出）

| 分类 | 包含组件与核心类 |
| :--- | :--- |
| **通用 (General)** | `Button` · `PrimaryButton` · `SecondaryButton` · `Icon` · `Text` · `Kbd` |
| **布局 (Layout)** | `Flex` · `Grid` · `Card` · `SplitPane` · `Scroll` · `Separator` · `Spacer` · `Spacing` |
| **窗口与系统壳 (Shell)** | `Window` · `TitleBar` · `MenuBar` · `StatusBar` · `SystemTray` · `GlobalHotkey` |
| **导航 (Navigation)** | `Sidebar` · `Tabs` · `Tab` · `SegmentedControl` · `Breadcrumb` · `Pagination` · `Steps` · `CommandPalette` |
| **数据录入 (Data Entry)** | `Form` · `FormField` · `Input` · `Textarea` · `NumberInput` · `TagInput` · `Checkbox` · `Switch` · `RadioGroup` · `Select` · `ComboBox` · `MultiSelect` · `Transfer` · `Slider` · `RangeSlider` · `DatePicker` · `Calendar` · `TimePicker` · `ColorPicker` · `FilePicker` · `FolderPicker` |
| **数据展示 (Data Display)** | `DataGrid` · `Table` · `ListView` · `TreeView` · `Timeline` · `Accordion` · `Collapsible` · `Badge` · `Avatar` · `Image` · `EmptyState` · `CodeBlock` · `Terminal` · `MarkdownView` |
| **图表与画布 (Charts & Canvas)** | `StatCard` · `Sparkline` · `LineChart` · `BarChart` · `DonutChart` · `Gauge` · `Canvas` · `DrawContext` |
| **反馈与浮层 (Feedback)** | `Alert` · `Toast` · `Tooltip` · `Notification` · `Modal` · `Dialog` · `Drawer` · `Popover` · `ContextMenu` · `ProgressBar` · `Spinner` · `Skeleton` |
| **运行时与基础设施** | `App` · `Theme` · `Color` · `State` · `Timer` · `TaskContext` · `TaskHandle` · `I18n` · `AppStorage` · `Event` · 5 类 `ModernFltk*Error` |

---

## 四大旗舰实战参考项目

克隆仓库后可直接运行位于 [`examples/`](https://github.com/JunjieDuan/Modern-Fltk/tree/main/examples) 下的完整参考工程：

```bash
python -m examples.crud_manager    # 企业级 CRUD 权限管理工作台（复选框/行内动作/真分页/双抽屉审批流）
python -m examples.task_manager    # 系统任务管理器与 100,000 行 0.25ms 虚拟化内核日志台
python -m examples.node_editor     # 可视化 DSP 贝塞尔节点编辑器与实时 Python AST 编译器
python -m examples.ai_chat_client  # 中/英/日三语流式 Markdown AI 对话与本地 RAG 工作台
```

---

## 开源许可

本项目采用商业友好的 [MIT License](https://github.com/JunjieDuan/Modern-Fltk/blob/main/LICENSE) 开源发布。
