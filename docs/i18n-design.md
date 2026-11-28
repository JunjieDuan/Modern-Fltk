# ModernFltk 多国语国际化与运行期零重建热切换架构设计（Phase P — i18n Hot-Swap）

> **文档状态**：✅ 已落地实现并通过编译、类型与视觉回归验证（Phase P）  
> **核心目标**：原生支持多国语桌面应用开发，内置 **`zh-CN`（简体中文）**、**`en-US`（English）**、**`ja-JP`（日本語）** 三套完整语言包并支持无限扩展任意左到右（LTR）自定义语种；实现**运行期零窗口重建、零状态丢失、零闪烁的毫秒级热切换（Live Hot-Swap）**。  
> **安全与工程约束**：延续全仓 `#![forbid(unsafe_code)]`、零 `unwrap()`/`expect()`、`#[pyclass(unsendable)]` 主线程规则与 100% `.pyi` `mypy --strict` 类型安全。

---

## 1. 痛点分析与设计原则

在传统桌面 GUI 框架（如 Tkinter 或 Qt `retranslateUi`）中，实现运行期语言热切换通常面临四大痛点：
1. **样板代码繁重**：开发者必须手动保存几十个按钮/标签变量，手写几百行 `setText(tr(...))` 刷新函数；
2. **切换后文案截断（Truncation）**：中文 `"保存"`（2 字）切为英文 `"Save Changes"`（12 字符）或日文 `"変更を保存"`（5 字）后，若不重算控件固有宽度（`intrinsic_width`）与多行折行高度（`height_for_width`），长文案会被直接截断；
3. **内置组件残留硬编码英文**：业务界面切成了中文/日文，但点开 `DatePicker` 日历仍是 `"Mo Tu We..."`、点开 `ColorPicker` 仍是 `"System... / Done"`、点开 `CodeBlock` 仍是 `"Copy"`；
4. **中日汉字字形混排（Han Unification）与假名行高问题**：Unicode 中日共享汉字码位（如 `直`、`骨`、`設定`、`曜日`），切到 `ja-JP` 时若仍强制使用简中字体而非日文原生 UI 字体（如 Windows `Yu Gothic UI`、macOS `Hiragino Sans`），日文假名与汉字字形观感不够地道。

因此，`ModernFltk` 的 i18n 系统确立四大核心设计原则：
- **声明式一键绑定 + 命令式动态改字双轨并存**：既支持 `.i18n("btn.save")` 自动随全局语言热刷新，也补齐全部组件的 `.set_text(...)` / `.set_label(...)` 命令式接口；
- **换语种自动联动字体优先级 + 自动重测尺寸并触发 `relayout`**：切换语言不仅是换字符串，更自动同步中日英最佳系统字体并重排自适应宽高，彻底杜绝截断；
- **全组件（含系统托盘菜单！）100% 覆盖**：连 OS 右下角 `SystemTray` 原生菜单项也能原地无感热切换文字；
- **诚实声明平台边界**：完整覆盖中、英、日、韩、俄、法、德、西、葡、越等全部左到右（LTR）UTF-8 语种；明确标注底层 FLTK 2D 引擎不支持阿拉伯语/希伯来语等从右向左（RTL）界面自动镜像翻转。

---

## 2. 总体架构分层

```text
┌──────────────────────────────────────────────────────────────────────┐
│                        Python 业务层 API                             │
│  • App(theme="zinc-dark", locale="zh-CN") / app.set_locale("ja-JP")  │
│  • I18n.load({...}) / I18n.load_json(...) / I18n.t("key", count=5)   │
│  • 控件链式声明绑定：Button().i18n("btn.save") / Input().i18n_placeholder │
└──────────────────────────────────┬───────────────────────────────────┘
                                   │
                                   ▼
┌──────────────────────────────────────────────────────────────────────┐
│                   Rust 核心国际化引擎 (`src/i18n.rs`)                 │
│  • 语言规范化：'zh'/'zh_CN' -> 'zh-CN', 'ja'/'jp' -> 'ja-JP', 'en' -> 'en-US'│
│  • 内置三语系统词表（Calendar 月份/星期、ColorPicker、CodeBlock、Dialog）│
│  • 用户词表存储 + `{param}` 占位符安全插值 + 四级回退链（绝不抛渲染异常） │
└───────────────┬──────────────────────────────────┬───────────────────┘
                │                                  │
                ▼                                  ▼
┌───────────────────────────────┐  ┌───────────────────────────────────┐
│ 语种感知字体调度 (`typography.rs`)│  │ 窗口与托盘热刷新总线 (`runtime.rs`) │
│ • zh-CN: YaHei UI / PingFang  │  │ • 遍历 `locale_hooks` 更新绑定文案   │
│ • ja-JP: Yu Gothic / Hiragino │  │ • 重算 `intrinsic_width` / 折行高度 │
│ • en-US: Segoe UI / SF + CJK备选│  │ • 触发全窗口 `relayout` + `redraw` │
└───────────────────────────────┘  └───────────────────────────────────┘
```

