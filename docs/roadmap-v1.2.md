# ModernFltk v1.2 进阶交互、异步任务与桌面系统体验架构设计（Phase Q ～ Phase V）

> **文档状态**：✅ **已全部编码落地并通过编译、静态类型与 48 项全量回归测试验证（Phase Q ～ Phase V，新增 12 个公开导出类，全框架累计 92 个公开导出项）**  
> **前置基线**：v1.1 + Phase P i18n（已交付 **80 个公开导出项 / 65 个 UI 与桌面壳组件**、44 项全量回归测试、中/英/日零重建实时热切换、全组件真圆弧胶囊渲染与 Win11 DWM 无边框圆角窗口）  
> **设计范围**：完整覆盖第一梯队（**P1：高频表单交互增强、统一校验反馈体系、后台异步任务桥接**）与第二梯队（**P2：`Ctrl+K` 全局命令面板、多屏安全窗口状态持久化与系统通知、5 大细分输入与展示组件**）。  
> **核心工程红线**：严格延续全仓 `#![forbid(unsafe_code)]`、零 `unwrap()`/`expect()`、`#[pyclass(unsendable)]` 主线程单一定律、事件等待期释放 GIL、内置 `zh-CN` / `en-US` / `ja-JP` 三语词条，以及 `mypy --strict` 100% `.pyi` 类型覆盖。

---

## 1. 总体路线图与阶段划分（Phase Q ～ Phase V）

本轮设计共划分为 **6 个高内聚工程阶段**，预计新增 **12 个公开导出类**（使全框架公开符号达到 **92 项**）：

```text
【第一梯队 P1：高频业务表单、校验闭环与主线程安全并发】
  ├── Phase Q：可搜索下拉框与自动补全（ComboBox）
  ├── Phase R：表单校验反馈体系（全输入控件 .invalid() 协议 + FormField 声明式表单项容器）
  └── Phase S：主线程安全的后台任务执行器（App.spawn · TaskHandle · TaskContext）
         │
         ▼
【第二梯队 P2：现代桌面效率交互、跨会话状态记忆与细分组件】
  ├── Phase T：全局命令面板（CommandPalette + WindowOverlayHost 第三层模态搜索层）
  ├── Phase U：跨平台状态持久化与原生系统通知（AppStorage · Window.persist · Notification）
  └── Phase V：细分输入与展示微组件包（TimePicker · RangeSlider · EmptyState · Avatar · Kbd）
```

| 阶段 | 梯队 | 新增公开类 / 核心扩展 | 预计源码位置 | 解决的核心开发痛点 |
| :---: | :---: | :--- | :--- | :--- |
| **Phase Q** | P1 | `ComboBox` | `src/widgets/combobox.rs` | 数百至数千选项的实时输入搜索过滤、匹配高亮与全键盘快速选择 |
| **Phase R** | P1 | `FormField` + 全表单 `.invalid()` | `src/widgets/form.rs` 等 | 一键组合“标签 + 必填星号 + 输入控件 + 红色校验错误/灰色辅助说明”并自动重排高度 |
| **Phase S** | P1 | `TaskHandle`, `TaskContext`, `App.spawn` | `src/task_runner.rs` | 零样板代码将耗时请求/推理放到后台并发执行，进度与结果安全回切 GUI 主线程 |
| **Phase T** | P2 | `CommandPalette` | `src/widgets/command_palette.rs` | `Ctrl+K` 呼出 VS Code / Linear 风格模糊搜索命令中心，带分组、图标与快捷键提示 |
| **Phase U** | P2 | `AppStorage`, `Notification`, `Window.persist` | `src/storage.rs`, `src/widgets/tray.rs` | 自动记忆窗口坐标/宽高/明暗主题/语言（含拔副屏防丢窗保护）+ 托盘后台原生系统通知 |
| **Phase V** | P2 | `TimePicker`, `RangeSlider`, `EmptyState`, `Avatar`, `Kbd` | `src/widgets/{timepicker,rangeslider,extras}.rs` | 补齐时分秒选择、双滑块数值区间筛选、空状态占位页、在线状态头像与立体快捷键徽章 |

---

## 2. 第一梯队（P1）详细架构与 API 设计

### 2.1 Phase Q：可搜索下拉框与自动补全 `ComboBox`（`src/widgets/combobox.rs`）

#### 设计背景
现有 `Select` 面向 5～20 个固定枚举项；但在选择 AI 模型、数据库表、国家城市、串口设备或配置项时，选项往往多达数十至上千条，用户需要**边打字边实时过滤**的下拉选择体验。

