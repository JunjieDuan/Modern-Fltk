# ModernFltk v1.1+ 进阶桌面工作台与企业级组件架构设计（Phase K ～ Phase O）

> **文档状态**：✅ **已全部编码落地并通过自动化回归测试验证**（Phase K ～ Phase O，新增 11 个核心组件/系统类，全框架累计 77 个公开导出项、63 个 UI/桌面壳组件）  
> **前置基线**：v1.0（Phase A ～ Phase J，已交付 52 个 UI/桌面壳组件、66 个公开导出项与 34 项全量回归测试）  
> **核心工程红线**：继续严格遵守全仓 `#![forbid(unsafe_code)]`、零 `unwrap()`/`expect()`、`#[pyclass(unsendable)]` 主线程单一定律、GIL 等待期释放与 100% `.pyi` `mypy --strict` 类型覆盖。

---

## 0. 关于「可折叠侧边栏」与「抽屉」的现状评估与设计定位

针对当前 `v1.0` 组件库对现代中后台/桌面工作台高频布局模式的覆盖情况：

1. **可折叠侧边栏（`Sidebar`）**：
   - **当前状态**：`v1.0` 虽可通过 `Flex.row` + 手动改 `.width(...)` 模拟左栏，但缺少开箱即用的**展开态（`220px` 图标+文字+徽章）↔ 紧凑图标轨态（`56px` Icon Rail + 悬停 Tooltip）一键切换**、分组标题自动收敛、激活指示条以及底部固定工具槽位（如设置/账户区）。
   - **v1.1 方案**：在 **Phase K** 原生提供声明式与配置式双模 **`Sidebar`** 组件，内置折叠按钮、激活态竖条、未读徽章与可选平滑宽度过渡。
2. **抽屉面板（`Drawer` / Shadcn `Sheet`）**：
   - **当前状态**：`v1.0` 已具备居中模态窗 `Modal` 与控件锚定小气泡 `Popover`，但尚未提供**贴附窗口左/右/上/下边缘全高（或定高）滑出的抽屉浮层**。
   - **v1.1 方案**：在 **Phase K** 升级 [`src/widgets/overlay.rs`](../src/widgets/overlay.rs) 为**分层浮层栈（Layered Overlay Stack）**，原生实现四向 **`Drawer`** 容器，并从架构上解决「在 `Drawer` 内部打开 `Select` / `DatePicker` 下拉浮层不误关抽屉」的关键交互问题。

---

## 1. 总体迭代路线与阶段依赖关系

`v1.1+` 规划划分为 **5 个内聚阶段（Phase K ～ Phase O）**，预计新增 **12 个公开组件/系统能力类**：

```text
Phase K：现代应用工作台导航壳（Sidebar 可折叠侧边栏 + Drawer 四向滑出抽屉 + 双层浮层栈）
   │
   ▼
Phase L：导航辅助、复合输入与加载态组件包（Breadcrumb · Pagination · TagInput · Spinner · Skeleton）
   │
   ▼
Phase M：十万行级虚拟滚动与原地单元格编辑表格（DataGrid）
   │
   ▼
Phase N：语法高亮代码视图与轻量富文本排版（CodeBlock · MarkdownView）
   │
   ▼
Phase O：桌面系统级深度集成（GlobalHotkey 全局热键唤醒 + 原生系统通知联动）
```

---

## 2. Phase K：现代应用工作台壳 —— `Sidebar` 与 `Drawer`

### 2.1 可折叠侧边导航栏 `Sidebar`（`src/widgets/sidebar.rs`）

#### 目标 Python API
```python
with Flex.row(gap=0):
    sidebar = (
        Sidebar(width=220, collapsed_width=56, collapsed=False, collapsible=True)
        .section("监控中心")
        .item("overview", "集群总览", icon="activity", badge="Live")
        .item("nodes", "节点拓扑", icon="server", badge="1,284")
        .section("系统治理")
        .item("alerts", "告警策略", icon="bell", badge="3")
        .footer_item("settings", "系统偏好", icon="settings")
        .value("overview")
        .on_change(lambda ev: switch_page(str(ev.value)))
        .on_toggle(lambda ev: print("Collapsed:", ev.checked))
    )

    with Flex.column(padding=Spacing.LG, gap=Spacing.MD).flex(1):
        ...
```