---

## 3. 核心模块详细设计

### 3.1 `I18n` 多语言中心与回退链（新增 `src/i18n.rs` + 导出 `I18n` 类）

#### 目标 Python 使用体验
```python
from modernfltk import App, Window, TitleBar, Sidebar, Flex, Text, PrimaryButton, Select, I18n

# 1. 注册中/英/日三语词表（也支持 I18n.load_json_file(locale, path) 按文件加载）
I18n.load({
    "zh-CN": {
        "app.title": "多语言云工作台",
        "nav.dashboard": "实时看板",
        "nav.settings": "系统设置",
        "hero.greeting": "欢迎回来，{user}！当前在线节点 {count} 台。",
        "btn.apply": "应用配置",
        "input.search": "搜索配置键或标签...",
        "tray.show": "显示主窗口",
        "tray.quit": "退出程序",
    },
    "en-US": {
        "app.title": "Multilingual Cloud Workbench",
        "nav.dashboard": "Live Dashboard",
        "nav.settings": "Preferences",
        "hero.greeting": "Welcome back, {user}! {count} nodes online.",
        "btn.apply": "Apply Changes",
        "input.search": "Search config keys or tags...",
        "tray.show": "Show Window",
        "tray.quit": "Quit",
    },
    "ja-JP": {
        "app.title": "多言語クラウドワークベンチ",
        "nav.dashboard": "リアルタイム監視",
        "nav.settings": "システム設定",
        "hero.greeting": "お帰りなさい、{user} さん！稼働ノード {count} 台。",
        "btn.apply": "設定を適用",
        "input.search": "設定キーまたはタグを検索...",
        "tray.show": "ウィンドウを表示",
        "tray.quit": "終了",
    },
})

app = App(theme="zinc-dark", locale="zh-CN")

with Window(width=960, height=620, frameless=True).i18n_title("app.title") as win:
    with TitleBar(height=42):
        Text().weight("bold").i18n("app.title")
        # 下拉框一行代码实现中/英/日实时热切换！
        Select(["zh-CN", "en-US", "ja-JP"], value="zh-CN").width(110).on_change(
            lambda ev: app.set_locale(str(ev.value))
        )
    with Flex.row(gap=0).flex(1):
        Sidebar() \
            .item("dash", "", icon="activity").i18n_item("dash", "nav.dashboard") \
            .item("pref", "", icon="settings").i18n_item("pref", "nav.settings")
        with Flex.column(padding=20, gap=12).flex(1):
            greeting = Text().size(18).weight("bold").i18n(
                "hero.greeting", user="Alice", count=128
            )
            PrimaryButton(icon="check").i18n("btn.apply")
```

#### `I18n` 类公开 API 设计
- `I18n.set_locale(locale: str) -> None`（等价于 `app.set_locale(locale) -> App`）
- `I18n.locale() -> str`（等价于只读属性 `app.locale -> str`，默认 `"zh-CN"` 或可指定 `"en-US"` / `"ja-JP"`）
- `I18n.set_fallback_locale(locale: str) -> None`（默认 `"en-US"`）
- `I18n.available_locales() -> list[str]`（初始内置 `["en-US", "ja-JP", "zh-CN"]`，加载新语种后自动合并排序）
- `I18n.load(catalog: Mapping[str, Mapping[str, str]]) -> None`：增量合并多语种字典（不覆盖未提及的已有键，方便按业务模块拆分词表！）
- `I18n.load_locale(locale: str, entries: Mapping[str, str]) -> None`：增量合并单个语种词表
- `I18n.load_json(path: str, locale: str | None = None) -> None`：支持加载单语种扁平/嵌套 JSON（如 `ja-JP.json`，嵌套键 `{"nav": {"settings": "..."}}` 自动展平为 `"nav.settings"`！）或多语种根 JSON
- `I18n.t(key: str, **kwargs: object) -> str`：立即翻译并替换 `{name}` 命名参数
- `I18n.on_change(callback: Callable[[str], Any]) -> int` / `I18n.unsubscribe(sub_id: int) -> bool`：订阅全局语言变更通知（便于更新复杂自定义画布或格式化图表单位）

