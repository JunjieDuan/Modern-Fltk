"""Windows 11-style Task Manager & 100k Kernel Event Auditor built with ModernFltk.

Probes:
  1. Real-time OS telemetry (Win32 ctypes GlobalMemoryStatusEx / GetSystemTimes +
     cross-platform synthetic fallback) driving StatCard, LineChart, Gauge,
     DonutChart, BarChart, and Sparkline via App.every() Timer.
  2. Interactive Process Table (DataGrid) with Search Input, ComboBox category
     filter, RangeSlider CPU% filter, inline priority cell editing, ContextMenu,
     and slide-out right Drawer process inspector.
  3. Massive-data virtualization probe: 100,000-row Kernel Audit Log DataGrid
     with sub-millisecond O(1) viewport rendering, Breadcrumb, Pagination, and
     built-in latency benchmark.
  4. Startup & Services governance using TreeView, Accordion, Collapsible, and Switch.
  5. Desktop shell integration: frameless rounded Window, custom TitleBar,
     collapsible Sidebar, CommandPalette (Ctrl+K), SystemTray, and App.spawn
     background OS process snapshot scanner.
"""

from __future__ import annotations

import ctypes
import math
import os
import subprocess
import sys
import time
from dataclasses import dataclass, field
from typing import Callable

from modernfltk import (
    Accordion,
    Alert,
    App,
    Badge,
    BarChart,
    Breadcrumb,
    Button,
    Card,
    CodeBlock,
    Collapsible,
    ComboBox,
    CommandPalette,
    ContextMenu,
    DataGrid,
    DonutChart,
    Drawer,
    Event,
    Flex,
    Gauge,
    Grid,
    Icon,
    Input,
    Kbd,
    LineChart,
    Pagination,
    PrimaryButton,
    ProgressBar,
    RangeSlider,
    Scroll,
    SecondaryButton,
    SegmentedControl,
    Separator,
    Sidebar,
    Spacer,
    Sparkline,
    SplitPane,
    StatCard,
    StatusBar,
    Switch,
    SystemTray,
    Tab,
    Table,
    Tabs,
    TaskContext,
    Text,
    TitleBar,
    Toast,
    TreeView,
    Window,
)


@dataclass
class ProcessEntry:
    pid: int
    name: str
    category: str
    priority: str
    cpu_pct: float
    mem_mb: float
    threads: int
    status: str
    cmdline: str
    history: list[float] = field(default_factory=list)


def _seed_processes() -> list[ProcessEntry]:
    specs: list[tuple[int, str, str, str, float, float, int, str, str]] = [
        (4120, "python.exe", "应用进程", "High", 14.8, 312.4, 18, "Running", "python examples/task_manager.py --live"),
        (8840, "rust-analyzer.exe", "开发工具", "Normal", 28.4, 1480.0, 32, "Running", "rust-analyzer --log-file target/ra.log"),
        (6312, "Code.exe", "应用进程", "Normal", 9.6, 920.5, 44, "Running", "Code.exe --unity-launch D:\\codes\\rust\\Modern-Fltk"),
        (1904, "dwm.exe", "系统核心", "High", 4.2, 168.0, 14, "Running", "C:\\Windows\\System32\\dwm.exe"),
        (5528, "cargo.exe", "开发工具", "AboveNormal", 36.5, 640.2, 24, "Running", "cargo build --release --target x86_64-pc-windows-msvc"),
        (2216, "postgres.exe", "后台服务", "Normal", 3.1, 412.8, 12, "Running", "postgres -D C:\\pgdata\\16"),
        (7712, " msedgewebview2.exe".strip(), "应用进程", "BelowNormal", 6.4, 534.0, 29, "Running", "msedgewebview2.exe --type=renderer"),
        (984, "svchost.exe (netsvcs)", "系统核心", "Normal", 1.2, 94.6, 21, "Running", "C:\\Windows\\System32\\svchost.exe -k netsvcs"),
        (3392, "ollama.exe", "AI 引擎", "High", 42.0, 3890.0, 28, "Running", "ollama serve --host 127.0.0.1:11434"),
        (4908, "node.exe", "开发工具", "Normal", 5.3, 286.4, 11, "Running", "node scripts/dev-proxy.mjs"),
        (1120, "explorer.exe", "系统核心", "Normal", 2.4, 215.0, 52, "Running", "C:\\Windows\\explorer.exe"),
        (6044, "redis-server.exe", "后台服务", "Normal", 0.9, 64.2, 6, "Running", "redis-server --port 6379"),
        (7180, "pytest.exe", "开发工具", "Normal", 18.2, 198.5, 8, "Suspended", "pytest -v tests/"),
        (8420, "qdrant.exe", "AI 引擎", "Normal", 7.8, 742.0, 16, "Running", "qdrant --config-path config/production.yaml"),
    ]
    entries: list[ProcessEntry] = []
    for idx, (pid, name, cat, prio, cpu, mem, th, status, cmd) in enumerate(specs):
        hist = [
            round(max(0.2, min(99.0, cpu + math.sin(step * 0.5 + idx) * (cpu * 0.25 + 1.5))), 1)
            for step in range(20)
        ]
        entries.append(
            ProcessEntry(
                pid=pid,
                name=name,
                category=cat,
                priority=prio,
                cpu_pct=cpu,
                mem_mb=mem,
                threads=th,
                status=status,
                cmdline=cmd,
                history=hist,
            )
        )
    return entries


