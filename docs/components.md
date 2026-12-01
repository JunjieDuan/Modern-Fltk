# ModernFltk 已实现组件与公开 API 手册

当前版本（v1.3）共向 Python 侧导出 **97 个公开符号**（完整类型签名见 [`python/modernfltk/__init__.pyi`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/python/modernfltk/__init__.pyi)，分专题图文详解见 [组件全景速查索引](components/overview.md)）：
- **78 个 UI 窗口、无边框圆角标题栏、系统托盘、全局热键、全局命令面板（`CommandPalette`）、可折叠侧边栏、四向抽屉、导航、步骤向导（`Steps`）、审计时间轴（`Timeline`）、表单校验容器（`FormField`）、双列表穿梭框（`Transfer`）、可搜索单选/多选下拉框（`ComboBox` / `MultiSelect`）、文件/文件夹/日期/时间选择器、双滑块区间选择、十万行虚拟化 CRUD 数据网格（`DataGrid`）、语法高亮代码框、Markdown 渲染器、空状态/头像/键帽徽章、圆角悬浮 `Tooltip`、多条堆叠 `Toast`、画布、Dashboard 图表与对话框类**
- **13 个运行时、`I18n` 多国语中心、`AppStorage` 状态持久化、`Notification` 原生通知、`TaskContext` / `TaskHandle` 后台并发桥接、定时器、状态、画布绘制上下文、主题与事件基础设施类**
- **5 个分层异常类型 + `__version__`**

---

## 1. 运行时、国际化、持久化、并发与主题基础设施（13 个类）