#### 核心渲染与防坑细节
1. **展开态 vs 折叠轨态（Icon Rail）几何切换**：
   - **展开态（`width = 220`）**：每项高度 `36px`，渲染左侧 `3px` 激活指示竖条（仅选中项）、`18px` 矢量图标、导航标题文本及右侧胶囊 `badge`；分组标题（`section`）以 `11px` `muted_foreground` 渲染。
   - **折叠态（`collapsed_width = 56`）**：隐藏文本与徽章文字（若有未读徽章则在图标右上角绘制 `6px` 语义圆点提示！），分组标题自动退化为 `1px` 细水平分割线；鼠标悬停在折叠态图标项上时，自动同步更新底层 `Tooltip` 显示完整项名称。
2. **动态触发布局重算与平滑过渡**：
   - 点击顶部/底部的折叠按钮（`chevron-left` / `chevron-right`）或调用 `sidebar.toggle()` / `sidebar.set_collapsed(bool)` 时：
     - 默认立即更新 `LayoutConstraints.explicit_width` 并调用所属窗口 `WindowNode::relayout`，右侧 `.flex(1)` 主工作区（含图表、`Table`、`Scroll`）零延迟自适应铺满剩余宽度；
     - 可选开启 `.animate(True)`：通过 `16ms` 帧定时器做 `140ms` Cubic-Out 宽度插值，动画结束帧强制对齐精确目标整数像素，且窗口隐藏或关闭时立即终止定时器。

### 2.2 四向抽屉容器 `Drawer`（`src/widgets/drawer.rs` + 升级 [`src/widgets/overlay.rs`](../src/widgets/overlay.rs)）

#### 目标 Python API
```python
with Drawer(
    title="节点详情与热更新配置",
    subtitle="node-east-04 · 10.24.8.19",
    side="right",      # "right" | "left" | "top" | "bottom"
    size=380,          # 左右方向代表宽度，上下方向代表高度
    padding=20,
    gap=12,
) as detail_drawer:
    Input(placeholder="实例别名")
    Select(["生产流量", "灰度引流", "维护摘流"], value="生产流量")
    Spacer()
    with Flex.row(gap=8, justify="end"):
        SecondaryButton("取消").on_click(lambda _: detail_drawer.close())
        PrimaryButton("保存配置").on_click(lambda _: save_and_close())

# 任意按钮或表格行点击时唤起：
detail_drawer.open()
```

#### 核心底层机制与防 Bug 铁律（重点！）
1. **`WindowOverlayHost` 双层浮层栈升级（杜绝浮层互顶 Bug）**：
   - **问题预判**：目前 [`src/widgets/overlay.rs`](../src/widgets/overlay.rs) 采用单一 `active: Option<ActiveOverlay>` 槽位。如果 `Drawer` 直接复用该单一槽位，一旦用户在打开的 `Drawer` 内部点击 `Select`、`DatePicker`、`ColorPicker` 或右键 `ContextMenu`，新弹出的菜单浮层就会把宿主 `Drawer` 顶掉关闭！
   - **架构解法**：将 `WindowOverlayHost` 明确划分为两层独立 Z-Order 槽位：
     - **Layer 1（面板抽屉层 `sheet_layer`）**：承载 `Drawer`（全窗暗化背景遮罩 + 贴边抽屉容器）；
     - **Layer 2（瞬态弹出层 `popup_layer`）**：承载 `Select` / `ContextMenu` / `Popover` / `DatePicker` / `ColorPicker`（始终位于 `Drawer` 之上！）。
   - **事件路由优先级**：
     - 当 `popup_layer` 打开时，点击外部或按 `Escape` **仅关闭顶层 `popup_layer`**，保持下层 `Drawer` 完好打开；
     - 仅当 `popup_layer` 为空时，点击 `Drawer` 外部遮罩区（同样保持 `swallow_until_release` 吸收配对 `FL_RELEASE` 防点击穿透！）或按 `Escape` 才关闭 `Drawer` 并触发 `on_close`。