class _WinMemoryStatusEx(ctypes.Structure):
    _fields_ = [
        ("dwLength", ctypes.c_ulong),
        ("dwMemoryLoad", ctypes.c_ulong),
        ("ullTotalPhys", ctypes.c_ulonglong),
        ("ullAvailPhys", ctypes.c_ulonglong),
        ("ullTotalPageFile", ctypes.c_ulonglong),
        ("ullAvailPageFile", ctypes.c_ulonglong),
        ("ullTotalVirtual", ctypes.c_ulonglong),
        ("ullAvailVirtual", ctypes.c_ulonglong),
        ("sullAvailExtendedVirtual", ctypes.c_ulonglong),
    ]


class _FileTime(ctypes.Structure):
    _fields_ = [("dwLowDateTime", ctypes.c_ulong), ("dwHighDateTime", ctypes.c_ulong)]


class OsTelemetrySampler:
    """Zero-dependency Win32 ctypes CPU/RAM sampler with deterministic fallback."""

    def __init__(self, live_os: bool = True) -> None:
        self.live_os = live_os and sys.platform == "win32"
        self._prev_idle: int = 0
        self._prev_kernel: int = 0
        self._prev_user: int = 0
        self._tick: int = 0

    def sample(self) -> tuple[float, float, float, float]:
        """Returns (cpu_pct, mem_pct, used_gb, total_gb)."""
        self._tick += 1
        if self.live_os:
            try:
                mem = _WinMemoryStatusEx()
                mem.dwLength = ctypes.sizeof(_WinMemoryStatusEx)
                windll = getattr(ctypes, "windll", None)
                if windll is not None and windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(mem)):
                    total_gb = max(1.0, mem.ullTotalPhys / (1024.0**3))
                    avail_gb = mem.ullAvailPhys / (1024.0**3)
                    used_gb = max(0.1, total_gb - avail_gb)
                    mem_pct = float(mem.dwMemoryLoad)

                    idle_ft = _FileTime()
                    kernel_ft = _FileTime()
                    user_ft = _FileTime()
                    cpu_pct = 24.0
                    if windll.kernel32.GetSystemTimes(
                        ctypes.byref(idle_ft),
                        ctypes.byref(kernel_ft),
                        ctypes.byref(user_ft),
                    ):
                        idle = (idle_ft.dwHighDateTime << 32) | idle_ft.dwLowDateTime
                        kernel = (kernel_ft.dwHighDateTime << 32) | kernel_ft.dwLowDateTime
                        user = (user_ft.dwHighDateTime << 32) | user_ft.dwLowDateTime
                        if self._prev_kernel > 0:
                            d_idle = max(0, idle - self._prev_idle)
                            d_total = max(1, (kernel - self._prev_kernel) + (user - self._prev_user))
                            cpu_pct = round(max(1.0, min(100.0, (1.0 - d_idle / d_total) * 100.0)), 1)
                        self._prev_idle = idle
                        self._prev_kernel = kernel
                        self._prev_user = user
                    return (cpu_pct, mem_pct, round(used_gb, 1), round(total_gb, 1))
            except Exception:
                pass

        # Deterministic smooth telemetry wave for non-Windows or headless probes
        phase = self._tick * 0.35
        cpu_pct = round(32.0 + 18.5 * math.sin(phase) + 6.0 * math.cos(phase * 2.1), 1)
        total_gb = 32.0
        used_gb = round(18.4 + 2.2 * math.sin(phase * 0.4), 1)
        mem_pct = round((used_gb / total_gb) * 100.0, 1)
        return (cpu_pct, mem_pct, used_gb, total_gb)


def _scan_os_processes_worker(ctx: TaskContext, limit: int = 28) -> list[ProcessEntry]:
    """Background worker executed via App.spawn() so subprocess I/O never blocks GUI."""
    ctx.report(0.15, "正在调用系统进程快照接口...")
    if sys.platform == "win32":
        try:
            proc = subprocess.run(
                ["tasklist", "/FO", "CSV", "/NH"],
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                timeout=4.0,
                creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
            )
            lines = [ln.strip() for ln in proc.stdout.splitlines() if ln.strip()]
            parsed: list[ProcessEntry] = []
            for idx, ln in enumerate(lines[:limit]):
                if ctx.is_cancelled:
                    return []
                parts = [p.strip('"') for p in ln.split('","')]
                if len(parts) >= 5:
                    name = parts[0]
                    try:
                        pid = int(parts[1])
                    except ValueError:
                        pid = 1000 + idx
                    mem_digits = "".join(ch for ch in parts[4] if ch.isdigit())
                    mem_mb = round((int(mem_digits) if mem_digits else 4096) / 1024.0, 1)
                    cpu_est = round(((pid * 7 + idx * 13) % 380) / 10.0 + 0.4, 1)
                    cat = (
                        "系统核心"
                        if name.lower() in {"svchost.exe", "dwm.exe", "explorer.exe", "lsass.exe", "csrss.exe"}
                        else ("开发工具" if any(k in name.lower() for k in ("python", "code", "rust", "cargo", "git", "node")) else "后台服务")
                    )
                    parsed.append(
                        ProcessEntry(
                            pid=pid,
                            name=name,
                            category=cat,
                            priority="Normal",
                            cpu_pct=cpu_est,
                            mem_mb=mem_mb,
                            threads=6 + (pid % 28),
                            status="Running",
                            cmdline=f"{name} (PID {pid}, Session {parts[2]})",
                            history=[round(max(0.2, cpu_est + math.sin(s * 0.4 + idx) * 3.0), 1) for s in range(20)],
                        )
                    )
                if idx % 6 == 0:
                    ctx.report(min(0.92, 0.2 + idx / max(1, limit) * 0.75), f"已解析 {idx + 1} 个系统进程...")
            if parsed:
                parsed.sort(key=lambda item: item.mem_mb, reverse=True)
                ctx.report(1.0, f"系统快照完成（共载入 {len(parsed)} 个活跃进程）")
                return parsed
        except Exception:
            pass

    time.sleep(0.05)
    fallback = _seed_processes()
    ctx.report(1.0, f"已载入 {len(fallback)} 个基准进程")
    return fallback


