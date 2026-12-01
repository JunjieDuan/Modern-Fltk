# 多国语流式 AI 聊天与本地 RAG 工作台

![流式 AI 聊天客户端运行截图](../assets/screenshots/showcase_ai_chat.png)

- **启动命令**：`python -m examples.ai_chat_client`
- **工程源码**：[`examples/ai_chat_client.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/ai_chat_client.py)

---

## 架构与组件组合亮点

1. **多线程 Token 增量流式排版**：
   - 通过 `app.spawn` 在工作线程流式产出回复片段，主线程调用 `MarkdownView.stream_chunk()` 增量渲染富文本并自动提取围栏代码至右侧 `CodeBlock`；
   - 生成期间动态展示 `Spinner`、`Skeleton` 与 `ProgressBar`，并支持点击停止按钮通过 `TaskHandle.cancel()` 即时中断生成。
2. **中 / 英 / 日三语零闪烁热切换**：
   - 标题栏一键切换 `中文` / `English` / `日本語`，整座工作台（含 `Sidebar`、`Tabs`、`EmptyState`、`FormField` 以及知识库定时构建页面中的 `Calendar`、`DatePicker`、`TimePicker`、`FilePicker`、`FolderPicker`）全部原地切换语种与优选字体。
3. **`AppStorage` 跨会话持久化**：自动保存窗口位置尺寸、模型超参数与累计 Token 统计。
