"""Interactive Visual Node Graph & Signal Pipeline Editor built with ModernFltk.

Probes:
  1. Custom 2D vector graphics via Canvas + DrawContext: pan & wheel-zoom
     infinite blueprint grid, smooth rounded node cards, colored input/output
     ports, 20-segment cubic Bezier connection wires, inline node waveform
     oscilloscope previews (push_clip / pop_clip), and selection rings.
  2. Full mouse hit-testing & interaction state machine:
     - Left-drag node card -> moves node (with optional 12px grid snap)
     - Left-drag from Output Port -> live rubber-band Bezier wire -> release on
       Input Port connects wire (with automatic DAG cycle detection!)
     - Right-click Input Port -> disconnects wire; Right/Middle-drag -> pans canvas
     - Mouse wheel -> zooms viewport (0.60x .. 1.75x)
  3. Live Topological Sort & Signal Evaluation Engine:
     Propagates scalar values + 32-point waveform buffers across Constant,
     WaveGen, MathOp, ClampFilter, and OutputMonitor nodes, and auto-compiles
     the graph into syntax-highlighted Python code in CodeBlock.
  4. Rich Inspector Form: MenuBar, SplitPane, ListView, Popover, FormField,
     Input, ColorPicker, Select, NumberInput, Slider, RangeSlider, Switch,
     Checkbox, CommandPalette, and Toast.
"""

from __future__ import annotations

import math
from dataclasses import dataclass, field
from typing import Callable

from modernfltk import (
    App,
    Badge,
    Button,
    Canvas,
    Card,
    Checkbox,
    CodeBlock,
    ColorPicker,
    CommandPalette,
    ContextMenu,
    DrawContext,
    Event,
    Flex,
    FormField,
    Icon,
    Input,
    Kbd,
    ListView,
    MenuBar,
    NumberInput,
    Popover,
    PrimaryButton,
    RangeSlider,
    Scroll,
    SecondaryButton,
    Select,
    Separator,
    Slider,
    Spacer,
    Sparkline,
    SplitPane,
    StatusBar,
    Switch,
    Text,
    TitleBar,
    Toast,
    Window,
)

PORT_RADIUS = 7
HEADER_H = 30
PORT_ROW_H = 24


@dataclass
class GraphNode:
    node_id: int
    kind: str  # "constant" | "wave" | "math" | "clamp" | "output"
    title: str
    x: float
    y: float
    width: float = 188.0
    accent: str = "#3B82F6"
    in_ports: list[str] = field(default_factory=list)
    out_ports: list[str] = field(default_factory=list)
    # Editable parameters
    value: float = 1.0
    freq: float = 2.0
    op: str = "Multiply"  # "Add" | "Subtract" | "Multiply" | "Max"
    clamp_range: tuple[float, float] = (-2.0, 2.0)
    # Evaluated outputs
    out_scalar: float = 0.0
    out_wave: list[float] = field(default_factory=lambda: [0.0] * 32)

    def height(self) -> float:
        port_rows = max(len(self.in_ports), len(self.out_ports), 1)
        extra = 38.0 if self.kind in {"wave", "output"} else 22.0
        return HEADER_H + port_rows * PORT_ROW_H + extra


@dataclass
class GraphWire:
    src_node: int
    src_port: int
    dst_node: int
    dst_port: int


def _cubic_bezier_points(
    x0: float,
    y0: float,
    x1: float,
    y1: float,
    segments: int = 20,
) -> list[tuple[int, int]]:
    span = max(48.0, abs(x1 - x0) * 0.52)
    cx0, cy0 = x0 + span, y0
    cx1, cy1 = x1 - span, y1
    pts: list[tuple[int, int]] = []
    for i in range(segments + 1):
        t = i / segments
        mt = 1.0 - t
        bx = mt**3 * x0 + 3 * mt**2 * t * cx0 + 3 * mt * t**2 * cx1 + t**3 * x1
        by = mt**3 * y0 + 3 * mt**2 * t * cy0 + 3 * mt * t**2 * cy1 + t**3 * y1
        pts.append((round(bx), round(by)))
    return pts