KERNEL_SUBSYSTEMS = ("NtKernel", "Win32kGui", "TcpIpStack", "NvmeStor", "DwmCompositor", "PyO3Bridge", "FltkRender", "SecAudit")
KERNEL_LEVELS = ("INFO", "INFO", "INFO", "WARN", "INFO", "AUDIT", "TRACE", "ERROR")
KERNEL_ACTIONS = (
    "ContextSwitch committed on core #{core} (quantum=15.6ms)",
    "VirtualAlloc reserved 4096 KB page-aligned arena",
    "IOCP completion packet dequeued (bytes={bytes}, latency=0.{lat}ms)",
    "DWM framefence signaled vblank #{seq} without tearing",
    "ETW syscall probe NtQuerySystemInformation completed",
    "Socket loopback frame dispatched 127.0.0.1:{port} -> ACK",
    "NVMe queue #2 scatter-gather DMA flush ({bytes} B)",
    "FLTK Damage::Child dirty-rect clipped cleanly",
)


@dataclass
class TaskManagerHandles:
    app: App
    window: Window
    sidebar: Sidebar
    tabs: Tabs
    search_input: Input
    category_combo: ComboBox
    cpu_range: RangeSlider
    process_grid: DataGrid
    audit_grid: DataGrid
    audit_pagination: Pagination
    audit_breadcrumb: Breadcrumb
    bench_badge: Badge
    stat_cpu: StatCard
    stat_mem: StatCard
    stat_procs: StatCard
    stat_events: StatCard
    line_chart: LineChart
    mem_gauge: Gauge
    mem_donut: DonutChart
    top_bar: BarChart
    service_tree: TreeView
    inspector_drawer: Drawer
    inspector_code: CodeBlock
    inspector_spark: Sparkline
    cmd_palette: CommandPalette
    status_bar: StatusBar
    processes: list[ProcessEntry]
    visible_indices: list[int]
    tick_once: Callable[[], None]
    run_100k_benchmark: Callable[[], float]
    refresh_process_filter: Callable[[], None]