2. **无边框 `TitleBar` 避让与窗口缩放跟随**：
   - 若所属 `Window` 为无边框窗口（`frameless=True`），`Drawer` 默认从标题栏下沿 `y = titlebar_bottom` 铺满至窗口底边 `win_h - 1`，保留顶部无边框标题栏的窗口拖拽与最小化/关闭控制能力（也可通过 `cover_titlebar=True` 覆盖全窗）；
   - 窗口拉伸（`WM_SIZE`）时，`WindowOverlayHost::sync_window_size` 实时重算打开态 `Drawer` 的贴边坐标与内部子控件布局（含 `.flex(1)` 与 `Spacer()` 推底按钮栏！）。
3. **FLTK 2D 暗化遮罩绘制边界说明**：
   - 鉴于 FLTK 2D 驱动无 GPU Alpha 图层混合器，遮罩背景不伪造半透明模糊，而是在 `Drawer` 抽屉外侧绘制简洁的 `1px` `palette.border` 分隔阴影线（可选 `backdrop="dim" | "none"`，其中 `"dim"` 对捕获的静态底图执行 `55%` 暗化采样缓存后贴图，仅在 `open()` 与窗口 `resize` 时重采样一次，拖拽内部滑块或输入时零额外开销！）。

---

## 3. Phase L：导航辅助、复合输入与加载反馈组件包

### 3.1 `Breadcrumb` 面包屑导航（`src/widgets/navigation.rs`）
- **API**：`Breadcrumb(["工作台", "华东集群", "实例详情"]).on_click(lambda ev: ...)`（支持 `.set_items(list[str])`）。
- **细节**：前序层级使用 `muted_foreground` 并在鼠标悬停时切为 `foreground` + 手型光标，点击派发 `ev.index` 与 `ev.value`；末级当前页使用粗体 `foreground`；分隔符统一绘制 `12px` `chevron-right` 矢量图标；超宽时首尾保留、中间层级自动折叠为 `...`。

### 3.2 `Pagination` 智能分页器（`src/widgets/navigation.rs`）
- **API**：`Pagination(total=1280, page_size=20, page=1).on_change(lambda ev: ...)`（`ev.index` 返回 1-based 页码，支持 `.set_total(n)` / `.set_page(p)`）。
- **防溢出省略算法**：无论总页数是 5 页还是 5,000 页，固定最多渲染 **7 个页码槽位**（如 `[<] [1] [...] [49] [50] [51] [...] [500] [>]`），严防大页数撑爆父容器宽度；第 1 页自动禁用上一页，末页自动禁用下一页，支持键盘左右方向键翻页。

### 3.3 `TagInput` 多标签胶囊输入框（`src/widgets/tag_input.rs`）
- **API**：`TagInput(tags=["rust", "gui"], placeholder="输入标签按回车添加...", max_tags=12).on_change(lambda ev: ...)`（`ev.value` 为 `list[str]`）。
- **交互细节**：支持流式多行自动折行（或单行横向滚动）渲染圆角 `secondary` 标签胶囊 + 右侧 `×` 删除热区；内嵌无边框文本输入区，按 `Enter` 或英文逗号 `,` 自动去重追加标签，当前输入为空时按 `Backspace` 移除最后一个标签。

