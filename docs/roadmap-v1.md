# ModernFltk v1.0 产品化进阶开发计划（Phase E ～ Phase H，已全部落地验证）

> **当前状态**：Phase E、Phase F、Phase G、Phase H 均已完成编码实现、静态类型存根补齐、视觉截图巡检与 26 项自动化回归测试验证。

本文档定义 `ModernFltk` 迈向成熟 v1.0 桌面产品级框架的四阶段补强工程计划，重点解决当前评估识别出的四项核心短板：

1. **中英文现代 UI 字体与等宽代码字体系统（Phase E）**
2. **全自绘圆角弹出浮层与无箭头胶囊细滚动条（Phase F）**
3. **5 大高频进阶业务控件扩展（Phase G）**
4. **OS 级交互坐标事件模拟与像素回归测试体系（Phase H）**

所有方案均已核对 `fltk 1.5.24` 与 `PyO3 0.23` 真实源码接口，严格延续全仓库 `#![forbid(unsafe_code)]` 与零 `unwrap()` 约束。

---

## 总体迭代依赖顺序

```text
Phase E (字体与排版系统)
   │  统一全控件文本宽度/折行高度度量基准
   ▼
Phase F (OverlayManager 圆角浮层 + 无箭头胶囊滚动条)
   │  沉淀窗口顶层弹出面板基础设施，消除传统原生直角弹窗与滚动条箭头端帽
   ▼
Phase G (Collapsible/Accordion · Popover · DatePicker · ColorPicker · Canvas)
   │  复用 OverlayManager 与 ContainerNode 交付 5 大进阶控件
   ▼
Phase H (TestDriver 坐标事件模拟 + 像素快照回归集)
      对新老全部组件执行端到端点击、滚轮、拖拽、拉伸与换肤像素级锁定
```

---

## Phase E：中英文现代字体与排版系统

### 1. 背景与痛点
目前 [`src/widgets/text.rs`](../src/widgets/text.rs)、[`src/widgets/button.rs`](../src/widgets/button.rs)、[`src/widgets/input.rs`](../src/widgets/input.rs) 等统一使用 FLTK 默认的 `Font::Helvetica` / `Font::HelveticaBold` 槽位：
- 在中文 Windows / Linux 环境下默认回退字体的字重层次感较弱；
- 缺少语义化的等宽代码字体（Monospace）支持，不利于日志控制台、代码/配置编辑器等典型桌面场景；
- 尚未暴露加载自定义打包 `.ttf` / `.otf` 字体文件的接口；
- 原生 `Tooltip` 悬浮气泡尚未同步当前主题色与字体。

### 2. 技术方案
- **新增模块**：`src/theme/typography.rs`，并在 [`src/runtime.rs`](../src/runtime.rs) 初始化及换肤流程中联动调用。
- **跨平台系统现代字体自动探测与槽位重映射**：
  - 通过 `fltk::app::fonts()` 获取当前宿主已注册字体列表，利用 `fltk::enums::Font::set_font` 重映射 `Font::Helvetica`（常规 UI）、`Font::HelveticaBold`（粗体 UI）、`Font::Courier`（等宽常规）与 `Font::CourierBold`（等宽粗体）：
    - **Windows**：优先匹配 `" Microsoft YaHei UI"` / `"BMicrosoft YaHei UI"`（备选 `" Segoe UI"`），等宽优先 `" Cascadia Mono"`（备选 `" Consolas"`）。
      > **Win32 字体驱动注意**：FLTK 在 Windows 下规定字体名首字符为空格 `' '` 表示 Regular，`'B'` 表示 Bold，`'I'` 表示 Italic，`'P'` 表示 Bold-Italic，匹配与绑定时须严格遵守该前缀规范。
    - **macOS**：优先匹配 `" PingFang SC"` / `".AppleSystemUIFont"`，等宽 `" Menlo"` / `" SF Mono"`。
    - **Linux**：优先匹配 `" Noto Sans CJK SC"` / `" Ubuntu"` / `" DejaVu Sans"`，等宽 `" JetBrains Mono"` / `" DejaVu Sans Mono"`。
  - 若目标机器（如最小化无头 CI 容器）均未安装上述字体，保持 FLTK 内置默认槽位不变，绝不抛错。
