# 主题系统与自定义配色

`ModernFltk` 采用参考 Shadcn/UI 与 Tailwind CSS 色彩工程学设计的语义令牌（Semantic Palette）架构，所有 78 个组件绝不硬编码任何散落色值，支持**运行期毫秒级一键全局换肤**。

=== "深色主题预设（zinc-dark + 中文）"

    ![深色主题运行截图](../assets/screenshots/14_themes_i18n_dark.png)

=== "浅色主题预设（blue-light + 日语）"

    ![浅色主题运行截图](../assets/screenshots/14_themes_i18n_light_ja.png)

> 完整交互示例源码：[`examples/components/themes_i18n_runtime.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/themes_i18n_runtime.py)

---

## 1. 内置 10 套明暗主题预设

可通过 `App(theme="...")` 初始化，或在运行期随时调用 `app.set_theme("...")` 实时切换：

| 色系风格 | 深色模式（Dark） | 浅色模式（Light） | 适用产品气质 |
| :--- | :--- | :--- | :--- |
| **Zinc 极简灰** | `"zinc-dark"`（默认） | `"zinc-light"` | 现代开发者工具、AI 客户端、通用生产力套件 |
| **Slate 冷岩灰** | `"slate-dark"` | `"slate-light"` | 运维控制台、企业后台管理、数据工作台 |
| **Blue 科技蓝** | `"blue-dark"` | `"blue-light"` | 云平台客户端、工程仿真软件、办公套件 |
| **Emerald 翡翠绿** | `"emerald-dark"` | `"emerald-light"` | 金融量化终端、健康监控、能源物联网大屏 |
| **Rose 玫瑰红** | `"rose-dark"` | `"rose-light"` | 创意设计工具、多媒体创作与品牌定制界面 |

获取全部内置主题名称列表：

```python
from modernfltk import Theme

print(Theme.available_themes())
# ['zinc-light', 'zinc-dark', 'slate-light', 'slate-dark', 'blue-light', 'blue-dark', ...]
```

---

## 2. 使用 `Theme.custom()` 定制专属品牌主题

无需从零填写全部字段，只需指定一套 `base` 基础预设并按需覆盖你的品牌主色或圆角半径：

```python
from modernfltk import App, Theme

brand_theme = Theme.custom(
    name="enterprise-violet",
    base="zinc-dark",
    primary="#8B5CF6",             # 品牌主色（紫罗兰）
    primary_foreground="#FFFFFF",  # 主按钮文字色
    focus_ring="#A78BFA",          # 键盘 Tab 焦点外环色
    card="#13131A",                # 卡片背景色微调
    border="#2A2A3C",              # 边框线色
    radius_small=6,                # 按钮/输入框默认圆角
    radius_medium=10,              # 卡片/浮层默认圆角
)

app = App(theme=brand_theme)
# 或在运行中随时切换：
app.set_theme(brand_theme)
```

---

## 3. 语义色彩体系与 `Color` 工具类

在 `Text.color(...)`、`Icon(..., color=...)` 或 `Canvas` 绘图中，推荐优先传入**语义色彩名称**而非写死 `#RRGGBB`，这样用户在明暗主题切换时依然拥有完美的对比度：

| 语义名称 | 用途说明 |
| :--- | :--- |
| `"background"` / `"foreground"` | 窗口底色与主正文前景色 |
| `"card"` / `"card_foreground"` | `Card`、弹出浮层表面色与文字色 |
| `"primary"` / `"primary_foreground"` | 主强调色（主按钮、选中高亮、激活滑块）与反白文字 |
| `"secondary"` / `"secondary_foreground"` | 次要按钮与胶囊背景色 |
| `"muted"` / `"muted_foreground"` | 弱化底衬与次要说明文字色（等价于 `Text.muted()`） |
| `"border"` / `"focus_ring"` | 1px 分割边框与 `:focus-visible` 焦点环 |
| `"success"` / `"warning"` / `"danger"` | 成功绿、警告琥珀黄、危险/校验报错红 |

`Color` 类同样支持 HEX 解析、RGB 构造与读取当前激活主题下的实际色值：

```python
from modernfltk import Color

c1 = Color("#3B82F6")
c2 = Color.rgb(16, 185, 129)
c3 = Color.semantic("primary")
print(c3.to_hex(), c3.r, c3.g, c3.b)
```

---

## 4. `Spacing` 4px 栅格间距与自定义字体

```python
from modernfltk import App, Spacing

# 标准 4px 倍数常量：XS=4, SM=8, MD=12, LG=16, XL=20, XXL=24, XXXL=32
pad = Spacing.LG       # 16
custom = Spacing.scale(5)  # 20

# 加载项目自带的自定义 .ttf / .otf 字体文件并设为全局 UI 或等宽代码字体
family = App.load_font("assets/fonts/JetBrainsMono-Regular.ttf")
app.set_font(mono_family=family)
```