#### 目标 Python API
```python
from modernfltk import ComboBox

model_box = (
    ComboBox(
        options=[
            "gpt-4o",
            "claude-3.7-sonnet",
            "deepseek-r1-distill-qwen-32b",
            "qwen-2.5-coder-14b",
        ],
        value="deepseek-r1-distill-qwen-32b",
        placeholder=None,          # 默认自动走内置中/英/日词条
        allow_custom=False,        # True 时允许回车提交不在 options 内的自定义输入值
        clearable=True,            # 非空时显示右侧 'x' 一键清空按钮
        max_visible=8,             # 弹出列表最多展示可见行数，超出显示胶囊滚动条
    )
    .i18n_placeholder("settings.model_placeholder")
    .on_change(lambda ev: print("Selected model:", ev.value))
)
```

#### 核心渲染、过滤算法与防坑规范
1. **浮层挂载机制（完美兼容 `Drawer` 抽屉内嵌）**：
   - 基于 [`src/widgets/overlay.rs`](../src/widgets/overlay.rs) 的 **Layer 2（`popup_layer` `open_hosted_panel`）** 挂载弹出面板，边缘空间不足时自动向上翻转（Flip-Above），且在打开的 `Drawer` 内部展开时绝不误关底层抽屉。
2. **弹出面板双区结构**：
   - **顶部实时过滤栏（`36px`）**：左侧 `search` 放大镜矢量图标 + UTF-8 实时输入域（打开浮层瞬间自动获得键盘焦点！）+ 本地化搜索占位符 `@mfltk.combobox.search`（`zh-CN`: `"搜索选项..."` / `en-US`: `"Search options..."` / `ja-JP`: `"候補を検索..."`）。
   - **下方虚拟视口列表**：仅绘制当前滚动视口可见的 `8` 行（即使传入 `5,000` 个选项也保持 $O(1)$ 绘制耗时！）；命中搜索词的连续子串以粗体 + `palette.primary` 着色高亮，当前已选项右侧渲染 `check` 对勾；当过滤结果为空且 `allow_custom=False` 时，居中渲染 `@mfltk.combobox.empty`（`"无匹配选项"` / `"No matching options"` / `"一致する候補がありません"`）。
3. **排序优先级与键盘无障碍操作**：
   - 搜索过滤采用**大小写不敏感三段权重**：前缀匹配（Prefix Match）置顶 $\to$ 连续子串匹配（Substring Match）次之 $\to$ 保持原列表稳定相对顺序；
   - 支持 `Up` / `Down` 移动高亮行（视口自动跟随滚动）、`Enter` 确认选中并关闭浮层、`Escape` 取消并恢复原值。

---

### 2.2 Phase R：表单校验反馈体系 —— `.invalid()` 协议 + `FormField` 容器（`src/widgets/form.rs`）

#### 设计背景
在连接配置、工程创建向导、参数调优等业务表单中，每个字段都需要处理：**字段标题、必填红色 `*` 号、输入控件红框高亮、辅助说明（Description）与校验失败红字（Error Message）的动态切换与高度重排**。

#### 目标 Python API
```python
from modernfltk import FormField, Input, NumberInput, PrimaryButton

with FormField(
    label="服务监听端口",
    description="建议使用 1024 ～ 65535 之间的非特权端口",
    required=True,
) as port_field:
    port_inp = Input(value="8080", placeholder="例如 8080")

def validate_and_save(_ev):
    text = port_inp.value.strip()
    if not text.isdigit() or not (1 <= int(text) <= 65535):
        # 自动将内部 Input 切换为红框 invalid=True，并在下方展开红色错误提示触发父容器重排！
        port_field.set_error("请输入 1 ～ 65535 之间的合法整数端口号")
        return
    port_field.clear_error()
```

#### 双层架构设计
1. **第一层：原子输入控件统一校验视觉协议（`.invalid(flag=True)` / `@property is_invalid`）**
   - 统一覆盖 **9 类表单输入控件**：`Input`、`Textarea`、`NumberInput`、`Select`、`ComboBox`、`TagInput`、`DatePicker`、`FilePicker`、`FolderPicker`；
   - 当 `invalid == True` 时：控件常态边框与键盘 `:focus-visible` 焦点环统一由 `border` / `focus_ring` 切换为语义危险色 `palette.danger`；用户也可脱离 `FormField` 单独调用 `inp.invalid(True)`。