### 3.4 `Spinner` 旋转加载器与 `Skeleton` 骨架屏（`src/widgets/loading.rs`）
- **`Spinner(size=20, label: str | None = None, color="primary")`**：基于 `fltk::draw::draw_arc` 绘制 `270°` 缺口圆弧，通过 `50ms` 步进旋转角度。
- **`Skeleton(width=..., height=20, radius=6, animated=True)`**：在 `palette.muted` 与 `palette.secondary` 之间做柔和明暗插值脉冲。
- **后台零耗电防坑铁律**：动画定时器每次触发时严格检查 `widget.visible_r() && window.shown() && !lifecycle.is_closed()`——**一旦页面切换了 `Tab`、收起了 `Drawer`、或者用户将主窗口关闭隐藏到了 `SystemTray`，动画定时器立即自动挂起停止，窗口重新显示（`FL_SHOW`）时再自动恢复**，确保后台驻留期 CPU 占用严格维持 `0%`！

---

## 4. Phase M：十万行级虚拟化可编辑数据表格 `DataGrid`

### 4.1 定位与现有 `Table` 的分工
- 现有 `Table` 保持简洁轻量的二维字符串列表展示与排序接口，适合百行至数千行常规列表；
- 新增 **`DataGrid`**（`src/widgets/datagrid.rs`）面向日志检索、数据库客户端、配置矩阵等重度桌面业务场景，提供**列式紧凑存储 / 大数据量秒开**与**双击单元格原地编辑**。

### 4.2 目标 Python API
```python
grid = (
    DataGrid(
        headers=["键名 (Key)", "当前值 (Value)", "环境", "启用"],
        rows=[
            ["max_connections", "512", "prod", "true"],
            ["request_timeout_ms", "3000", "prod", "true"],
        ],
        editable_columns=[1, 2],  # 指定允许双击编辑的列索引
        sortable=True,
    )
    .column_editors({2: ["dev", "staging", "prod"]})  # 第 2 列双击直接弹出下拉选择，第 1 列原地文本输入！
    .on_cell_edit(lambda ev: print(ev.index, ev.value))
)
```

### 4.3 核心防 Bug 机制
1. **单实例浮动编辑器复用（Single Floating Input）**：
   - 整个 `DataGrid` 内部仅维护 **1 个**按需显隐的 `fltk::input::Input`，绝不按行数乘列数创建成千上万个原生子控件！
   - 双击可编辑文本列时，计算单元格精确屏幕内矩形（扣除表头与滚动偏移），移动并显示该输入框；若该列配置了枚举选项 `column_editors`，直接在该单元格矩形处唤起 `WindowOverlayHost` 下拉菜单选择！
2. **滚动/排序/换页防错位自动提交**：
   - 一旦监听到鼠标滚轮、滚动条拖动、表头点击排序、窗口缩放或按 `Enter` / 外部点击，立即先执行 `commit_active_edit()` 提交（或按 `Escape` 取消）并隐藏浮动输入框，**彻底杜绝滚动表格时输入框悬停在半空错位覆盖其他行的经典 GUI Bug**！

---

## 5. Phase N：语法着色代码视图 `CodeBlock` 与轻量 `MarkdownView`

### 5.1 `CodeBlock` 只读/可复制语法着色代码与日志框（`src/widgets/codeblock.rs`）
- **底层实现**：基于已核实存在的 `fltk::text::TextDisplay` + 双缓冲区（文本 `TextBuffer` + 样式字符 `TextBuffer`）配合 `set_highlight_data(style_buf, Vec<StyleTableEntry>)` 实现，**无需引入任何外部 C 语法树依赖**。
- **内置轻量词法规则（Rust 原生有限状态机扫描，微秒级耗时）**：
  - `language: Literal["python", "json", "toml", "sql", "bash", "log", "text"] = "text"`
  - 自动区分注释（`muted_foreground`）、字符串（`success`）、关键字（`primary` 粗体）、数字/布尔常量（`warning`）、以及 `log` 模式下的 `ERROR`/`FATAL`（`danger`）、`WARN`（`warning`）、`INFO`（`primary`）时间戳高亮！