class NodeGraphModel:
    """Topological DAG evaluator + coordinate hit-tester for the visual node graph."""

    def __init__(self) -> None:
        self.nodes: list[GraphNode] = []
        self.wires: list[GraphWire] = []
        self._next_id = 1
        self.pan_x: float = 28.0
        self.pan_y: float = 24.0
        self.zoom: float = 1.0
        self.snap_to_grid: bool = True
        self.show_minimap: bool = True
        self.selected_node_id: int | None = None
        self.reset_demo_graph()

    def reset_demo_graph(self) -> None:
        self.nodes.clear()
        self.wires.clear()
        self._next_id = 1
        self.pan_x = 18.0
        self.pan_y = 20.0
        self.zoom = 0.84

        n_wave = self.add_node("wave", "正弦信号源", 12.0, 36.0, accent="#3B82F6", value=1.8, freq=2.0)
        n_gain = self.add_node("constant", "增益系数 Gain", 12.0, 216.0, accent="#10B981", value=1.5)
        n_mul = self.add_node("math", "混频乘法器", 228.0, 108.0, accent="#8B5CF6", op="Multiply")
        n_clamp = self.add_node("clamp", "软限幅器 Clamp", 432.0, 108.0, accent="#F59E0B", clamp_range=(-2.0, 2.0))
        n_out = self.add_node("output", "主总线输出监视器", 636.0, 96.0, accent="#EC4899")
        for n in (n_wave, n_gain, n_mul, n_clamp, n_out):
            n.width = 168.0

        self.connect(n_wave.node_id, 0, n_mul.node_id, 0)
        self.connect(n_gain.node_id, 0, n_mul.node_id, 1)
        self.connect(n_mul.node_id, 0, n_clamp.node_id, 0)
        self.connect(n_clamp.node_id, 0, n_out.node_id, 0)
        self.selected_node_id = n_mul.node_id
        self.evaluate()

    def add_node(
        self,
        kind: str,
        title: str | None = None,
        x: float = 120.0,
        y: float = 120.0,
        *,
        accent: str | None = None,
        value: float = 1.0,
        freq: float = 2.0,
        op: str = "Add",
        clamp_range: tuple[float, float] = (-2.0, 2.0),
    ) -> GraphNode:
        nid = self._next_id
        self._next_id += 1
        defaults: dict[str, tuple[str, str, list[str], list[str]]] = {
            "constant": (f"常量源 #{nid}", "#10B981", [], ["Out"]),
            "wave": (f"波形发生器 #{nid}", "#3B82F6", [], ["Wave"]),
            "math": (f"数学运算 #{nid}", "#8B5CF6", ["A", "B"], ["Result"]),
            "clamp": (f"限幅滤波 #{nid}", "#F59E0B", ["Signal"], ["Clamped"]),
            "output": (f"输出监视器 #{nid}", "#EC4899", ["Input"], []),
        }
        d_title, d_acc, ins, outs = defaults.get(kind, (f"Node #{nid}", "#3B82F6", ["In"], ["Out"]))
        node = GraphNode(
            node_id=nid,
            kind=kind,
            title=title or d_title,
            x=x,
            y=y,
            accent=accent or d_acc,
            in_ports=list(ins),
            out_ports=list(outs),
            value=value,
            freq=freq,
            op=op,
            clamp_range=clamp_range,
        )
        self.nodes.append(node)
        self.selected_node_id = nid
        self.evaluate()
        return node

    def get_node(self, node_id: int | None) -> GraphNode | None:
        if node_id is None:
            return None
        for n in self.nodes:
            if n.node_id == node_id:
                return n
        return None

    def remove_node(self, node_id: int) -> bool:
        before = len(self.nodes)
        self.nodes = [n for n in self.nodes if n.node_id != node_id]
        if len(self.nodes) == before:
            return False
        self.wires = [w for w in self.wires if w.src_node != node_id and w.dst_node != node_id]
        if self.selected_node_id == node_id:
            self.selected_node_id = self.nodes[0].node_id if self.nodes else None
        self.evaluate()
        return True

    def _creates_cycle(self, src_id: int, dst_id: int) -> bool:
        if src_id == dst_id:
            return True
        # Check if src_id is reachable from dst_id
        stack = [dst_id]
        visited: set[int] = set()
        while stack:
            cur = stack.pop()
            if cur == src_id:
                return True
            if cur in visited:
                continue
            visited.add(cur)
            for w in self.wires:
                if w.src_node == cur:
                    stack.append(w.dst_node)
        return False

    def connect(self, src_node: int, src_port: int, dst_node: int, dst_port: int) -> tuple[bool, str]:
        s_node = self.get_node(src_node)
        d_node = self.get_node(dst_node)
        if s_node is None or d_node is None:
            return (False, "源或目标节点不存在")
        if not (0 <= src_port < len(s_node.out_ports)) or not (0 <= dst_port < len(d_node.in_ports)):
            return (False, "端口索引越界")
        if self._creates_cycle(src_node, dst_node):
            return (False, "拓扑保护：禁止创建有向环路 (DAG Cycle Detected)")
        # Replace any existing wire feeding the same (dst_node, dst_port)
        self.wires = [w for w in self.wires if not (w.dst_node == dst_node and w.dst_port == dst_port)]
        self.wires.append(GraphWire(src_node, src_port, dst_node, dst_port))
        self.evaluate()
        return (True, f"已连接 {s_node.title} -> {d_node.title}")

    def disconnect_input(self, dst_node: int, dst_port: int) -> bool:
        before = len(self.wires)
        self.wires = [w for w in self.wires if not (w.dst_node == dst_node and w.dst_port == dst_port)]
        if len(self.wires) != before:
            self.evaluate()
            return True
        return False

    def world_to_screen(self, wx: float, wy: float) -> tuple[float, float]:
        return (wx * self.zoom + self.pan_x, wy * self.zoom + self.pan_y)

    def screen_to_world(self, sx: float, sy: float) -> tuple[float, float]:
        return ((sx - self.pan_x) / self.zoom, (sy - self.pan_y) / self.zoom)

    def port_world_pos(self, node: GraphNode, is_output: bool, port_idx: int) -> tuple[float, float]:
        px = node.x + (node.width if is_output else 0.0)
        py = node.y + HEADER_H + 14.0 + port_idx * PORT_ROW_H
        return (px, py)

    def hit_test_port(self, sx: float, sy: float) -> tuple[int, bool, int] | None:
        """Returns (node_id, is_output, port_idx) in screen coordinates."""
        hit_r = max(10.0, PORT_RADIUS * self.zoom + 5.0)
        for node in reversed(self.nodes):
            for idx in range(len(node.out_ports)):
                wx, wy = self.port_world_pos(node, True, idx)
                px, py = self.world_to_screen(wx, wy)
                if math.hypot(sx - px, sy - py) <= hit_r:
                    return (node.node_id, True, idx)
            for idx in range(len(node.in_ports)):
                wx, wy = self.port_world_pos(node, False, idx)
                px, py = self.world_to_screen(wx, wy)
                if math.hypot(sx - px, sy - py) <= hit_r:
                    return (node.node_id, False, idx)
        return None

    def hit_test_node(self, sx: float, sy: float) -> GraphNode | None:
        wx, wy = self.screen_to_world(sx, sy)
        for node in reversed(self.nodes):
            if node.x <= wx <= node.x + node.width and node.y <= wy <= node.y + node.height():
                return node
        return None

    def topological_order(self) -> list[GraphNode]:
        id_map = {n.node_id: n for n in self.nodes}
        indeg: dict[int, int] = {n.node_id: 0 for n in self.nodes}
        adj: dict[int, list[int]] = {n.node_id: [] for n in self.nodes}
        for w in self.wires:
            if w.src_node in id_map and w.dst_node in id_map:
                adj[w.src_node].append(w.dst_node)
                indeg[w.dst_node] += 1
        ready = [nid for nid, deg in indeg.items() if deg == 0]
        ordered: list[GraphNode] = []
        while ready:
            cur = ready.pop(0)
            ordered.append(id_map[cur])
            for nxt in adj[cur]:
                indeg[nxt] -= 1
                if indeg[nxt] == 0:
                    ready.append(nxt)
        # Fallback if any orphan remained
        seen = {n.node_id for n in ordered}
        for n in self.nodes:
            if n.node_id not in seen:
                ordered.append(n)
        return ordered

    def _incoming_wave(self, dst_id: int, dst_port: int) -> list[float]:
        for w in self.wires:
            if w.dst_node == dst_id and w.dst_port == dst_port:
                src = self.get_node(w.src_node)
                if src is not None:
                    return list(src.out_wave)
        return [0.0] * 32

    def evaluate(self) -> None:
        ordered = self.topological_order()
        for node in ordered:
            if node.kind == "constant":
                node.out_wave = [round(node.value, 4)] * 32
                node.out_scalar = round(node.value, 3)
            elif node.kind == "wave":
                amp = node.value
                freq = node.freq
                node.out_wave = [
                    round(amp * math.sin((i / 31.0) * math.pi * 2.0 * freq), 4)
                    for i in range(32)
                ]
                node.out_scalar = round(max(abs(v) for v in node.out_wave), 3)
            elif node.kind == "math":
                wa = self._incoming_wave(node.node_id, 0)
                wb = self._incoming_wave(node.node_id, 1)
                res: list[float] = []
                for a, b in zip(wa, wb):
                    if node.op == "Add":
                        res.append(round(a + b, 4))
                    elif node.op == "Subtract":
                        res.append(round(a - b, 4))
                    elif node.op == "Max":
                        res.append(round(max(a, b), 4))
                    else:
                        res.append(round(a * b, 4))
                node.out_wave = res
                node.out_scalar = round(sum(abs(v) for v in res) / len(res), 3)
            elif node.kind == "clamp":
                sig = self._incoming_wave(node.node_id, 0)
                lo, hi = node.clamp_range
                node.out_wave = [round(max(lo, min(hi, v)), 4) for v in sig]
                node.out_scalar = round(max((abs(v) for v in node.out_wave), default=0.0), 3)
            else:  # output monitor
                sig = self._incoming_wave(node.node_id, 0)
                node.out_wave = sig
                rms = math.sqrt(sum(v * v for v in sig) / max(1, len(sig)))
                node.out_scalar = round(rms, 3)

    def compile_to_python(self) -> str:
        lines = [
            "# Auto-generated by ModernFltk Node Pipeline Compiler",
            "import math",
            "",
            "def evaluate_pipeline(samples: int = 32) -> dict[str, list[float]]:",
        ]
        for node in self.topological_order():
            var = f"node_{node.node_id}"
            if node.kind == "constant":
                lines.append(f"    {var} = [{node.value:.3f}] * samples  # {node.title}")
            elif node.kind == "wave":
                lines.append(
                    f"    {var} = [{node.value:.3f} * math.sin((i / (samples - 1)) * 2 * math.pi * {node.freq:.2f}) for i in range(samples)]"
                )
            elif node.kind == "math":
                src_a = next((f"node_{w.src_node}" for w in self.wires if w.dst_node == node.node_id and w.dst_port == 0), "[0.0] * samples")
                src_b = next((f"node_{w.src_node}" for w in self.wires if w.dst_node == node.node_id and w.dst_port == 1), "[0.0] * samples")
                op_sym = {"Add": "a + b", "Subtract": "a - b", "Multiply": "a * b", "Max": "max(a, b)"}.get(node.op, "a * b")
                lines.append(f"    {var} = [{op_sym} for a, b in zip({src_a}, {src_b})]  # {node.title}")
            elif node.kind == "clamp":
                src = next((f"node_{w.src_node}" for w in self.wires if w.dst_node == node.node_id and w.dst_port == 0), "[0.0] * samples")
                lo, hi = node.clamp_range
                lines.append(f"    {var} = [max({lo:.2f}, min({hi:.2f}, v)) for v in {src}]  # {node.title}")
            else:
                src = next((f"node_{w.src_node}" for w in self.wires if w.dst_node == node.node_id and w.dst_port == 0), "[0.0] * samples")
                lines.append(f"    {var} = {src}  # {node.title} (RMS={node.out_scalar:.3f})")
        out_vars = ", ".join(f"'node_{n.node_id}': node_{n.node_id}" for n in self.nodes if n.kind == "output") or "'empty': []"
        lines.append(f"    return {{{out_vars}}}")
        return "\n".join(lines)


