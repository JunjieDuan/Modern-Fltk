# 组件全景速查索引（97 项公开导出）

`ModernFltk` 将全部 **78 个可视化与桌面壳组件** + **13 个运行时基础设施** 按业务场景划分为 **14 个专题模块**。每个模块均配有独立可运行的交互示例脚本（位于仓库 [`examples/components/`](https://github.com/JunjieDuan/Modern-Fltk/tree/main/examples/components)）与真实窗口高清截图。

---

## 按场景快速检索组件

| 专题章节 | 包含组件类 | 对应可运行教学脚本 |
| :--- | :--- | :--- |
| **[01. 窗口与桌面系统壳](window-and-shell.md)** | `Window` · `TitleBar` · `Modal` · `MenuBar` · `StatusBar` · `SystemTray` · `GlobalHotkey` · `Dialog` | `python -m examples.components.window_and_shell` |
| **[02. 布局与分栏容器](layout.md)** | `Flex` · `Card` · `Grid` · `Scroll` · `SplitPane` · `Separator` · `Spacer` · `Spacing` | `python -m examples.components.layout_containers` |
| **[03. 文本排版、图标与头像](typography-and-media.md)** | `Text` · `Icon` · `Image` · `Avatar` · `Badge` · `Kbd` | `python -m examples.components.typography_and_media` |
| **[04. 按钮与分段控制器](buttons.md)** | `Button` · `PrimaryButton` · `SecondaryButton` · `SegmentedControl` | `python -m examples.components.buttons_and_actions` |
| **[05. 文本、数值与标签输入](inputs.md)** | `Input` · `Textarea` · `NumberInput` · `TagInput` | `python -m examples.components.text_and_tag_inputs` |
| **[06. 开关、单选与可搜索多选](selection.md)** | `Checkbox` · `Switch` · `RadioGroup` · `Select` · `ComboBox` · `MultiSelect` | `python -m examples.components.selection_controls` |
| **[07. 滑块与日期/时间/路径选择器](pickers-and-sliders.md)** | `Slider` · `RangeSlider` · `Calendar` · `DatePicker` · `TimePicker` · `ColorPicker` · `FilePicker` · `FolderPicker` | `python -m examples.components.sliders_and_pickers` |
| **[08. 表单校验与双栏穿梭框](forms-and-transfer.md)** | `FormField` · `Transfer` | `python -m examples.components.form_and_transfer` |
| **[09. 导航栏、分页、步骤条与时间轴](navigation.md)** | `Sidebar` · `Breadcrumb` · `Pagination` · `Tabs` · `Tab` · `Accordion` · `Collapsible` · `Steps` · `Timeline` | `python -m examples.components.navigation_and_steps` |
| **[10. 抽屉、命令面板与通知反馈](overlays-and-feedback.md)** | `Drawer` · `Popover` · `ContextMenu` · `CommandPalette` · `Alert` · `Toast` · `Tooltip` · `Notification` · `ProgressBar` · `Spinner` · `Skeleton` · `EmptyState` | `python -m examples.components.overlays_and_feedback` |
| **[11. 数据网格 DataGrid、表格与树](tables-and-trees.md)** | `DataGrid` · `Table` · `ListView` · `TreeView` | `python -m examples.components.tables_and_trees` |
| **[12. Dashboard 图表与监控大屏](charts.md)** | `StatCard` · `Sparkline` · `LineChart` · `BarChart` · `DonutChart` · `Gauge` | `python -m examples.components.charts_and_dashboard` |
| **[13. 代码高亮、Markdown 与 2D 画布](code-markdown-canvas.md)** | `CodeBlock` · `MarkdownView` · `Canvas` · `DrawContext` | `python -m examples.components.code_markdown_canvas` |
| **[14. 主题、多国语与并发基础设施](../guides/theming.md)** | `App` · `Theme` · `Color` · `I18n` · `State` · `Timer` · `TaskContext` · `TaskHandle` · `AppStorage` · `Event` | `python -m examples.components.themes_i18n_runtime` |

---

## 如何本地运行示例或更新文档截图

```bash
# 交互式打开任意专题窗口亲自操作体验
python -m examples.components.tables_and_trees

# 一键重新渲染全部 22 张组件与实战项目 PNG 截图
python -m examples.components.capture_screenshots
```