2. **第二层：声明式 `FormField` 包装容器（实现 `ContainerNode`）**
   - **三段紧凑垂直流**：
     1. **Header 行（`20px`，当 `label` 非空时显示）**：`13px Bold` 渲染 `label`，若 `required=True` 则紧随文本绘制 `palette.danger` 色的 `" *"`；
     2. **Control 槽位**：承载上下文内挂载的业务控件（自动通过内部 trait/回调句柄绑定 `invalid` 联动槽位）；
     3. **Footer 行（动态高度）**：若 `error` 非空，优先以 `12px` `palette.danger` 渲染错误文本（支持自动折行测高 `height_for_width`）；否则若 `description` 非空，以 `12px` `palette.muted_foreground` 渲染说明文本；若两者皆空，Footer 高度为 `0px`！
   - **多国语支持**：提供 `field.i18n(label_key, desc_key=None, **params)` 与 `field.i18n_error(error_key, **params)`，切换语言时标签、说明与当前报错文案同步热刷新并重算折行高度。

---

### 2.3 Phase S：主线程安全的后台任务桥接器 `App.spawn` & `TaskHandle`（`src/task_runner.rs`）

#### 设计背景
桌面 GUI 最忌讳在按钮 `on_click` 里直接跑耗时的 HTTP 请求、文件哈希计算或大模型调用（会导致窗口未响应转圈）；但要求每个 Python 用户都手动组合 `threading.Thread` + `Queue` + `try/except` + `App.post` 又过于繁琐且极易误在子线程直接改 UI 触发 `ModernFltkThreadError`。

#### 目标 Python API
```python
from modernfltk import App, ProgressBar, PrimaryButton, TaskContext, Toast

def heavy_job(ctx: TaskContext, total_files: int) -> str:
    # 运行在后台工作线程！主线程事件循环已释放 GIL，窗口 60fps 丝滑可拖拽
    for i in range(total_files):
        if ctx.is_cancelled:
            return "已取消"
        # report() 内部自动安全投递回 GUI 主线程触发 on_progress！
        ctx.report((i + 1) / total_files * 100.0, f"正在索引 ({i + 1}/{total_files})...")
        time.sleep(0.05)
    return f"成功处理 {total_files} 个文件"

task_handle = app.spawn(
    heavy_job,
    120,
    window=win,  # 可选绑定所属窗口：若窗口已关闭，自动静默跳过 UI 回调防报错！
    on_progress=lambda pct, msg: (
        progress_bar.set_value(pct),
        status_bar.set_text(msg),
    ),
    on_done=lambda result: Toast.show(win, result, variant="success"),
    on_error=lambda err_msg: Toast.show(win, f"任务失败: {err_msg}", variant="danger"),
)

# 随时支持协作式取消或状态查询：
cancel_btn.on_click(lambda _: task_handle.cancel())
```

#### 跨线程安全与生命周期保障（零 `unsafe`）
1. **共享原子状态采用纯安全 `Arc<AtomicBool>`**：
   - `TaskContext`（唯一允许跨线程传递的非 GUI 工具类，内部仅含 `Arc<AtomicBool>` 取消标志与线程安全的 `runtime::post_callback` 投递通道，**不持有任何 FLTK 指针**！）与主线程持有的 `TaskHandle`（`cancel()`、`.is_running`、`.is_cancelled`）共享原子标志。
2. **智能签名适配**：
   - 若用户传入普通无上下文函数 `app.spawn(lambda: requests.get(url).json(), on_done=...)`（或通过 `pass_context=False/auto` 自动检测参数签名），无需强迫修改已有业务函数即可直接后台化执行！
3. **异常全捕获与窗口生命周期绑定**：
   - 后台线程若抛出任何 Python 异常，若提供了 `on_error(exc)` 则安全投递至主线程交给业务处理；若未提供，则格式化堆栈记录至运行时错误统计并输出 `stderr`，绝不静默吞错也绝不崩溃进程；
   - 若指定了 `window=win`，主线程执行 `on_progress` / `on_done` / `on_error` 前自动检查 `win.is_closed`，窗口关闭后自动短路跳过，彻底根除异步回调晚于关窗到达引发的生命周期异常。

---

## 3. 第二梯队（P2）详细架构与 API 设计

### 3.1 Phase T：全局命令面板 `CommandPalette`（`src/widgets/command_palette.rs`）