- **公开 Python API 扩展**：
  - `App(theme="zinc-dark", font: str | None = None, mono_font: str | None = None)`
  - `app.set_font(family: str, bold_family: str | None = None, mono_family: str | None = None) -> None`：运行期切换全局字体并触发全窗口 `relayout` + `redraw`。
  - `App.load_font(path: str) -> str`：安全封装 `fltk::enums::Font::load_font(path)`，文件不存在或格式非法时抛出 `ModernFltkError`。
  - `App.available_fonts() -> list[str]`：查询宿主可用字体族名称。
  - 控件侧新增 `.mono(enabled: bool = True) -> Self`（支持 `Text`、`Input`、`Textarea`）。
- **全局 `Tooltip` 主题同步**：
  - 在 `apply_theme` 时同步调用 `fltk::misc::Tooltip::{set_color, set_text_color, set_font, set_font_size, set_margin_width(10), set_margin_height(6), set_delay(0.35)}`。

### 3. 验收标准
- 中英文混排文本、表单输入、表格与树控件字体清晰统一；
- `.mono()` 与 `App.load_font(...)` 经过单元测试与离屏渲染验证；
- 切换字体后多行折行 `Text` 高度重算无截断。

---

## Phase F：窗口级圆角浮层引擎与无箭头胶囊滚动条

### 1. 背景与痛点
当前视觉一致性还剩两处传统 FLTK 原生痕迹：
1. [`src/widgets/select.rs`](../src/widgets/select.rs) 与 [`src/widgets/menu.rs`](../src/widgets/menu.rs) 中的 `ContextMenu` 调用 `MenuItem::popup` 弹出无圆角传统菜单；
2. [`src/widgets/scroll.rs`](../src/widgets/scroll.rs)、[`src/widgets/table.rs`](../src/widgets/table.rs)、[`src/widgets/listview.rs`](../src/widgets/listview.rs)、[`src/widgets/treeview.rs`](../src/widgets/treeview.rs) 的滚动条上下两端带有传统三角箭头按钮。

### 2. 技术方案

#### 2.1 无箭头现代胶囊滚动条（`draw_modern_scrollbar`）
- 在 [`src/drawing/primitives.rs`](../src/drawing/primitives.rs) 实现通用滚动条重绘函数，对各组件的 `Scrollbar` 实例调用 `sb.super_draw(false)` + `sb.draw(...)`：
  - **交互零损耗**：100% 复用 FLTK `Fl_Scrollbar` 经过长期验证的滑块拖拽、轨道翻页与滚轮步进数学状态（读取 `sb.value()`、`sb.minimum()`、`sb.maximum()`、`sb.slider_size()` 计算滑块几何比例）；
  - **视觉全自绘**：以容器背景色清空整个滚动条槽位（彻底消除上下两端的三角箭头按钮），仅在中央绘制 `6px` 宽圆角胶囊滑块（常态半低对比 `border` 色，悬停/拖拽时高亮为 `muted_foreground`）。

#### 2.2 窗口内顶层浮层管理器 `OverlayManager`
- **新增模块**：`src/widgets/overlay.rs`，集成至 [`src/widgets/window.rs`](../src/widgets/window.rs) 顶层绘制与事件拦截层：
  - **Z-Order 与事件路由**：浮层挂载在 `DoubleWindow` 子控件树末尾（位于主内容布局之上、`Toast` 之下或同级管理）。当有活动浮层打开时：
    - 鼠标点击浮层矩形内部：事件优先路由给浮层内容；
    - 鼠标左/右键点击浮层矩形外部（Click-Outside）或按下 `Escape` 键：自动关闭当前浮层并重绘窗口；
    - 靠近窗口右/下边界时自动向左或向上翻转坐标（Flip Positioning），防止弹出层被窗口裁切。
- **重构全自绘 `Select` 下拉框（[`src/widgets/select.rs`](../src/widgets/select.rs)）**：
  - 点击触发框展开 `radius_medium = 8px`、`1px border`、柔和阴影的现代下拉列表浮层；
  - 渲染当前选中项左侧矢量对勾 `check`、鼠标悬停圆角高亮条、键盘 `Up` / `Down` / `Enter` / `Escape` 完整导航，以及超过 8 项时的内部滚轮滚动与胶囊细滚动条。
