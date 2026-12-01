# ModernFltk 组件分专题教学示例集（`examples/components/`）

本目录将 `ModernFltk` 全部 **97 个公开导出符号** 按职能拆分为 **14 个独立可交互运行的组件教学脚本**。每个脚本均包含详尽的中文参数注解、事件回调示例，并支持一键导出供 MkDocs 文档站使用的高清无损窗口截图。

---

## 快速运行单个组件示例

在仓库根目录下直接运行任意模块即可打开真实桌面窗口体验交互：

```powershell
python -m examples.components.window_and_shell
python -m examples.components.layout_containers
python -m examples.components.typography_and_media
python -m examples.components.buttons_and_actions
python -m examples.components.text_and_tag_inputs
python -m examples.components.selection_controls
python -m examples.components.sliders_and_pickers
python -m examples.components.form_and_transfer
python -m examples.components.navigation_and_steps
python -m examples.components.overlays_and_feedback
python -m examples.components.tables_and_trees
python -m examples.components.charts_and_dashboard
python -m examples.components.code_markdown_canvas
python -m examples.components.themes_i18n_runtime
```

也可以传入 `--screenshot <路径.png>` 为单个示例导出窗口快照：

```powershell
python -m examples.components.buttons_and_actions --screenshot docs/assets/screenshots/buttons_and_actions.png
```

---

## 一键生成全部 MkDocs 文档截图

运行截图批量采集器即可一次性生成 **14 套组件主图 + 弹出层/抽屉/命令面板/堆叠通知展开态截图 + 亮暗主题对比图 + 4 大旗舰实战项目截图** 到 `docs/assets/screenshots/`：

```powershell
python -m examples.components.capture_screenshots
```

---

## 14 个教学模块对照索引

| 序号 | 示例脚本 | 涵盖核心组件与基础设施 |
| :---: | :--- | :--- |
| 01 | [`window_and_shell.py`](./window_and_shell.py) | `App`, `Window`, `TitleBar`, `MenuBar`, `StatusBar`, `Modal`, `Dialog`, `SystemTray`, `GlobalHotkey` |
| 02 | [`layout_containers.py`](./layout_containers.py) | `Flex`, `Card`, `Grid`, `Scroll`, `SplitPane`, `Separator`, `Spacer`, `Spacing` |
| 03 | [`typography_and_media.py`](./typography_and_media.py) | `Text`, `Icon`, `Image`, `Avatar`, `Badge`, `Kbd` |
| 04 | [`buttons_and_actions.py`](./buttons_and_actions.py) | `Button`, `PrimaryButton`, `SecondaryButton`, `SegmentedControl` |
| 05 | [`text_and_tag_inputs.py`](./text_and_tag_inputs.py) | `Input`, `Textarea`, `NumberInput`, `TagInput` |
| 06 | [`selection_controls.py`](./selection_controls.py) | `Checkbox`, `Switch`, `RadioGroup`, `Select`, `ComboBox`, `MultiSelect` |
| 07 | [`sliders_and_pickers.py`](./sliders_and_pickers.py) | `Slider`, `RangeSlider`, `Calendar`, `DatePicker`, `TimePicker`, `ColorPicker`, `FilePicker`, `FolderPicker` |
| 08 | [`form_and_transfer.py`](./form_and_transfer.py) | `FormField`（联动 `.invalid()` 红框校验）, `Transfer` |
| 09 | [`navigation_and_steps.py`](./navigation_and_steps.py) | `Sidebar`, `Breadcrumb`, `Pagination`, `Tabs`, `Tab`, `Accordion`, `Collapsible`, `Steps`, `Timeline` |
| 10 | [`overlays_and_feedback.py`](./overlays_and_feedback.py) | `Drawer`, `Popover`, `ContextMenu`, `CommandPalette`, `Alert`, `Toast`, `Tooltip`, `Notification`, `ProgressBar`, `Spinner`, `Skeleton`, `EmptyState` |
| 11 | [`tables_and_trees.py`](./tables_and_trees.py) | `DataGrid`（复选框/行号/徽章/动作列/原生输入法编辑/10万行虚拟源）, `Table`, `ListView`, `TreeView` |
| 12 | [`charts_and_dashboard.py`](./charts_and_dashboard.py) | `StatCard`, `Sparkline`, `LineChart`, `BarChart`, `DonutChart`, `Gauge` |
| 13 | [`code_markdown_canvas.py`](./code_markdown_canvas.py) | `CodeBlock`, `MarkdownView`, `Canvas`, `DrawContext` |
| 14 | [`themes_i18n_runtime.py`](./themes_i18n_runtime.py) | `Theme`, `Color`, `I18n`（中英日热切换）, `State[T]`, `App.spawn`, `TaskContext`, `TaskHandle`, `AppStorage` |
