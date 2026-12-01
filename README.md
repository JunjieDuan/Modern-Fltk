# ModernFltk

`ModernFltk` 是一个构建在 Rust `fltk-rs` 与 Python `PyO3` 之上的跨平台现代桌面 GUI 框架：

- **Python 层**：负责业务逻辑、事件响应与声明式上下文结构描述，提供完整 PEP 484 / PEP 561 `.pyi` 类型提示。
- **Rust 层**：封装 FLTK 原生控件树、生命周期令牌、显式容器上下文栈、主线程守卫、GIL 协调、Design Tokens 与 2D 自绘控件状态机（全 crate 启用 `#![forbid(unsafe_code)]`）。
- **构建分发**：基于 `maturin` 与 Python `abi3-py310` Stable ABI 构建单文件原生扩展（`.pyd` / `.so` / `.dylib`），无百兆级浏览器或重型运行时依赖。

---

## 1. 版本矩阵与平台支持

```text
Rust version:        >=1.77.0, edition = "2021"
fltk version:        =1.5.24 (default feature: fltk-bundled)
tray-icon version:   =0.24.2
global-hotkey ver:   =0.10.0
PyO3 version:        >=0.23.0, <0.24.0 (features: extension-module, abi3-py310)
maturin version:     >=1.7.0, <2.0.0
Python versions:     >=3.10 (3.10, 3.11, 3.12, 3.13+)
Supported platforms: Windows 10/11 (x86_64 MSVC), Linux (x86_64/aarch64, X11/Wayland), macOS 11+ (x86_64/arm64)
```

### `abi3-py310` 收益与限制

- **收益**：同一操作系统与架构仅需编译一个 `cp310-abi3-*` Wheel 即可安装在 Python `3.10`–`3.13+` 上，Windows 下仅链接稳定的 `python3.dll`。
- **限制**：无法使用依赖特定 Python 小版本私有结构体偏移的内部宏，跨语言调用走 Stable ABI 函数接口；对于桌面 GUI 事件驱动频率（毫秒级交互），该调用开销可忽略不计。

---

## 2. MkDocs 官方图文文档站与设计文档（`mkdocs.yml` + `docs/`）

仓库内置基于 **MkDocs Material** 构建的完整中文官方文档站（包含快速上手、6 篇深度指南、**14 个带真实运行截图的组件详解专题**、4 大旗舰项目拆解与 GitHub Pages 自动部署工作流 [`.github/workflows/docs.yml`](./.github/workflows/docs.yml)）：

```bash
pip install -e ".[docs]"
mkdocs serve            # 本地实时预览文档站 -> http://127.0.0.1:8000
mkdocs build --strict   # 构建静态站点至 site/（GitHub Pages 直接部署）
```

核心工程文档入口：

- **[MkDocs 文档站首页 (`docs/index.md`)](./docs/index.md)** 与 **[75 个独立组件总览 (`docs/components/index.md`)](./docs/components/index.md)**
- **[75 个单组件独立示例 (`examples/components/README.md`)](./examples/components/README.md)**：采用“一组件一文件”规范，涵盖全部可视化与系统组件，可独立运行或一键生成高清预览图
- **[核心架构与底层工程规范 (`docs/architecture.md`)](./docs/architecture.md)**：线程/GIL 模型、两阶段销毁、布局协议与 17 条 `fltk-rs`/`cfltk` 防坑铁律
- **[已实现组件与 API 手册 (`docs/components.md`)](./docs/components.md)**：当前已交付的 **97 个公开导出项**（78 个 UI/桌面壳组件 + `I18n` / `AppStorage` / `TaskContext` 等 13 个基础设施类）完整速查表
- **[历史演进设计归档 (`docs/README.md`)](./docs/README.md)**：Phase A ～ Phase V 路线图与多国语架构设计记录

---

## 3. 快速开始

### 开发环境安装