- **升级全自绘 `ContextMenu`（[`src/widgets/menu.rs`](../src/widgets/menu.rs)）**：
  - 支持菜单项配置左侧矢量图标 `icon: str | None = None`、右侧快捷键提示文本 `shortcut_hint: str | None = None`、`disabled: bool = False` 禁用态以及 `1px` 细分割线。

### 3. 验收标准
- `Select` 与 `ContextMenu` 彻底告别直角原生菜单，具备圆角边框、悬停胶囊、选中对勾、边缘自动翻转与点击外部自动收起；
- 全框架所有可滚动区域的滚动条均统一为无箭头圆角胶囊样式，且明暗主题实时联动。

---

## Phase G：5 大高频进阶业务控件

基于 `ContainerNode` 与 Phase F 的 `OverlayManager`，新增以下 5 组高价值业务组件：

### 1. `Collapsible` 与 `Accordion`（`src/widgets/accordion.rs`）
- **API 设计**：
  ```python
  with Accordion(multiple=False, gap=8):
      with Collapsible("网络代理配置", open=True, icon="globe") as section:
          Input(placeholder="http://127.0.0.1:7890")
      with Collapsible("高级 TLS 选项", open=False, icon="lock"):
          Checkbox("跳过证书主机名校验")
  ```
- **实现要点**：标题栏自绘圆角边框与右侧旋转箭头（展开 `chevron-down` / 折叠 `chevron-right`）；切换展开状态时更新内容区可见性并向上触发 `Window::relayout`，在 `Accordion(multiple=False)` 内自动互斥收起兄弟面板。

### 2. `Popover` 气泡浮层容器（`src/widgets/popover.rs`）
- **API 设计**：
  ```python
  with Popover(width=280, padding=16, gap=10) as filter_pop:
      Text("筛选条件").weight("bold")
      Checkbox("仅显示异常节点", checked=True)
      PrimaryButton("应用").on_click(lambda e: filter_pop.close())

  Button("筛选", variant="outline", icon="filter").on_click(
      lambda e: filter_pop.toggle_at(filter_btn)
  )
  ```
- **实现要点**：本身实现 `ContainerNode`，允许在 `with Popover(...):` 中放入任意表单与布局组件；调用 `open_at(anchor_widget)` / `open_xy(x, y)` 时将其挂载进所属 `Window` 的 `OverlayManager` 定位展示。

### 3. `Calendar` 与 `DatePicker`（`src/widgets/datepicker.rs`）
- **API 设计**：
  ```python
  Calendar(value="2026-11-27", min_date="2026-01-01", max_date="2027-12-31") \
      .on_change(lambda e: print(e.value))

  DatePicker(value="2026-11-27", placeholder="选择日期...") \
      .width(200) \
      .on_change(lambda e: print(e.value))
  ```
- **实现要点**：纯 Rust 实现公历闰年、星期推算与 `6x7` 日期矩阵（零第三方时间库重依赖），支持 `< 年 / 月 >` 快速切换、今日描边圆环、选中日期 `primary` 圆角块、越界日期置灰禁用；`DatePicker` 由圆角触发框（右侧日历矢量图标）+ 浮层 `Calendar` 组合而成，统一以 ISO `"YYYY-MM-DD"` 字符串读写。

### 4. `ColorPicker` 取色器（`src/widgets/colorpicker.rs`）
- **API 设计**：
  ```python
  ColorPicker(value="#3B82F6", presets=["#EF4444", "#10B981", "#3B82F6", "#8B5CF6"]) \
      .on_change(lambda e: print(e.value))
  ```
- **实现要点**：触发按钮左侧展示圆角实时色块预览 + 右侧 `#RRGGBB` 文本；点击展开浮层提供预设色板网格、R/G/B 实时滑块、Hex 输入框，并附带“更多颜色…”按钮按需调用 `fltk::dialog::color_chooser_with_default`。