| 类名 | 源码位置 | 核心职责与关键方法 |
| :--- | :--- | :--- |
| `App` | [`src/lib.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/lib.rs) / [`src/runtime.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/runtime.rs) | 应用单例与事件循环：`App(theme=..., locale=...)`、`run()`、`quit()`、`spawn(fn, ...)`、`persist_preferences(storage)`、`quit_on_last_window_closed(enabled)`、`set_theme(theme)`、`set_locale(locale)`、`.locale`、`set_font(...)`、`App.load_font(path)`、`after(ms, cb)`、`every(ms, cb) -> Timer`、`App.post(cb)`、`App.clipboard_get()` / `App.clipboard_set(text)` |
| `I18n` | [`src/i18n.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/i18n.rs) | 多国语翻译与热切换中心（内置 `zh-CN` / `en-US` / `ja-JP` 系统词包）：`load(dict)`、`load_locale(locale, dict)`、`load_json(path, locale=None)`、`set_locale(locale)`、`set_fallback_locale(locale)`、`t(key, default=None, **params)`、`has_key`、`available_locales()`、`on_change(cb)` / `unsubscribe(id)` |
| `AppStorage` | [`src/storage.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/storage.rs) | 跨平台原子 JSON 状态存储（`%APPDATA%` / `Application Support` / `$XDG_CONFIG_HOME`）：`get`、`set`、`delete`、`has`、`keys`、`clear`、`save`、`.path`，配合 `Window.persist(storage)` 实现拔副屏防丢窗自动记忆 |
| `Notification` | [`src/storage.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/storage.rs) | 非阻塞系统原生桌面通知：`Notification.send(title, body="", level="info")`、`Notification.last_sent()` |
| `TaskContext` & `TaskHandle` | [`src/task_runner.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/task_runner.rs) | `App.spawn(...)` 后台并发桥接句柄：工作线程内 `ctx.report(pct, msg)` / `ctx.is_cancelled`，主线程侧 `handle.cancel()` / `.is_running` / `.is_cancelled` |
| `DrawContext` | [`src/widgets/canvas.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/canvas.rs) | 受控栈帧 2D 绘制上下文（仅在 `Canvas.on_draw` 帧内有效）：`clear`、`line`、`polyline`、`rect`、`rounded_rect`、`circle`、`arc`、`pie`、`text`、`push_clip`/`pop_clip` |
| `Timer` | [`src/lib.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/lib.rs) | 周期定时器控制句柄：`cancel()`、`.active` |
| `State[T]` | [`src/state.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/state.rs) | 主线程响应式状态容器：`.value`、`set(val)`、`update(fn)`、`subscribe(cb) -> int`、`unsubscribe(id)` |
| `Theme` | [`src/lib.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/lib.rs) / [`src/theme/`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/theme) | 内置 10 套明暗预设（`zinc-light/dark`、`slate-light/dark`、`blue-light/dark`、`emerald-light/dark`、`rose-light/dark`）及 `Theme.custom(name=..., base=..., ...)` 自定义品牌主题 |
| `Color` | [`src/lib.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/lib.rs) | 支持 `#RGB` / `#RRGGBB`、`Color.rgb(r, g, b)` 与语义令牌名解析 |
| `Spacing` | [`src/lib.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/lib.rs) | `4px` 基准间距常量体系（`XS=4`、`SM=8`、`MD=12`、`LG=16`、`XL=20`、`XXL=24`、`XXXL=32`） |
| `Event` | [`src/event.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/event.rs) | 统一事件对象：`widget_id`、`event_type`、`timestamp`、`mouse_x`、`mouse_y`、`value`、`checked`、`index` |

---

## 2. 窗口、系统托盘、全局热键、工作台导航壳与布局容器（23 个类）

| 类名 | 源码位置 | 核心特性 |
| :--- | :--- | :--- |
| `Window` | [`src/widgets/window.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/window.rs) | 顶层双缓冲窗口：支持 `frameless=True` 无边框模式（自动同步系统任务栏与 `Alt+Tab` 展示，可选 `skip_taskbar(bool)` 悬浮窗模式）、8 方向边缘拉伸、`close_policy` / `close_to_tray(bool)` 关闭策略、`show()`/`present()`/`toggle_visible()`/`hide()`/`minimize()`/`maximize()`/`restore()`、`min_size`、`icon`、`on_close` 否决拦截、`on_file_drop`、`shortcut`、`capture_rgb()` 与 `simulate_*` |
| `TitleBar` | [`src/widgets/titlebar.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/titlebar.rs) | 无边框可组合自绘标题栏容器：支持内嵌图标/标题/`SegmentedControl`/按钮/`Spacer`，跨屏混合 DPI 拖拽移动、最大化撕离拖拽、双击最大化还原与右侧最小化/最大化/变红关闭三联控制键 |
| `SystemTray` | [`src/widgets/tray.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/tray.rs) | 跨平台系统托盘图标与右键菜单：直通内置矢量图标/SVG/PNG，支持 `bind_window(window, toggle_on_click=True)` 绑定主窗口智能切换显隐、`add`/`add_check`/`add_separator`/`on_click`/`on_double_click` 以及隐藏主窗口后的后台常驻存活 |
| `GlobalHotkey` | [`src/widgets/hotkey.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/hotkey.rs) | 跨平台全局系统热键（如 `"Ctrl+Alt+Shift+M"`）：主窗口隐藏至托盘时仍可跨进程主线程安全唤醒或触发回调，支持 `unregister()` 与退出自动释放 |
| `CommandPalette` | [`src/widgets/command_palette.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/command_palette.rs) | `Ctrl+K` 全局模糊搜索命令面板：支持分组、图标、关键字加权匹配、右侧立体键帽快捷键提示与 `bind_shortcut(win, "Ctrl+K")` |
| `FormField` | [`src/widgets/form.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/form.rs) | 声明式表单字段包装容器：自动组合必填红星标签、输入控件槽位与动态说明/红色报错文案，调用 `set_error` 自动联动子控件 `.invalid(True)` 红框态 |
| `Sidebar` | [`src/widgets/sidebar.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/sidebar.rs) | 可折叠桌面工作台侧边导航栏：一键切换展开态（`220px` 图标+文本+胶囊徽章+分组标题）与紧凑图标轨态（`56px` Icon Rail + 小红点徽章 + 悬停完整提示），支持底部固定工具槽位 `footer_item` 与可选 Cubic-Out 平滑动画 |
| `Drawer` | [`src/widgets/drawer.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/drawer.rs) | 四向贴边滑出抽屉容器（`side="right" \| "left" \| "top" \| "bottom"`）：基于双层浮层栈承载，抽屉内部展开 `Select` / `DatePicker` 等弹出层时绝不误关底层抽屉，无边框窗口自动避让 `TitleBar` |
| `Breadcrumb` | [`src/widgets/navigation.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/navigation.rs) | 层级面包屑导航栏：前序层级悬停可点击并返回 `index` / `value`，末级粗体当前页，窄宽自动省略折叠中间层级 |
| `Pagination` | `src/widgets/navigation.rs` | 7 槽位智能省略分页器（`[<] [1] [...] [49] [50] [51] [...] [500] [>]`）：支持任意页数零溢出、方向键/`Home`/`End` 导航与 `on_change` |
| `Steps` | `src/widgets/composite.rs` | 水平/垂直流程向导步骤条：支持 `process`/`finish`/`error`/`wait` 四态与点击跳步 |
| `Timeline` | `src/widgets/composite.rs` | 纵向自适应折行测高（`height_for_width`）事件审计时间轴 |
| `Modal` | [`src/widgets/modal.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/modal.rs) | 可嵌套任意声明式布局树的模态对话框窗口（支持 `frameless=True`） |
| `MenuBar` | [`src/widgets/menu.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/menu.rs) | 窗口顶部原生风格菜单栏：`add("File/Save\tCtrl+S", cb)`、`add_separator("File")` |
| `ContextMenu` | [`src/widgets/menu.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/menu.rs) | 可绑定在窗口或任意子控件上的右键上下文菜单：`add(label, cb)`、`add_separator()`、`popup()` |
| `Flex` | [`src/widgets/flex.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/flex.rs) | 声明式线性容器：`Flex.row(...)` / `Flex.column(...)`，支持 `padding`、`gap`、`align`、`justify`、`.flex(weight)` 比例伸缩与 `.clear()` 动态重挂载 |
| `Card` | [`src/widgets/card.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/card.rs) | 带 `8px` 圆角、`card` 背景、语义边框与轻量阴影的表面容器，支持 `padding`、`gap`、`.clear()` |
| `Grid` | [`src/widgets/grid.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/grid.rs) | 二维多列网格容器：支持 `columns`、`column_weights` 不等宽列权重、子控件 `.col_span(n)` 跨列排布与 `.clear()` |
| `Scroll` | [`src/widgets/scroll.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/scroll.rs) | 零漂移锚点滚动视口容器：支持垂直/双轴滚动、`scroll_to(x, y)`、`scroll_to_top()` 与 `.clear()` |
| `SplitPane` | [`src/widgets/split.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/split.rs) | 水平/垂直可拖拽分栏工作台容器：支持 `ratio`、`min_pane_size`、`on_change` |
| `Tabs` & `Tab` | [`src/widgets/tabs.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/tabs.rs) | 现代分段胶囊标签栏与标签页容器：支持键盘左右方向键切换、`set_active(idx)` 与 `on_change` |
| `Accordion` & `Collapsible` | [`src/widgets/accordion.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/accordion.rs) | 可折叠卡片面板与互斥/多开手风琴容器：支持左侧矢量图标、旋转箭头与父容器动态高度重算 |
| `Popover` | [`src/widgets/popover.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/popover.rs) | 锚定式圆角阴影气泡浮层容器（`open_at(widget)` / `toggle_at(widget)` / `close()`），点击外部或按 `Escape` 自动收起 |
| `Separator` | [`src/widgets/separator.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/separator.rs) | 1px 语义色水平/垂直分割线 |
| `Spacer` | [`src/widgets/separator.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/separator.rs) | 弹性推开占位器（如顶栏左右两端对齐）或固定像素留白 |

---

## 3. 展示、通知与按钮组件（10 个类）

| 类名 | 源码位置 | 核心特性 |
| :--- | :--- | :--- |
| `Text` | [`src/widgets/text.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/text.rs) | 文本排版：`.size(px)`、`.weight("normal" \| "bold")`、`.color(...)`、`.muted()`、`.align(...)`、`.wrap(True)` 自动随父容器宽度测高折行、`.set_text(...)` |
| `Icon` | [`src/widgets/image.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/image.rs) | 内置 23 种随主题自动着色的 Lucide 风格矢量图标（`check`、`plus`、`trash`、`search`、`settings`、`folder`、`sun`、`moon` 等）及内联 `<svg>` 渲染 |
| `Image` | [`src/widgets/image.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/image.rs) | 位图与矢量图展示：支持本地路径、`Image.from_svg(...)`、`Image.from_bytes(...)` 及 `contain` / `fill` / `none` 缩放模式 |
| `Badge` | [`src/widgets/badge.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/badge.rs) | 圆角胶囊状态标签：支持 `default` / `secondary` / `outline` / `danger` / `success` / `warning` |
| `Alert` | [`src/widgets/alert.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/alert.rs) | 带左侧语义强调色条的通知横幅（标题 + 正文，支持 `info` / `success` / `warning` / `danger`） |
| `ProgressBar` | [`src/widgets/progress.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/progress.rs) | 圆角胶囊进度条：`0.0..=1.0` 浮点进度与动态 `.set_value(v)` |
| `Spinner` | [`src/widgets/loading.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/loading.rs) | 旋转圆弧加载指示器（附可选提示文本）：窗口隐藏、切走标签页或最小化至托盘时**自动挂起停表（后台 0% CPU）**，重新可见时自动恢复旋转 |
| `Skeleton` | [`src/widgets/loading.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/loading.rs) | 柔和明暗呼吸占位骨架块（同样具备不可见自动停表休眠机制） |
| `EmptyState` | [`src/widgets/extras.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/extras.rs) | 空表格/无搜索结果居中占位引导组件：圆形图标底衬 + 标题 + 说明文字 + 可选主动作按钮 + `.i18n(...)` |
| `Avatar` | [`src/widgets/extras.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/extras.rs) | 圆形/圆角方形头像组件：支持姓名首字母提取或本地 PNG/SVG 图像及 `online`/`busy`/`away`/`offline` 状态圆点 |
| `Kbd` | [`src/widgets/extras.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/extras.rs) | 立体物理键盘键帽徽章组（如 `Kbd("Ctrl+Shift+K")`） |
| `StatusBar` | [`src/widgets/statusbar.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/statusbar.rs) | 窗口底部 `28px` 状态栏：左侧主状态文案 + 右侧辅助信息（如编码、行列号、连接状态） |
| `Toast` | `src/widgets/statusbar.rs` | 窗口右下角多条垂直堆叠非阻塞轻提示队列：`Toast.show`、`Toast.clear`、`Toast.active_count`、`Toast.set_max_visible` |
| `Tooltip` | `src/widgets/statusbar.rs` | 窗口内 4×4 MSAA 圆角悬浮气泡提示控制器：`Tooltip.enable`、`set_delay`、`show`、`hide`、`active_text` |
| `Button` / `PrimaryButton` / `SecondaryButton` | [`src/widgets/button.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/button.rs) | 五种变体（`primary` / `secondary` / `outline` / `ghost` / `danger`）、可选矢量图标 `icon="..."`、完整五态反馈与键盘 `:focus-visible` 焦点环 |

---

## 4. 表单输入、数据视图与系统对话框（13 个类）

| 类名 | 源码位置 | 核心特性 |
| :--- | :--- | :--- |
| `Input` | [`src/widgets/input.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/input.rs) | 单行文本/密码输入框：`placeholder`、`password=True`、`on_change`、`on_submit`（回车提交） |
| `Textarea` | [`src/widgets/textarea.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/textarea.rs) | 多行滚动文本编辑域：`placeholder`、`.value` / `.set_value(...)`、`on_change` |
| `Checkbox` | [`src/widgets/checkbox.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/checkbox.rs) | 自绘圆角复选框 + 矢量对勾：支持鼠标点击与 `Space`/`Enter` 切换 |
| `Switch` | [`src/widgets/switch.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/switch.rs) | 自绘胶囊拨动开关（附可选文案标签） |
| `RadioGroup` | [`src/widgets/radio.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/radio.rs) | 水平/垂直互斥单选按钮组（跨平台双圆填充空心环绘制） |
| `Select` | [`src/widgets/select.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/select.rs) | 下拉选择框：支持选项数组更新 `set_options(...)`、`.selected` 索引与 `.value` 文本读取 |
| `ComboBox` | `src/widgets/combobox.rs` | 可搜索下拉框与自动补全：顶部实时搜索栏、前缀/子串权重排序、匹配高亮、$O(1)$ 虚拟视口列表、`allow_custom` 与一键清空 |
| `MultiSelect` | `src/widgets/multiselect.rs` | 可搜索多选标签下拉框：触发器内嵌可移除胶囊芯片、`+N` 溢出汇总徽章、弹出层关键字过滤与一键全选/清空 |
| `Transfer` | `src/widgets/composite.rs` | 可搜索双列表穿梭框：左右独立过滤、勾选计数徽章与双向批量穿梭 |
| `Slider` | [`src/widgets/slider.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/slider.rs) | 自绘轨道与圆滑块范围选择器（支持 `min_value`、`max_value`、`step`、方向键微调） |
| `RangeSlider` | [`src/widgets/rangeslider.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/rangeslider.rs) | 双滑块数值区间选择器 `(low, high)`：真圆胶囊底轨 + 主题色高亮区间段 + 防交叉钳制 |
| `NumberInput` | [`src/widgets/number_input.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/number_input.rs) | 带右侧 `-` / `+` 矢量步进按钮的数值输入框（支持整数/小数精度格式化） |
| `TagInput` | [`src/widgets/tag_input.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/tag_input.rs) | 多标签胶囊输入框：支持流式自动折行、`Enter`/`,` 去重追加胶囊、`BackSpace` 弹出末尾胶囊与点击 `×` 移除 |
| `Calendar` & `DatePicker` | [`src/widgets/datepicker.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/datepicker.rs) | 公历月视图日历与圆角弹出式日期选择器（ISO `'YYYY-MM-DD'`、闰年校验、`min_date`/`max_date`） |
| `TimePicker` | [`src/widgets/timepicker.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/timepicker.rs) | `'HH:MM'` / `'HH:MM:SS'` 时间选择器：前置时钟图标 + 多列胶囊滚动选时浮层 + 三语本地化 `"此刻 / 确定"` 按钮 |
| `ColorPicker` | [`src/widgets/colorpicker.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/colorpicker.rs) | 实时色块触发器 + 16 色预设网格 + R/G/B 拖拽滑块 + 原生系统取色器兜底 |
| `FilePicker` & `FolderPicker` | [`src/widgets/filepicker.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/filepicker.rs) | 内联文件/保存路径/文件夹选择表单控件：前置文件/文件夹矢量图标、长路径居中省略、一键 `×` 清空、集成右侧本地化 `"浏览..." / "Browse..." / "参照..."` 胶囊按钮及 `filter` / `directory` / `on_change` 支持 |
| `Canvas` | [`src/widgets/canvas.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/canvas.rs) | Python 2D 自定义矢量绘图表面：支持 `on_draw(ctx)` 及局部坐标 `on_click`/`on_mouse_down`/`on_mouse_up`/`on_mouse_move`/`on_wheel` |
| `ListView` | [`src/widgets/listview.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/listview.rs) | 高性能单选列表框（无箭头胶囊滚动条）：`set_items(...)`、`append(...)`、`clear()`、`on_select` |
| `Table` | [`src/widgets/table.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/table.rs) | 多列自绘数据表格：支持表头点击升/降序排序（`sortable=True` + 矢量箭头）、`sort_by`、多选 `multi_select`、列宽比例 `column_weights`、列对齐 `column_aligns`、斑马纹、`on_select` 与 `on_double_click` |
| `DataGrid` | [`src/widgets/datagrid.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/datagrid.rs) | 十万行级虚拟化与原地可编辑数据网格：支持 `set_virtual_source(count, fn)` 按需视口渲染、单实例浮动输入框双击原地修改、`column_editors` 双击枚举下拉选择，以及滚轮/排序自动提交防悬空错位 |
| `CodeBlock` | [`src/widgets/codeblock.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/codeblock.rs) | 多语言语法高亮代码与日志框（`python`/`json`/`toml`/`sql`/`bash`/`log`/`rust`）：行号槽、UTF-8 字节级对齐着色、右上角一键复制 `Copy` 按钮与 `.append_line` 实时日志流追加 |
| `MarkdownView` | [`src/widgets/markdown.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/markdown.rs) | 纯 Rust 轻量流式 Markdown 渲染器：支持三级标题、粗体、行内代码胶囊、有序/无序列表、引用竖条、分割线与语法着色围栏代码块 |
| `TreeView` | [`src/widgets/treeview.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/treeview.rs) | 层级树视图：`add("src/widgets/window.rs")`、`remove`、`expand`、`collapse`、`select`、全节点实时换肤 |
| `Dialog` | [`src/widgets/dialog.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/dialog.rs) | 原生系统对话框：`info`、`alert`、`confirm`、`open_file`、`save_file`、`choose_folder` |

---

## 4.5 Dashboard 数据可视化与监控大屏套件（7 个类）

| 类名 | 源码位置 | 核心特性 |
| :--- | :--- | :--- |
| `SegmentedControl` | [`src/widgets/segmented.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/segmented.rs) | 分段胶囊切换器（如 `["1H", "6H", "24H", "7D"]`）：支持鼠标悬停、键盘左右方向键循环切换、`set_value` / `select` 与 `on_change` |
| `StatCard` | [`src/widgets/statcard.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/statcard.rs) | 核心 KPI 指标卡片：标题、右上角着色矢量图标徽章、24px 粗体主指标、`up`/`down`/`neutral` 语义涨跌胶囊、副标题、内嵌迷你趋势线与 `push_sparkline` 流式刷新 |
| `Sparkline` | [`src/widgets/statcard.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/statcard.rs) | 紧凑无轴迷你趋势图（`variant="line" \| "bar"`）：内置混色阴影面积与最新点高亮圆环，支持 `.push(val, max_points=32)` 实时推流 |
| `LineChart` | [`src/widgets/charts.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/charts.rs) | 多序列时序折线/面积图：自动 Y 轴刻度与网格线、防重叠 X 轴标签、右上角图例、**鼠标悬停垂直十字准星 + 多序列浮动数值卡片**，以及 `.push_point(label, vals, max_points=60)` 实时流式滚动窗口 |
| `BarChart` | [`src/widgets/charts.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/charts.rs) | 纵向对比柱状图与横向 Top-N 排行榜（`orientation="vertical" \| "horizontal"`）：支持圆角柱体、数值标注与鼠标悬停高亮 |
| `DonutChart` | [`src/widgets/gauge.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/gauge.rs) | 环形占比图 / 饼图（`thickness_ratio` 可调）：中心汇总大字 + 副标题、右侧百分比图例、扇区极坐标悬停放大与提示 |
| `Gauge` | [`src/widgets/gauge.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/widgets/gauge.rs) | `240°` 马蹄形圆弧仪表盘：支持 `min`/`max`、`unit`、`label` 与 `(warn, danger)` 阈值三段语义自动变色 |

---

## 5. 通用链式修饰协议与异常体系

### 跨控件统一链式修饰方法（均返回 `Self`）
- **尺寸与布局权重**：`.width(px)`、`.height(px)`、`.flex(weight)`、`.col_span(n)`
- **交互与可见性**：`.disabled(bool)`、`.visible(bool)`（隐藏时自动触发父容器收拢重排）、`.tooltip(text)`、`.context_menu(menu)`

### 异常继承层次（[`src/error.rs`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/src/error.rs)）
```text
Exception
 └── ModernFltkError              # 框架根异常（含非法主题/颜色/参数校验错误）
      ├── ModernFltkThreadError     # 跨线程违规调用 GUI 操作
      ├── ModernFltkLifecycleError  # App 未初始化、重复启动或访问已关闭窗口下的控件
      ├── ModernFltkLayoutError     # 容器嵌套非法、无父容器创建控件或行列跨度越界
      └── ModernFltkCallbackError   # 回调不可调用或回调管理异常
```