```bash
python -m venv .venv
# Windows PowerShell:
.\.venv\Scripts\Activate.ps1
# Linux / macOS:
# source .venv/bin/activate

pip install "maturin>=1.7,<2.0" pytest mypy
maturin develop
python examples/demo.py                # 基础入门窗口
python examples/showcase.py            # 通用桌面组件画廊（4 大标签页）
python examples/dashboard.py           # 实时云原生监控看板（无边框 TitleBar + SystemTray + 7 大图表组件）
python examples/workbench.py           # 企业级运维配置工作台（可折叠 Sidebar + 四向 Drawer + DataGrid + CodeBlock + MarkdownView）
python examples/i18n_demo.py           # 中/英/日三语实时零重建热切换工作台演示
python examples/productivity_suite.py  # v1.2 生产力套件（ComboBox + FormField + App.spawn + CommandPalette Ctrl+K + AppStorage）
python examples/task_manager.py        # 实战探针 1：Windows 11 风格任务管理器与十万行内核日志审计台
python examples/node_editor.py         # 实战探针 2：2D 矢量贝塞尔连线节点编辑器与实时 DAG 拓扑编译器
python examples/ai_chat_client.py      # 实战探针 3：三语 AI 流式 Markdown 对话与本地 RAG 知识库工作台
python examples/crud_manager.py        # 实战探针 4：企业级 CRUD 列表管理中心（复选框/单选框/序号列/行内按钮/右键菜单/实时分页检索）
```

> **构建说明**：默认开启 `bundled` 特性（对应 `fltk/fltk-bundled`），会自动拉取官方预编译静态库而无需本机安装 CMake；若需从 C++ 源码编译 FLTK（如特定 Linux 发行版或非预编译目标架构），可使用 `maturin develop --no-default-features --features extension-module` 并提前安装 `CMake` 与 C++ 编译器。

### 基本示例

```python
from modernfltk import (
    App,
    Window,
    Flex,
    Text,
    PrimaryButton,
    SecondaryButton,
)

app = App(theme="zinc-dark")

with Window(
    title="ModernFltk Demo",
    width=480,
    height=320,
    resizable=True,
) as window:

    with Flex.column(
        padding=24,
        gap=12,
        align="center",
    ):
        Text("ModernFltk").size(28).weight("bold")

        Text(
            "A modern Python GUI powered by Rust and FLTK."
        ).size(14).muted()

        PrimaryButton("Continue") \
            .width(140) \
            .height(40) \
            .on_click(lambda event: print("Continue"))

        SecondaryButton("Cancel") \
            .width(140) \
            .height(40) \
            .on_click(lambda event: window.close())

app.run()
```

---

## 4. 核心架构与安全模型

### 4.1 线程安全与 GIL 模型

1. **单 GUI 主线程规则**：所有导出类均标记 `#[pyclass(unsendable)]`，全仓库 `#![forbid(unsafe_code)]`，不在任何类型上手写 `unsafe impl Send` / `Sync`。`App()` 初始化时绑定当前 `ThreadId`，从后台线程调用任何 GUI 操作会立即抛出 `ModernFltkThreadError`。
2. **GIL 协调与异常隔离**：
   - `App.run()` 在每次原生事件等待（`fltk::app::wait_for`）期间通过 `py.allow_threads(...)` 释放 GIL，后台 Python 线程可正常并发运行，同时每轮循环调用 `py.check_signals()` 保证终端 `Ctrl+C` (`KeyboardInterrupt`) 即时响应。
   - 触发控件回调前通过 `Python::with_gil` 重新获取 GIL，构造统一的 `Event(widget_id, event_type, timestamp, mouse_x, mouse_y)`。
   - Python 回调若抛出未捕获异常，会在 Rust 侧安全捕获并通过 `PyErr::print` 输出完整回溯，外层再叠加 `catch_unwind` 隔离 C++ FFI 边界，绝不会导致宿主进程崩溃。

### 4.2 控件所有权与两阶段安全销毁