def build_task_manager(
    app: App,
    *,
    enable_tray: bool = False,
    live_os: bool = True,
    enable_timer: bool = True,
) -> TaskManagerHandles:
    """Construct the Task Manager window and return testable handles."""
    processes: list[ProcessEntry] = _seed_processes()
    visible_indices: list[int] = list(range(len(processes)))
    sampler = OsTelemetrySampler(live_os=live_os)

    audit_total_rows = 100_000
    audit_level_filter: list[str] = ["ALL"]
    tick_counter = [20]
    paused = [False]
    selected_proc_pos = [0]

    cpu_series = [26.0 + 10.0 * math.sin(i * 0.35) for i in range(24)]
    mem_series = [56.0 + 4.0 * math.cos(i * 0.25) for i in range(24)]
    time_labels = [f"-{(24 - i)}s" for i in range(24)]

    cmd_palette = CommandPalette(placeholder="输入命令跳转工作区、切换主题、扫描进程或运行十万行基准...")

    with Window(
        title="ModernFltk 系统任务管理器",
        width=1180,
        height=760,
        frameless=True,
        corner_radius=8,
    ) as win:
        win.min_size(920, 600).icon("activity")

        # 1. Frameless TitleBar (direct child of Window)
        with TitleBar(height=42, gap=8):
            Icon("activity", size=16, color="primary")
            Text("ModernFltk 任务管理器 · 系统遥测与十万级审计台").size(13).weight("bold")
            Spacer()
            live_badge = Badge("实时采集中 · 1.0s", variant="success")
            Spacer(size=6)
            speed_seg = SegmentedControl(
                ["0.5s", "1.0s", "2.0s", "暂停"],
                value="1.0s",
            )
            Spacer(size=6)
            Kbd("Ctrl+K")
            Button("命令", variant="ghost", icon="search").padding((10, 4)).on_click(
                lambda _e: cmd_palette.toggle(win)
            )
            theme_btn = Button("浅色", variant="ghost").padding((10, 4))

        with Flex.column(padding=0, gap=0, fill=True):

            # 2. Main Body: Collapsible Sidebar + Content Workspace
            with Flex.row(padding=0, gap=0, fill=True).flex(1.0):
                sidebar = (
                    Sidebar(width=208, collapsed_width=56)
                    .section("核心监控")
                    .item("processes", "进程管理", icon="layers", badge=str(len(processes)))
                    .item("performance", "性能遥测", icon="activity")
                    .item("audit_log", "十万级内核日志", icon="file", badge="100K")
                    .section("系统治理")
                    .item("services", "服务与启动项", icon="settings")
                    .footer_item("scan_os", "扫描本机进程", icon="refresh")
                )

                with Flex.column(padding=(16, 12, 16, 12), gap=10, fill=True).flex(1.0):
                    # Compact top workspace Tabs (synced with Sidebar)
                    with Tabs(active=0, fill=True) as main_tabs:
                        # ==================== TAB 0: PROCESSES ====================
                        with Tab("进程管理", padding=10, gap=10):
                            with Card(padding=12, gap=10):
                                with Flex.row(gap=8, align="center", fill=False):
                                    search_in = (
                                        Input(placeholder="搜索进程 / PID...")
                                        .width(184)
                                    )
                                    cat_combo = ComboBox(
                                        ["全部分类", "系统核心", "开发工具", "应用进程", "AI 引擎", "后台服务"],
                                        value="全部分类",
                                        clearable=False,
                                    ).width(140)
                                    Text("CPU:").size(12).muted()
                                    cpu_range = RangeSlider(
                                        min=0.0,
                                        max=100.0,
                                        value=(0.0, 100.0),
                                        step=1.0,
                                    ).width(132)
                                    cpu_range_lbl = Badge("0% - 100%", variant="outline")
                                    Spacer()
                                    scan_btn = SecondaryButton("异步刷新进程").padding((10, 6))
                                    inspect_btn = PrimaryButton("检查选中进程").padding((10, 6))

                                scan_progress = ProgressBar(value=100.0).height(6).visible(False)

                            proc_menu = ContextMenu()
                            proc_grid = (
                                DataGrid(
                                    headers=[
                                        "PID",
                                        "进程名称",
                                        "分类",
                                        "优先级 (双击可改)",
                                        "CPU %",
                                        "内存 (MB)",
                                        "线程数",
                                        "状态",
                                    ],
                                    editable_columns=[3],
                                    sortable=True,
                                )
                                .column_editors(
                                    {3: ["Realtime", "High", "AboveNormal", "Normal", "BelowNormal", "Low"]}
                                )
                                .column_weights([0.8, 1.8, 1.1, 1.4, 0.9, 1.1, 0.8, 1.0])
                                .context_menu(proc_menu)
                                .flex(1.0)
                            )

                        # ==================== TAB 1: PERFORMANCE ====================
                        with Tab("性能遥测", padding=10, gap=12):
                            with Scroll(direction="vertical", gap=12, fill=True):
                                with Grid(columns=4, gap=12):
                                    stat_cpu = StatCard(
                                        title="CPU 总利用率",
                                        value=f"{cpu_series[-1]:.1f}%",
                                        delta="+1.8% 实时波动",
                                        trend="up",
                                        subtitle=f"逻辑核心: {os.cpu_count() or 8} Threads",
                                        icon="activity",
                                        sparkline=cpu_series[-16:],
                                    )
                                    stat_mem = StatCard(
                                        title="物理内存占用",
                                        value="18.4 / 32.0 GB",
                                        delta="57.5% 已提交",
                                        trend="neutral",
                                        subtitle="DDR5 双通道工作集",
                                        icon="layers",
                                        sparkline=mem_series[-16:],
                                    )
                                    stat_procs = StatCard(
                                        title="活跃受控进程",
                                        value=str(len(processes)),
                                        delta="零僵尸句柄",
                                        trend="down",
                                        subtitle="双击行可在线调优优先级",
                                        icon="check",
                                    )
                                    stat_events = StatCard(
                                        title="虚拟审计缓冲区",
                                        value="100,000 行",
                                        delta="O(1) 视口裁剪",
                                        trend="up",
                                        subtitle="仅绘制可见 ~20 行零卡顿",
                                        icon="database",
                                    )

                                with SplitPane(direction="horizontal", ratio=0.64, height=270, fill=False):
                                    line_chart = LineChart(
                                        labels=time_labels,
                                        series=[
                                            ("CPU %", cpu_series, "#3B82F6"),
                                            ("内存 %", mem_series, "#10B981"),
                                        ],
                                        title="CPU 与内存实时负载曲线 (60 秒滚动窗口)",
                                        y_min=0.0,
                                        y_max=100.0,
                                        area=True,
                                        show_points=False,
                                    )
                                    with Card(padding=12, gap=8):
                                        Text("物理内存压力仪表盘").size(13).weight("bold")
                                        mem_gauge = Gauge(
                                            value=mem_series[-1],
                                            min=0.0,
                                            max=100.0,
                                            unit="%",
                                            label="Memory Load",
                                            thresholds=(65.0, 85.0),
                                        ).height(210)

                                with Grid(columns=2, gap=12):
                                    mem_donut = DonutChart(
                                        slices=[
                                            ("应用独占工作集", 14.2, "#3B82F6"),
                                            ("系统内核与驱动", 4.2, "#8B5CF6"),
                                            ("文件缓存可回收", 6.8, "#F59E0B"),
                                            ("空闲可用内存", 6.8, "#10B981"),
                                        ],
                                        title="物理内存结构分布 (GB)",
                                        center_text="32.0 GB",
                                        center_subtext="总装机容量",
                                    ).height(240)

                                    top_bar = BarChart(
                                        categories=[p.name[:14] for p in processes[:6]],
                                        values=[p.mem_mb for p in processes[:6]],
                                        title="Top 6 内存占用进程排行 (MB)",
                                        orientation="horizontal",
                                        color="#6366F1",
                                    ).height(240)

                        # ==================== TAB 2: 100K AUDIT LOG ====================
                        with Tab("十万级内核日志", padding=10, gap=10):
                            with Card(padding=12, gap=8):
                                with Flex.row(gap=10, align="center", fill=False):
                                    audit_bc = Breadcrumb(["系统内核", "ETW 环形缓冲", "全部级别 (100,000 条)"])
                                    Spacer()
                                    level_seg = SegmentedControl(
                                        ["ALL", "INFO", "WARN", "ERROR"],
                                        value="ALL",
                                    )
                                    bench_badge = Badge("待测速", variant="secondary")
                                    bench_btn = PrimaryButton("运行十万行渲染基准").padding((12, 6))

                            audit_grid = (
                                DataGrid(
                                    headers=["事件序号", "高精度时间戳", "内核子系统", "级别", "事件载荷详情"],
                                    sortable=False,
                                    row_numbers=True,
                                )
                                .column_weights([0.9, 1.2, 1.2, 0.7, 3.4])
                                .column_badges(
                                    3,
                                    {
                                        "INFO": "info",
                                        "WARN": "warning",
                                        "ERROR": "danger",
                                        "AUDIT": "success",
                                        "TRACE": "outline",
                                    },
                                )
                                .flex(1.0)
                            )

                            with Flex.row(gap=10, align="center", fill=False):
                                Text("分页快速跳转 (每页 1,000 条，直达十万行任意偏移):").size(12).muted()
                                Spacer()
                                audit_page = Pagination(total=audit_total_rows, page_size=1000, page=1)

                        # ==================== TAB 3: SERVICES & STARTUP ====================
                        with Tab("服务与启动项", padding=10, gap=12):
                            with SplitPane(direction="horizontal", ratio=0.46, fill=True):
                                with Card(padding=12, gap=8):
                                    Text("Windows / 守护服务依赖拓扑树").size(14).weight("bold")
                                    Text("点击任意服务节点查看下级依赖守护模块").size(12).muted()
                                    service_tree = TreeView(
                                        items=[
                                            "SystemRoot/RpcSs (远程过程调用)/DcomLaunch",
                                            "SystemRoot/RpcSs (远程过程调用)/Winmgmt (WMI 遥测)",
                                            "SystemRoot/Tcpip (网络协议栈)/DhcpClient",
                                            "SystemRoot/Tcpip (网络协议栈)/Dnscache",
                                            "ModernFltkRuntime/GuiEventLoop/OverlayHost",
                                            "ModernFltkRuntime/GuiEventLoop/TaskRunnerPool",
                                            "AIStack/OllamaDaemon/CudaComputeStream",
                                            "AIStack/QdrantVectorEngine/WalFlusher",
                                        ]
                                    ).flex(1.0)
                                    service_sel_lbl = Badge("未选中节点", variant="outline")

                                with Scroll(direction="vertical", gap=10, fill=True):
                                    Alert(
                                        title="启动项治理安全提示",
                                        description="禁用高耗时自启守护程序可将桌面冷启动时间缩短约 38%。所有切换实时生效且可随时回滚。",
                                        variant="info",
                                    )
                                    with Accordion(multiple=False):
                                        with Collapsible("高影响自启应用 (High Impact)", open=True, gap=8):
                                            with Flex.row(align="center", gap=10):
                                                Switch("Docker Desktop WSL2 Backend (启动耗时 ~4.2s)", checked=True)
                                                Spacer()
                                                Badge("高影响", variant="danger")
                                            with Flex.row(align="center", gap=10):
                                                Switch("Ollama Local Model Preloader (启动耗时 ~2.8s)", checked=True)
                                                Spacer()
                                                Badge("高影响", variant="warning")
                                        with Collapsible("开发辅助与索引服务 (Medium Impact)", open=False, gap=8):
                                            Switch("Rust Analyzer Symbol Warmup Cache", checked=True)
                                            Switch("Git Credential Manager Background Helper", checked=True)
                                        with Collapsible("内核遥测快照汇总表 (Summary Table)", open=False, gap=8):
                                            Table(
                                                columns=["子系统", "句柄数", "分页池 (KB)", "健康度"],
                                                rows=[
                                                    ["Win32k Window Manager", "1,420", "18,240", "Healthy"],
                                                    ["DWM DirectComposition", "680", "12,900", "Healthy"],
                                                    ["ModernFltk Arena", "128", "2,048", "Optimal"],
                                                ],
                                            ).height(136)

            # 3. Bottom StatusBar
            status_bar = StatusBar(
                f"就绪 · 受控进程: {len(processes)} | 虚拟日志池: 100,000 条 | Ctrl+K 唤出全局命令面板"
            )

        # 4. Slide-out Process Inspector Drawer
        with Drawer(
            title="进程深度检查器",
            subtitle="实时查看线程栈、命令行与 CPU 微趋势图",
            side="right",
            size=400,
        ) as inspector_drawer:
            insp_header = Text("python.exe (PID 4120)").size(16).weight("bold")
            insp_meta = Text("分类: 应用进程  |  优先级: High  |  线程: 18").size(12).muted()
            Separator()
            Text("近期 CPU 采样微趋势 (Sparkline):").size(12).weight("medium")
            insp_spark = Sparkline(processes[0].history, variant="line", color="#3B82F6").height(64)
            Text("启动命令行与环境摘要:").size(12).weight("medium")
            insp_code = CodeBlock(
                code=processes[0].cmdline,
                language="bash",
                line_numbers=False,
                wrap=True,
            ).height(110)
            with Flex.row(gap=8):
                Button("提升为 High 优先级").on_click(lambda _e: _boost_selected_priority())
                Button("结束该进程", variant="danger").on_click(lambda _e: _terminate_selected_process())

    # ==================== LOGIC & EVENT WIRING ====================
    def _proc_cell_provider(row: int, col: int) -> str:
        if row < 0 or row >= len(visible_indices):
            return ""
        p = processes[visible_indices[row]]
        if col == 0:
            return str(p.pid)
        if col == 1:
            return p.name
        if col == 2:
            return p.category
        if col == 3:
            return p.priority
        if col == 4:
            return f"{p.cpu_pct:.1f}%"
        if col == 5:
            return f"{p.mem_mb:,.1f}"
        if col == 6:
            return str(p.threads)
        return p.status

    def refresh_process_filter() -> None:
        query = search_in.value.strip().lower()
        cat = cat_combo.value or "全部分类"
        low_cpu, high_cpu = cpu_range.value
        cpu_range_lbl.set_text(f"{low_cpu:.0f}% - {high_cpu:.0f}%")
        visible_indices.clear()
        for idx, p in enumerate(processes):
            if cat != "全部分类" and p.category != cat:
                continue
            if not (low_cpu <= p.cpu_pct <= high_cpu):
                continue
            if query and (
                query not in p.name.lower()
                and query not in str(p.pid)
                and query not in p.cmdline.lower()
            ):
                continue
            visible_indices.append(idx)
        proc_grid.set_virtual_source(len(visible_indices), _proc_cell_provider)
        sidebar.set_badge("processes", str(len(visible_indices)))
        stat_procs.set_value(str(len(visible_indices)))

    def _sync_inspector(vis_row: int) -> None:
        if 0 <= vis_row < len(visible_indices):
            selected_proc_pos[0] = vis_row
            p = processes[visible_indices[vis_row]]
            insp_header.set_text(f"{p.name} (PID {p.pid})")
            insp_meta.set_text(
                f"分类: {p.category}  |  优先级: {p.priority}  |  内存: {p.mem_mb:.1f} MB  |  线程: {p.threads}"
            )
            insp_spark.set_values(p.history)
            insp_code.set_code(
                f"# Command Line\n{p.cmdline}\n\n# Live Status\nstatus={p.status}  cpu={p.cpu_pct:.1f}%",
                language="bash",
            )

    def _on_priority_edited(ev: Event) -> None:
        # DataGrid on_cell_edit emits index=row and value="col:new_val" or new_val
        r = proc_grid.selected_row
        if r is None and ev.index is not None:
            r = ev.index
        if r is not None and 0 <= r < len(visible_indices):
            new_prio = str(ev.value or "Normal")
            if ":" in new_prio:
                _, new_prio = new_prio.split(":", 1)
            processes[visible_indices[r]].priority = new_prio
            refresh_process_filter()
            _sync_inspector(r)
            Toast.show(win, f"已将 {processes[visible_indices[r]].name} 优先级调整为 {new_prio}", variant="success")

    def _boost_selected_priority() -> None:
        r = selected_proc_pos[0]
        if 0 <= r < len(visible_indices):
            p = processes[visible_indices[r]]
            p.priority = "High"
            refresh_process_filter()
            _sync_inspector(r)
            Toast.show(win, f"{p.name} (PID {p.pid}) 已提升至 High 优先级", variant="info")

    def _terminate_selected_process() -> None:
        r = proc_grid.selected_row if proc_grid.selected_row is not None else selected_proc_pos[0]
        if r is not None and 0 <= r < len(visible_indices):
            real_idx = visible_indices[r]
            removed = processes.pop(real_idx)
            inspector_drawer.close()
            refresh_process_filter()
            Toast.show(win, f"已移除模拟受控进程 {removed.name} (PID {removed.pid})", variant="warning")

    def _open_inspector_for_selected(_ev: Event) -> None:
        _sync_inspector(proc_grid.selected_row or 0)
        inspector_drawer.open()

    def _copy_selected_cmdline(_ev: Event) -> None:
        if visible_indices:
            idx = proc_grid.selected_row or 0
            if 0 <= idx < len(visible_indices):
                App.clipboard_set(processes[visible_indices[idx]].cmdline)

    proc_menu.add("查看进程详情抽屉", _open_inspector_for_selected)
    proc_menu.add("复制进程命令行", _copy_selected_cmdline)
    proc_menu.separator()
    proc_menu.add("结束选中进程", lambda _e: _terminate_selected_process())

    proc_grid.on_select(lambda ev: _sync_inspector(ev.index or 0))
    proc_grid.on_cell_edit(_on_priority_edited)
    inspect_btn.on_click(_open_inspector_for_selected)

    search_in.on_change(lambda _e: refresh_process_filter())
    cat_combo.on_change(lambda _e: refresh_process_filter())
    cpu_range.on_change(lambda _e: refresh_process_filter())

    # 100,000-row virtualized Kernel Event Audit provider
    def _audit_row_count() -> int:
        return audit_total_rows if audit_level_filter[0] == "ALL" else audit_total_rows // 4

    def _audit_cell_provider(row: int, col: int) -> str:
        lvl_f = audit_level_filter[0]
        actual_id = row if lvl_f == "ALL" else row * 4 + {"INFO": 0, "WARN": 3, "ERROR": 7}.get(lvl_f, 0)
        if col == 0:
            return f"EVT-{actual_id + 1:06d}"
        if col == 1:
            sec = (actual_id * 17) // 1000
            ms = (actual_id * 17) % 1000
            return f"12:{(sec // 60) % 60:02d}:{sec % 60:02d}.{ms:03d}"
        if col == 2:
            return KERNEL_SUBSYSTEMS[actual_id % len(KERNEL_SUBSYSTEMS)]
        if col == 3:
            return lvl_f if lvl_f != "ALL" else KERNEL_LEVELS[actual_id % len(KERNEL_LEVELS)]
        tmpl = KERNEL_ACTIONS[actual_id % len(KERNEL_ACTIONS)]
        return tmpl.format(
            core=actual_id % max(1, os.cpu_count() or 8),
            bytes=4096 * ((actual_id % 16) + 1),
            lat=(actual_id % 9) + 1,
            seq=actual_id + 10_000,
            port=5000 + (actual_id % 400),
        )

    def _refresh_audit_source() -> None:
        cnt = _audit_row_count()
        audit_grid.set_virtual_source(cnt, _audit_cell_provider)
        audit_page.set_total(cnt)
        audit_bc.set_items(["系统内核", "ETW 环形缓冲", f"{audit_level_filter[0]} ({cnt:,} 条)"])

    def _on_level_filter(ev: Event) -> None:
        options = ["ALL", "INFO", "WARN", "ERROR"]
        idx = ev.index if ev.index is not None else 0
        audit_level_filter[0] = options[idx] if 0 <= idx < len(options) else "ALL"
        _refresh_audit_source()

    def _on_audit_page_change(_ev: Event) -> None:
        start_row = (audit_page.page - 1) * 1000
        audit_grid.scroll_to_row(start_row)
        audit_grid.select_row(start_row)
        audit_bc.set_items(
            [
                "系统内核",
                "ETW 环形缓冲",
                f"第 {audit_page.page}/{audit_page.page_count} 页 (起始行 #{start_row + 1:,})",
            ]
        )
        status_bar.set_text(
            f"已跳转至内核事件日志第 {audit_page.page} / {audit_page.page_count} 页 (自动滚动定位至行 #{start_row + 1:,})"
        )

    level_seg.on_change(_on_level_filter)
    audit_page.on_change(_on_audit_page_change)

    def run_100k_benchmark() -> float:
        t0 = time.perf_counter()
        audit_level_filter[0] = "ALL"
        audit_grid.set_virtual_source(100_000, _audit_cell_provider)
        # Touch head, middle, and tail cells + force full FLTK flush
        _ = audit_grid.get_cell(0, 4)
        _ = audit_grid.get_cell(49_999, 4)
        _ = audit_grid.get_cell(99_999, 4)
        app.flush()
        elapsed_ms = round((time.perf_counter() - t0) * 1000.0, 2)
        bench_badge.set_text(f"100K 刷新耗时: {elapsed_ms:.2f} ms").variant("success")
        status_bar.set_text(f"十万行虚拟表格基准测试完成：{elapsed_ms:.2f} ms 零拷贝视口渲染")
        return elapsed_ms

    bench_btn.on_click(lambda _e: run_100k_benchmark())

    service_tree.on_select(
        lambda _e: service_sel_lbl.set_text(f"当前节点: {service_tree.selected_path or '-'}")
    )

    # Async OS process scanner via App.spawn
    def _trigger_os_scan() -> None:
        scan_progress.set_value(5.0).visible(True)
        scan_btn.disabled(True)

        def _on_prog(pct: float, msg: str) -> None:
            scan_progress.set_value(pct * 100.0)
            status_bar.set_text(msg)

        def _on_done(new_entries: list[ProcessEntry]) -> None:
            scan_progress.visible(False)
            scan_btn.disabled(False)
            if new_entries:
                processes.clear()
                processes.extend(new_entries)
                refresh_process_filter()
                top_bar.set_data(
                    [p.name[:14] for p in processes[:6]],
                    [p.mem_mb for p in processes[:6]],
                )
                Toast.show(win, f"已从操作系统同步 {len(new_entries)} 个真实运行进程", variant="success")

        def _on_err(err: str) -> None:
            scan_progress.visible(False)
            scan_btn.disabled(False)
            Toast.show(win, err, variant="danger")

        app.spawn(
            _scan_os_processes_worker,
            window=win,
            on_progress=_on_prog,
            on_done=_on_done,
            on_error=_on_err,
        )

    scan_btn.on_click(lambda _e: _trigger_os_scan())

    # Navigation sync between Sidebar and Tabs
    tab_keys = ["processes", "performance", "audit_log", "services"]

    def _on_sidebar_nav(ev: Event) -> None:
        key = str(ev.value or "")
        if key == "scan_os":
            _trigger_os_scan()
            return
        if key in tab_keys:
            main_tabs.set_active(tab_keys.index(key))

    sidebar.on_change(_on_sidebar_nav)
    main_tabs.on_change(
        lambda ev: sidebar.select(tab_keys[ev.index]) if ev.index is not None and 0 <= ev.index < len(tab_keys) else None
    )

    # Telemetry tick
    def tick_once() -> None:
        if paused[0]:
            return
        tick_counter[0] += 1
        cpu_pct, mem_pct, used_gb, total_gb = sampler.sample()
        lbl = f"T+{tick_counter[0]}s"

        line_chart.push_point(lbl, [cpu_pct, mem_pct], max_points=36)
        stat_cpu.set_value(f"{cpu_pct:.1f}%").push_sparkline(cpu_pct)
        stat_mem.set_value(f"{used_gb:.1f} / {total_gb:.1f} GB").set_delta(
            f"{mem_pct:.1f}% 已提交", "neutral"
        ).push_sparkline(mem_pct)
        mem_gauge.set_value(mem_pct)
        free_gb = max(0.5, round(total_gb - used_gb, 1))
        app_gb = round(used_gb * 0.74, 1)
        kern_gb = round(used_gb * 0.26, 1)
        mem_donut.set_slices(
            [
                ("应用独占工作集", app_gb, "#3B82F6"),
                ("系统内核与驱动", kern_gb, "#8B5CF6"),
                ("空闲与可回收内存", free_gb, "#10B981"),
            ]
        ).set_center_text(f"{used_gb:.1f} GB", f"/ {total_gb:.0f} GB")

        # Gently jitter process CPU loads for realism
        for idx, p in enumerate(processes):
            if p.status == "Running":
                delta = math.sin(tick_counter[0] * 0.6 + idx) * 1.8
                p.cpu_pct = round(max(0.1, min(99.0, p.cpu_pct + delta)), 1)
                p.history.append(p.cpu_pct)
                if len(p.history) > 24:
                    p.history.pop(0)
        proc_grid.refresh()
        if inspector_drawer.is_open and 0 <= selected_proc_pos[0] < len(visible_indices):
            _sync_inspector(selected_proc_pos[0])

    timer = app.every(1000, tick_once) if enable_timer else None

    def _on_speed_change(ev: Event) -> None:
        idx = ev.index or 0
        if idx == 3:
            paused[0] = True
            live_badge.set_text("已暂停采样").variant("warning")
        else:
            paused[0] = False
            labels = ["0.5s", "1.0s", "2.0s"]
            live_badge.set_text(f"实时采集中 · {labels[idx]}").variant("success")
            if timer is not None:
                # Trigger an immediate refresh when speed changes
                tick_once()

    speed_seg.on_change(_on_speed_change)

    def _toggle_theme() -> None:
        nxt = "zinc-light" if "dark" in app.theme_name else "zinc-dark"
        app.set_theme(nxt)
        theme_btn.set_text("深色" if "light" in nxt else "浅色")

    theme_btn.on_click(lambda _e: _toggle_theme())

    def _jump_and_bench(_ev: Event) -> None:
        main_tabs.set_active(2)
        run_100k_benchmark()

    # CommandPalette (Ctrl+K) registration
    cmd_palette.add("nav.proc", "跳转至：进程管理工作台", lambda _e: main_tabs.set_active(0), group="导航", icon="layers", shortcut="Alt+1")
    cmd_palette.add("nav.perf", "跳转至：实时性能遥测图表", lambda _e: main_tabs.set_active(1), group="导航", icon="activity", shortcut="Alt+2")
    cmd_palette.add("nav.audit", "跳转至：十万级内核事件日志", lambda _e: main_tabs.set_active(2), group="导航", icon="file", shortcut="Alt+3")
    cmd_palette.add("nav.svc", "跳转至：服务与启动项治理", lambda _e: main_tabs.set_active(3), group="导航", icon="settings", shortcut="Alt+4")
    cmd_palette.add("act.bench", "性能探针：立即执行 100,000 行渲染基准", _jump_and_bench, group="基准测试", icon="check")
    cmd_palette.add("act.scan", "系统采集：异步扫描本机进程快照", lambda _e: _trigger_os_scan(), group="操作", icon="refresh")
    cmd_palette.add("act.theme", "外观：切换深色 / 浅色主题", lambda _e: _toggle_theme(), group="外观", shortcut="Ctrl+T")
    cmd_palette.bind_shortcut(win, "Ctrl+K")

    if enable_tray:
        app.quit_on_last_window_closed(False)
        tray = SystemTray(icon="activity", tooltip="ModernFltk 任务管理器")
        tray.bind_window(win)
        tray.on_click(lambda _e: win.present())
        tray.add("打开任务管理器", lambda _e: win.present())

        def _tray_bench(_ev: Event) -> None:
            win.present()
            main_tabs.set_active(2)
            run_100k_benchmark()

        def _tray_quit(_ev: Event) -> None:
            tray.destroy()
            app.quit()

        tray.add("运行十万行基准", _tray_bench)
        tray.add_separator()
        tray.add("退出程序", _tray_quit)

    # Initial population
    refresh_process_filter()
    _refresh_audit_source()
    sidebar.select("processes")

    return TaskManagerHandles(
        app=app,
        window=win,
        sidebar=sidebar,
        tabs=main_tabs,
        search_input=search_in,
        category_combo=cat_combo,
        cpu_range=cpu_range,
        process_grid=proc_grid,
        audit_grid=audit_grid,
        audit_pagination=audit_page,
        audit_breadcrumb=audit_bc,
        bench_badge=bench_badge,
        stat_cpu=stat_cpu,
        stat_mem=stat_mem,
        stat_procs=stat_procs,
        stat_events=stat_events,
        line_chart=line_chart,
        mem_gauge=mem_gauge,
        mem_donut=mem_donut,
        top_bar=top_bar,
        service_tree=service_tree,
        inspector_drawer=inspector_drawer,
        inspector_code=insp_code,
        inspector_spark=insp_spark,
        cmd_palette=cmd_palette,
        status_bar=status_bar,
        processes=processes,
        visible_indices=visible_indices,
        tick_once=tick_once,
        run_100k_benchmark=run_100k_benchmark,
        refresh_process_filter=refresh_process_filter,
    )


def main() -> None:
    app = App(theme="zinc-dark", locale="zh-CN")
    build_task_manager(app, enable_tray=True, live_os=True, enable_timer=True)
    app.run()


if __name__ == "__main__":
    main()