### 5. `Canvas` 2D 矢量画布与 `DrawContext`（`src/widgets/canvas.rs`）
- **API 设计**：
  ```python
  canvas = (
      Canvas(width=480, height=220)
      .on_draw(lambda ctx: (
          ctx.clear("card"),
          ctx.polyline([(10, 180), (120, 90), (240, 130), (460, 40)], color="#3B82F6", width=2),
          ctx.circle(240, 130, 4, fill="#3B82F6"),
          ctx.text("CPU 68%", 16, 24, size=12, color="muted_foreground"),
      ))
      .on_mouse_move(lambda e: ...)
      .on_mouse_down(lambda e: ...)
      .on_wheel(lambda e: ...)
  )
  ```
- **安全边界设计**：`DrawContext` 内置 `active: Rc<Cell<bool>>` 栈帧守卫——仅在 `on_draw(ctx)` 执行期间为 `true`，一旦回调返回立即置为 `false`；若用户将 `ctx` 缓存到外部在非绘制时机调用，安全抛出 `ModernFltkLifecycleError`，彻底杜绝在 FLTK 绘制上下文之外误调 `fltk::draw` 导致未定义行为！

### 6. 验收标准
- 5 组新控件全部补齐 [`python/modernfltk/__init__.pyi`](../python/modernfltk/__init__.pyi) 严格类型签名并通过 `mypy --strict`；
- 更新 [`examples/showcase.py`](../examples/showcase.py) 展示新组件真实联动效果。

---

## Phase H：OS 级交互模拟与像素回归测试体系

### 1. 背景与痛点
目前的 [`tests/test_api.py`](../tests/test_api.py) 已覆盖线程安全、生命周期、链式调用与窗口缩放像素零漂移断言，但对控件的测试仍以直接调用方法为主，缺少模拟真实鼠标点击、拖拽、滚轮、键盘按键穿过 FLTK 事件分发树后的端到端验证。

### 2. 技术方案
1. **控件几何查询属性 `.bounds`**：
   - 为所有可视控件与容器统一提供只读属性 `.bounds -> tuple[int, int, int, int]`（返回窗口内当前布局后的 `(x, y, width, height)` 逻辑矩形），方便自动化测试精确获取点击/拖拽中心点。
2. **窗口级确定性事件注入方法（扩展 [`src/widgets/window.rs`](../src/widgets/window.rs)）**：
   - 提供 `window.simulate_click(x, y, button="left")`、`window.simulate_double_click(x, y)`、`window.simulate_move(x, y)`、`window.simulate_drag(x1, y1, x2, y2, steps=5)`、`window.simulate_scroll(x, y, dy)`、`window.simulate_key(key)`，驱动真实 `handle` 事件流并刷新帧缓冲。
3. **新增交互与像素回归测试套件 `tests/test_interactions.py`**：
   - **用例组 1（浮层闭环）**：点击 `Select` 中心坐标打开圆角浮层 → 像素断言浮层区域已渲染 → 点击第 2 个选项坐标 → 断言 `on_change` 恰好触发 1 次、浮层已收起；再测试点击外部空白区自动收起 `Popover` / `ContextMenu`。
   - **用例组 2（滚动严格裁剪）**：在 `Tabs` + `Scroll` 复合页面注入连续滚轮事件，对比滚动前后顶部标签栏像素切片，断言 **0 像素越界污染**。
   - **用例组 3（分栏拖拽）**：对 `SplitPane` 分隔条执行 `simulate_drag` 水平移动 `+100px`，断言左右面板 `.bounds` 同步变化且 `on_change` 比例准确。
   - **用例组 4（表格排序交互）**：点击 `Table(sortable=True)` 列头坐标两次，断言数据行按升序 → 降序翻转且表头排序箭头像素正常更新。
   - **用例组 5（连续多轮非对称缩放零漂移）**：连续多轮缩放窗口宽高后恢复原尺寸，断言整窗 `capture_rgb()` 字节级完全相等。
   - **用例组 6（进阶控件像素校验）**：断言 `Collapsible` 折叠前后后续兄弟控件 `y` 坐标自动上移收拢；断言 `Canvas` 绘制指定纯色图形后目标像素采样值与预期 RGB 匹配。
4. **CI 无头环境适配（更新 [`.github/workflows/ci.yml`](../.github/workflows/ci.yml)）**：
   - 在 Linux Runner 中通过 `xvfb-run -a pytest` 执行包含 `capture_rgb()` 与事件模拟的完整 GUI 测试集，Windows / macOS Runner 直接在桌面会话下执行。

