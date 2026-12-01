# ModernFltk 核心架构与底层工程规范

## 1. 框架定位与选型取舍

`ModernFltk` 构建于 Rust `fltk-rs` 与 Python `PyO3` 之上，面向工具软件、科研上位机、内网配置台与轻量商业桌面客户端：

- **Python 层**：专注业务逻辑、响应式状态组织与 `with` 声明式界面树构建，对外隐藏原始 C++ 指针、`begin()/end()`、绝对像素坐标、`FrameType` 与生命周期细节。
- **Rust 层**：全仓库启用 `#![forbid(unsafe_code)]`，承担主线程校验、容器上下文栈、自定义权重布局引擎、Design System 令牌管理、2D 矢量绘制与异常安全隔离。
- **分发层**：通过 `maturin` + `abi3-py310` 编译单文件原生扩展（Windows 下约 1.8 MB `.pyd`），零浏览器内核依赖、毫秒级冷启动。

### 与其他跨平台方案的核心取舍

| 维度 | ModernFltk (`fltk-rs` + `PyO3`) | Qt for Python (`PySide6`) | Tauri / WebView | Iced / Slint |
| :--- | :--- | :--- | :--- | :--- |
| **安装包体积** | 极小（单 `.pyd`/`.so` 数 MB） | 大（数十至上百 MB） | 依赖系统 WebView + 前后端双栈 | 中等（往往需 GPU 后端） |
| **内存占用与冷启动** | 极低内存、毫秒级启动 | 中高 | 多进程通信开销较高 | 依赖 WGPU/OpenGL 驱动兼容性 |
| **商业授权** | FLTK LGPL（含静态链接例外）+ MIT/Apache | LGPLv3 / 商业授权约束较严 | MIT / Apache-2.0 | MIT（Iced）/ GPL 或商业（Slint） |
| **渲染能力边界** | 原生 2D CPU 矢量绘制，无内置高斯模糊/3D 合成层 | 完整复杂控件树 + QPainter/QML | 完整 CSS3 / WebGL | GPU 着色器管线 |

---

## 2. 版本锁定策略

源码对应文件：[`Cargo.toml`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/Cargo.toml)、[`pyproject.toml`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/pyproject.toml)。

```text
Rust edition:        2021 (rustc >= 1.75)
fltk:                =1.5.24 (default feature: fltk-bundled)
tray-icon:           =0.24.2 (features: gtk on Linux; Win32 Shell_NotifyIconW / macOS NSStatusBar)
pyo3:                >=0.23.0, <0.24.0 (features: extension-module, abi3-py310)
maturin:             >=1.7.0, <2.0.0
Python:              >=3.10 (3.10 / 3.11 / 3.12 / 3.13+)
```

- **统一 PyO3 0.23 新版 `Bound<'py, PyAny>` API**：禁止混用旧版 `&PyAny` / `into_py` 接口。
- **`abi3-py310` 权衡**：牺牲少数 CPython 版本私有的结构体直访宏，换取单一二进制产物跨 Python `3.10+` 免重编译通用兼容。

---

## 3. 线程模型与 GIL 协调机制

源码对应文件：[`src/runtime.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/runtime.rs)、[`src/error.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/error.rs)。

### 3.1 单 GUI 主线程强约束
1. 所有暴露给 Python 的 GUI 类一律标注 `#[pyclass(unsendable)]`，严禁手写 `unsafe impl Send` 或 `unsafe impl Sync`。
2. `App()` 首次构造时记录当前宿主线程 `std::thread::ThreadId`。
3. 任何控件构造、属性读取/链式修改、容器进出、窗口操作入口均调用 `runtime::check_gui_thread()`；若跨线程违规访问，立即返回 `ModernFltkThreadError`，绝不触发底层原生 API 竞态崩溃。
4. 后台 Python 线程更新界面统一走无锁跨线程任务队列 `App.post(callable)`，由主线程事件循环安全排空执行。

