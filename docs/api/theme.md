# `Theme` / `Color` / `Spacing`

管理视觉设计系统预设、自定义品牌色板、色彩格式转换与 4px 栅格间距常量。

---

## `Theme`

### 构造与工厂方法

- `Theme(name: str = "zinc-dark")`：按内置预设名构造主题。
- 10 个快捷静态工厂：`Theme.zinc_light()`, `Theme.zinc_dark()`, `Theme.slate_light()`, `Theme.slate_dark()`, `Theme.blue_light()`, `Theme.blue_dark()`, `Theme.emerald_light()`, `Theme.emerald_dark()`, `Theme.rose_light()`, `Theme.rose_dark()`。
- `Theme.available_themes() -> list[str]`：返回全部内置预设名称。
- `Theme.custom(...) -> Theme`：继承 `base` 预设并按需覆盖字段：
  ```python
  Theme.custom(
      name: str = "custom",
      base: str = "zinc-dark",
      background: str | None = None,
      foreground: str | None = None,
      card: str | None = None,
      card_foreground: str | None = None,
      primary: str | None = None,
      primary_foreground: str | None = None,
      secondary: str | None = None,
      secondary_foreground: str | None = None,
      muted: str | None = None,
      muted_foreground: str | None = None,
      border: str | None = None,
      focus_ring: str | None = None,
      danger: str | None = None,
      success: str | None = None,
      warning: str | None = None,
      input_bg: str | None = None,
      radius_small: int | None = None,
      radius_medium: int | None = None,
  )
  ```

### 只读属性

`name` (`str`), `background`, `foreground`, `card`, `card_foreground`, `primary`, `primary_foreground`, `secondary`, `secondary_foreground`, `muted`, `muted_foreground`, `border`, `focus_ring`, `danger`, `success`, `warning`（以上均为 `Color`），以及 `radius_small` (`int`), `radius_medium` (`int`), `spacing_unit` (`int`)。

---

## `Color`

| 构造 / 方法 / 属性 | 返回类型 | 说明 |
| :--- | :--- | :--- |
| `Color(value: str)` | `Color` | 解析 `#RGB`、`#RRGGBB` 或语义色名 |
| `Color.rgb(r: int, g: int, b: int)` | `Color` | 通过 `0..=255` 三通道构造 |
| `Color.hex(value: str)` | `Color` | 显式解析十六进制色值 |
| `Color.semantic(name: str)` | `Color` | 解析当前激活主题下的语义令牌对应色值 |
| `.to_hex()` | `str` | 转为大写 `#RRGGBB` 字符串 |
| `.r` / `.g` / `.b` | `int` | 读取红、绿、蓝分量（`0..=255`） |

---

## `Spacing`

基于 `4px` 逻辑像素网格的只读类常量：

| 常量 / 方法 | 像素值 |
| :--- | :--- |
| `Spacing.UNIT` / `Spacing.XS` | `4` |
| `Spacing.SM` | `8` |
| `Spacing.MD` | `12` |
| `Spacing.LG` | `16` |
| `Spacing.XL` | `20` |
| `Spacing.XXL` | `24` |
| `Spacing.XXXL` | `32` |
| `Spacing.scale(units: int) -> int` | `units * 4` |
