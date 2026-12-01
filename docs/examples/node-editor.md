# 可视化 DSP 算子节点编辑器

![可视化节点编辑器运行截图](../assets/screenshots/showcase_node_editor.png)

- **启动命令**：`python -m examples.node_editor`
- **工程源码**：[`examples/node_editor.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/node_editor.py)

---

## 架构与组件组合亮点

1. **`Canvas` + `DrawContext` 复杂 2D 图形引擎实战**：
   - 支持画布平移、鼠标滚轮缩放、12px 网格磁吸对齐拖拽与右下角全局缩略雷达图；
   - 使用 4×4 MSAA `rounded_rect` 绘制算子卡片、三次贝塞尔折线绘制端口连接导线，并利用 `push_clip` / `pop_clip` 在每个节点内部实时渲染局部信号波形预览。
2. **DAG 环路防护与实时编译器**：
   - 拖拽端口连线时自动执行有向无环图环路检测；
   - 右侧 `Scroll` 属性检查器（`FormField` + `ColorPicker` + `Select` + `NumberInput`）修改任意节点参数时，下方 `SplitPane` 中的 `CodeBlock` 同步生成对应的 Python DSP 计算代码。
