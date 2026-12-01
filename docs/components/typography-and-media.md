# 03. 文本排版、矢量图标、图像、头像与键帽

本专题涵盖高频展示型原子组件：`Text`、`Icon`、`Image`、`Avatar`、`Badge` 与 `Kbd`。

![文本排版与媒体微组件运行截图](../assets/screenshots/03_typography_and_media.png)

- **交互示例运行**：`python -m examples.components.typography_and_media`
- **完整源码**：[`examples/components/typography_and_media.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/typography_and_media.py)

---

## `Text` — 响应式多行自动测高文本

`Text` 在父容器宽度变化时会自动重新计算折行高度（`height_for_width`），绝不出现传统 GUI 文本被腰斩截断的问题。

```python
Text("主标题").size(22).weight("bold")
Text("次要说明文字").size(12).muted()
Text("fn main() -> Result<()>").size(12).mono().color("primary")
```

| 方法 / 属性 | 说明 |
| :--- | :--- |
| `.size(px: int)` | 设置逻辑像素字号（默认 `14`） |
| `.weight("normal" \| "medium" \| "bold")` | 设置字重 |
| `.muted()` | 一键应用 `muted_foreground` 次要说明文字色 |
| `.mono(True)` | 切换为平台优选等宽代码字体（Consolas / Cascadia Mono / SF Mono） |
| `.color(token_or_hex)` | 指定语义色名（如 `"primary"` / `"danger"`）或 `#RRGGBB` |
| `.align("left" \| "center" \| "right")` | 水平对齐方式 |
| `.set_text(str)` / `.value` | 动态修改或读取当前显示文本 |
| `.i18n(key, **params)` | 绑定国际化词条 |

---

## `Icon` — 内置自适应矢量图标

无需打包任何外部图片文件，内置 **47 个高频矢量图标**，自动随明暗主题前景色或指定语义色渲染，也可直接传入内联 `<svg>...</svg>` 字符串！

```python
Icon("search", size=18, color="primary")
print(Icon.available_icons())
```

??? info "展开查看全部内置图标名称清单"
    `activity`, `bell`, `calendar`, `check`, `chevron-down`, `chevron-left`, `chevron-right`, `chevron-up`, `clock`, `close`, `code`, `copy`, `cpu`, `database`, `download`, `edit`, `eye`, `file`, `filter`, `folder`, `globe`, `home`, `inbox`, `info`, `layers`, `lock`, `menu`, `minus`, `moon`, `palette`, `panel-left`, `play`, `plus`, `refresh`, `save`, `search`, `server`, `settings`, `star`, `sun`, `tag`, `terminal`, `trash`, `upload`, `user`, `warning`, `zap`

---

## `Image` — 位图与内联 SVG 图像组件

支持三种加载方式与 `"contain"` / `"fill"` / `"none"` 缩放模式，并支持绑定 `.on_click(cb)`：

```python
img1 = Image("assets/banner.png", fit="contain").width(240).height(120)
img2 = Image.from_svg("<svg ...>...</svg>", width=48, height=48)
img3 = Image.from_bytes(png_bytes, format="png", fit="contain")
```

---

## `Avatar` — 用户/智能体状态头像

```python
Avatar(
    text="张伟",          # 自动提取中英文首字/双首字母居中渲染
    image=None,           # 或传入本地 PNG/SVG 头像路径
    size=40,
    shape="circle",       # "circle" 圆形 | "square" 圆角方形
    status="online",      # "online" | "busy" | "away" | "offline" | None
    color="#3B82F6",      # 自定义底色
)
```

---

## `Badge` & `Kbd` — 状态胶囊与扁平键帽组

- `Badge(text, variant="default" | "secondary" | "outline" | "success" | "warning" | "danger")`：4×4 MSAA 全圆角胶囊，支持 `.set_text(...)`、`.variant(...)`、`.radius(px)` 与 `.i18n(key)`。
- `Kbd("Ctrl+Shift+K")`：自动按 `+` 号拆解组合键，以等宽 Medium 字体渲染现代扁平快捷键胶囊。
