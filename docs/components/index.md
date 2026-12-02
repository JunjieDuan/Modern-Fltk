# 组件总览（77 个独立组件）

`ModernFltk` 按照现代桌面设计系统规范，将全部可视化与系统集成组件划分为 **8 大职能分类、共 77 篇独立组件文档**。每篇文档均包含**适用场景指引、1:1 真实窗口截图、零外部耦合的独立可运行示例（`examples/components/*.py`）以及完整构造函数/方法/事件/属性 API 参考表**。

---

## 通用 (General)

构成所有界面的原子级交互与排版微组件。

<div class="mfltk-card-grid">
  <a class="mfltk-card-item" href="general/button/">
    <strong>Button 按钮</strong>
    <span>触发即时命令或业务操作的核心交互组件，内置 5 种语义变体、前置矢量...</span>
  </a>
  <a class="mfltk-card-item" href="general/icon/">
    <strong>Icon 图标</strong>
    <span>零外部图片资源依赖的自适应矢量图标组件，内置 47 种常用图标并支持...</span>
  </a>
  <a class="mfltk-card-item" href="general/text/">
    <strong>Text 文本排版</strong>
    <span>支持随容器宽度自动折行测高（Height-for-Width）的排版...</span>
  </a>
  <a class="mfltk-card-item" href="general/kbd/">
    <strong>Kbd 键盘按键</strong>
    <span>将快捷键字符串渲染为现代扁平键帽胶囊组的展示微组件。</span>
  </a>
</div>

---

## 布局 (Layout)

彻底告别手算像素坐标的响应式线性、二维网格、表面卡片与可折叠分栏容器。

