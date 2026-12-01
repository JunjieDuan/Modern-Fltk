# ModernFltk 单组件独立示例库（`examples/components/`）

本目录采用 **“一组件一文件（One Component, One File）”** 标准规范，为 `ModernFltk` 全部 **75 个可视化与桌面系统组件** 分别提供零外部耦合、可直接复制使用的独立运行脚本。

---

## 运行任意单个组件示例

```powershell
# 直接作为脚本或模块运行任意组件：
python -m examples.components.button
python -m examples.components.multi_select
python -m examples.components.data_grid
python -m examples.components.line_chart
python -m examples.components.drawer
```

---

## 一键生成全部 75 张单组件文档截图

```powershell
python -m examples.components._capture_all
```

截图将自动输出至 `docs/assets/screenshots/components/<name>.png`，供 MkDocs 官方组件文档一一对应引用。
