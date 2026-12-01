# 四大旗舰桌面工程拆解（Showcase）

除了 [`examples/components/`](https://github.com/JunjieDuan/Modern-Fltk/tree/main/examples/components) 中的 14 个单组件教学脚本外，仓库还在 [`examples/`](https://github.com/JunjieDuan/Modern-Fltk/tree/main/examples) 根目录下提供了 **4 个完整生产级复杂度的实战桌面应用**，全面检验了框架在**大数据量性能、高频 CRUD 事件联动、复杂 2D 几何绘图与多线程流式渲染**下的真实表现。

---

## 1. 企业级用户权限与许可证 CRUD 工作台（`crud_manager.py`）

![CRUD 管理台运行截图](../assets/screenshots/showcase_crud_manager.png)

- **运行命令**：`python -m examples.crud_manager`
- **完整源码**：[`examples/crud_manager.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/crud_manager.py)

### 覆盖核心技术点

- **富交互 `DataGrid` CRUD 闭环**：集成前置动态序号列（随页码自动偏移）、多选复选框（支持全选/半选批量删除与批量启停）与单选框模式切换、`column_badges` 状态胶囊、行内 `[编辑] [启停] [删除]` 操作按钮、双击原生输入法单元格编辑以及右键自动选中弹出上下文菜单。
- **实时多维过滤与真分页联动**：组合 `Input` 关键字检索、`ComboBox` 部门筛选、`SegmentedControl` 状态过滤、每页条数切换与 `Pagination` 分页器，实时对 68 条业务记录切片展示，无结果时自动切换展示 `EmptyState`。
- **双抽屉工作流面板**：右侧编辑 `Drawer` 内嵌 `FormField` 必填红框校验与 `MultiSelect` 权限多选；RBAC 审批 `Drawer` 串联展示 `Steps` 流程向导、`Transfer` 权限穿梭框与 `Timeline` 审计时间轴。

---

## 2. 系统任务管理器与十万行内核审计台（`task_manager.py`）

![系统任务管理器运行截图](../assets/screenshots/showcase_task_manager.png)

- **运行命令**：`python -m examples.task_manager`
- **完整源码**：[`examples/task_manager.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/task_manager.py)

### 覆盖核心技术点

- **十万行 $O(1)$ 视口虚拟化基准**：在「十万级内核日志」标签页通过 `DataGrid.set_virtual_source(100_000, provider)` 动态渲染 100,000 行结构化日志，首帧与任意滚动帧耗时稳定在 **`~0.25 ms`**。
- **实时系统遥测可视化大屏**：综合运用 `StatCard`、`LineChart` 双序列面积曲线、`DonutChart`、`Gauge` 与横向 `BarChart` 实时流式推送本机 CPU / 内存负载曲线。
- **异步扫描不阻塞 UI**：通过 `app.spawn` 在工作线程枚举系统进程列表，配合 `ProgressBar` 实时汇报进度，刷新表格时自动保留当前选中的进程行。

---

## 3. 可视化 DSP 算子节点编辑器（`node_editor.py`）

![可视化节点编辑器运行截图](../assets/screenshots/showcase_node_editor.png)

- **运行命令**：`python -m examples.node_editor`
- **完整源码**：[`examples/node_editor.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/node_editor.py)

### 覆盖核心技术点

- **纯 Python 驱动 `Canvas` 交互式拓扑图**：实现无限画布中键平移、滚轮缩放、12px 网格磁吸拖拽、4×4 MSAA 圆角算子卡片、三次贝塞尔连接导线、右下角雷达缩略图与每个节点内部的 `push_clip` 局部示波器波形预览！
- **有向无环图（DAG）环路检测与实时 AST 编译**：连线时自动检测拒绝环路，右侧 `FormField` + `ColorPicker` + `NumberInput` 属性检查器修改任意参数时，底部 `CodeBlock` 即时重编译生成对应的 Python 信号处理流水线代码。

---

## 4. 多国语流式 AI 聊天与本地 RAG 工作台（`ai_chat_client.py`）

![多国语流式 AI 聊天客户端运行截图](../assets/screenshots/showcase_ai_chat.png)

- **运行命令**：`python -m examples.ai_chat_client`
- **完整源码**：[`examples/ai_chat_client.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/ai_chat_client.py)

### 覆盖核心技术点

- **多线程 Token 增量流式渲染**：通过 `app.spawn` 模拟大模型逐 Token 生成，主线程 `MarkdownView.stream_chunk()` 实时流式排版并自动提取围栏代码段同步至右侧语法高亮 `CodeBlock`，支持中途随时点击按钮调用 `TaskHandle.cancel()` 毫秒级中断生成。
- **中 / 英 / 日三语零闪烁热切换**：标题栏内置语言分段切换器，一键切换整座工作台（侧边栏、标签页、空状态、RAG 知识库设置表单与内置日期/时间/文件选择器）的显示语言与系统字体。
- **`AppStorage` 状态记忆**：自动持久化对话 Token 统计、模型超参数与窗口几何状态。