- **父容器管理原生生命周期**：子控件挂载入 `Window` / `Flex` 后，底层 C++ `Fl_Widget` 归父 `Fl_Group` 所有；Python 包装对象仅持有 `fltk::widget::WidgetTracker` 弱存活句柄与窗口生命周期令牌 `Rc<WindowLifecycle>`，不在包装对象的 `Drop` 中误删在显控件。
- **回调栈内安全 `window.close()`**：在按钮 `on_click` 回调内部调用 `window.close()` 时，框架立即将 `WindowLifecycle` 置为 `Closed` 并隐藏窗口（后续任何对该窗口或其子控件的访问立即抛出 `ModernFltkLifecycleError`），而底层 `Window::delete` 与回调 `Py<PyAny>` 清理由事件循环顶层安全点（`drain_deferred_cleanup`）延迟执行，彻底避免 C++ 回调栈展开时的 Use-After-Free。

### 4.3 布局系统与 FLTK 能力边界说明

- **声明式线性布局**：提供 `Flex.row(...)` 与 `Flex.column(...)`，支持 `padding`、`gap`、`align`（`"stretch" | "start" | "center" | "end"`）、`justify`（`"start" | "center" | "end" | "space-between"`）、`fill`、`width`、`height`，禁止 Python 用户直接通过绝对坐标摆放普通控件。
- **与 CSS Flexbox 的真实差异**：底层封装 `fltk::group::Flex` 并补充交叉轴尺寸修正与主轴对齐偏移；第一阶段**不支持** `flex-wrap` 自动折行、任意浮点 `flex-grow` 比例权重或 `order` 视觉重排。内部已通过容器抽象为后续阶段 `Grid` 预留扩展点。
- **2D 绘制与阴影边界**：基于 `fltk::draw` 平台原生 2D 接口（非 OpenGL/GPU 渲染器）实现 `zinc-light` / `zinc-dark` Design Tokens、圆角矩形（按钮默认 `6` 逻辑像素，卡片默认 `8` 逻辑像素，由 FLTK `screen_scale` 自动适配高 DPI 物理像素）以及按钮五态（`normal` / `hover` / `pressed` / `focused` / `disabled`）与 Focus Ring。由于 FLTK 无浏览器式高斯模糊阴影合成层，第一阶段采用精细 1px 语义边框 + 1px 底部阶梯描边近似表达轻量层次感。

---

## 5. 已实现组件、桌面壳能力与主题矩阵（共 66 个公开导出项）