#### 四级容错回退链（防空白、防崩溃）
查询键 `key` 时按以下顺序查找：
1. 当前精确语种（如 `"ja-JP"`）；
2. 当前主语言前缀匹配（如 `"ja"` 匹配 `"ja-JP"`，`"zh"` 匹配 `"zh-CN"`）；
3. `fallback_locale`（默认 `"en-US"`）；
4. 若均未命中，直接返回原始 `key` 字符串本身（绝不在 UI 绘制或热切换中途抛出 `KeyError` 导致界面卡死）。

---

### 3.2 内置复合组件多语言词表（中 / 英 / 日开箱即用 + 支持覆盖）

框架内部自带文字的组件全部接入 `src/i18n.rs` 内置系统词条（键名前缀 `@mfltk.`，用户亦可通过 `I18n.load_locale` 自定义覆盖或扩展法语/德语/韩语！）：

| 内置系统键 / 组件位置 | `zh-CN`（简体中文） | `en-US`（English） | `ja-JP`（日本語） |
| :--- | :--- | :--- | :--- |
| **`Calendar` / `DatePicker` 月份标题格式** | `2026年 11月` | `November 2026` | `2026年 11月` |
| **`Calendar` / `DatePicker` 星期表头（周一至周日）** | `一` `二` `三` `四` `五` `六` `日` | `Mo` `Tu` `We` `Th` `Fr` `Sa` `Su` | `月` `火` `水` `木` `金` `土` `日` |
| **`ColorPicker` 系统取色器按钮** | `系统取色…` | `System...` | `システム色…` |
| **`ColorPicker` 确认关闭按钮** | `确定` | `Done` | `完了` |
| **`CodeBlock` 右上角复制按钮（常态 / 已复制）** | `复制` / `已复制` | `Copy` / `Copied` | `コピー` / `コピー済` |
| **`Dialog.confirm` 默认按钮文案** | `确定` / `取消` | `Confirm` / `Cancel` | `確認` / `キャンセル` |

> **布局细节防坑**：日文 `"システム色…"` 与 `"コピー済"` 字符宽度比英文 `"Copy"` 略宽！因此 [`src/widgets/codeblock.rs`](../src/widgets/codeblock.rs) 右上角复制胶囊按钮宽度不能写死 `68px`，必须改为 `draw::measure(label) + 32` 动态自适应宽度，确保日文 `"コピー済"` 绝不贴边或裁切！

---

### 3.3 语种感知的跨平台字体自动优选（升级 [`src/theme/typography.rs`](../src/theme/typography.rs)）

为解决中日韩汉字统一码（Han Unification）字形差异与假名混排美观度问题：
- 在 `TypographyState` 中记录 `user_pinned_ui_font: bool`（若用户显式调用了 `App(font=...)` 或 `app.set_font(...)`，严格尊重用户指定字体，绝不擅自覆盖！）。
- 若未手动锁定字体，调用 `app.set_locale(locale)` 时自动按目标语种切换最优原生 UI 字体候选链：
  - **`ja-JP`（日本語）**：
    - Windows：`Yu Gothic UI` → `Meiryo UI` → `Meiryo` → `MS UI Gothic` → `Microsoft YaHei UI`
    - macOS：`Hiragino Sans` → `Hiragino Kaku Gothic ProN` → `.AppleSystemUIFont`
    - Linux：`Noto Sans CJK JP` → `IPAPGothic` → `Noto Sans CJK SC` → `DejaVu Sans`
  - **`zh-CN` / `zh-TW`（中文）**：
    - Windows：`Microsoft YaHei UI` → `Microsoft JhengHei UI`（繁中优先）→ `Segoe UI`
    - macOS：`PingFang SC` / `PingFang TC` → `.AppleSystemUIFont`
    - Linux：`Noto Sans CJK SC` / `Noto Sans CJK TC` → `WenQuanYi Micro Hei` → `Ubuntu`
  - **`en-US` 及西欧/俄语语种**：
    - 优先匹配平台原生无衬线字体（同时在无对应字形时由 OS 字体回退链兜底 CJK 字符显示）。

