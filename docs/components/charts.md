# 12. Dashboard 图表与实时监控大屏套件

`ModernFltk` 在 Rust 侧内置了全套零外部依赖、支持 60fps 实时流式推点的原生可视化图表组件，无需引入重量级 Matplotlib 或浏览器图表库。

![Dashboard 图表大屏运行截图](../assets/screenshots/12_charts_and_dashboard.png)

- **交互示例运行**：`python -m examples.components.charts_and_dashboard`
- **完整源码**：[`examples/components/charts_and_dashboard.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/charts_and_dashboard.py)

---

## `StatCard` & `Sparkline` — KPI 指标卡与迷你趋势图

```python
kpi = StatCard(
    title="全网实时吞吐 (QPS)",
    value="28,450",
    delta="+14.2% 环比",
    trend="up",            # "up" 绿涨 | "down" 红跌 | "neutral" 中性灰
    subtitle="双活集群运行中",
    icon="zap",
    sparkline=[18, 21, 19, 23, 25, 27, 28.4],
)

# 定时流式刷新主指标与底部趋势线滑动窗口
kpi.set_value("29,120").push_sparkline(29.1, max_points=24)

# 独立迷你折线/柱状图（variant="line" | "bar"）
spark = Sparkline(values=[10, 15, 13, 22, 28], variant="bar", color="#8B5CF6")
spark.push(31.0, max_points=32)
```

---

## `LineChart` — 多序列面积折线图（内置悬停十字准星）

鼠标在图表区域移动时，自动吸附最近数据点并绘制**垂直十字准星与多序列对比数值悬浮卡片**！

```python
chart = LineChart(
    labels=["10:01", "10:02", "10:03", "10:04"],
    series=[
        ("入站流量 (Gbps)", [32.0, 36.5, 41.0, 45.8], "#3B82F6"),
        ("出站回包 (Gbps)", [24.0, 27.1, 30.5, 33.4], "#10B981"),
    ],
    title="核心网关双序列实时吞吐",
    area=True,        # 开启半透明渐变面积填充
    show_points=True,
    show_legend=True,
)

# 实时追加新时间点（超出 max_points 自动滚动淘汰最旧点）
chart.push_point("10:05", [48.2, 35.0], max_points=60)
```

---

## `BarChart` — 纵向对比柱状图与横向排行榜

```python
# orientation="vertical"（默认纵向柱状图）或 "horizontal"（横向 Top-N 排行榜）
bar = BarChart(
    categories=["上海", "北京", "东京", "法兰克福"],
    values=[92.0, 84.0, 68.0, 55.0],
    title="各区域节点健康度评分",
    orientation="horizontal",
    color="#06B6D4",
    show_values=True,
)
```

---

## `DonutChart` & `Gauge` — 环形占比图与阈值仪表盘

```python
# 环形图：支持中心汇总大字、右侧百分比图例与鼠标极坐标悬停扇区高亮放大
donut = DonutChart(
    slices=[
        ("大模型推理", 46.0, "#3B82F6"),
        ("向量检索库", 28.0, "#10B981"),
        ("网关鉴权", 26.0, "#F59E0B"),
    ],
    title="算力分配占比",
    center_text="100%",
    center_subtext="3 类核心负载",
    thickness_ratio=0.38,
)

# 240° 马蹄形仪表盘：超过 warn(70) 自动变琥珀黄，超过 danger(88) 自动变告警红！
gauge = Gauge(
    value=76.4,
    min=0.0,
    max=100.0,
    unit="%",
    label="GPU 显存水位",
    thresholds=(70.0, 88.0),
)
gauge.set_value(91.2)
```