### 3. 验收标准
- `cargo clippy --all-targets -- -D warnings` 零警告；
- `mypy --strict examples tests` 零类型错误；
- `pytest` 全量单元测试 + 交互模拟与像素回归测试 100% 通过。

---

## Phase I：Dashboard 数据可视化与大屏监控组件套件

### 1. 背景与定位
面向运维监控台、工业自动化上位机、科研遥测与商业数据看板（Dashboard）场景，零外部重型绘图库依赖（不引入 `matplotlib` / 浏览器内核），直接在 Rust 侧基于 `fltk::draw` GDI+/Cairo/CoreGraphics 抗锯齿矢量管线与主题 `ThemeTokens` 提供 **7 个开箱即用的高层可视化与分段切换组件**。

### 2. 模块划分与核心组件设计

| 组件名 | 模块路径 | 核心特性与交互能力 |
| :--- | :--- | :--- |
| **`SegmentedControl`** | `src/widgets/segmented.rs` | 分段胶囊切换器（如 `["1H", "6H", "24H", "7D"]`），支持鼠标悬停、键盘左右方向键切换、`:focus-visible` 焦点环与 `on_change` |
| **`StatCard`** | `src/widgets/statcard.rs` | KPI 指标卡片：标题、右上角着色矢量 `icon`、26px 醒目主数值、语义涨跌胶囊徽章（`trend="up" \| "down" \| "neutral"` + `delta`）、副标题与底部内嵌迷你趋势线（`sparkline`），支持实时 `.set_value(...)` / `.set_delta(...)` / `.set_sparkline(...)` |
| **`Sparkline`** | `src/widgets/statcard.rs` | 紧凑无坐标轴微图（支持 `variant="line" \| "bar"`、渐变近似面积填充、末点高亮圆点及 `.push(val, max_points=32)` 实时流式追加） |
| **`LineChart`** | `src/widgets/charts.rs` | 多序列时序折线/面积图：自动计算 Y 轴刻度与网格线、X 轴首中末标签、右上角多序列图例、可选面积阴影填充（`area=True`，采用主题背景混色模拟半透明层）、**鼠标悬停垂直十字准星（Crosshair）与多序列数值浮动提示框**，以及 `.push_point(label, values, max_points=60)` 实时滚动窗口推流 |
| **`BarChart`** | `src/widgets/charts.rs` | 纵向柱状对比图与横向 Top-N 排行榜（`orientation="vertical" \| "horizontal"`），支持圆角柱体、数值标注、悬停高亮与浮动数值卡片 |
| **`DonutChart`** | `src/widgets/gauge.rs` | 环形占比图 / 饼图（`thickness_ratio` 可调，`0.0` 为实心饼图，默认 `0.38` 为现代圆环图）：中心汇总标题 + 副标题、右侧百分比图例、扇区悬停角度命中检测与提示，对 `360°` 单一满占比扇区做半圆拆分规避 Win32 `Pie()` 退化问题 |
| **`Gauge`** | `src/widgets/gauge.rs` | `240°` 马蹄形工业/监控圆弧仪表盘（支持 `min`/`max`、`unit`、`label` 以及 `(warn, danger)` 阈值三段语义自动变色：`primary`/`success` → `warning` → `danger`） |

### 3. 关键边界与零除错安全规则
1. **极端数据防御**：空序列 `[]`、单点序列 `[x]`、全相等常数序列 `[5.0, 5.0, 5.0]`（`max == min`）、全零占比 `[("A", 0), ("B", 0)]` 或 `NaN`/`Inf` 输入均做有限值校验与非零跨度兜底，绝不产生除零或非法像素坐标。
2. **FLTK 逆时针角度规范**：严格遵守 `Fl_GDI_Graphics_Driver_arci.cxx` 角度定义（3 点钟为 `0°`，逆时针递增，且保证传入 `draw_arc` / `draw_pie` 时始终满足 `start_deg < end_deg`）。
### 3. 交付示例与测试
- 提供独立实时监控大屏示例 `examples/dashboard.py` 与专项交互像素测试集 `tests/test_dashboard.py`。

---

## Phase J：无边框现代标题栏与跨平台系统托盘（Frameless Window, `TitleBar` & `SystemTray`）