---

### 3.4 全组件动态文案 Setter 补齐与 `.i18n(...)` 响应式热绑定矩阵

为同时满足**命令式手动更新**与**声明式自动热切换**，补齐以下全部组件的动态文本更新能力与自动尺寸重算逻辑：

| 组件类 | 新增/完善命令式动态 Setter | 新增声明式热切换绑定方法 | 热切换时的自动几何重算行为 |
| :--- | :--- | :--- | :--- |
| **`Window` / `Modal`** | `.title(text)`（已有） | `.i18n_title(key, **kwargs)` | 同步更新原生系统任务栏标题与无边框默认 `TitleBar` 标题 |
| **`Text`** | `.set_text(text)`（已有） | `.i18n(key, **kwargs)` | 重算单行 `intrinsic_width` 及 `.wrap(True)` 折行高度，触发父容器 `relayout` |
| **`Button` / `PrimaryButton` / `SecondaryButton`** | **新增 `.set_text(text)`** + `.text` 属性 | **新增 `.i18n(key, **kwargs)`** | 若未显式锁定 `.width(px)`，重算按钮 `intrinsic_width`（图标+新文本+内边距）并 `relayout`，防止英文/日文长按钮截断！ |
| **`Checkbox` / `Switch`** | **新增 `.set_label(text)`** + `.label` 属性 | **新增 `.i18n(key, **kwargs)`** | 重算控件 `intrinsic_width` 并触发父容器 `relayout` |
| **`Input` / `Textarea`** | **新增 `.set_placeholder(text)`** | **新增 `.i18n_placeholder(key, **kwargs)`** | 保留用户已输入的业务文本不丢失，仅实时更新空值占位提示词并重绘 |
| **`Badge`** | `.text(text)` / **新增 `.set_text(text)`** | **新增 `.i18n(key, **kwargs)`** | 重算胶囊徽章宽度并 `relayout` |
| **`Alert`** | **新增 `.set_title(t)` / `.set_message(m)`** | **新增 `.i18n(title_key, message_key=None, **kwargs)`** | 重算多行告警横幅高度并 `relayout` |
| **`Tabs` / `Tab`** | **新增 `tabs.set_tab_title(idx, text)` / `tab.set_title(text)`** | **新增 `tab.i18n_title(key, **kwargs)`** | 立即刷新顶部胶囊标签栏对应页签文案并保持当前激活页不变 |
| **`Collapsible`** | **新增 `.set_title(text)`** | **新增 `.i18n_title(key, **kwargs)`** | 保持当前展开/折叠状态不变，刷新头部标题 |
| **`Sidebar`** | **新增 `.set_item_label(key, label)` / `.set_section_title(idx, title)`** | **新增 `.i18n_item(item_key, tr_key)` / `.i18n_section(idx, tr_key)`** | 展开态实时更新导航项/分组文案；折叠图标轨态下悬停 `Tooltip` 自动同步为新语种文案！ |
| **`Drawer`** | `.set_title(t)` / `.set_subtitle(s)`（已有） | **新增 `.i18n_title(title_key, subtitle_key=None)`** | 即使抽屉正处于打开状态，也实时刷新抽屉头部主副标题高度与内容布局 |
| **`StatCard`** | **新增 `.set_title(t)`**（已有 `set_value`/`set_subtitle`） | **新增 `.i18n(title_key, subtitle_key=None)`** | 保持实时流式图表数据不断流，仅原位切换指标卡标题与副标题语种 |
| **`LineChart` / `BarChart` / `DonutChart` / `Gauge`** | **新增 `.set_title(t)`**（`Gauge` 已有 `.label(t)`） | **新增 `.i18n_title(key)`** | 保持历史数据点与悬停交互状态，原地切换图表标题语种 |
| **`Table` / `DataGrid`** | **新增 `.set_headers(headers)`** | **新增 `.i18n_headers(keys: Sequence[str])`** | 保留当前选中行、滚动条偏移与排序状态不变，原地切换多语言表头列名！ |
| **`StatusBar`** | `.set_text(t)` / `.set_right_text(t)`（已有） | **新增 `.i18n(key, **kwargs)` / `.i18n_right(key, **kwargs)`** | 原地刷新底部左右状态栏文案 |
| **`SystemTray`** | **新增 `.set_item_label(item_id_or_idx, label)`** | **新增 `.i18n_tooltip(key)` + `add(..., i18n_key=...)`** | 基于底层 `muda::MenuItem::set_text` 原地热更新 OS 右下角托盘右键菜单文字，**不销毁、不闪烁托盘图标**！ |