<div class="mfltk-card-grid">
  <a class="mfltk-card-item" href="layout/flex/">
    <strong>Flex 弹性布局</strong>
    <span>一维水平（`Flex.row`）与垂直（`Flex.column`）...</span>
  </a>
  <a class="mfltk-card-item" href="layout/grid/">
    <strong>Grid 网格布局</strong>
    <span>支持不等宽列权重（`column_weights`）与子项跨列（`....</span>
  </a>
  <a class="mfltk-card-item" href="layout/card/">
    <strong>Card 卡片容器</strong>
    <span>自带圆角底色、细边框与内部 `Flex` 排布能力的表面分组容器。</span>
  </a>
  <a class="mfltk-card-item" href="layout/split-pane/">
    <strong>SplitPane 分割面板</strong>
    <span>支持鼠标拖拽分隔条、双击把手复位初始比例与边缘吸附折叠的双栏工作台容...</span>
  </a>
  <a class="mfltk-card-item" href="layout/scroll/">
    <strong>Scroll 滚动视图</strong>
    <span>配备现代无箭头胶囊细滚动条与防漂移原点锚点的滚动视口容器。</span>
  </a>
  <a class="mfltk-card-item" href="layout/separator/">
    <strong>Separator 分割线</strong>
    <span>1px 语义边框色的水平或垂直视觉分隔线。</span>
  </a>
  <a class="mfltk-card-item" href="layout/spacer/">
    <strong>Spacer 空白弹簧</strong>
    <span>自动撑开剩余空间的弹性弹簧（`Spacer()`）或精确像素留白块（...</span>
  </a>
</div>

---

## 窗口与系统壳 (Shell)

原生双缓冲窗口、无边框圆角标题栏、菜单栏、状态栏与跨进程托盘/全局热键。

<div class="mfltk-card-grid">
  <a class="mfltk-card-item" href="shell/window/">
    <strong>Window 应用窗口</strong>
    <span>顶层原生桌面窗口，支持无边框圆角、最小尺寸限制、文件拖放、快捷键与跨...</span>
  </a>
  <a class="mfltk-card-item" href="shell/title-bar/">
    <strong>TitleBar 无边框标题栏</strong>
    <span>专为 `Window(frameless=True)` 打造的可组合...</span>
  </a>
  <a class="mfltk-card-item" href="shell/menu-bar/">
    <strong>MenuBar 顶部菜单栏</strong>
    <span>通过斜杠层级路径快速声明多级桌面下拉菜单的顶部菜单栏。</span>
  </a>
  <a class="mfltk-card-item" href="shell/status-bar/">
    <strong>StatusBar 底部状态栏</strong>
    <span>固定于窗口底部的 28px 左右双栏状态条。</span>
  </a>
  <a class="mfltk-card-item" href="shell/system-tray/">
    <strong>SystemTray 系统托盘</strong>
    <span>跨平台系统托盘图标与右键菜单，支持绑定主窗口单击切换显隐与关闭最小化...</span>
  </a>
  <a class="mfltk-card-item" href="shell/global-hotkey/">
    <strong>GlobalHotkey 全局热键</strong>
    <span>跨进程系统级快捷键监听器，窗口隐藏或失焦时仍可即时唤醒主线程回调。</span>
  </a>
</div>

---

## 导航 (Navigation)

覆盖侧边栏、分段标签页、面包屑、智能分页、流程步骤条与 Ctrl+K 命令面板。

<div class="mfltk-card-grid">
  <a class="mfltk-card-item" href="navigation/sidebar/">
    <strong>Sidebar 侧边导航栏</strong>
    <span>支持在完整展开态（220px）与紧凑图标轨态（56px Icon R...</span>
  </a>
  <a class="mfltk-card-item" href="navigation/tabs/">
    <strong>Tabs 标签页</strong>
    <span>分段胶囊式多视图容器，支持鼠标点击与键盘左右方向键切换。</span>
  </a>
  <a class="mfltk-card-item" href="navigation/segmented-control/">
    <strong>SegmentedControl 分段控制器</strong>
    <span>单行紧凑胶囊切换器，用于 2～6 个互斥选项之间的高频切换。</span>
  </a>
  <a class="mfltk-card-item" href="navigation/breadcrumb/">
    <strong>Breadcrumb 面包屑</strong>
    <span>展示当前层级位置并支持点击任意前序节点快速回退的路径导航条。</span>
  </a>
  <a class="mfltk-card-item" href="navigation/pagination/">
    <strong>Pagination 分页器</strong>
    <span>固定 7 槽位智能省略号分页导航组件，支持上万页零溢出跳页。</span>
  </a>
  <a class="mfltk-card-item" href="navigation/steps/">
    <strong>Steps 步骤条</strong>
    <span>展示任务阶段进度并引导用户逐步完成流程的步骤条组件。</span>
  </a>
  <a class="mfltk-card-item" href="navigation/command-palette/">
    <strong>CommandPalette 命令面板</strong>
    <span>`Ctrl+K` 全局模糊检索命令中心，支持分组、图标、关键字权重匹...</span>
  </a>
</div>

---

## 数据录入 (Data Entry)

支持原生中文/日文输入法、统一 `.invalid()` 红框校验与窗口顶层圆角弹出的全系列表单控件。

<div class="mfltk-card-grid">
  <a class="mfltk-card-item" href="data-entry/form/">
    <strong>Form 表单聚合控制器</strong>
    <span>多字段键值字典读写、批量规则校验与一键快照重置控制器。</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/form-field/">
    <strong>FormField 表单项与校验</strong>
    <span>统一封装必填星号标签、输入控件、辅助说明与动态错误提示的自适应测高容...</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/input/">
    <strong>Input 单行输入框</strong>
    <span>支持常规文本、密码掩码、只读等宽模式与回车提交回调的单行输入框。</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/textarea/">
    <strong>Textarea 多行文本域</strong>
    <span>支持自动折行与现代胶囊细滚动条的多行文本编辑域。</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/number-input/">
    <strong>NumberInput 数字输入框</strong>
    <span>右侧集成 `-` / `+` 步进按钮并支持上下限钳制与小数位数格式...</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/tag-input/">
    <strong>TagInput 标签输入框</strong>
    <span>回车或输入逗号自动生成可删除胶囊芯片、超宽自动折行的多标签输入控件。</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/checkbox/">
    <strong>Checkbox 复选框</strong>
    <span>4×4 超采样圆角复选框与矢量对勾控件。</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/switch/">
    <strong>Switch 开关</strong>
    <span>全圆角胶囊轨道拨动开关，提供即时生效的状态切换语义。</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/radio-group/">
    <strong>RadioGroup 单选框组</strong>
    <span>支持横向或纵向排布的互斥单选按钮组（4×4 MSAA 双同心圆环绘制...</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/select/">
    <strong>Select 下拉选择框</strong>
    <span>基于窗口顶层浮层渲染的标准圆角单选下拉菜单。</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/combo-box/">
    <strong>ComboBox 可搜索下拉框</strong>
    <span>内置实时关键字搜索过滤、匹配高亮、虚拟列表与 `allow_cust...</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/multi-select/">
    <strong>MultiSelect 多选下拉框</strong>
    <span>触发器内直接渲染可删除标签胶囊、`+N` 溢出汇总徽章，弹出层支持搜...</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/transfer/">
    <strong>Transfer 穿梭框</strong>
    <span>左右双栏直观对比「可选池」与「已选列表」并支持双向批量移动与独立搜索...</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/slider/">
    <strong>Slider 滑块</strong>
    <span>支持连续滑动、固定步长吸附与键盘方向键微调的单值滑轨控件。</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/range-slider/">
    <strong>RangeSlider 区间双滑块</strong>
    <span>带双圆滑块与防交叉保护的数值上下限区间选择器，返回 `(low, h...</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/date-picker/">
    <strong>DatePicker 日期选择器</strong>
    <span>点击弹出公历月视图浮层的单行 ISO `'YYYY-MM-DD'` ...</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/calendar/">
    <strong>Calendar 日历面板</strong>
    <span>直接内嵌于页面卡片中的公历月视图日历面板。</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/time-picker/">
    <strong>TimePicker 时间选择器</strong>
    <span>支持 `'HH:MM'` 与 `'HH:MM:SS'` 多列胶囊滚动...</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/color-picker/">
    <strong>ColorPicker 颜色选择器</strong>
    <span>集成实时色块预览、16 色精选预设色板、RGB 滑块与系统原生调色盘...</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/file-picker/">
    <strong>FilePicker 文件选择器</strong>
    <span>一体化文件路径表单控件，内置前置图标、超长路径中间省略、一键清空与三...</span>
  </a>
  <a class="mfltk-card-item" href="data-entry/folder-picker/">
    <strong>FolderPicker 文件夹选择器</strong>
    <span>一体化本地目录路径选择表单控件，自动适配中/英/日系统浏览按钮。</span>
  </a>
</div>

---

## 数据展示 (Data Display)

从轻量徽标、头像、目录树、折叠面板、代码高亮、流式 Markdown 到十万行虚拟化可编辑数据网格。

<div class="mfltk-card-grid">
  <a class="mfltk-card-item" href="data-display/data-grid/">
    <strong>DataGrid 高级数据网格</strong>
    <span>支持复选框/单选框、自动行号、语义徽章列、行内动作按钮、原生输入法双...</span>
  </a>
  <a class="mfltk-card-item" href="data-display/table/">
    <strong>Table 基础数据表格</strong>
    <span>轻量只读多列数据表格，支持表头点击排序、列宽权重分配、对齐控制与拖拽...</span>
  </a>
  <a class="mfltk-card-item" href="data-display/list-view/">
    <strong>ListView 列表视图</strong>
    <span>配备现代胶囊细滚动条与刷新选中保持能力的单列高性能列表。</span>
  </a>
  <a class="mfltk-card-item" href="data-display/tree-view/">
    <strong>TreeView 树形视图</strong>
    <span>通过 `'a/b/c'` 斜杠路径字符串自动生成多级可展开/折叠节点...</span>
  </a>
  <a class="mfltk-card-item" href="data-display/timeline/">
    <strong>Timeline 时间轴</strong>
    <span>按时间先后纵向串联展示事件节点、语义状态圆点与自适应折行详情的时间流...</span>
  </a>
  <a class="mfltk-card-item" href="data-display/accordion/">
    <strong>Accordion 手风琴折叠面板</strong>
    <span>支持单开互斥（`Accordion`）或独立收展（`Collapsi...</span>
  </a>
  <a class="mfltk-card-item" href="data-display/badge/">
    <strong>Badge 状态徽标</strong>
    <span>6 种语义配色的全圆角状态胶囊标签。</span>
  </a>
  <a class="mfltk-card-item" href="data-display/avatar/">
    <strong>Avatar 头像</strong>
    <span>支持姓名首字自动提取、本地图片加载、圆/方造型与四种在线状态圆点的头...</span>
  </a>
  <a class="mfltk-card-item" href="data-display/image/">
    <strong>Image 图像与 SVG</strong>
    <span>支持本地位图、内存 PNG/JPEG 字节流及内联 SVG 矢量标记...</span>
  </a>
  <a class="mfltk-card-item" href="data-display/empty-state/">
    <strong>EmptyState 空状态</strong>
    <span>由圆形图标底衬、标题、说明文案与可选引导按钮组成的居中空数据占位面板...</span>
  </a>
  <a class="mfltk-card-item" href="data-display/code-block/">
    <strong>CodeBlock 代码高亮框</strong>
    <span>纯 Rust 多语言词法着色代码与日志视图，内置行号槽、一键复制与 ...</span>
  </a>
  <a class="mfltk-card-item" href="data-display/terminal/">
    <strong>Terminal 原生终端仿真器</strong>
    <span>原生 ANSI/VT100/24-bit 真彩色终端仿真器，内置命令历史栏与非阻塞子进程/Shell 管道。</span>
  </a>
  <a class="mfltk-card-item" href="data-display/markdown-view/">
    <strong>MarkdownView Markdown 视图</strong>
    <span>零 WebView 依赖的纯 Rust 富文本 Markdown 渲...</span>
  </a>
