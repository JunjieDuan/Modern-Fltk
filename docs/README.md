# ModernFltk 设计与工程文档索引

本目录存放 `ModernFltk` 跨平台桌面 GUI 框架（Rust `fltk-rs` + Python `PyO3`）的架构规范、组件矩阵参考以及 v1.0 产品化进阶路线图。

---

## 文档列表

1. **[核心架构与底层工程规范 (`architecture.md`)](./architecture.md)**
   - 框架定位与同类方案（Qt / Tauri / Iced / Slint）选型取舍
   - 锁定依赖版本矩阵与 `abi3-py310` Stable ABI 策略
   - 单 GUI 主线程规则、GIL 释放/重获模型与回调异常隔离
   - 控件所有权、弱句柄追踪与两阶段延迟销毁（防 Use-After-Free）
   - `ContainerNode` 声明式布局协议与 Design System 色板系统
   - **`fltk-rs` / `cfltk` 六大底层渲染与事件铁律（防回归必读）**
2. **[已实现组件与公开 API 手册 (`components.md`)](./components.md)**
   - 已交付的 **92 个公开导出项**（73 个 UI 窗口/无边框圆角标题栏/系统托盘/全局热键/命令面板/侧边栏/抽屉/表单校验/可搜索下拉框/文件选择器/数据网格/代码高亮/Markdown/画布/Dashboard 图表控件、13 个运行时/`I18n`/`AppStorage`/后台任务/状态/主题类、5 个异常类型与 `__version__`）全景分类说明
   - 跨组件通用链式修饰协议与统一 `Event` 事件载荷定义
3. **[v1.0 产品化进阶开发计划 (`roadmap-v1.md`)](./roadmap-v1.md)**
   - **Phase E**：中英文现代字体自动探测、`.mono()` 等宽排版与自定义 `.ttf` 加载
   - **Phase F**：窗口顶层 `WindowOverlayHost` 圆角浮层（重构 `Select` / `ContextMenu`）与无箭头胶囊滚动条
   - **Phase G**：5 大进阶业务控件（`Collapsible` / `Accordion`、`Popover`、`Calendar` / `DatePicker`、`ColorPicker`、`Canvas` & `DrawContext`）
   - **Phase H**：OS 级坐标事件注入器与像素级视觉回归测试体系
   - **Phase I**：Dashboard 数据可视化与大屏监控套件（`SegmentedControl`、`StatCard`、`Sparkline`、`LineChart`、`BarChart`、`DonutChart`、`Gauge`）
   - **Phase J**：无边框窗口与可组合 `TitleBar` + 跨平台 `SystemTray` 系统托盘常驻后台支持
4. **[v1.1+ 进阶桌面工作台与企业级组件开发计划 (`roadmap-v1.1.md`)](./roadmap-v1.1.md)**
   - **Phase K**：现代工作台导航壳 —— 可折叠侧边栏 `Sidebar`（展开态 ↔ 紧凑图标轨 Icon Rail）与四向滑出抽屉 `Drawer`（配双层浮层栈防互顶架构）
   - **Phase L**：导航辅助、复合输入与零后台耗电加载组件（`Breadcrumb`、`Pagination`、`TagInput`、`Spinner`、`Skeleton`）
   - **Phase M**：十万行级虚拟化与双击原地编辑数据表格 `DataGrid`
   - **Phase N**：多语言语法高亮代码/日志视图 `CodeBlock` 与纯 Rust 轻量 `MarkdownView`
   - **Phase O**：桌面系统级深度集成 —— `GlobalHotkey` 全局热键后台唤醒
5. **[多国语国际化与运行期零重建热切换架构设计 (`i18n-design.md`)](./i18n-design.md)**
   - **Phase P**：内置 `zh-CN` / `en-US` / `ja-JP` 三语系统词包、JSON 嵌套词表加载与 `{param}` 插值
   - 语种感知的中/日/英系统原生字体自动优选（解决中日汉字字形差异与假名混排度量）
   - 全组件命令式动态文案 Setter 与声明式 `.i18n(...)` 一键热绑定（自动重算控件固有宽度与折行高度，含 `SystemTray` 菜单原地热切换）
6. **[v1.2 进阶交互、异步任务与桌面系统体验架构设计 (`roadmap-v1.2.md`)](./roadmap-v1.2.md)**
   - **第一梯队（Phase Q ～ Phase S）**：可搜索下拉框 `ComboBox`、表单校验体系（`.invalid()` + `FormField`）、主线程安全的后台任务桥接器 `App.spawn` / `TaskHandle`
   - **第二梯队（Phase T ～ Phase V）**：`Ctrl+K` 全局命令面板 `CommandPalette`、多屏安全状态持久化 `AppStorage` / `Window.persist` 与系统通知 `Notification`、五大细分组件（`TimePicker`、`RangeSlider`、`EmptyState`、`Avatar`、`Kbd`）

