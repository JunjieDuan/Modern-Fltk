# 系统任务管理器与十万行内核日志审计台

![系统任务管理器运行截图](../assets/screenshots/showcase_task_manager.png)

- **启动命令**：`python -m examples.task_manager`
- **工程源码**：[`examples/task_manager.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/task_manager.py)

---

## 架构与组件组合亮点

1. **无边框桌面工作台骨架**：组合 `Window(frameless=True)`、`TitleBar`（内嵌采样频率 `SegmentedControl` 与 `Ctrl+K` `CommandPalette` 入口）、可折叠 `Sidebar` 与多页 `Tabs`。
2. **十万行 $O(1)$ 视口虚拟化基准**：在「十万级内核日志」标签页通过 `DataGrid.set_virtual_source(100_000, fn)` 按需渲染 100,000 条内核事件，首帧与任意快速拖拽滚动耗时仅 **`~0.25 ms`**。
3. **实时遥测图表大屏**：使用 `StatCard`、`LineChart` 双序列面积曲线、`DonutChart`、`Gauge` 与横向 `BarChart` 周期流式刷新系统 CPU / 内存占用，且定时刷新进程表格时自动保持用户当前选中行与滚动偏移。
4. **`App.spawn` 异步扫描**：在独立后台线程枚举本机系统进程并通过 `ProgressBar` 实时回传进度，主界面全程保持 60fps 丝滑响应。