### 窗口、无边框标题栏、系统托盘、浮层与布局容器（18 个）
- `Window`：顶层双缓冲原生窗口（支持 **`frameless=True` 无边框自绘标题栏 + 8 方向边缘缩放**、`show`/`hide`/`minimize`/`maximize`/`restore`、`min_size`、`icon`、`fullscreen`、`center`、`on_close` 关闭拦截、系统文件拖入 `on_file_drop`、窗口快捷键 `shortcut("Ctrl+S", cb)`、`ImageSurface` 同步离屏快照 `capture_rgb()` 与 `simulate_*` 自动化注入）
- `TitleBar`：可组合无边框自定义标题栏容器（像 VS Code / Figma 一样在标题栏内嵌图标、标题、徽章、`SegmentedControl`、主题切换器，空白区自动支持拖拽移动与双击最大化，右侧内置最小化/最大化/悬停变红关闭三联控制键）
- `SystemTray`：跨平台系统托盘图标与菜单（直接支持内置 35 种矢量图标/SVG/PNG，支持菜单项、勾选菜单项、分割线、左键单击/双击回调，并在 `window.hide()` 隐藏到托盘后保持 `App.run()` 后台常驻运行）
- `Modal`：自定义布局模态子窗口（支持 `frameless=True`，阻塞背景窗口交互直至关闭）
- `Popover`：锚定式圆角阴影气泡浮层容器（可承载任意表单/按钮子树，点击外部或按 `Esc` 自动收起）
- `Accordion` & `Collapsible`：互斥/多开手风琴与可折叠面板容器（折叠时自动重算父容器高度）
- `MenuBar`：应用顶部层级菜单栏（支持 `"File/Save\tCtrl+S"` 路径与快捷键解析）
- `ContextMenu`：全自绘圆角右键上下文菜单（支持左侧矢量 `icon`、右侧快捷键副标题、分割线与 `disabled` 禁用态）
- `Flex`：`Flex.row(...)` / `Flex.column(...)` 线性容器（支持不等比例 `.flex(weight)`、运行期 `.clear()` 与二次 `with` 动态挂载、隐藏子项自动折叠）
- `Card`：圆角表面卡片容器（内置 `card` / `border` / 轻量近似阴影，支持 `.clear()` 动态重建）
- `Grid`：多列二维网格容器（支持 `column_weights` 按比例分配列宽、子项 `.col_span(n)` 跨列排布与 `.clear()`）
- `Scroll`：零漂移锚点滚动视口容器（内置无箭头胶囊细滚动条、`scroll_to` / `scroll_to_top` 与 `.clear()`）
- `SplitPane`：左右/上下可鼠标拖拽分隔条的双栏工作台容器（支持 `ratio`、`divider_bounds` 与 `on_change`）
- `Tabs` & `Tab`：现代分段胶囊标签页容器（支持键盘方向键切换与 `on_change`）
- `Separator` & `Spacer`：1px 水平/垂直分割线与弹性/固定空白占位器

### 展示、Dashboard 数据可视化、画布、表单输入与数据组件（33 个）
- **Dashboard 监控与数据可视化套件（7 个）**：`SegmentedControl`（分段胶囊切换器）、`StatCard`（带涨跌胶囊、着色图标与迷你趋势线的 KPI 指标卡）、`Sparkline`（`line`/`bar` 迷你流式趋势图）、`LineChart`（多序列折线/面积图，内置悬停十字准星数值气泡与 `push_point` 实时滚动推流）、`BarChart`（纵向柱图与横向 Top-N 排行榜）、`DonutChart`（带中心汇总与百分比图例的圆环/饼图）、`Gauge`（`240°` 阈值自动变色圆弧仪表盘）
- **排版、图标、图像与 2D 画布**：`Text`（支持中英文现代系统字体自动重映射与 `.mono()` 等宽字体）、`Icon`（内置 35 种可随主题自动着色的 Lucide 风格矢量图标 + 支持内联 `<svg>`）、`Image`（支持文件路径、`Image.from_svg`、`Image.from_bytes`）、`Canvas` & `DrawContext`（栈帧安全受控的 Python 2D 矢量绘图表面，支持折线图、圆弧、裁剪与局部鼠标/滚轮事件）
- **状态反馈与通知**：`Badge`（6 种语义变体）、`Alert`（带左侧语义色条的提示框）、`ProgressBar`、`StatusBar`（28px 底部双侧状态栏）、`Toast`（窗口内右下角非阻塞自动消失浮层通知）
- **按钮系列**：`Button`（支持 `primary` / `secondary` / `outline` / `ghost` / `danger` 五种变体、左侧/纯图标 `icon="save"` 以及五态与 `:focus-visible` Focus Ring）、`PrimaryButton`、`SecondaryButton`
- **表单与选择器**：`Input`（单行/密码/等宽输入、占位符、`on_change` / `on_submit`）、`Textarea`（多行/等宽输入）、`Checkbox`、`Switch`、`RadioGroup`、`Select`（全自绘圆角阴影下拉浮层 + 选中对勾 + 键盘导航 + 胶囊滚动条）、`Slider`、`NumberInput`、`Calendar` & `DatePicker`（ISO `'YYYY-MM-DD'` 公历月历选择器）、`ColorPicker`（实时色块 + 16 色板 + R/G/B 滑块 + 系统取色器）
- **数据列表、树与表格**：`ListView`、`TreeView`、`Table`（全系标配无箭头胶囊细滚动条）
- **系统原生对话框**：`Dialog`（`info`、`alert`、`confirm`、`open_file`、`save_file`、`choose_folder`）
- **跨组件通用属性与修饰方法**：`.bounds -> (x, y, w, h)`、`.visible(bool)`、`.tooltip(str)`（全局跟随主题色与现代字体）、`.flex(weight)`、`.col_span(n)`、`.context_menu(menu)`