### 1. 无边框窗口与可组合 `TitleBar` 设计（`src/widgets/titlebar.rs` + [`src/widgets/window.rs`](../src/widgets/window.rs)）
- **核心目标**：解决原生标题栏无法跟随深色/品牌主题换肤及无法像 VS Code / Figma 一样在标题栏内嵌切换器、徽章、搜索框的问题。
- **双模式 Python API**：
  1. **开箱即用默认标题栏**：`Window(title="Studio", width=960, height=640, frameless=True, icon="activity")` 自动在顶部生成 `38px` 主题同步自绘标题栏（左侧着色矢量图标 + 标题，右侧最小化 `—` / 最大化还原 `□` / 悬停变红关闭 `×` 三联键，空白区拖拽移动、双击标题栏最大化还原）。
  2. **声明式可组合 `TitleBar` 容器**：
     ```python
     with Window(title="Studio", width=1020, height=680, frameless=True) as win:
         with TitleBar(height=42):
             Icon("activity", size=18, color="primary")
             Text("Telemetry Studio").weight("bold")
             Spacer()
             SegmentedControl(["Overview", "Logs"], value="Overview")
             Spacer()
     ```
     内部子控件优先响应交互，所有非交互空白/`Spacer`/标题区域自动支持拖拽窗口与双击最大化。
- **配套完整性细节**：
  - **8 方向边缘缩放热区（Resize Grips）**：`frameless=True` 且 `resizable=True`（非最大化态）时，窗口四边与四角 `5px` 热区自动切换 `WE` / `NS` / `NWSE` / `NESW` 光标，基于屏幕根坐标 `(event_x_root, event_y_root)` 平滑缩放并严格锚定对侧边缘遵守 `min_size`。
  - **外圈 `1px` 语义边框与工作区最大化**：非最大化态绘制 `1px` `palette.border` 外轮廓防深色背景混淆；最大化采用 `screen_work_area` 铺满当前显示器工作区而不遮挡系统任务栏；扩展 `window.show()` / `hide()` / `minimize()` / `maximize()` / `restore()` / `is_maximized` / `is_shown`。
- **明确平台边界说明**：基于纯安全 FLTK `set_border(false)` 实现，不提供系统合成器毛玻璃外投影与 Windows 11 Snap Layouts 分屏浮窗，Wayland 下受协议约束不支持客户端全局坐标移动。

### 2. 跨平台系统托盘 `SystemTray` 设计（`src/widgets/tray.rs` + [`src/runtime.rs`](../src/runtime.rs)）
- **依赖选型**：锁定 Tauri 官方生态库 `tray-icon = "=0.24.2"`（Windows 使用 Win32 `Shell_NotifyIconW`，macOS 使用 `NSStatusBar`，Linux 使用 `libayatana-appindicator` / `gtk`）。
- **核心特性与生命周期融合**：
  - **内置矢量图标与图像文件直通**：`SystemTray(icon="activity", tooltip="ModernFltk")` 可直接使用内置 35 种矢量图标、内联 `<svg>` 或 `.png`/`.jpg`/`.svg` 文件（Rust 侧自动光栅化并转换为 RGBA 缓冲区），无需额外准备平台专用 `.ico` 文件。
  - **托盘菜单与事件唤醒**：支持 `.add(label, cb, enabled=True)`、`.add_check(label, checked, cb)`、`.add_separator()`、`.on_click(cb)`、`.on_double_click(cb)`、`.set_tooltip(text)`、`.set_icon(icon)`、`.set_visible(bool)`、`.destroy()`；底层通过 `TrayIconEvent::set_event_handler` 推送通道并调用 `fltk::app::awake()` 零延迟唤醒 GUI 主循环在主线程安全分发 Python `Event`。
  - **最小化到托盘常驻后台防退出机制**：升级 [`src/runtime.rs`](../src/runtime.rs) 事件循环存活条件为 `has_open_windows() || has_active_trays()`——当用户通过 `window.on_close(lambda e: (window.hide(), False)[1])` 将主窗口隐藏到托盘时，`App.run()` 继续常驻后台响应托盘菜单，直至调用 `app.quit()`（自动销毁所有托盘图标并清理窗口）或 `tray.destroy()`。