- **交互增强**：默认使用系统等宽字体（`Cascadia Mono` / `Menlo` / `JetBrains Mono`），可选左侧行号槽 `line_numbers=True`、右上角悬浮一键复制胶囊按钮 `copyable=True`（直通剪贴板并反馈 `"Copied"` 状态），以及 `.append_line(line, auto_scroll=True)` 实时日志流追加接口；切换深浅主题时自动重建 `StyleTableEntry` 调色盘！

### 5.2 `MarkdownView` 轻量文档与 AI 消息流渲染器（`src/widgets/markdown.rs`）
- **定位**：在不引入百兆级浏览器 `WebView` 的前提下，采用纯 Rust 轻量块级解析器将常用 Markdown 结构化拆解为 `ModernFltk` 布局块流式渲染：
  - `# / ## / ###` 分级标题、段落自动随宽折行（含 `**粗体**` 与 `` `行内代码` `` 分段绘制）、无序/有序列表、左侧竖线引用块（Blockquote）、水平分割线、三引号围栏代码块（内嵌 `CodeBlock` 语法高亮！）。
- **典型场景**：AI 桌面助手回复卡片、应用内「关于 / 更新日志（Changelog）」抽屉、配置项说明文档。

---

## 6. Phase O：桌面系统深度集成 —— 全局热键 `GlobalHotkey`

### 6.1 技术选型与跨平台边界说明
- **选型**：引入与当前 `tray-icon = "=0.24.2"` 同属 Tauri 官方生态的 `global-hotkey` crate（Windows 基于 `RegisterHotKey`，macOS 基于 Carbon/CGEvent，Linux X11 基于 `XGrabKey`）。
- **诚实说明 Wayland 边界**：在 Linux Wayland 会话下，受限于合成器安全隔离协议（需 XDG GlobalShortcuts Portal 授权），传统全局抓键可能不可用；注册失败时明确返回 `ModernFltkError` 说明原因，绝不崩溃或假装注册成功。
- **目标 Python API**：
  ```python
  hotkey = GlobalHotkey("Ctrl+Alt+M", lambda _ev: window.toggle_visible())
  # 支持 hotkey.unregister()，且 app.quit() 时自动全量注销释放系统热键！
  ```
- **线程与生命周期安全**：后台钩子收到系统热键消息后，写入 `Mutex<VecDeque<u32>>` 队列并调用 `fltk::app::awake()`，统一在 `runtime::drain_posted_tasks` 主线程安全执行 Python 回调；`app.quit()` 自动注销所有已注册热键，防止二次重启时报热键占用错误。

---

## 7. 质量门禁与分阶段验收标准

每一个阶段（Phase K → Phase O）编码完成后，必须同时满足以下 5 项硬指标方可进入下一阶段：

1. **安全红线**：`#![forbid(unsafe_code)]` 全仓保持，零 `unwrap()` / `expect()`，所有异常参数均抛出明确的 `ModernFltk*Error` 子类。
2. **静态检查**：`cargo clippy --all-targets -- -D warnings` **0 警告**。
3. **类型完备**：同步更新 [`python/modernfltk/__init__.py`](../python/modernfltk/__init__.py) 与 [`python/modernfltk/__init__.pyi`](../python/modernfltk/__init__.pyi)，`mypy --strict examples tests` **0 错误**。
4. **端到端交互与像素测试**：新增专项测试文件（如 `tests/test_workbench.py`、`tests/test_datagrid_code.py`），利用 `window.simulate_*` 与 `capture_rgb()` 覆盖折叠重排、双层浮层互斥与共存、表格滚动自动收起编辑框、隐藏到托盘自动停表等全部边界。
5. **文档与示例同步**：同步更新 [`docs/components.md`](./components.md) 并提供一个综合管理工作台示例（展示 `TitleBar` + 可折叠 `Sidebar` + `DataGrid` + 点击行滑出右侧 `Drawer` + `CodeBlock` 日志抽屉的完整现代桌面应用形态）。