---

## 4. 生命周期与内存安全防坑设计（预排雷清单）

1. **窗口级 `locale_hooks` 自动随窗口清理**：
   - 与现有 `refresh_hooks`（主题换肤钩子）完全同构，所有控件的 `.i18n(...)` 刷新闭包统一注册在所属 `ManagedWindowRecord.locale_hooks` 下（使用 `Weak` 引用或随 `drain_deferred_cleanup` 一次性清空）；
   - 当某个二级窗口或对话框被销毁（`force_close` / `destroy`）后，后续再调用 `app.set_locale(...)` 绝不会访问已释放的控件或产生内存泄漏！
2. **动态参数重绑定支持（如在线节点数实时变化 + 语言热切换同时工作）**：
   - 当业务代码调用 `greeting.i18n("hero.greeting", user="Alice", count=130)` 时，控件内部**覆盖更新**其保存的 `(tr_key, params_map)` 槽位（而非重复向 `locale_hooks` 追加第二个闭包！），既能在数值变化时立即重渲染当前语言文本，又能在随后切换中/英/日时自动使用最新的 `count=130` 重新格式化！
3. **隐藏在系统托盘时的后台静默热切换**：
   - 若窗口正处于隐藏到托盘状态（`!window.is_shown && !window.is_closed`），通过托盘菜单切换语言时，`locale_hooks` 照常更新窗口标题、托盘菜单与所有子控件文本；当下次点击托盘唤醒窗口时，呈现出来的直接就是已经排好版的新语种界面。

---

## 5. 交付物与验收标准

确认本设计后，我们将一次性完成以下编码与验证交付：

1. **核心与组件实现**：
   - 新增 `src/i18n.rs`（内置 `zh-CN` / `en-US` / `ja-JP` 完整系统词包、JSON 平铺解析、`{param}` 插值器与订阅器）；
   - 升级 [`src/theme/typography.rs`](../src/theme/typography.rs)（中日英字体自动优选）与 [`src/runtime.rs`](../src/runtime.rs)（`locale_hooks` 热刷新总线）；
   - 为上述 **16 组组件**补齐动态文本 Setter 与 `.i18n*` 声明式热切换方法，修复 `CodeBlock` 复制按钮自适应文字宽度。
2. **类型存根与文档同步**：
   - 在 [`python/modernfltk/__init__.py`](../python/modernfltk/__init__.py) 与 [`python/modernfltk/__init__.pyi`](../python/modernfltk/__init__.pyi) 导出 `I18n` 类与全部新增方法签名，`mypy --strict` 零错误。
3. **全新三语热切换演示应用 `examples/i18n_demo.py`（及升级 `examples/workbench.py`）**：
   - 提供包含 **简体中文 (`zh-CN`) / English (`en-US`) / 日本語 (`ja-JP`)** 顶部切换器的完整多语言桌面应用示例，涵盖侧边栏、表格表头、抽屉表单、日历月份星期、取色器、代码框复制按钮、状态栏插值与系统托盘右键菜单的全界面零闪烁实时热切换。
4. **自动化回归测试 `tests/test_i18n.py`**：
   - 校验中/英/日切换前后所有绑定控件文本、按钮宽度自动扩张重排、`Calendar`/`ColorPicker`/`CodeBlock` 内置词条本地化、JSON 词典加载、缺失键四级回退容错以及关闭窗口后的钩子安全回收。