### 3.2 GIL 释放与异常隔离
- **事件等待释放 GIL**：`App.run()` 内采用约 16ms 时间片在 `py.allow_threads(|| fltk::app::wait_for(0.016))` 中释放 GIL，既允许 Python 后台线程并发执行，又能在每轮唤醒时调用 `py.check_signals()` 即时响应 `Ctrl+C` (`KeyboardInterrupt`)。
- **回调重获 GIL 与双层隔离**：原生控件触发回调时，通过 `Python::with_gil` 获取 GIL 构造统一 `Event` 实例执行回调；Python 异常由 Rust 捕获并调用 `err.print(py)` 打印完整栈回溯，最外层辅以 `std::panic::catch_unwind` 防止任何异常跨越 C++ FFI 栈帧引发 `abort`。

---

## 4. 控件所有权与两阶段延迟销毁模型

源码对应文件：[`src/runtime.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/runtime.rs)、[`src/widgets/window.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/window.rs)、[`src/widgets/mod.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/mod.rs)。

```text
Window (持有 WindowLifecycle = Active | Closed)
  └── C++ Fl_Group 父子控件树（负责子控件底层内存释放）
        ▲
        │ WidgetTracker（弱存活探针，不拥有原生释放权）
Python 包装对象（Window / Flex / Button / Input / ...）
```

1. **禁止在 Python 包装层 `Drop` 中直接 delete 子控件**：子控件挂载至容器后所有权归属父级 `Fl_Group`，Python 侧引用计数归零不销毁界面在显控件。
2. **窗口生命周期令牌 `Rc<WindowLifecycle>`**：每个子控件与子容器均持有所属 `Window` 的生命周期令牌；窗口一旦关闭，对窗口或其下任意子控件的读写均稳定抛出 `ModernFltkLifecycleError`。
3. **两阶段延迟销毁（防回调栈内自毁 UAF）**：当用户在按钮 `on_click` 内部调用 `window.close()` 时，第一阶段仅标记 `Closed` 并隐藏窗口，将底层 `DoubleWindow` 推入延迟销毁队列；待 C++ 事件分发栈安全返回事件循环顶层后，第二阶段 `drain_deferred_cleanup` 才真正释放窗口树及关联的 `Py<PyAny>` 回调闭包。

---

## 5. 声明式布局引擎与容器协议

源码对应文件：[`src/widgets/mod.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/mod.rs)、[`src/widgets/flex.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/flex.rs)、[`src/widgets/grid.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/grid.rs)。

- **显式容器上下文栈**：`with Window(...)` / `with Flex.column(...)` / `with Card(...)` 等通过 Rust 侧 `Vec<ContainerFrame>` 管理栈帧，退出 `__exit__`（含 Python 代码抛异常场景）时确保成对关闭底层 `Fl_Group::end()` 并触发完整递归几何计算。
- **`ContainerNode` 统一布局协议**：所有容器实现 `measure_natural_width()`、`measure_natural_height(for_width)` 与 `relayout_children(x, y, w, h)`，支持：
  - `LayoutConstraints`：固定宽高、`min/max` 约束、`flex_grow` 比例权重、`col_span` 网格跨列、`visible` 隐藏自动收拢占位以及基于分配宽度的多行文本动态折行测高（`height_for_width`）。

---

## 6. Design System 色板与 2D 绘制体系

源码对应文件：[`src/theme/palette.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/theme/palette.rs)、[`src/theme/zinc.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/theme/zinc.rs)、[`src/drawing/primitives.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/drawing/primitives.rs)。

> **工程命名说明**：受仓库安全内容排除策略约束，项目内任何源码与文档文件名均避免匹配敏感词模式，因此主题色板模块统一命名为 [`src/theme/palette.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/theme/palette.rs)。