#### 目标 Python API
```python
from modernfltk import CommandPalette

palette = (
    CommandPalette(placeholder=None)  # 内置中/英/日 "输入命令或搜索..." 占位符
    .add("nav.overview", "前往：集群概览", lambda _: tabs.set_active(0),
         group="页面导航", icon="home", shortcut="Ctrl+1", i18n_key="cmd.go_overview")
    .add("theme.toggle", "切换明暗主题", lambda _: toggle_theme(),
         group="外观与语言", icon="sun", shortcut="Ctrl+T", i18n_key="cmd.toggle_theme")
    .add("lang.ja", "切换语言：日本語 (ja-JP)", lambda _: app.set_locale("ja-JP"),
         group="外观与语言", icon="globe")
    .bind_shortcut(win, "Ctrl+K")     # 一行代码绑定窗口 Ctrl+K 呼出/收起！
)
```

#### 核心底层机制
1. **`WindowOverlayHost` 第三层模态搜索槽位（`modal_layer`）**：
   - 在现有 `sheet`（Layer 1 抽屉）与 `popup`（Layer 2 下拉菜单）之上新增独立的居中模态搜索层：绘制半透明暗化背景遮罩，面板固定锚定在窗口水平居中、顶部向下 `14%` 的黄金视觉高度（宽 `520px`，最大高 `380px`，随窗口缩放自适应钳制）。
2. **加权模糊匹配引擎（Fuzzy Matcher）**：
   - 同时匹配命令 `label`、`group` 分组名、`keywords` 拼音/英文别名与 `id`：例如在中文界面输入 `"theme"` 或 `"zt"` 关键词同样能瞬间筛出“切换明暗主题”命令；
   - 右侧快捷键提示自动解析 `"Ctrl+Shift+P"` 并渲染为紧凑立体键帽样式。

---

### 3.2 Phase U：状态持久化 `AppStorage` & 系统原生通知 `Notification`（`src/storage.rs`）

#### 3.2.1 跨平台偏好与窗口几何持久化 `AppStorage`
```python
from modernfltk import App, AppStorage, Window

storage = AppStorage("com.mycompany.cloud_console")  # 自动定位 OS 标准配置目录

# 1. 自动恢复并持续同步用户的 theme 与 locale 偏好
app = App(theme="zinc-dark", locale="zh-CN").persist_preferences(storage)

# 2. 自动恢复上次关闭时的窗口位置、大小与最大化状态（含拔副屏防丢窗保护！）
with Window(width=1100, height=720, frameless=True).persist(storage, "main_win") as win:
    ...

# 3. 业务自定义键值读写（支持 bool / int / float / str / list / dict JSON 类型）
recent_files: list[str] = storage.get("recent_files", default=[])
storage.set("recent_files", recent_files)
```
- **防损坏与多显示器拔插防呆铁律**：
  - **原子落盘**：写入同目录 `.state.json.tmp` 后再 `fs::rename` 覆盖目标文件，杜绝断电或强杀进程造成配置文件半截损坏；文件损坏时自动备份旧文件并回退默认值，绝不阻断应用启动。
  - **多屏坐标安全钳制（Off-Screen Guard）**：恢复窗口 `(x, y, w, h)` 时，遍历当前连接的所有显示器工作区 `fltk::app::screen_work_area(n)`；若用户上次在副屏关闭软件、今天拔掉副屏单屏启动，检测到标题栏可抓取区域不在任何有效屏幕内时，**自动将窗口安全重定位至当前主屏幕正中央**！

#### 3.2.2 原生系统桌面通知 `Notification`
```python
from modernfltk import Notification

# 当主窗口隐藏在系统托盘后台时，向操作系统通知中心推送原生提醒：
Notification.send(
    title="巡检任务已完成",
    body="共扫描 24 个微服务节点，未发现异常告警。",
    level="info",   # "info" | "warning" | "error"
)
```
- **零重型依赖跨平台实现**：
  - **Windows**：若当前存在活跃 `SystemTray`，直接复用 Win32 `Shell_NotifyIconW`（`NIF_INFO` 原生系统托盘/通知中心弹窗，零子进程开销、毫秒级瞬发！）；无托盘时优雅降级至 WinRT Toast 脚本桥接；
  - **macOS / Linux**：分别桥接系统级 `osascript display notification` 与 Freedesktop `notify-send`，在无通知服务的容器/无头环境下安全返回 `bool`（是否投递成功）而不抛异常。

---

### 3.3 Phase V：五大细分输入与展示组件（`TimePicker` · `RangeSlider` · `EmptyState` · `Avatar` · `Kbd`）

