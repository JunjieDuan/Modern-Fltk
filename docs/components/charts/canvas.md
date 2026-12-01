# Canvas 2D 矢量画布

通过栈帧安全的 `DrawContext` 提供抗锯齿几何绘图原语与完整鼠标/滚轮交互的自定义画布。

---

## 何时使用

- 开发节点连线编辑器、实时信号示波器、拓扑图或自定义工业组态画面。

---

## 运行效果预览

![Canvas 2D 矢量画布](../../assets/screenshots/components/canvas.png)

---

## 代码演示

- **运行命令**：`python -m examples.components.canvas`
- **独立源码**：[`examples/components/canvas.py`](https://github.com/JunjieDuan/Modern-Fltk/blob/main/examples/components/canvas.py)

```python
from __future__ import annotations

import math

from modernfltk import App, Badge, Canvas, DrawContext, Flex, SecondaryButton, Spacer, Text, Window

def build_demo(app: App) -> Window:
    _ = app
    phase = 0.6
    probe = [260, 110]

    with Window(title="Canvas 2D 矢量画布", width=660, height=340) as win:
        with Flex.column(padding=18, gap=10, fill=True):
            with Flex.row(align="center", gap=8, fill=False):
                Text("Canvas & DrawContext 2D 矢量绘图").size(18).weight("bold")
                Spacer()
                pos_badge = Badge("点击画布任意位置移动探针", variant="secondary")
                step_btn = SecondaryButton("推进相位", icon="refresh").padding((10, 4)).height(28)

            cv = Canvas(border=True).radius(8).flex(1.0)

    def render(ctx: DrawContext) -> None:
        w, h = ctx.width, ctx.height
        ctx.clear("#09090B")
        for gx in range(40, w, 48):
            ctx.line(gx, 0, gx, h, color="#18181B")
        for gy in range(32, h, 36):
            ctx.line(0, gy, w, gy, color="#18181B")

        mid = h // 2
        wave1 = [(x, int(mid - math.sin(x * 0.03 + phase) * (h * 0.30))) for x in range(12, max(24, w - 12), 4)]
        wave2 = [(x, int(mid - math.cos(x * 0.045 + phase) * (h * 0.18))) for x in range(12, max(24, w - 12), 4)]
        ctx.polyline(wave2, color="#10B981", width=2)
        ctx.polyline(wave1, color="#3B82F6", width=2)

        px, py = max(20, min(w - 20, probe[0])), max(20, min(h - 20, probe[1]))
        ctx.line(px, 8, px, h - 8, color="#F59E0B")
        ctx.circle(px, py, 6, fill="#F59E0B", border="#FFFFFF", border_width=2)
        ctx.rounded_rect(12, 10, 210, 26, radius=6, fill="#1E293B", border="#334155")
        ctx.text(f"Probe @ ({px}, {py}) | φ={phase:.1f}", 20, 14, size=11, color="#E2E8F0", mono=True)

    cv.on_draw(render)
    cv.on_click(
        lambda ev: (
            probe.__setitem__(0, int(ev.mouse_x or 200)),
            probe.__setitem__(1, int(ev.mouse_y or 100)),
            pos_badge.set_text(f"探针坐标: ({probe[0]}, {probe[1]})"),
            cv.redraw(),
        )
    )

    def advance() -> None:
        nonlocal phase
        phase += 0.5
        cv.redraw()

    step_btn.on_click(lambda _e: advance())
    return win

if __name__ == "__main__":
    app = App(theme="zinc-dark", locale="zh-CN")
    build_demo(app)
    app.run()
```

---

## API 参考

### `Canvas`

#### 构造函数

```python
Canvas(width: int | None = None, height: int | None = None, border: bool = True)
```

| 参数 | 类型 | 默认值 | 说明 |
| :--- | :--- | :--- | :--- |
| `width` | `int \| None` | `None` | 显式固定逻辑像素宽度 |
| `height` | `int \| None` | `None` | 显式固定逻辑像素高度 |
| `border` | `bool` | `True` | 是否绘制画布外边框或图形描边 |

#### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.redraw` | `.redraw()` | `Canvas` | 标记画布脏区，请求在下一帧执行 `on_draw` 重绘 |
| `.width` | `.width(width: int)` | `Canvas` | 设置固定逻辑像素宽度，返回自身支持链式调用 |
| `.height` | `.height(height: int)` | `Canvas` | 设置固定逻辑像素高度，返回自身支持链式调用 |
| `.radius` | `.radius(radius: int)` | `Canvas` | 自定义圆角逻辑像素半径 |
| `.visible` | `.visible(visible: bool = True)` | `Canvas` | 切换可见性；设为 `False` 时自动从布局流中收拢空白并重排父容器 |
| `.tooltip` | `.tooltip(text: str)` | `Canvas` | 绑定鼠标悬停圆角气泡提示文案 |
| `.flex` | `.flex(weight: float = 1.0)` | `Canvas` | 设置在父级 `Flex` 容器中的主轴弹性伸缩权重 |
| `.col_span` | `.col_span(span: int)` | `Canvas` | 设置在父级 `Grid` 网格中横向跨越的列数 |
| `.context_menu` | `.context_menu(menu: ContextMenu)` | `Canvas` | 为当前组件绑定右键上下文弹出菜单 |
| `.simulate_mouse_down` | `.simulate_mouse_down(x: int, y: int, button: str = 'left')` | `None` | 测试注入：模拟画布局部坐标鼠标按下 |
| `.simulate_mouse_move` | `.simulate_mouse_move(x: int, y: int, dragging: bool = False)` | `None` | 测试注入：模拟画布局部坐标鼠标移动/拖拽 |
| `.simulate_mouse_up` | `.simulate_mouse_up(x: int, y: int, button: str = 'left')` | `None` | 测试注入：模拟画布局部坐标鼠标释放 |
| `.simulate_wheel` | `.simulate_wheel(x: int, y: int, direction: str = 'down')` | `None` | 测试注入：模拟画布局部坐标滚轮缩放/滚动 |

#### 事件 (Events)

| 事件方法 | 返回类型 | 触发时机与载荷 |
| :--- | :--- | :--- |
| `.on_draw(callback)` | `Canvas` | 注册画布重绘回调 `Callable[[DrawContext], Any]` |
| `.on_click(callback)` | `Canvas` | 鼠标左键点击时触发 |
| `.on_mouse_down(callback)` | `Canvas` | 画布内鼠标按键按下时触发（携带局部 `mouse_x` / `mouse_y`） |
| `.on_mouse_up(callback)` | `Canvas` | 画布内鼠标按键抬起时触发 |
| `.on_mouse_move(callback)` | `Canvas` | 画布内鼠标移动或拖拽时触发 |
| `.on_wheel(callback)` | `Canvas` | 画布内滚动鼠标滚轮时触发（用于画布缩放或平移） |

#### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.bounds` | `BoundsTuple` | 组件在所属窗口内的逻辑像素矩形 `(x, y, width, height)` |
| `.id` | `str` | 组件全局唯一字符串标识符（对应 `Event.widget_id`） |

### `DrawContext`

#### 方法 (Methods)

| 方法 | 参数签名 | 返回类型 | 说明 |
| :--- | :--- | :--- | :--- |
| `.clear` | `.clear(color: ColorInput \| None = None)` | `None` | 清空全部子元素、列表项、标签或通知 |
| `.line` | `.line(x1: int, y1: int, x2: int, y2: int, color: ColorInput \| None = None, width: int = 1)` | `None` | 绘制连接 `(x1, y1)` 与 `(x2, y2)` 的抗锯齿直线 |
| `.polyline` | `.polyline(points: Sequence[tuple[int, int]], color: ColorInput \| None = None, width: int = 2, closed: bool = False)` | `None` | 绘制连续多点折线或闭合多边形 |
| `.rect` | `.rect(x: int, y: int, w: int, h: int, fill: ColorInput \| None = None, border: ColorInput \| None = None, border_width: int = 1)` | `None` | 绘制填充或描边直角矩形 |
| `.rounded_rect` | `.rounded_rect(x: int, y: int, w: int, h: int, radius: int = 6, fill: ColorInput \| None = None, border: ColorInput \| None = None)` | `None` | 绘制 4×4 超采样圆角矩形 |
| `.circle` | `.circle(cx: int, cy: int, radius: int, fill: ColorInput \| None = None, border: ColorInput \| None = None, border_width: int = 1)` | `None` | 绘制抗锯齿实心圆或圆环 |
| `.arc` | `.arc(x: int, y: int, w: int, h: int, start_deg: float, end_deg: float, color: ColorInput \| None = None, width: int = 2)` | `None` | 绘制指定起止角度的圆弧线 |
| `.pie` | `.pie(x: int, y: int, w: int, h: int, start_deg: float, end_deg: float, fill: ColorInput \| None = None)` | `None` | 绘制指定起止角度的填充扇形 |
| `.text` | `.text(content: str, x: int, y: int, w: int \| None = None, h: int \| None = None, size: int = 13, color: ColorInput \| None = None, weight: FontWeightValue = 'normal', mono: bool = False, align: TextAlignValue = 'left')` | `None` | 链式设置文本内容 |
| `.push_clip` | `.push_clip(x: int, y: int, w: int, h: int)` | `None` | 将局部矩形压入裁剪栈，限制后续绘制范围 |
| `.pop_clip` | `.pop_clip()` | `None` | 弹出栈顶局部裁剪区域 |

#### 属性 (Properties)

| 属性 | 类型 | 说明 |
| :--- | :--- | :--- |
| `.width` | `int` | 当前画布像素宽度 |
| `.height` | `int` | 当前画布像素高度 |