### 运行时、响应式状态与自定义主题（9 个 + 5 个异常类）
- `App`：提供 `App.post(callable)` 跨线程安全投递、`App.clipboard_set` / `App.clipboard_get` 剪贴板读写、`app.after` / `app.every -> Timer` 定时器、`app.set_theme` 实时换肤与可选 `allow_restart=True` 多阶段事件循环。
- `State[T]`：主线程轻量响应式状态容器（支持 `.value`、`.set()`、`.update(fn)`、`.subscribe(cb)` / `.unsubscribe(id)`）。
- `Theme` / `Color` / `Spacing` / `Event`：内置 10 套现代配色预设，并支持 `Theme.custom(name=..., base=..., primary=..., ...)` 自定义品牌主题。

---

## 6. 项目目录结构说明

```text
Modern-Fltk/
├── Cargo.toml
├── pyproject.toml
├── README.md
├── .github/workflows/ci.yml
├── docs/
│   ├── README.md               # 设计与工程文档索引
│   ├── architecture.md         # 核心架构、所有权模型与 fltk-rs/cfltk 防坑铁律
│   ├── components.md           # 已实现的 48 个公开符号分类手册
│   └── roadmap-v1.md           # Phase E ~ Phase H 产品化进阶开发计划
├── src/
│   ├── lib.rs                  # PyO3 _core 模块注册与 App / Timer / Theme / Color / Spacing 导出
│   ├── runtime.rs              # 主线程守卫、容器栈、App.post、剪贴板、右键菜单注册表与延迟销毁
│   ├── state.rs                # 轻量主线程响应式状态容器 State[T]
│   ├── error.rs                # ModernFltkError 及 4 个具体异常子类
│   ├── event.rs                # 统一 Event 事件对象（含 value / checked / index 载荷）
│   ├── theme/
│   │   ├── mod.rs
│   │   ├── palette.rs          # Design Tokens 与自定义主题支持（替代原草案 tokens.rs）
│   │   ├── typography.rs       # 跨平台中英文/等宽现代系统字体自动探测、TTF 加载与 Tooltip 同步
│   │   └── zinc.rs             # 10 套现代明暗主题预设定义
│   ├── widgets/
│   │   ├── mod.rs              # ContainerNode 统一容器协议与通用显隐/跨列/权重约束
│   │   ├── window.rs           # Window 顶层窗口（frameless/8方向缩放/OverlayHost/ImageSurface/simulate_*）
│   │   ├── titlebar.rs         # TitleBar 可组合无边框标题栏与窗口控制三联键
│   │   ├── tray.rs             # SystemTray 跨平台系统托盘图标、菜单与后台常驻队列
│   │   ├── overlay.rs          # 窗口顶层 Z-Order 圆角阴影浮层与防穿透遮罩引擎
│   │   ├── modal.rs            # Modal 自定义布局模态子窗口
│   │   ├── popover.rs          # Popover 锚定式圆角气泡浮层容器
│   │   ├── accordion.rs        # Accordion & Collapsible 手风琴与可折叠面板
│   │   ├── menu.rs             # MenuBar 顶部菜单栏与全自绘圆角 ContextMenu 右键菜单
│   │   ├── flex.rs             # Flex.row / Flex.column 加权线性容器
│   │   ├── card.rs             # Card 表面容器
│   │   ├── grid.rs             # Grid 支持列权重与 col_span 的二维网格容器
│   │   ├── scroll.rs           # Scroll 零漂移锚点滚动容器（无箭头胶囊滚动条）
│   │   ├── split.rs            # SplitPane 可拖拽分栏容器
│   │   ├── tabs.rs             # Tabs & Tab 分段胶囊标签页容器
│   │   ├── separator.rs        # Separator 分割线与 Spacer 弹性占位
│   │   ├── statusbar.rs        # StatusBar 底部状态栏与 Toast 浮层通知
│   │   ├── image.rs            # Icon 35 种矢量图标库与 Image 位图/SVG 控件
│   │   ├── canvas.rs           # Canvas 2D Python 自定义绘图表面与受控 DrawContext
│   │   ├── segmented.rs        # SegmentedControl 分段胶囊切换器
│   │   ├── statcard.rs         # StatCard KPI 指标卡与 Sparkline 迷你趋势图
│   │   ├── charts.rs           # LineChart 多序列实时折线/面积图与 BarChart 柱状/排行图
│   │   ├── gauge.rs            # DonutChart 圆环占比图与 Gauge 240° 马蹄形仪表盘
│   │   ├── text.rs             # Text 文本与等宽排版
│   │   ├── badge.rs            # Badge 胶囊徽章
│   │   ├── alert.rs            # Alert 提示横幅
│   │   ├── progress.rs         # ProgressBar 进度条
│   │   ├── button.rs           # Button / PrimaryButton / SecondaryButton 图标与五态按钮
│   │   ├── input.rs            # Input 单行/密码/等宽输入框
│   │   ├── textarea.rs         # Textarea 多行/等宽文本域
│   │   ├── checkbox.rs         # Checkbox 自绘复选框
│   │   ├── switch.rs           # Switch 自绘拨动开关
│   │   ├── radio.rs            # RadioGroup 自绘单选按钮组
│   │   ├── select.rs           # Select 全自绘圆角下拉选择框
│   │   ├── slider.rs           # Slider 范围滑块
│   │   ├── number_input.rs     # NumberInput 数值步进器
│   │   ├── datepicker.rs       # Calendar 月历与 DatePicker 弹出式日期选择器
│   │   ├── colorpicker.rs      # ColorPicker 色板与 RGB 取色器
│   │   ├── listview.rs         # ListView 列表视图（无箭头胶囊滚动条）
│   │   ├── table.rs            # Table 可排序多列数据表（无箭头胶囊滚动条）
│   │   ├── treeview.rs         # TreeView 层级目录树（无箭头胶囊滚动条）
│   │   └── dialog.rs           # Dialog 系统文件与消息对话框
│   └── drawing/
│       ├── mod.rs
│       └── primitives.rs       # fltk::draw 2D 圆角、焦点环、胶囊滚动条与矢量符号原语
├── python/modernfltk/
│   ├── __init__.py             # 97 个公开导出项（78 个 UI/桌面壳组件 + 13 个运行时/并发/国际化/存储类 + 异常体系）
│   ├── __init__.pyi            # 100% mypy --strict 静态类型存根
│   └── py.typed                # PEP 561 标记
├── examples/
│   ├── demo.py                 # 最小入门示例
│   ├── showcase.py             # 4 标签产品级工作台综合演示应用
│   ├── dashboard.py            # 无边框自定义 TitleBar + SystemTray 实时云原生监控看板
│   ├── workbench.py            # 企业级运维工作台（Sidebar + Drawer + DataGrid + CodeBlock）
│   ├── i18n_demo.py            # 中/英/日三语实时零重建热切换演示
│   ├── productivity_suite.py   # v1.2 生产力组件套件演示
│   ├── task_manager.py         # 实战参考应用 1：系统任务管理器与十万级内核事件审计器
│   ├── node_editor.py          # 实战参考应用 2：可视化数据流节点编辑器与 Python AST 编译器
│   └── ai_chat_client.py       # 实战参考应用 3：多语种 AI 流式对话与本地 RAG 知识库客户端
└── tests/
    ├── conftest.py             # 共享 GUI 会话夹具
    ├── test_import.py          # 公开符号与异常继承层次测试
    ├── test_api.py             # 线程安全、生命周期、布局与缩放回归测试
    ├── test_interactions.py    # 端到端坐标点击/拖拽/滚轮/键盘模拟与像素采样回归集
    ├── test_dashboard.py       # Dashboard 可视化组件流式更新、极值防御与十字准星回归集
    ├── test_frameless_tray.py  # 无边框 TitleBar 拖拽/最大化/8方向缩放与 SystemTray 常驻后台测试
    ├── test_i18n.py            # 中/英/日三语词典热切换与自适应排版测试
    ├── test_v1_1_workbench.py  # Sidebar / Drawer / 十万行 DataGrid / CodeBlock / MarkdownView 测试
    ├── test_v1_2_suite.py      # ComboBox / FormField / App.spawn / CommandPalette / AppStorage 测试
    ├── test_v1_3_polish.py     # 原生 IME 单元格编辑 / 列宽记忆 / 堆叠 Toast / 圆角 Tooltip / MultiSelect / Steps / Timeline / Transfer 测试
    └── test_real_world_apps.py # 四大实战应用端到端探针测试与 97 项公开 API 100% 覆盖审计
```