- **语义化色板**：所有控件严禁硬编码颜色值，统一从当前活跃 `ThemeTokens` 读取 `background`、`foreground`、`card`、`primary`、`secondary`、`muted`、`border`、`focus_ring`、`danger`、圆角（`radius_small = 6`、`radius_medium = 8`）与间距基准（`spacing_unit = 4`）。
- **高 DPI 缩放策略**：API 全程接收逻辑像素（Logical Pixels），高分屏物理像素换算交由 FLTK `screen_scale` 底层图形驱动自动完成。
- **阴影与焦点环**：鉴于 FLTK 2D 绘制层无 GPU 高斯模糊合成器，卡片与按钮采用 `1px` 语义边框配合底部 `1px` 柔和阶梯投影近似表达立体感；焦点环采用现代浏览器 `:focus-visible` 策略（仅键盘 `Tab` 导航时渲染外圈 Focus Ring，鼠标点击不残留刺眼外框）。

---

## 7. `fltk-rs` / `cfltk` 十七大底层防坑铁律（后续迭代必读）

在组件扩展与交互排查中，我们定位并验证了以下 17 条 `fltk-rs 1.5.24` / `cfltk` 关键底层机制，后续维护时必须严格遵守：

1. **非 `Fl_Widget` 子类的 `super_draw` 与 `super_handle_first` 默认行为**
   - `cfltk` 宏对 `Fl_Group`、`Fl_Menu_Button`、`Fl_Window` 等子类默认开启 `super_draw = true` 且 `super_handle_first = true`。
   - **铁律**：凡自绘背景并手动调用 `draw_children()` 的 `Group` 包装器（如 `Card`、`Input`、`Textarea`）**必须显式调用 `.super_draw(false)`**，否则子控件会被重复绘制两遍；凡自定义弹出交互的控件（如 `Select`）必须基于纯 `fltk::widget::Widget` 构建，禁止包裹 `Fl_Menu_Button` 以免触发原生与自定义双弹窗。
2. **`Fl_Scroll` 内边距锚点与防窗口缩放累积漂移铁律**
   - C++ `Fl_Scroll::draw()` 每次重绘都会重算 `xposition_ = innerchild.x - min_child_x`。若 `Scroll` 设有 `padding > 0` 且无原点锚点，`xposition_` / `yposition_` 会变为负数（如 `-4`），在下一次窗口 `WM_SIZE` 布局时叠加形成 `-4 -> -8 -> -12` 的单向不可逆漂移！
   - **铁律**：[`src/widgets/scroll.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/scroll.rs) 必须在 `(base_x, base_y)` 固定放置一个 `1x1` 可见 `NoBox` 的 `top_anchor` 原点锚点，并在每次 `relayout_children` 时将滚动偏移严格钳制在 `[0, max_scroll]` 闭区间内。
3. **窗口自由拉伸必须使用 `size_range` 而非 `make_resizable(true)`**
   - C++ `Fl_Window::is_resizable()` 实际检查 `minw != maxw || minh != maxh`（即 `size_range`），而 `make_resizable(true)` 会触发 `Fl_Group::init_sizes()` 按初始比例强行扭曲子控件坐标。
   - **铁律**：`Window` 统一设置 `fltk_window.make_resizable(false)` 配合 `fltk_window.size_range(min_w, min_h, 0, 0)`，既保留系统四边拖拽缩放与最大化按钮，又让 Rust 布局引擎 100% 独占几何计算权。
4. **Win32 GDI 下空心圆环绘制规则**
   - 在 Windows GDI 后端中，`fltk::draw::draw_circle` 内部调用 Win32 `Ellipse()`，会使用当前活跃画刷将圆内部实心填满。
   - **铁律**：绘制单选框（`RadioGroup`）等空心圆环时，必须使用两次同心 `draw::draw_circle_fill`（先画外圆边框色，再画内圆背景色）实现跨平台一致的圆环效果。
5. **`SvgImage` 栅格化前必须调用 `normalize()`**
   - `fltk::image::SvgImage` 采用惰性光栅化，在 `scale(...)` 后直接调用 `to_rgb()` 会触发内部空指针断言。
   - **铁律**：任何 SVG 转位图流程必须严格遵循 `from_data -> scale -> normalize() -> to_rgb()` 顺序。
6. **`Fl_Tree` 动态换肤必须遍历已有 `TreeItem`**
   - `Fl_Tree` 在创建节点时会将当时的前景色/背景色缓存在每个 `TreeItem` 实例内部，后续仅修改 `tree.set_item_labelfgcolor(...)` 只对新建节点生效。
   - **铁律**：在 `apply_theme` 回调中必须遍历 `tree.get_items()` 逐项同步更新已存在节点的文本色与底色。
7. **内嵌 C++ `Fl_Scrollbar` 成员不可挂载 Rust `draw/handle` 闭包**
   - `Fl_Scroll::scrollbar()` 与 `Fl_Table::scrollbar()` 返回的是宿主内部直接持有的普通 C++ `Fl_Scrollbar` 成员，而非 `Fl_Scrollbar_Derived` 派生类实例。
   - **铁律**：严禁对内嵌 `Scrollbar` 调用 `.draw(...)` 或 `.super_draw(false)`；必须在外部 `Scroll` / `Table` / `Tree` 自身的 `Derived::draw` 后置钩子中只读查询 `Scrollbar` 数值并覆盖重绘无箭头胶囊滑块。
8. **浮层点击外部收起（Click-Outside）必须吸收配对的 `FL_RELEASE`**
   - 在 `Fl_Group::handle` 中，若顶层遮罩层在 `FL_PUSH` 时立即调用 `hide()`，后续鼠标抬起的 `FL_RELEASE` 会穿透落入遮罩下方的背景控件（如绑定 `CallbackTrigger::Release` 的 `Table`）。
   - **铁律**：[`src/widgets/overlay.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/overlay.rs) 在点击外部关闭浮层时，视觉上立即清空活动浮层重绘，但保持透明遮罩吸收完紧随其后的 `FL_DRAG` / `FL_RELEASE` 后再执行 `hide()`。
