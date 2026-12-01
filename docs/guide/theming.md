# 主题与色彩定制

`ModernFltk` 所有组件的颜色、圆角与基准间距均由统一的语义色板（Semantic Palette）驱动，支持启动时指定或运行期一键全局实时换肤。

=== "深色主题（zinc-dark）"

    ![深色主题预览](../assets/screenshots/theme_dark_zh.png)

=== "浅色主题（blue-light）"

    ![浅色主题预览](../assets/screenshots/theme_light_ja.png)

---

## 1. 内置 10 套明暗主题预设

| 色系 | 深色预设名 | 浅色预设名 | 视觉特征 |
| :--- | :--- | :--- | :--- |
| **Zinc** | `"zinc-dark"`（默认） | `"zinc-light"` | 纯正中性极简灰，高对比反白主按钮 |
| **Slate** | `"slate-dark"` | `"slate-light"` | 沉稳蓝灰岩色调，适合运维与数据后台 |
| **Blue** | `"blue-dark"` | `"blue-light"` | 经典工程科技蓝主强调色 |
| **Emerald** | `"emerald-dark"` | `"emerald-light"` | 清新翡翠绿主强调色，适合量化与能源监控 |
| **Rose** | `"rose-dark"` | `"rose-light"` | 现代珊瑚玫瑰红主强调色 |

```python
app = App(theme="slate-dark")
# 运行期任意时刻动态切换整座应用主题：
app.set_theme("blue-light")
```

---

## 2. 自定义品牌主题（`Theme.custom`）

基于任意内置预设继承派生，仅需覆盖你想调整的品牌色或圆角半径：

```python
from modernfltk import Theme

violet_theme = Theme.custom(
    name="brand-violet",
    base="zinc-dark",
    primary="#8B5CF6",
    primary_foreground="#FFFFFF",
    focus_ring="#A78BFA",
    radius_small=6,
    radius_medium=10,
)
app.set_theme(violet_theme)
```

---

## 3. 语义颜色令牌对照

在 `Text.color(...)`、`Icon(..., color=...)`、`Spinner(..., color=...)` 与 `Canvas` 绘图中均可直接传入语义名称：

- **表面与正文**：`"background"`、`"foreground"`、`"card"`、`"card_foreground"`
- **品牌与次级**：`"primary"`、`"primary_foreground"`、`"secondary"`、`"secondary_foreground"`
- **弱化与边框**：`"muted"`、`"muted_foreground"`、`"border"`、`"focus_ring"`
- **状态语义**：`"success"`、`"warning"`、`"danger"`

完整 API 签名请查阅 [`Theme / Color / Spacing API 参考`](../api/theme.md)。