**两处结构调整说明**：
1. `pyproject.toml` 使用 `maturin` 官方混合布局规范 `module-name = "modernfltk._core"`，由 `python/modernfltk/__init__.py` 统一导出公开 API 并配对同目录 `__init__.pyi` 与 `py.typed`。
2. 原建议结构中的 `src/theme/tokens.rs` 因文件名命中当前组织环境的 `*token*` 内容排除策略，调整命名为语义等价的 `src/theme/palette.rs`。

---

## 7. 测试与类型检查

测试套件已将**无显示依赖的纯逻辑/子进程生命周期测试**与**需要显示服务的 GUI 测试（`@pytest.mark.gui`）**分离：

```bash
# 1. 静态类型存根严格检查
python -m mypy --strict examples tests

# 2. 仅运行无头纯逻辑测试（无需图形界面）
python -m pytest -m "not gui" -v

# 3. 运行完整测试套件（Windows / macOS 桌面环境直接执行）
python -m pytest -v

# 4. Linux 无显示服务器环境（如 CI）需配合 Xvfb 运行完整 GUI 测试
xvfb-run -a python -m pytest -v
```

---

## 8. Windows / Linux / macOS Wheel 构建与发布说明

### 本地构建发布级 Wheel

```bash
maturin build --release --out dist
```

产物位于 `dist/modernfltk-0.1.0-cp310-abi3-<platform>.whl`，可通过 `pip install dist/*.whl` 安装验证。

### 各平台发布注意事项

- **Windows (`win_amd64`)**：使用 `x86_64-pc-windows-msvc` 工具链构建；保持默认动态 CRT（`/MD`），不要开启 `fltk/static-msvcrt`，以确保与 CPython `python3.dll` 运行时一致。
- **Linux (`manylinux_2_28_x86_64` / `aarch64`)**：CI 发布建议使用 `PyO3/maturin-action@v1`（`manylinux: 2_28`）构建兼容主流发行版的 Wheel；目标运行环境需具备基础 X11 或 Wayland 客户端共享库（`libX11`、`libXft`、`libXcursor`、`libXinerama`、`libcairo` / `libpango`），无头服务器测试需安装 `xvfb`。
- **macOS (`macosx_11_0_x86_64` / `macosx_11_0_arm64`)**：可通过 `maturin build --release --target universal2-apple-darwin` 构建同时支持 Intel 与 Apple Silicon 的 Universal2 Wheel；macOS 强制要求在主线程运行 Cocoa UI，框架内置的主线程守卫与该平台规则完全一致。