9. **无头 Linux 字体枚举保护与离屏 `ImageSurface` 快照**
   - Linux X11/Pango 下 `fltk::app::get_font_names()` 会调用 `fl_open_display()`，在无 `$DISPLAY`/`$WAYLAND_DISPLAY` 的纯逻辑测试容器中会直接终止进程；同时屏幕级 `Fl_read_image` 受 `WM_PAINT` 队列延迟与窗口遮挡影响。
   - **铁律**：[`src/theme/typography.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/theme/typography.rs) 在无显示环境变量时跳过系统字体枚举；`Window.capture_rgb()` 统一使用 `fltk::surface::ImageSurface` 在内存中同步离屏光栅化整棵窗口控件树。
10. **多显示器混合 DPI（如 `125% <-> 100% <-> 150%`）下无边框窗口拖拽铁律**
    - 在 Win32 Per-Monitor DPI v2 驱动（`Fl_win32.cxx`）中，同时存在三处底层耦合陷阱：① `Fl::e_x_root = int(pt.x / scale(window->screen_num()))` 按当前窗口所属屏幕缩放比换算，跨屏切换瞬间会发生数百单位的坐标跳变；② `fl_win.set_pos(nx, ny)` 传入未变宽高时携带 `SWP_NOSIZE`，触发 `WM_MOVE` 先改写 `screen_num` 却不重设物理 HWND 尺寸，进而令 `WM_DPICHANGED` 误判或以左上角 `lParam_rect` 瞬移窗口并篡改逻辑宽高；③ 偏离中心抓取标题栏跨屏重缩放后，新物理中心可能退回旧屏幕触发每帧来回震荡（Ping-Pong）。
    - **铁律**：[`src/widgets/titlebar.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/titlebar.rs) 与 [`src/widgets/window.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/window.rs) 必须维护权威逻辑宽高 `(logical_w, logical_h)`，在拖拽中还原连续物理光标坐标 `event_x_root() * scale`，跨屏前将新物理中心钳制在目标屏幕内侧 `8px` 并平滑重锚定 `grab_ratio`；由于 `Fl_Window::screen_num(int)` 在 `shown()` 为真时被 C++ 忽略，跨屏瞬间须先将窗口物理中心落入目标屏触发 `WM_MOVE` 切换 `wd->screen_num`，再绕过 `SWP_NOSIZE` 原子更新物理 HWND 尺寸。
11. **Win32 无边框窗口任务栏图标、前台置顶与托盘单击显隐铁律**
    - 上游 FLTK `Fl_win32.cxx`（`makeWindow`）将所有 `!w->border()` 无边框窗口视作弹出菜单，强制附加 `WS_EX_TOOLWINDOW` 并调用 `SW_SHOWNOACTIVATE`，导致：① 系统任务栏与 `Alt+Tab` 隐藏该窗口；② 程序启动时窗口被压在当前全屏 IDE/浏览器底层不可见；③ 跨进程从系统托盘唤醒时，单纯调用 `BringWindowToTop` 被 Windows 前台锁拦截，仅闪烁任务栏却不抬升窗口 Z 序；④ 左键单击托盘时若不检查窗口是否被其他普通窗口遮挡，会把本就压在底层的窗口先执行一次隐藏，导致用户必须点两次才看到界面。
    - **铁律**：[`src/widgets/window.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/window.rs) 与 [`src/runtime.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/runtime.rs) 在非模态无边框窗口创建、`App.run()` 首帧与 `present_window` 唤醒时，必须使用 64 位 `HWND` 签名清除 `WS_EX_TOOLWINDOW | WS_EX_WINDOWEDGE`、设置 `WS_EX_APPWINDOW | WS_SYSMENU | WS_MINIMIZEBOX`，通过 `HWND_TOPMOST -> HWND_NOTOPMOST` + `AttachThreadInput` + `SetForegroundWindow` 将窗口抬升至非置顶层 `#1` 前台（不残留永久置顶标志），且 `toggle_visible` 在窗口被其他普通窗口遮挡时优先执行唤醒置顶而非隐藏。
12. **`super_draw(false)` 容器与 `Fl_Table` 鼠标拖选局部脏区（`Damage::Child`）防擦除铁律**
    - 当用户在 `Input`、`Textarea`、`CodeBlock`、`Table`、`DataGrid` 或 `ListView` 内按住鼠标滑动选中文本/多行时，C++ 原生控件仅在自身标记局部增量脏区并向祖先链传播 `Damage::Child`（而非整窗 `Damage::All`）：① 若外层 `super_draw(false)` 容器（如 `Card`、`Collapsible`、`CodeBlock`）未检查 `damage_type() != Damage::Child` 就无条件重涂整块实心底色，随后 `draw_children()` 仅调用 `update_child` 局部重绘被拖动的那一个子控件或 1～2 个字符，就会把容器内所有兄弟控件与未拖选的文本瞬间抹黑擦除；② C++ `Fl_Table::draw()` 第 1321 行即使在 `Damage::Child` 下也会无条件调用 `draw_box(box(), ...)`，若将 `TableRow` 设为实心 `FrameType::FlatBox` 便会瞬间抹空表头与所有未变动行。
    - **铁律**：所有 `super_draw(false)` 外层容器必须仅在 `grp.damage_type() != Damage::Child` 时绘制实心背景底板（或如 `Input`/`Textarea` 调用 `grp.draw_child` 强制全量绘制内部编辑域）；所有 `TableRow`（`Table`、`DataGrid`、`ListView`）必须统一使用 `FrameType::NoBox` 并在后置钩子中描边；中性单色主题（如 `zinc-dark`）文本选区底色使用高对比 `ThemeTokens::text_selection_bg()` 避免白底白字冲突。
13. **`Fl_Scroll` 原生滚动平移下的子容器实时坐标读取铁律（严禁缓存 `last_rect`）**
    - 当 `Tabs`、`SplitPane` 等内部自带局部重排逻辑（如点击切换标签页 `select_tab`、拖拽分割条 `apply_current_split`）的复合容器嵌套在 `Scroll` 内时，用户滚动滚轮或拖动滚动条会由 C++ `Fl_Scroll::scroll_to()` 直接平移外层 `outer_group.x()/y()`，**期间不会回调 Rust `ContainerNode::layout_in_rect`**。若子容器使用上次 `layout_in_rect` 缓存的 `last_rect` 重排内部面板，就会把面板贴回滚动前的旧 `y` 坐标（向下滚后点击标签出现大段空白断层，向上滚后点击标签导致内容钻入标签栏下方被截断）。
    - **铁律**：任何非顶层浮层的内联复合容器（如 [`src/widgets/tabs.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/tabs.rs)、[`src/widgets/split.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/split.rs)）严禁缓存 `last_rect` 用于后续局部重排，必须始终实时读取 `(outer_group.x(), outer_group.y(), outer_group.w(), outer_group.h())`。
14. **`Fl_Table::set_rows(n)` 动态扩容时的默认 `50px` 行高陷阱与命中对齐铁律**
    - 上游 C++ `Fl_Table::rows(int val)` 在行数增加（`val > old_rows`）时，会将所有新增行的高度硬编码初始化为 `50px`（`while (val > _rowheights.size()) _rowheights.push_back(50)`），无视此前调用过的 `set_row_height_all(row_h)`！同时 `Fl_Table::scrollbar` 在首次完整绘制或滚轮触发时，会将滚动步长量化对齐到顶行边界（`scroll_y` 不等于手算像素值）。若 Rust 侧仍按固定 `row_h` 整除计算悬停/点击行号，当页大小从 10 条切到 25 条或滚动列表时，就会发生**鼠标在第 15 行但高亮/点击落到上方第 10 行**的累积错位。
    - **铁律**：`src/widgets/datagrid.rs`、`src/widgets/table.rs` 与 `src/widgets/listview.rs` 在每次调用 `set_rows`、`set_virtual_source` 或 `append_row` 之后，**必须立即重新调用 `set_row_height_all(row_h)`**；且单元格鼠标悬停/点击命中测试必须优先查询 `TableRow::visible_cells()` + `TableRow::find_cell(TableContext::Cell, r, c)` 真实绘制矩形，确保绘制坐标与命中坐标 100% 像素级一致。
15. **`cfltk` 派生控件 `super_handle_first = true` 默认前置陷阱**
    - 在 `cfl_widget.hpp` 中，`Widget_Derived<T>::super_handle_first` 默认值为 `true`，意味着 C++ 基类 `T::handle(event)` 会在 Rust `.handle(...)` 闭包**之前**抢先执行（即使 Rust 闭包返回 `true` 也无法阻止！）。
    - **铁律**：对于需要拦截合成按键或自定义点击逻辑的 `Fl_Input`（如 `DataGrid` 原地编辑器）与 `TableRow`，必须显式调用 `.super_handle_first(false)`，防止合成 `simulate_key` 触发 `Fl_Input::handle_key()` 读取未初始化的全局 `Fl::e_text` 引发非法内存访问，或防止 `Fl_Table` 在 `FL_RELEASE` 时覆盖复选框/右键选中行。
16. **`WindowOverlayHost::sync_window_size` 同尺寸内部重排防误关浮层铁律**
    - 动态控件（如 `Badge.set_text`、`Timeline`、`FormField.set_error`）修改内容时会向上触发 `WindowNode::relayout_with_size`。
    - **铁律**：`overlay_host.sync_window_size(win_w, win_h)` 仅在窗口真实外框尺寸 `(win_w, win_h)` 发生改变时才可收起当前弹出层（`dismiss_popup()`），严禁在同尺寸内部局部重排时无条件收起右键菜单或下拉框。
17. **鼠标穿透型窗口内顶层浮层（如圆角 `Tooltip`）实现铁律**
    - 窗口内自绘悬浮层（如 `Tooltip` 气泡）对底层 `Widget` 调用 `.deactivate()` 后，在 `Fl_Group::draw_children()` 与 `Window.capture_rgb()` 离屏光栅化中依然 100% 正常渲染可见，但 C++ `Fl_Group::handle` 与 `simulate_*` 命中链会自动将其跳过，实现零遮挡、零闪烁的鼠标完全穿透效果。