@dataclass
class NodeEditorHandles:
    app: App
    window: Window
    model: NodeGraphModel
    canvas: Canvas
    palette_list: ListView
    title_input: Input
    color_picker: ColorPicker
    op_select: Select
    val_num: NumberInput
    freq_slider: Slider
    clamp_slider: RangeSlider
    snap_switch: Switch
    minimap_check: Checkbox
    compiled_code: CodeBlock
    output_spark: Sparkline
    cmd_palette: CommandPalette
    status_bar: StatusBar
    sync_inspector: Callable[[], None]


def build_node_editor(app: App) -> NodeEditorHandles:
    """Construct the interactive Visual Node Graph Studio and return handles."""
    model = NodeGraphModel()
    cmd_palette = CommandPalette(placeholder="输入命令添加算子节点、自动排版、重置缩放或复制编译代码...")

    # Drag interaction state
    drag_mode: list[str] = ["idle"]  # "idle" | "move_node" | "wire_drag" | "pan"
    drag_node_id: list[int | None] = [None]
    drag_offset: list[tuple[float, float]] = [(0.0, 0.0)]
    wire_src: list[tuple[int, int] | None] = [None]  # (src_node_id, src_port_idx)
    wire_cursor: list[tuple[float, float]] = [(0.0, 0.0)]
    pan_anchor: list[tuple[float, float, float, float]] = [(0.0, 0.0, 0.0, 0.0)]
    hover_port: list[tuple[int, bool, int] | None] = [None]
    updating_inspector = [False]

    with Window(
        title="ModernFltk 节点编辑器 · 可视化信号流与 DAG 编译器",
        width=1240,
        height=780,
        frameless=True,
        corner_radius=8,
    ) as win:
        win.min_size(960, 620).icon("code")

        with TitleBar(height=42, gap=8):
            Icon("code", size=16, color="primary")
            Text("ModernFltk Node Studio · 2D 矢量拓扑画布与实时编译器").size(13).weight("bold")
            zoom_badge = Badge(f"{round(model.zoom * 100)}% 缩放", variant="secondary")
            dag_badge = Badge(f"{len(model.nodes)} 节点 · {len(model.wires)} 连线", variant="success")
            Spacer()
            help_btn = Button("操作指南", variant="ghost", icon="info").padding((10, 4))
            Kbd("Ctrl+K")
            Button("命令面板", variant="ghost", icon="search").padding((10, 4)).on_click(
                lambda _e: cmd_palette.toggle(win)
            )
            theme_btn = Button("浅色", variant="ghost").padding((10, 4))

        # Top MenuBar + Main Workspace
        with Flex.column(padding=0, gap=0, fill=True):
            menubar = MenuBar()

            with SplitPane(direction="horizontal", ratio=0.73, fill=True):
                # Left + Center: Palette rail + Interactive Canvas + Compiled Code drawer
                with Flex.row(padding=0, gap=0, fill=True):
                    # Node Palette Rail
                    with Flex.column(padding=12, gap=10, width=204, fill=False):
                        Text("算子节点库 (Palette)").size(13).weight("bold")
                        palette_list = ListView(
                            items=[
                                "[~] 波形发生器 (Wave)",
                                "[#] 常量信号源 (Const)",
                                "[*] 数学运算器 (Math)",
                                "[|] 软限幅滤波 (Clamp)",
                                "[>] 输出监视器 (Out)",
                            ],
                            selected=0,
                        ).height(168)
                        add_selected_btn = PrimaryButton("添加选中节点", icon="plus")
                        reset_view_btn = SecondaryButton("重置画布视角", icon="refresh")
                        delete_node_btn = Button("删除当前节点", variant="danger", icon="trash")
                        Separator()
                        snap_sw = Switch("12px 网格磁吸对齐", checked=True)
                        minimap_cb = Checkbox("显示右下角缩略雷达", checked=True)
                        Spacer()
                        Text("主监视器实时波形:").size(12).muted()
                        out_spark = Sparkline(
                            model.nodes[-1].out_wave,
                            variant="line",
                            color="#EC4899",
                        ).height(58)

                    # Center Split: Top Canvas + Bottom Compiled Python CodeBlock
                    with SplitPane(direction="vertical", ratio=0.68, fill=True):
                        canvas = Canvas(border=True).radius(8).flex(1.0)
                        with Flex.column(padding=(10, 8, 10, 8), gap=6, fill=True):
                            with Flex.row(align="center", gap=8, fill=False):
                                Icon("terminal", size=14, color="primary")
                                Text("实时 DAG 拓扑编译产物 (Python Pipeline AST)").size(12).weight("bold")
                                Spacer()
                                rms_badge = Badge("输出 RMS: 0.000", variant="outline")
                            compiled_code = CodeBlock(
                                code=model.compile_to_python(),
                                language="python",
                                line_numbers=True,
                                font_size=12,
                            ).flex(1.0)

                # Right Pane: Live Node Property Inspector Form
                with Scroll(direction="vertical", padding=14, gap=12, fill=True):
                    Text("节点属性检查器 (Inspector)").size(15).weight("bold")
                    sel_kind_badge = Badge("选中: math", variant="default")

                    with Card(padding=12, gap=10):
                        with FormField(
                            label="节点标题",
                            description="画布顶部显示的语义化算子名称",
                            required=True,
                        ) as title_field:
                            title_in = Input(value="混频乘法器")

                        with FormField(
                            label="节点主题强调色",
                            description="自定义算子头部色带与输出导线色彩",
                        ):
                            color_pk = ColorPicker(value="#8B5CF6")

                        with FormField(
                            label="双端口数学算子 (MathOp)",
                            description="仅对 MathOp 类型节点生效",
                        ) as op_field:
                            op_sel = Select(
                                ["Multiply", "Add", "Subtract", "Max"],
                                value="Multiply",
                            )

                        with FormField(
                            label="幅值 / 常量数值 (Amplitude / Value)",
                            description="支持步进微调并即时重算下游拓扑",
                        ) as val_field:
                            val_num = NumberInput(
                                value=1.5,
                                min=-20.0,
                                max=20.0,
                                step=0.1,
                                precision=2,
                            )

                        with FormField(
                            label="波形频率 (Hz 倍频)",
                            description="拖动滑块实时观察画布内嵌示波器变化",
                        ) as freq_field:
                            freq_sl = Slider(min=0.5, max=8.0, value=2.0, step=0.25)

                        with FormField(
                            label="双拇指软限幅区间 (Clamp Low / High)",
                            description="截断超出上下界的信号峰值",
                        ) as clamp_field:
                            clamp_sl = RangeSlider(
                                min=-5.0,
                                max=5.0,
                                value=(-2.0, 2.0),
                                step=0.25,
                            )

            status_bar = StatusBar(
                "提示：左键拖拽节点移动 | 从右侧输出圆点拖向左侧输入圆点连线 | 右键点击输入圆点断开连线 | 右键拖拽平移 | 滚轮缩放"
            )

        # Popover quick guide anchored to TitleBar button
        with Popover(width=320, padding=14, gap=8) as guide_pop:
            Text("画布交互手势速查").size(14).weight("bold")
            Separator()
            Text("• 移动节点：左键按住节点卡片任意区域拖动").size(12)
            Text("• 建立连线：左键按住右侧输出端口拖至目标左侧端口").size(12)
            Text("• 断开连线：右键单击已连接的左侧输入端口").size(12)
            Text("• 画布漫游：按住鼠标右键或中键拖拽无限画布").size(12)
            Text("• 视口缩放：在画布上滚动鼠标滚轮 (60% ~ 175%)").size(12)

    help_btn.on_click(lambda _e: guide_pop.toggle_at(help_btn))

    # ==================== CANVAS 2D RENDERER ====================
    def _draw_graph(ctx: DrawContext) -> None:
        cw, ch = ctx.width, ctx.height
        is_dark = "dark" in app.theme_name
        bg_col = "#111318" if is_dark else "#F8FAFC"
        grid_col = "#272A34" if is_dark else "#CBD5E1"
        card_fill = "#1B1F2A" if is_dark else "#FFFFFF"
        card_border = "#323846" if is_dark else "#CBD5E1"
        text_main = "#F4F4F5" if is_dark else "#0F172A"
        text_muted = "#9CA3AF" if is_dark else "#64748B"

        ctx.clear(bg_col)

        # 1. Zoom/pan-aware blueprint dot grid
        step = max(14, round(24 * model.zoom))
        ox = int(model.pan_x) % step
        oy = int(model.pan_y) % step
        for gx in range(ox, cw, step):
            for gy in range(oy, ch, step):
                ctx.rect(gx, gy, 2, 2, fill=grid_col)

        # 2. Draw existing Bezier wires
        for wire in model.wires:
            s_node = model.get_node(wire.src_node)
            d_node = model.get_node(wire.dst_node)
            if s_node is None or d_node is None:
                continue
            wx0, wy0 = model.port_world_pos(s_node, True, wire.src_port)
            wx1, wy1 = model.port_world_pos(d_node, False, wire.dst_port)
            sx0, sy0 = model.world_to_screen(wx0, wy0)
            sx1, sy1 = model.world_to_screen(wx1, wy1)
            pts = _cubic_bezier_points(sx0, sy0, sx1, sy1, segments=20)
            # Soft shadow underpass + colored signal wire
            ctx.polyline(pts, color="#090B10" if is_dark else "#94A3B8", width=5)
            ctx.polyline(pts, color=s_node.accent, width=3)
            mid_pt = pts[len(pts) // 2]
            ctx.circle(mid_pt[0], mid_pt[1], 4, fill=s_node.accent)

        # 3. Draw live rubber-band wire while dragging from an output port
        if drag_mode[0] == "wire_drag" and wire_src[0] is not None:
            src_nid, src_pidx = wire_src[0]
            s_node = model.get_node(src_nid)
            if s_node is not None:
                wx0, wy0 = model.port_world_pos(s_node, True, src_pidx)
                sx0, sy0 = model.world_to_screen(wx0, wy0)
                tx, ty = wire_cursor[0]
                pts = _cubic_bezier_points(sx0, sy0, tx, ty, segments=18)
                ctx.polyline(pts, color="#FBBF24", width=3)

        # 4. Draw Node Cards
        z = model.zoom
        for node in model.nodes:
            sx, sy = model.world_to_screen(node.x, node.y)
            nw = max(80, round(node.width * z))
            nh = max(56, round(node.height() * z))
            ix, iy = round(sx), round(sy)
            rad = max(5, round(8 * z))

            is_sel = node.node_id == model.selected_node_id
            if is_sel:
                ctx.rounded_rect(ix - 2, iy - 2, nw + 4, nh + 4, radius=rad + 2, border="#38BDF8")

            ctx.rounded_rect(ix, iy, nw, nh, radius=rad, fill=card_fill, border=node.accent if is_sel else card_border)

            # Colored header band clipped cleanly to top of card
            hh = max(20, round(HEADER_H * z))
            ctx.push_clip(ix + 1, iy + 1, nw - 2, hh)
            ctx.rounded_rect(ix + 1, iy + 1, nw - 2, hh + rad, radius=rad, fill=node.accent)
            ctx.pop_clip()

            font_sz = max(10, round(12 * z))
            ctx.text(
                node.title,
                ix + round(10 * z),
                iy + round(5 * z),
                w=nw - round(20 * z),
                h=hh - 4,
                size=font_sz,
                color="#FFFFFF",
                weight="bold",
            )

            # Ports & labels
            small_sz = max(9, round(11 * z))
            for idx, pname in enumerate(node.in_ports):
                pwx, pwy = model.port_world_pos(node, False, idx)
                psx, psy = model.world_to_screen(pwx, pwy)
                is_hov = hover_port[0] == (node.node_id, False, idx)
                pr = round((PORT_RADIUS + (2 if is_hov else 0)) * z)
                ctx.circle(round(psx), round(psy), max(4, pr), fill="#22C55E" if is_hov else "#64748B", border="#FFFFFF")
                ctx.text(
                    pname,
                    ix + round(12 * z),
                    round(psy - 8 * z),
                    w=round(nw * 0.48),
                    h=round(18 * z),
                    size=small_sz,
                    color=text_main,
                )

            for idx, pname in enumerate(node.out_ports):
                pwx, pwy = model.port_world_pos(node, True, idx)
                psx, psy = model.world_to_screen(pwx, pwy)
                is_hov = hover_port[0] == (node.node_id, True, idx)
                pr = round((PORT_RADIUS + (2 if is_hov else 0)) * z)
                ctx.circle(round(psx), round(psy), max(4, pr), fill="#FBBF24" if is_hov else node.accent, border="#FFFFFF")
                ctx.text(
                    pname,
                    ix + round(nw * 0.45),
                    round(psy - 8 * z),
                    w=round(nw * 0.48),
                    h=round(18 * z),
                    size=small_sz,
                    color=text_main,
                    align="right",
                )

            # Inline footer readout or mini-oscilloscope preview
            port_rows = max(len(node.in_ports), len(node.out_ports), 1)
            fy = iy + round((HEADER_H + port_rows * PORT_ROW_H + 4) * z)
            if node.kind in {"wave", "output"} and node.out_wave:
                box_x = ix + round(10 * z)
                box_w = max(24, nw - round(20 * z))
                box_h = max(14, round(26 * z))
                ctx.rounded_rect(box_x, fy, box_w, box_h, radius=4, fill="#0D1117" if is_dark else "#F1F5F9")
                ctx.push_clip(box_x + 2, fy + 2, box_w - 4, box_h - 4)
                peak = max(1.0, max(abs(v) for v in node.out_wave))
                wave_pts: list[tuple[int, int]] = []
                for wi, wv in enumerate(node.out_wave):
                    px = box_x + 3 + round((wi / 31.0) * (box_w - 6))
                    py = fy + box_h // 2 - round((wv / peak) * (box_h * 0.38))
                    wave_pts.append((px, py))
                ctx.polyline(wave_pts, color=node.accent, width=2)
                ctx.pop_clip()
            else:
                summary = (
                    f"val = {node.value:.2f}"
                    if node.kind == "constant"
                    else (
                        f"{node.op} -> {node.out_scalar:.2f}"
                        if node.kind == "math"
                        else f"[{node.clamp_range[0]:.1f}, {node.clamp_range[1]:.1f}]"
                    )
                )
                ctx.text(
                    summary,
                    ix + round(10 * z),
                    fy - round(2 * z),
                    w=nw - round(20 * z),
                    h=round(18 * z),
                    size=small_sz,
                    color=text_muted,
                    mono=True,
                )

        # 5. Optional bottom-right radar minimap
        if model.show_minimap and cw > 280 and ch > 200 and model.nodes:
            mw, mh = 148, 92
            mx, my = cw - mw - 12, ch - mh - 12
            ctx.rounded_rect(mx, my, mw, mh, radius=6, fill="#0B0E14" if is_dark else "#E2E8F0", border=card_border)
            for n in model.nodes:
                nx = mx + 8 + round(max(0.0, min(1.0, n.x / 1020.0)) * (mw - 28))
                ny = my + 8 + round(max(0.0, min(1.0, n.y / 480.0)) * (mh - 20))
                ctx.rect(nx, ny, 16, 8, fill=n.accent)

    canvas.on_draw(_draw_graph)

    # ==================== SYNC & INSPECTOR WIRING ====================
    def _refresh_outputs_and_code() -> None:
        dag_badge.set_text(f"{len(model.nodes)} 节点 · {len(model.wires)} 连线")
        compiled_code.set_code(model.compile_to_python(), language="python")
        out_nodes = [n for n in model.nodes if n.kind == "output"]
        if out_nodes:
            out_spark.set_values(out_nodes[0].out_wave)
            rms_badge.set_text(f"输出 RMS: {out_nodes[0].out_scalar:.3f}")
        canvas.redraw()

    def sync_inspector() -> None:
        node = model.get_node(model.selected_node_id)
        updating_inspector[0] = True
        try:
            if node is None:
                sel_kind_badge.set_text("未选中节点")
                title_in.disabled(True)
                return
            title_in.disabled(False)
            sel_kind_badge.set_text(f"选中 #{node.node_id} · {node.kind}")
            title_in.set_value(node.title)
            title_field.clear_error()
            color_pk.set_value(node.accent)
            op_sel.set_value(node.op)
            val_num.set_value(node.value)
            freq_sl.set_value(node.freq)
            clamp_sl.set_value(node.clamp_range[0], node.clamp_range[1])

            op_field.visible(node.kind == "math")
            val_field.visible(node.kind in {"constant", "wave"})
            freq_field.visible(node.kind == "wave")
            clamp_field.visible(node.kind == "clamp")
        finally:
            updating_inspector[0] = False

    def _on_title_edit(_ev: Event) -> None:
        if updating_inspector[0]:
            return
        node = model.get_node(model.selected_node_id)
        if node is None:
            return
        txt = title_in.value.strip()
        if not txt:
            title_field.set_error("节点标题不能为空")
            return
        title_field.clear_error()
        node.title = txt
        _refresh_outputs_and_code()

    def _on_color_edit(_ev: Event) -> None:
        if updating_inspector[0]:
            return
        node = model.get_node(model.selected_node_id)
        if node is not None:
            node.accent = color_pk.value
            canvas.redraw()

    def _on_op_edit(_ev: Event) -> None:
        if updating_inspector[0]:
            return
        node = model.get_node(model.selected_node_id)
        if node is not None and op_sel.value:
            node.op = op_sel.value
            model.evaluate()
            _refresh_outputs_and_code()

    def _on_val_edit(_ev: Event) -> None:
        if updating_inspector[0]:
            return
        node = model.get_node(model.selected_node_id)
        if node is not None:
            node.value = val_num.value
            model.evaluate()
            _refresh_outputs_and_code()

    def _on_freq_edit(_ev: Event) -> None:
        if updating_inspector[0]:
            return
        node = model.get_node(model.selected_node_id)
        if node is not None:
            node.freq = freq_sl.value
            model.evaluate()
            _refresh_outputs_and_code()

    def _on_clamp_edit(_ev: Event) -> None:
        if updating_inspector[0]:
            return
        node = model.get_node(model.selected_node_id)
        if node is not None:
            node.clamp_range = clamp_sl.value
            model.evaluate()
            _refresh_outputs_and_code()

    title_in.on_change(_on_title_edit)
    color_pk.on_change(_on_color_edit)
    op_sel.on_change(_on_op_edit)
    val_num.on_change(_on_val_edit)
    freq_sl.on_change(_on_freq_edit)
    clamp_sl.on_change(_on_clamp_edit)

    def _on_minimap_toggle(_ev: Event) -> None:
        model.show_minimap = minimap_cb.checked
        canvas.redraw()

    snap_sw.on_change(lambda _e: setattr(model, "snap_to_grid", snap_sw.checked))
    minimap_cb.on_change(_on_minimap_toggle)

    # ==================== CANVAS MOUSE & WHEEL INTERACTIONS ====================
    def _on_canvas_down(ev: Event) -> None:
        sx = float(ev.mouse_x or 0)
        sy = float(ev.mouse_y or 0)
        btn = str(ev.value or "left")

        port_hit = model.hit_test_port(sx, sy)
        if btn == "right" and port_hit is not None and not port_hit[1]:
            if model.disconnect_input(port_hit[0], port_hit[2]):
                _refresh_outputs_and_code()
                status_bar.set_text("已断开输入端口连线")
            return

        if btn in {"right", "middle"}:
            drag_mode[0] = "pan"
            pan_anchor[0] = (sx, sy, model.pan_x, model.pan_y)
            return

        if port_hit is not None and port_hit[1]:
            # Start dragging a new wire from output port
            drag_mode[0] = "wire_drag"
            wire_src[0] = (port_hit[0], port_hit[2])
            wire_cursor[0] = (sx, sy)
            canvas.redraw()
            return

        hit_node = model.hit_test_node(sx, sy)
        if hit_node is not None:
            model.selected_node_id = hit_node.node_id
            # Bring clicked node to visual front
            model.nodes.remove(hit_node)
            model.nodes.append(hit_node)
            wx, wy = model.screen_to_world(sx, sy)
            drag_mode[0] = "move_node"
            drag_node_id[0] = hit_node.node_id
            drag_offset[0] = (wx - hit_node.x, wy - hit_node.y)
            sync_inspector()
            canvas.redraw()
        else:
            drag_mode[0] = "pan"
            pan_anchor[0] = (sx, sy, model.pan_x, model.pan_y)

    def _on_canvas_move(ev: Event) -> None:
        sx = float(ev.mouse_x or 0)
        sy = float(ev.mouse_y or 0)
        prev_hov = hover_port[0]
        hover_port[0] = model.hit_test_port(sx, sy)

        if drag_mode[0] == "move_node" and drag_node_id[0] is not None:
            node = model.get_node(drag_node_id[0])
            if node is not None:
                wx, wy = model.screen_to_world(sx, sy)
                nx = wx - drag_offset[0][0]
                ny = wy - drag_offset[0][1]
                if model.snap_to_grid:
                    nx = round(nx / 12.0) * 12.0
                    ny = round(ny / 12.0) * 12.0
                node.x = nx
                node.y = ny
                canvas.redraw()
        elif drag_mode[0] == "wire_drag":
            wire_cursor[0] = (sx, sy)
            canvas.redraw()
        elif drag_mode[0] == "pan":
            ax, ay, ox, oy = pan_anchor[0]
            model.pan_x = ox + (sx - ax)
            model.pan_y = oy + (sy - ay)
            canvas.redraw()
        elif hover_port[0] != prev_hov:
            canvas.redraw()

    def _on_canvas_up(ev: Event) -> None:
        sx = float(ev.mouse_x or 0)
        sy = float(ev.mouse_y or 0)
        if drag_mode[0] == "wire_drag" and wire_src[0] is not None:
            target = model.hit_test_port(sx, sy)
            if target is not None and not target[1]:
                ok, msg = model.connect(wire_src[0][0], wire_src[0][1], target[0], target[2])
                status_bar.set_text(msg)
                if not ok:
                    Toast.show(win, msg, variant="warning")
                else:
                    _refresh_outputs_and_code()
            wire_src[0] = None
            canvas.redraw()
        drag_mode[0] = "idle"
        drag_node_id[0] = None

    def _on_canvas_wheel(ev: Event) -> None:
        factor = 1.12 if ev.value == "up" else (1.0 / 1.12)
        new_z = round(max(0.60, min(1.75, model.zoom * factor)), 2)
        if new_z != model.zoom:
            sx = float(ev.mouse_x or 240)
            sy = float(ev.mouse_y or 180)
            wx, wy = model.screen_to_world(sx, sy)
            model.zoom = new_z
            model.pan_x = sx - wx * new_z
            model.pan_y = sy - wy * new_z
            zoom_badge.set_text(f"{round(new_z * 100)}% 缩放")
            canvas.redraw()

    canvas.on_mouse_down(_on_canvas_down)
    canvas.on_mouse_move(_on_canvas_move)
    canvas.on_mouse_up(_on_canvas_up)
    canvas.on_wheel(_on_canvas_wheel)

    # Palette & Menu actions
    kind_order = ["wave", "constant", "math", "clamp", "output"]

    def _spawn_node_of_kind(kind: str) -> None:
        offset = (len(model.nodes) % 6) * 28.0
        model.add_node(kind, x=140.0 + offset, y=84.0 + offset)
        sync_inspector()
        _refresh_outputs_and_code()

    add_selected_btn.on_click(
        lambda _e: _spawn_node_of_kind(kind_order[palette_list.selected_index or 0])
    )

    def _reset_viewport() -> None:
        model.pan_x = 28.0
        model.pan_y = 24.0
        model.zoom = 1.0
        zoom_badge.set_text("100% 缩放")
        canvas.redraw()

    reset_view_btn.on_click(lambda _e: _reset_viewport())

    def _delete_selected() -> None:
        if model.selected_node_id is not None and model.remove_node(model.selected_node_id):
            sync_inspector()
            _refresh_outputs_and_code()
            Toast.show(win, "已移除选中算子节点及关联连线", variant="info")

    delete_node_btn.on_click(lambda _e: _delete_selected())

    def _reset_demo(_ev: Event) -> None:
        model.reset_demo_graph()
        _reset_viewport()
        sync_inspector()
        _refresh_outputs_and_code()
        Toast.show(win, "已恢复五节点混频限幅示例拓扑", variant="success")

    def _copy_compiled(_ev: Event) -> None:
        App.clipboard_set(model.compile_to_python())
        Toast.show(win, "已将生成的 Python 拓扑代码复制到系统剪贴板", variant="success")

    menubar.add("文件/恢复默认演示拓扑", _reset_demo, shortcut="Ctrl+R")
    menubar.add("文件/复制编译 Python 代码", _copy_compiled, shortcut="Ctrl+Shift+C")
    menubar.add("节点/添加波形发生器 (WaveGen)", lambda _e: _spawn_node_of_kind("wave"))
    menubar.add("节点/添加常量源 (Constant)", lambda _e: _spawn_node_of_kind("constant"))
    menubar.add("节点/添加数学运算器 (MathOp)", lambda _e: _spawn_node_of_kind("math"))
    menubar.add("节点/添加软限幅器 (Clamp)", lambda _e: _spawn_node_of_kind("clamp"))
    menubar.add("节点/添加输出监视器 (Monitor)", lambda _e: _spawn_node_of_kind("output"))
    menubar.add("视图/重置 100% 视口与平移", lambda _e: _reset_viewport())

    cmenu = ContextMenu()
    cmenu.add("在此新增数学运算节点", lambda _e: _spawn_node_of_kind("math"))
    cmenu.add("在此新增常量信号源", lambda _e: _spawn_node_of_kind("constant"))
    cmenu.separator()
    cmenu.add("重置视口缩放", lambda _e: _reset_viewport())

    def _toggle_theme() -> None:
        nxt = "zinc-light" if "dark" in app.theme_name else "zinc-dark"
        app.set_theme(nxt)
        theme_btn.set_text("深色" if "light" in nxt else "浅色")
        canvas.redraw()

    theme_btn.on_click(lambda _e: _toggle_theme())

    cmd_palette.add("node.wave", "新增算子：波形发生器 (WaveGen)", lambda _e: _spawn_node_of_kind("wave"), group="算子", icon="activity")
    cmd_palette.add("node.math", "新增算子：双端口数学运算器 (MathOp)", lambda _e: _spawn_node_of_kind("math"), group="算子", icon="plus")
    cmd_palette.add("node.clamp", "新增算子：软限幅滤波器 (Clamp)", lambda _e: _spawn_node_of_kind("clamp"), group="算子", icon="filter")
    cmd_palette.add("graph.reset", "画布：恢复默认五节点混频拓扑", _reset_demo, group="画布", icon="refresh", shortcut="Ctrl+R")
    cmd_palette.add("graph.copy", "编译器：复制生成的 Python 代码", _copy_compiled, group="编译器", icon="copy")
    cmd_palette.add("view.theme", "外观：切换深色 / 浅色画布主题", lambda _e: _toggle_theme(), group="外观")
    cmd_palette.bind_shortcut(win, "Ctrl+K")

    sync_inspector()
    _refresh_outputs_and_code()

    return NodeEditorHandles(
        app=app,
        window=win,
        model=model,
        canvas=canvas,
        palette_list=palette_list,
        title_input=title_in,
        color_picker=color_pk,
        op_select=op_sel,
        val_num=val_num,
        freq_slider=freq_sl,
        clamp_slider=clamp_sl,
        snap_switch=snap_sw,
        minimap_check=minimap_cb,
        compiled_code=compiled_code,
        output_spark=out_spark,
        cmd_palette=cmd_palette,
        status_bar=status_bar,
        sync_inspector=sync_inspector,
    )


def main() -> None:
    app = App(theme="zinc-dark", locale="zh-CN")
    build_node_editor(app)
    app.run()


if __name__ == "__main__":
    main()