</div>

---

## 图表与画布 (Charts & Canvas)

纯 Rust 原生自绘实时监控图表套件与受控栈帧安全的 2D 矢量交互画布。

<div class="mfltk-card-grid">
  <a class="mfltk-card-item" href="charts/stat-card/">
    <strong>StatCard 统计指标卡</strong>
    <span>集标题、着色图标徽章、大号核心数值、语义涨跌胶囊与内嵌迷你趋势线于一...</span>
  </a>
  <a class="mfltk-card-item" href="charts/sparkline/">
    <strong>Sparkline 迷你趋势图</strong>
    <span>无坐标轴紧凑折线面积图或柱状趋势图，支持 `.push()` 滑动窗...</span>
  </a>
  <a class="mfltk-card-item" href="charts/line-chart/">
    <strong>LineChart 折线面积图</strong>
    <span>支持多序列渐变面积填充、自适应刻度、图例、鼠标悬停十字准星浮窗与实时...</span>
  </a>
  <a class="mfltk-card-item" href="charts/bar-chart/">
    <strong>BarChart 柱状条形图</strong>
    <span>支持纵向分类对比（`vertical`）与横向 Top-N 排行榜（...</span>
  </a>
  <a class="mfltk-card-item" href="charts/donut-chart/">
    <strong>DonutChart 环形占比图</strong>
    <span>带中心汇总主副文案、百分比图例与极坐标扇区悬停高亮的环形/饼图组件。</span>
  </a>
  <a class="mfltk-card-item" href="charts/gauge/">
    <strong>Gauge 仪表盘</strong>
    <span>240° 马蹄形圆弧进度仪表盘，支持配置 `(warn, dange...</span>
  </a>
  <a class="mfltk-card-item" href="charts/canvas/">
    <strong>Canvas 2D 矢量画布</strong>
    <span>通过栈帧安全的 `DrawContext` 提供抗锯齿几何绘图原语与...</span>
  </a>
</div>

---

## 反馈与浮层 (Feedback)

涵盖警告横幅、堆叠 Toast、圆角 Tooltip、系统通知、模态框、抽屉、气泡、右键菜单与零耗电骨架屏。

<div class="mfltk-card-grid">
  <a class="mfltk-card-item" href="feedback/alert/">
    <strong>Alert 警告提示横幅</strong>
    <span>带左侧语义强调色条的页面内静态提示横幅（支持 `info` / `s...</span>
  </a>
  <a class="mfltk-card-item" href="feedback/toast/">
    <strong>Toast 轻提示通知队列</strong>
    <span>在窗口右下角自下而上整齐堆叠的非阻塞浮动通知卡片，每条具备独立倒计时...</span>
  </a>
  <a class="mfltk-card-item" href="feedback/tooltip/">
    <strong>Tooltip 文字气泡提示</strong>
    <span>接管全框架 `.tooltip('...')` 的 4×4 MSAA...</span>
  </a>
  <a class="mfltk-card-item" href="feedback/notification/">
    <strong>Notification 系统桌面通知</strong>
    <span>跨平台操作系统级通知中心消息发送器。</span>
  </a>
  <a class="mfltk-card-item" href="feedback/modal/">
    <strong>Modal 模态对话框</strong>
    <span>可自由嵌套任意声明式布局与复杂表单的自定义模态子窗口。</span>
  </a>
  <a class="mfltk-card-item" href="feedback/dialog/">
    <strong>Dialog 原生系统对话框</strong>
    <span>一键唤起操作系统原生信息框、确认框与文件/目录选取框的静态工具类。</span>
  </a>
  <a class="mfltk-card-item" href="feedback/drawer/">
    <strong>Drawer 抽屉面板</strong>
    <span>从窗口四边滑出的浮层工作面板，采用双层浮层栈设计确保内部展开下拉框绝...</span>
  </a>
  <a class="mfltk-card-item" href="feedback/popover/">
    <strong>Popover 气泡卡片</strong>
    <span>锚定在指定目标按钮旁弹出的轻量圆角交互卡片容器，点击外部或按 `Es...</span>
  </a>
  <a class="mfltk-card-item" href="feedback/context-menu/">
    <strong>ContextMenu 右键上下文菜单</strong>
    <span>支持图标、快捷键提示、禁用项与分割线的自绘圆角右键弹出菜单。</span>
  </a>
  <a class="mfltk-card-item" href="feedback/progress-bar/">
    <strong>ProgressBar 进度条</strong>
    <span>圆润胶囊轨道线性进度条，支持任意高度定制与实时进度推流。</span>
  </a>
  <a class="mfltk-card-item" href="feedback/spinner/">
    <strong>Spinner 加载旋转器</strong>
    <span>带可选说明文字的平滑旋转圆弧指示器，窗口隐藏或切走标签页时自动 0%...</span>
  </a>
  <a class="mfltk-card-item" href="feedback/skeleton/">
    <strong>Skeleton 骨架屏</strong>
    <span>模拟头像、标题与卡片段落结构的明暗呼吸占位块，同样具备不可见自动休眠...</span>
  </a>
</div>