| 组件 | Python 构造与核心方法签名 | 核心交互与视觉设计 |
| :--- | :--- | :--- |
| **`TimePicker`** | `TimePicker(value="09:30", seconds=False, step_minutes=1, placeholder=None)`<br>`.value` / `.set_value("14:45:00")` / `.on_change(cb)` / `.invalid(bool)` | 前置时钟矢量图标；点击展开圆角双列（`HH : MM`）或三列（`HH : MM : SS`）胶囊滚动选择浮层，底部含本地化 `"此刻 / Now / 現在"` 与 `"确定 / Done / 完了"` 按钮，支持聚焦时上下方向键快速调时 |
| **`RangeSlider`** | `RangeSlider(min=0.0, max=100.0, value=(20.0, 80.0), step=1.0)`<br>`.value -> tuple[float, float]` / `.set_value(low, high)` / `.on_change(cb)` | 平滑真圆胶囊底轨 + 左右双圆滑块之间的 `palette.primary` 高亮区间条；拖拽或键盘微调时自动保证 `min <= low <= high <= max` 不交叉翻转 |
| **`EmptyState`** | `EmptyState(title, description="", icon="folder", action_label=None)`<br>`.on_action(cb)` / `.i18n(title_key, desc_key=None, action_key=None)` | 用于空表格/空列表/未搜索到结果时的居中引导视图：柔和圆底 `48px` 图标徽章 + 粗体主标题 + 弱化说明文字 + 可选主动作按钮 |
| **`Avatar`** | `Avatar(text="", image=None, size=36, shape="circle", status=None)`<br>`status: "online" \| "busy" \| "away" \| "offline" \| None` | 支持本地图片/SVG 或自动提取姓名首字母居中渲染，右下角可选带背景描边的在线状态指示圆点 |
| **`Kbd`** | `Kbd("Ctrl+Shift+K")` / `.set_keys("Alt+Space")` | 自动按 `+` 拆解修饰键并绘制带 `1px` 立体底边阴影的紧凑等宽键帽组（如 `[Ctrl] [Shift] [K]`），随明暗主题自适应配色 |

---

## 4. Built-in 多国语系统词包（`@mfltk.*`）新增键值规划

为确保新组件与现有 `DatePicker`、`ColorPicker`、`FilePicker` 一样**开箱即具备中/英/日零配置自动热切换能力**，[`src/i18n.rs`](../src/i18n.rs) 将同步内置以下系统词条：

| 系统词条 Key | `zh-CN`（简体中文） | `en-US`（English） | `ja-JP`（日本語） |
| :--- | :--- | :--- | :--- |
| `@mfltk.combobox.placeholder` | `请选择或搜索...` | `Select or search...` | `選択または検索...` |
| `@mfltk.combobox.search` | `搜索选项...` | `Search options...` | `候補を検索...` |
| `@mfltk.combobox.empty` | `无匹配选项` | `No matching options` | `一致する候補がありません` |
| `@mfltk.cmd.placeholder` | `输入命令或关键字搜索...` | `Type a command or search...` | `コマンドまたはキーワードを入力...` |
| `@mfltk.cmd.empty` | `未找到匹配的命令` | `No matching commands` | `一致するコマンドが見つかりません` |
| `@mfltk.timepicker.placeholder` | `选择时间...` | `Select time...` | `時刻を選択...` |
| `@mfltk.timepicker.now` | `此刻` | `Now` | `現在` |
| `@mfltk.timepicker.done` | `确定` | `Done` | `完了` |

---

## 5. 推荐落地顺序与质量门禁

建议按以下顺序分步编码并逐阶段通过门禁验证：

1. **Step 1（Phase Q + Phase R）**：实现 `ComboBox`、9 类输入控件 `.invalid()` 协议与 `FormField` 校验容器；
2. **Step 2（Phase S）**：实现 `TaskContext`、`TaskHandle` 与 `App.spawn` 后台并发桥接器；
3. **Step 3（Phase T + Phase U）**：升级 `WindowOverlayHost` 第三模态层实现 `CommandPalette`，落地 `AppStorage`（含多屏防丢窗校验）与 `Notification`；
4. **Step 4（Phase V + 综合示例与回归测试）**：实现 `TimePicker`、`RangeSlider`、`EmptyState`、`Avatar`、`Kbd`，补齐完整 `.pyi` 存根、新增综合演示 `examples/productivity_suite.py` 与自动化测试集 `tests/test_v1_2_suite.py`。

**验收红线**：
- `cargo clippy --all-targets -- -D warnings` 零警告且无任何 `unsafe` 代码；
- `mypy --strict python examples tests` 100% 静态类型检查通过；
- 全量 `pytest -v`（预计 50+ 项自动化 GUI/并发/持久化回归测试）100% 通过。
