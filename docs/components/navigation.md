# 09. 导航栏、分页、手风琴、步骤条与时间轴

本专题涵盖现代桌面工作台的全套导航与流程展示组件：`Sidebar`、`Breadcrumb`、`Pagination`、`Tabs` / `Tab`、`Accordion` / `Collapsible`、`Steps` 与 `Timeline`。

![导航、分页、步骤条与时间轴运行截图](../assets/screenshots/09_navigation_and_steps.png)

- **交互示例运行**：`python -m examples.components.navigation_and_steps`
- **完整源码**：[`examples/components/navigation_and_steps.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/navigation_and_steps.py)

---

## `Sidebar` — 可折叠工作台侧边导航栏

支持在**完整展开态**（默认 `220px`，展示分组标题、图标、名称与胶囊计数徽章）与**紧凑图标轨态**（默认 `56px` Icon Rail，徽章自动转为右上角状态圆点并附带悬停 `Tooltip`）之间一键切换：

```python
sidebar = (
    Sidebar(width=210, collapsed_width=56, collapsible=True)
    .section("核心监控")
    .item("overview", "集群总览", icon="home")
    .item("alerts", "实时告警", icon="bell", badge="12")
    .section("系统设置")
    .item("config", "参数中心", icon="settings")
    .footer_item("collapse", "收起侧边栏", icon="panel-left")
    .on_change(lambda ev: print("切换导航项 key:", ev.value))
)

# 动态更新某一项右上角徽章或切换折叠状态
sidebar.set_badge("alerts", "3")
sidebar.toggle()
```

---

## `Breadcrumb` & `Pagination` — 面包屑与智能省略分页器

```python
# 面包屑：前序节点悬停高亮可点击，返回 ev.index 与 ev.value
crumb = Breadcrumb(["控制台", "用户管理", "角色权限详情"]).on_click(
    lambda ev: print(f"回退至第 {ev.index} 级: {ev.value}")
)

# 7 槽位恒定宽度分页器：无论 5 页还是 50,000 页均自动省略中间页码，绝不撑破布局！
pager = Pagination(total=480, page_size=20, page=1).on_change(
    lambda _e: print(f"切换到第 {pager.page} / {pager.page_count} 页")
)
```

---

## `Tabs` & `Tab` — 分段胶囊标签页容器

```python
with Tabs(active=0, fill=True) as tabs:
    with Tab("运行状态", padding=12, gap=10):
        Text("第一个标签页内容")
    with Tab("高级参数", padding=12, gap=10):
        Text("第二个标签页内容")

tabs.on_change(lambda ev: print("激活标签索引:", ev.index, "标题:", ev.value))
```

---

## `Accordion` & `Collapsible` — 手风琴与折叠卡片

`Collapsible` 展开或收起时会自动通知祖先容器重新计算高度；套在 `Accordion(multiple=False)` 中即可获得「点开一项自动收起其余项」的互斥手风琴效果：

```python
with Accordion(multiple=False, gap=8):
    with Collapsible("数据库连接配置", open=True, icon="database"):
        Input(value="postgres://localhost:5432/prod")
    with Collapsible("高级 TLS 证书选项", open=False, icon="lock"):
        Text("证书指纹：SHA256:9f86d08...")
```

---

## `Steps` & `Timeline` — 步骤向导与审计时间轴

```python
# 水平/垂直流程向导（status 支持 "process" | "finish" | "error" | "wait"）
steps = Steps(
    items=[
        ("提交申请", "填写工单信息"),
        ("安全扫描", "静态代码与许可证审计"),
        ("灰度上线", "正在同步生产节点"),
    ],
    current=2,
    clickable=True,
).on_change(lambda ev: print("跳至步骤:", ev.index))

# 自动随宽度折行测高的纵向时间轴（variant 支持 default/success/warning/danger/secondary）
timeline = (
    Timeline()
    .add("创建发布单 #2048", "申请人：张伟", time="09:30", variant="default")
    .add("自动化回归测试通过", "57/57 用例全部绿灯", time="09:42", variant="success")
)
```