---

## 阶段演进总览

| 阶段 | 主题 | 状态 | 核心里程碑 |
| :---: | :--- | :---: | :--- |
| **Phase A** | 架构设计与技术边界核验 | ✅ 已完成 | 明确线程/GIL/所有权模型与版本锁定 |
| **Phase B** | 最小可运行内核 | ✅ 已完成 | `App`、`Window`、`Flex`、`Text`、`Button` 与跨语言回调闭环 |
| **Phase C** | Design System 与现代绘制 | ✅ 已完成 | 10 套明暗主题、`Theme.custom`、五态自绘与 `:focus-visible` |
| **Phase D** | 工程化扩展与稳定性攻坚 | ✅ 已完成 | 扩展桌面组件矩阵、修复窗口拉伸漂移与双弹窗等底层缺陷 |
| **Phase E** | 跨平台现代字体与 CJK 排版系统 | ✅ 已完成 | 系统 UI/等宽字体自动重映射、`.mono()`、`load_font`、主题化 `Tooltip` |
| **Phase F** | 全自绘圆角浮层与无箭头滚动条 | ✅ 已完成 | `WindowOverlayHost`、圆角下拉/右键菜单、无端帽胶囊细滚动条 |
| **Phase G** | 高频进阶业务控件包 | ✅ 已完成 | `Accordion`/`Collapsible`、`Popover`、`Calendar`/`DatePicker`、`ColorPicker`、`Canvas`/`DrawContext` |
| **Phase H** | 交互模拟与像素回归测试体系 | ✅ 已完成 | `.bounds` 几何查询、`simulate_*` 窗口坐标事件注入、`ImageSurface` 同步快照与回归集 |
| **Phase I** | Dashboard 数据可视化与监控大屏套件 | ✅ 已完成 | `SegmentedControl`、`StatCard`、`Sparkline`、`LineChart`、`BarChart`、`DonutChart`、`Gauge` 与 `dashboard.py` |
| **Phase J** | 无边框 `TitleBar` 与 `SystemTray` 系统托盘 | ✅ 已完成 | `Window(frameless=True)`、跨屏混合 DPI 拖拽、Win32 任务栏同步与常驻后台 `SystemTray` |
| **Phase K** | 可折叠 `Sidebar` 与四向抽屉 `Drawer` | ✅ 已完成 | 展开/图标轨双态侧边栏、分层浮层栈 `Drawer`（内嵌下拉不误关） |
| **Phase L** | 导航、复合标签输入与加载反馈套件 | ✅ 已完成 | `Breadcrumb`、`Pagination`、`TagInput`、`Spinner`、`Skeleton` |
| **Phase M** | 可编辑虚拟化数据表格 `DataGrid` | ✅ 已完成 | 十万行级视口按需绘制 + 单实例浮动编辑器原地双击修改 |
| **Phase N** | 语法高亮代码框与轻量 Markdown | ✅ 已完成 | `CodeBlock`（多语言/日志高亮 + 一键复制）与 `MarkdownView` |
| **Phase O** | 全局热键 `GlobalHotkey` 唤醒集成 | ✅ 已完成 | 隐藏托盘状态下跨进程全局快捷键唤醒主窗口 |
| **Phase P** | 多国语国际化与三语（中/英/日）热切换 | ✅ 已完成 | `I18n` 中心、语种字体优选、内置选择器本地化与全组件 `.i18n(...)` 零重建热切换 |
| **Phase Q** | 可搜索下拉框与自动补全 `ComboBox` | ✅ 已完成 | 实时输入过滤、子串高亮、虚拟视口列表与 `allow_custom` 支持 |
| **Phase R** | 表单校验反馈体系 `FormField` | ✅ 已完成 | 9 类输入控件统一 `.invalid()` 红框态 + `FormField` 动态错误测高重排 |
| **Phase S** | 后台异步任务执行器 `App.spawn` | ✅ 已完成 | `TaskContext` 进度/协作取消 + `App.post` 主线程安全回调与关窗保护 |
| **Phase T** | 全局命令面板 `CommandPalette` | ✅ 已完成 | 居中模态搜索浮层 + `Ctrl+K` 加权模糊检索与立体键帽提示 |
| **Phase U** | 状态持久化与原生系统通知 | ✅ 已完成 | 原子落盘 `AppStorage`、`Window.persist` 拔副屏防丢窗保护与 `Notification` |
| **Phase V** | 细分输入与展示微组件包 | ✅ 已完成 | `TimePicker`、`RangeSlider`、`EmptyState`、`Avatar`、`Kbd` |
