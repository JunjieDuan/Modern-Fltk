"""Enterprise User & License CRUD + Paginated Search Manager built with ModernFltk.

Demonstrates every interactive capability of the upgraded `DataGrid` + `Pagination`
event architecture in one cohesive CRUD workbench:
  1. Prefix Row Numbers (`row_numbers(True, start=...)` synced with current page offset)
  2. Selection Mode Switcher: Live toggle between Multi-Select Checkboxes
     (with Select-All / Indeterminate header checkbox + Batch Enable / Batch Delete)
     and Single-Select Radio Buttons (`selection_mode("checkbox" | "radio" | "none")`)
  3. Inline Semantic Status Badges (`column_badges`) & Inline Row Action Pill Buttons
     (`column_actions` -> `[编辑] [启停] [删除]` firing `on_action` with `ev.value` + `ev.index`)
  4. Full Mouse Event Matrix: Left-click (`on_click`), Double-click (`on_double_click` +
     inline cell/dropdown editing), Right-click (`on_right_click` auto-selecting the
     clicked row and opening `ContextMenu`), and Hover Row Highlight (`hover_highlight`)
  5. Live Search + Department/Status Filtering + Page-Size Selector + `Pagination`
     slicing a 68-record dataset in real time, plus Create / Edit `Drawer` form with
     `FormField` validation!
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Callable

from modernfltk import (
    App,
    Badge,
    Button,
    Card,
    ComboBox,
    CommandPalette,
    ContextMenu,
    DataGrid,
    Drawer,
    EmptyState,
    Event,
    Flex,
    FormField,
    Icon,
    Input,
    Kbd,
    MultiSelect,
    NumberInput,
    Pagination,
    PrimaryButton,
    RadioGroup,
    Scroll,
    SecondaryButton,
    SegmentedControl,
    Select,
    Separator,
    Spacer,
    StatusBar,
    Steps,
    Text,
    Timeline,
    TitleBar,
    Toast,
    Transfer,
    Window,
)


@dataclass
class AccountRecord:
    emp_id: str
    name: str
    email: str
    department: str
    role: str
    quota_gb: int
    status: str  # "正常" | "待审批" | "已禁用"


DEPARTMENTS = ["平台研发部", "AI 算法组", "云原生运维", "产品设计部", "安全合规部"]
ROLES = ["管理员", "架构师", "研发工程师", "审计员", "访客"]
STATUSES = ["正常", "待审批", "已禁用"]
PERMISSIONS = [
    "用户读写",
    "审计日志导出",
    "生产集群发布",
    "密钥轮换治理",
    "财务账单查看",
    "模型仓库推送",
    "告警策略配置",
    "只读安全巡检",
]


def _seed_accounts(total: int = 68) -> list[AccountRecord]:
    surnames = ["张", "林", "陈", "王", "周", "沈", "顾", "赵", "苏", "陆", "许", "何"]
    given = ["明远", "思涵", "宇轩", "若汐", "嘉禾", "知行", "景行", "清扬", "星河", "亦凡"]
    pinyin = ["zhang", "lin", "chen", "wang", "zhou", "shen", "gu", "zhao", "su", "lu", "xu", "he"]
    records: list[AccountRecord] = []
    for i in range(total):
        sn = surnames[i % len(surnames)]
        gn = given[(i * 3) % len(given)]
        py = pinyin[i % len(pinyin)]
        dept = DEPARTMENTS[i % len(DEPARTMENTS)]
        role = ROLES[(i * 2) % len(ROLES)]
        status = "正常" if i % 5 not in (3, 4) else ("待审批" if i % 5 == 3 else "已禁用")
        records.append(
            AccountRecord(
                emp_id=f"EMP-{1001 + i}",
                name=f"{sn}{gn}",
                email=f"{py}.{1001 + i}@modernfltk.dev",
                department=dept,
                role=role,
                quota_gb=50 + (i % 8) * 50,
                status=status,
            )
        )
    return records


@dataclass
class CrudManagerHandles:
    app: App
    window: Window
    grid: DataGrid
    pager: Pagination
    empty_state: EmptyState
    search_input: Input
    dept_combo: ComboBox
    status_seg: SegmentedControl
    mode_seg: SegmentedControl
    page_size_select: Select
    batch_delete_btn: Button
    batch_toggle_btn: SecondaryButton
    create_btn: PrimaryButton
    editor_drawer: Drawer
    name_field: FormField
    name_input: Input
    email_field: FormField
    email_input: Input
    dept_select: Select
    role_select: Select
    quota_num: NumberInput
    perm_multiselect: MultiSelect
    status_radio: RadioGroup
    save_drawer_btn: PrimaryButton
    workflow_drawer: Drawer
    approval_steps: Steps
    perm_transfer: Transfer
    audit_timeline: Timeline
    event_log_badge: Badge
    summary_text: Text
    cmd_palette: CommandPalette
    status_bar: StatusBar
    records: list[AccountRecord]
    page_record_indices: list[int]
    refresh_view: Callable[[], None]
    open_create_drawer: Callable[[], None]
    submit_drawer_form: Callable[[], bool]
    batch_delete_checked: Callable[[], int]


def build_crud_manager(app: App) -> CrudManagerHandles:
    """Construct the Enterprise CRUD + Pagination List Manager and return handles."""
    records: list[AccountRecord] = _seed_accounts(68)
    filtered_indices: list[int] = []
    page_record_indices: list[int] = []
    next_seq = [1001 + len(records)]
    editing_global_idx: list[int | None] = [None]  # None => Creating new record
    last_right_clicked_vis_row: list[int] = [0]

    cmd_palette = CommandPalette(placeholder="输入命令新建成员、切换单选/多选模式、批量删除或跳页...")

    with Window(
        title="ModernFltk 企业级账号 CRUD 与分页检索工作台",
        width=1220,
        height=760,
        frameless=True,
        corner_radius=8,
    ) as win:
        win.min_size(960, 600).icon("layers")

        # 1. Frameless TitleBar with clean flat Kbd keycaps
        with TitleBar(height=42, gap=8):
            Icon("layers", size=16, color="primary")
            Text("ModernFltk CRUD 列表管理中心 · 分页检索 / 复选框 / 行内操作按钮 / 右键菜单").size(13).weight("bold")
            Spacer()
            event_log_badge = Badge("最近事件: 就绪", variant="secondary")
            Spacer(size=6)
            Kbd("Ctrl+K")
            Button("命令", variant="ghost", icon="search").padding((10, 4)).on_click(
                lambda _e: cmd_palette.toggle(win)
            )
            theme_btn = Button("浅色", variant="ghost").padding((10, 4))

        # 2. Main Content Workspace
        with Flex.column(padding=(16, 12, 16, 10), gap=10, fill=True):
            # Top Query & Batch Toolbar Card
            with Card(padding=12, gap=10):
                with Flex.row(gap=10, align="center", fill=False):
                    search_in = Input(placeholder="搜索工号 / 姓名 / 邮箱关键字...").width(230)
                    dept_cb = ComboBox(
                        ["全部部门", *DEPARTMENTS],
                        value="全部部门",
                        clearable=False,
                    ).width(152)
                    status_seg = SegmentedControl(
                        ["全部状态", "正常", "待审批", "已禁用"],
                        value="全部状态",
                    )
                    Spacer()
                    Text("选择列模式:").size(12).muted()
                    mode_seg = SegmentedControl(
                        ["多选框", "单选框", "无选择列"],
                        value="多选框",
                    )

                with Flex.row(gap=8, align="center", fill=False):
                    create_btn = (
                        PrimaryButton("新增成员账号", icon="plus")
                        .padding((12, 6))
                        .tooltip("打开右侧表单抽屉新建成员（支持多选权限与实时校验）")
                    )
                    batch_toggle_btn = (
                        SecondaryButton("批量切换启停 (0)", icon="refresh")
                        .padding((10, 6))
                        .disabled(True)
                        .tooltip("将当前所有勾选记录在「正常」与「已禁用」间批量切换")
                    )
                    batch_delete_btn = (
                        Button("批量删除勾选 (0)", variant="danger", icon="trash")
                        .padding((10, 6))
                        .disabled(True)
                        .tooltip("永久移除当前页所有已勾选的账号记录")
                    )
                    workflow_btn = (
                        Button("权限向导与审计轴", variant="outline", icon="layers")
                        .padding((10, 6))
                        .tooltip("打开 RBAC 穿梭框授权向导（Steps + Transfer + Timeline）")
                    )
                    Spacer()
                    Text("提示：双击姓名/角色/配额原地编辑(支持中文输入法与Tab跳列) | 拖拽表头列宽自动记忆").size(12).muted()

            # EmptyState when search matches 0 records
            empty_state = (
                EmptyState(
                    title="没有符合当前筛选条件的成员记录",
                    description="请尝试清空搜索关键字或切换部门/状态过滤条件。",
                    icon="search",
                    action_label="一键重置所有筛选条件",
                )
                .height(260)
                .visible(False)
            )

            # Rich CRUD DataGrid
            row_menu = ContextMenu()
            grid = (
                DataGrid(
                    headers=[
                        "工号",
                        "姓名",
                        "企业邮箱",
                        "所属部门",
                            "系统角色",
                            "配额 (GB)",
                        "账号状态",
                        "行内操作",
                    ],
                    editable_columns=[1, 4, 5],
                    sortable=True,
                    selection_mode="checkbox",
                    row_numbers=True,
                )
                .row_height(38)
                .header_height(38)
                .column_weights([0.85, 0.85, 1.85, 1.15, 1.25, 1.05, 0.90, 1.75])
                .column_aligns(["left", "left", "left", "left", "left", "right", "center", "center"])
                .column_editors({4: ROLES})
                .column_badges(
                    6,
                    {
                        "正常": "success",
                        "待审批": "warning",
                        "已禁用": "danger",
                    },
                )
                .column_actions(
                    7,
                    [
                        ("编辑", "secondary"),
                        ("启停", "outline"),
                        ("删除", "danger"),
                    ],
                )
                .context_menu(row_menu)
                .flex(1.0)
            )

            # Bottom Pagination Bar
            with Card(padding=(12, 8, 12, 8), gap=0):
                with Flex.row(gap=10, align="center", fill=False):
                    summary_txt = Text("共 68 条记录 · 当前显示第 1 - 10 条").size(12).muted()
                    Spacer()
                    Text("每页条数:").size(12).muted()
                    page_size_sel = Select(["8 条/页", "10 条/页", "15 条/页", "25 条/页"], value="10 条/页").width(108)
                    pager = Pagination(total=len(records), page_size=10, page=1)

        status_bar = StatusBar(
            "就绪 · 支持表头复选框全选、行内按钮直达编辑/启停/删除、右键上下文菜单与实时分页联动"
        )

        # 3. Create / Edit Account Drawer
        with Drawer(
            title="新增成员账号",
            subtitle="填写企业成员信息并执行实时表单校验",
            side="right",
            size=420,
        ) as editor_drawer:
            with FormField(label="成员姓名", description="必填，至少 2 个字符", required=True) as name_ff:
                name_in = Input(placeholder="例如：林知行")

            with FormField(label="企业邮箱", description="必填，需包含 @ 域名后缀", required=True) as email_ff:
                email_in = Input(placeholder="name@modernfltk.dev")

            with FormField(label="所属部门") as _dept_ff:
                dept_sel = Select(DEPARTMENTS, value=DEPARTMENTS[0])

            with FormField(label="系统角色权限") as _role_ff:
                role_sel = Select(ROLES, value=ROLES[2])

            with FormField(label="细粒度权限组 (MultiSelect)", description="支持搜索过滤、全选与胶囊标签快捷移除"):
                perm_ms = MultiSelect(
                    PERMISSIONS,
                    values=["用户读写", "只读安全巡检"],
                    max_tags_shown=2,
                )

            with FormField(label="云盘存储配额 (GB)"):
                quota_num = NumberInput(value=100.0, min=10.0, max=2000.0, step=10.0, precision=0)

            with FormField(label="初始账号状态"):
                status_rg = RadioGroup(STATUSES, value="正常", direction="row", gap=16)

            Separator()
            with Flex.row(gap=10, fill=False):
                save_drawer_btn = PrimaryButton("保存提交", icon="check")
                SecondaryButton("取消").on_click(lambda _e: editor_drawer.close())

        # 4. RBAC Approval Steps + Transfer Shuttle + Live Audit Timeline Drawer
        with Drawer(
            title="RBAC 权限批量授权向导与操作时间轴",
            subtitle="演示 Steps 步骤条、Transfer 双栏穿梭框与 Timeline 实时审计流",
            side="left",
            size=560,
        ) as workflow_drawer:
            with Scroll(direction="vertical", gap=12, fill=True):
                approval_steps = Steps(
                    [
                        ("1. 分配权限集", "双栏穿梭过滤"),
                        ("2. 安全复核", "最小权限校验"),
                        ("3. 归档生效", "写入审计时间轴"),
                    ],
                    current=0,
                )
                with Flex.row(gap=8, fill=False):
                    SecondaryButton("上一步").padding((10, 4)).on_click(lambda _e: approval_steps.prev())
                    PrimaryButton("下一步推进").padding((10, 4)).on_click(
                        lambda _e: (
                            approval_steps.next(),
                            Toast.show(
                                win,
                                f"审批流程已推进至第 {approval_steps.current + 1} 步",
                                variant="info",
                            ),
                        )
                    )
                    Button("标记完成", variant="outline", icon="check").padding((10, 4)).on_click(
                        lambda _e: (
                            approval_steps.set_current(2).set_status("finish"),
                            audit_timeline.add(
                                "完成 RBAC 权限集批量下发",
                                f"已下发 {len(perm_transfer.value)} 项生产权限策略：{', '.join(perm_transfer.value[:4])}",
                                "刚刚",
                                "success",
                                icon="check",
                            ),
                            Toast.show(win, "权限变更已归档写入审计时间轴", variant="success"),
                        )
                    )

                Text("双栏权限穿梭框 (Transfer)：").size(13).weight("bold")
                perm_transfer = Transfer(
                    PERMISSIONS,
                    selected=["用户读写", "审计日志导出"],
                    titles=("待分配权限池", "已授权策略"),
                ).height(246)

                Separator()
                Text("实时 CRUD 与权限变更审计时间轴 (Timeline)：").size(13).weight("bold")
                audit_timeline = (
                    Timeline()
                    .add(
                        "系统初始化载入 68 条企业成员档案",
                        "已启用 4x4 超采样抗锯齿、列宽拖拽记忆与原生输入法单元格编辑。",
                        "09:50",
                        "info",
                        icon="database",
                    )
                    .add(
                        "安全基线自动巡检通过",
                        "所有管理员账号均已开启多因子审批保护策略。",
                        "09:55",
                        "success",
                        icon="check",
                    )
                )

    # ==================== CRUD + PAGINATION CONTROLLER ====================
    def _current_page_size() -> int:
        raw = page_size_sel.value or "10 条/页"
        digits = "".join(ch for ch in raw if ch.isdigit())
        return max(1, int(digits) if digits else 10)

    def _sync_batch_buttons() -> None:
        checked = grid.checked_rows
        cnt = len(checked)
        is_chk_mode = (mode_seg.selected_index == 0)
        batch_toggle_btn.set_text(f"批量切换启停 ({cnt})").disabled(not is_chk_mode or cnt == 0)
        batch_delete_btn.set_text(f"批量删除勾选 ({cnt})").disabled(not is_chk_mode or cnt == 0)

    def _refresh_grid_rows(*, keep_selection: bool) -> None:
        kw = search_in.value.strip().lower()
        dept = dept_cb.value or "全部部门"
        st_idx = status_seg.selected_index
        st_filter = ["全部状态", "正常", "待审批", "已禁用"][st_idx]

        filtered_indices.clear()
        for gidx, rec in enumerate(records):
            if dept != "全部部门" and rec.department != dept:
                continue
            if st_filter != "全部状态" and rec.status != st_filter:
                continue
            if kw and (
                kw not in rec.emp_id.lower()
                and kw not in rec.name.lower()
                and kw not in rec.email.lower()
                and kw not in rec.role.lower()
            ):
                continue
            filtered_indices.append(gidx)

        total = len(filtered_indices)
        psize = _current_page_size()
        pager.set_page_size(psize)
        pager.set_total(total)

        cur_page = pager.page
        start = (cur_page - 1) * psize
        end = min(total, start + psize)

        page_record_indices.clear()
        page_record_indices.extend(filtered_indices[start:end])

        has_rows = len(page_record_indices) > 0
        empty_state.visible(not has_rows)
        grid.visible(has_rows)

        grid.row_numbers(True, start=start + 1, header="序号")
        grid.set_rows(
            [
                [
                    records[gi].emp_id,
                    records[gi].name,
                    records[gi].email,
                    records[gi].department,
                    records[gi].role,
                    str(records[gi].quota_gb),
                    records[gi].status,
                    "",
                ]
                for gi in page_record_indices
            ],
            preserve_selection=keep_selection,
        )
        _sync_batch_buttons()

        if total == 0:
            summary_txt.set_text("共 0 条匹配记录")
        else:
            summary_txt.set_text(
                f"共 {total} 条记录 · 第 {cur_page}/{pager.page_count} 页（显示序号 #{start + 1} - #{end}）"
            )

    def refresh_view() -> None:
        _refresh_grid_rows(keep_selection=True)

    # Filter & Pagination event bindings
    def _on_filter_changed(_ev: Event) -> None:
        pager.set_page(1)
        grid.scroll_to_row(0)
        _refresh_grid_rows(keep_selection=False)

    search_in.on_change(_on_filter_changed)
    dept_cb.on_change(_on_filter_changed)
    status_seg.on_change(_on_filter_changed)
    page_size_sel.on_change(_on_filter_changed)

    def _on_page_changed(ev: Event) -> None:
        grid.scroll_to_row(0)
        _refresh_grid_rows(keep_selection=False)
        event_log_badge.set_text(f"翻页 -> 第 {ev.index or pager.page} 页")
        status_bar.set_text(f"已切换至第 {pager.page} / {pager.page_count} 页，表格数据与序号列已实时同步")

    pager.on_change(_on_page_changed)

    def _on_mode_changed(ev: Event) -> None:
        modes = ["checkbox", "radio", "none"]
        m = modes[ev.index or 0]
        grid.selection_mode(m)
        _sync_batch_buttons()
        event_log_badge.set_text(f"选择列: {m}")

    mode_seg.on_change(_on_mode_changed)

    def _reset_all_filters(_ev: Event) -> None:
        search_in.set_value("")
        dept_cb.set_value("全部部门")
        status_seg.select(0)
        pager.set_page(1)
        _refresh_grid_rows(keep_selection=False)

    empty_state.on_action(_reset_all_filters)

    # Drawer Create & Edit handlers
    def open_create_drawer() -> None:
        editing_global_idx[0] = None
        editor_drawer.set_title("新增成员账号").set_subtitle("创建后自动定位至最新记录页")
        name_ff.clear_error()
        email_ff.clear_error()
        name_in.set_value("")
        email_in.set_value(f"user.{next_seq[0]}@modernfltk.dev")
        dept_sel.set_value(DEPARTMENTS[0])
        role_sel.set_value(ROLES[2])
        quota_num.set_value(100.0)
        status_rg.set_value("正常")
        editor_drawer.open()

    def _open_edit_drawer_for_vis_row(vis_row: int) -> None:
        if not (0 <= vis_row < len(page_record_indices)):
            return
        gidx = page_record_indices[vis_row]
        rec = records[gidx]
        editing_global_idx[0] = gidx
        editor_drawer.set_title(f"编辑账号 · {rec.emp_id}").set_subtitle(f"正在修改 {rec.name} 的权限与配额")
        name_ff.clear_error()
        email_ff.clear_error()
        name_in.set_value(rec.name)
        email_in.set_value(rec.email)
        dept_sel.set_value(rec.department)
        role_sel.set_value(rec.role)
        quota_num.set_value(float(rec.quota_gb))
        status_rg.set_value(rec.status)
        editor_drawer.open()

    def submit_drawer_form() -> bool:
        ok = True
        nm = name_in.value.strip()
        em = email_in.value.strip()
        if len(nm) < 2:
            name_ff.set_error("姓名至少需要 2 个字符")
            ok = False
        else:
            name_ff.clear_error()

        if "@" not in em or "." not in em.split("@")[-1]:
            email_ff.set_error("请输入合法的企业邮箱地址（如 user@domain.com）")
            ok = False
        else:
            email_ff.clear_error()

        if not ok:
            return False

        if editing_global_idx[0] is None:
            new_id = f"EMP-{next_seq[0]}"
            next_seq[0] += 1
            records.insert(
                0,
                AccountRecord(
                    emp_id=new_id,
                    name=nm,
                    email=em,
                    department=dept_sel.value or DEPARTMENTS[0],
                    role=role_sel.value or ROLES[2],
                    quota_gb=int(quota_num.value),
                    status=status_rg.value or "正常",
                ),
            )
            pager.set_page(1)
            editor_drawer.close()
            refresh_view()
            event_log_badge.set_text(f"已创建: {new_id}")
            Toast.show(win, f"已成功创建账号 {nm} ({new_id})", variant="success")
        else:
            rec = records[editing_global_idx[0]]
            rec.name = nm
            rec.email = em
            rec.department = dept_sel.value or rec.department
            rec.role = role_sel.value or rec.role
            rec.quota_gb = int(quota_num.value)
            rec.status = status_rg.value or rec.status
            editor_drawer.close()
            refresh_view()
            event_log_badge.set_text(f"已更新: {rec.emp_id}")
            Toast.show(win, f"已保存 {rec.name} ({rec.emp_id}) 的变更", variant="info")
        return True

    workflow_btn.on_click(lambda _e: workflow_drawer.open())
    create_btn.on_click(lambda _e: open_create_drawer())
    save_drawer_btn.on_click(lambda _e: submit_drawer_form())

    # Single-row status toggle & delete helpers
    def _toggle_vis_row_status(vis_row: int) -> None:
        if 0 <= vis_row < len(page_record_indices):
            rec = records[page_record_indices[vis_row]]
            rec.status = "已禁用" if rec.status == "正常" else "正常"
            refresh_view()
            event_log_badge.set_text(f"状态切换: {rec.emp_id} -> {rec.status}")
            Toast.show(win, f"{rec.name} 状态已切换为「{rec.status}」", variant="info")

    def _delete_vis_row(vis_row: int) -> None:
        if 0 <= vis_row < len(page_record_indices):
            gidx = page_record_indices[vis_row]
            removed = records.pop(gidx)
            grid.clear_checked()
            _refresh_grid_rows(keep_selection=False)
            event_log_badge.set_text(f"已删除: {removed.emp_id}")
            Toast.show(win, f"已删除账号 {removed.name} ({removed.emp_id})", variant="warning")

    # Batch operations on checked rows
    def _batch_toggle_checked(_ev: Event) -> None:
        checked = grid.checked_rows
        if not checked:
            return
        for vr in checked:
            if 0 <= vr < len(page_record_indices):
                rec = records[page_record_indices[vr]]
                rec.status = "已禁用" if rec.status == "正常" else "正常"
        refresh_view()
        Toast.show(win, f"已批量切换 {len(checked)} 个账号的启停状态", variant="success")

    def batch_delete_checked() -> int:
        checked = sorted(grid.checked_rows, reverse=True)
        if not checked:
            return 0
        global_to_drop = sorted(
            {page_record_indices[vr] for vr in checked if 0 <= vr < len(page_record_indices)},
            reverse=True,
        )
        for gi in global_to_drop:
            records.pop(gi)
        grid.clear_checked()
        _refresh_grid_rows(keep_selection=False)
        event_log_badge.set_text(f"批量删除 {len(global_to_drop)} 条")
        Toast.show(win, f"已批量删除 {len(global_to_drop)} 条勾选记录", variant="warning")
        return len(global_to_drop)

    batch_toggle_btn.on_click(_batch_toggle_checked)
    batch_delete_btn.on_click(lambda _e: batch_delete_checked())

    # ==================== TABLE RICH EVENT WIRING ====================
    grid.on_click(
        lambda ev: (
            event_log_badge.set_text(f"左键单击: 行 #{(ev.index or 0) + 1} 列 {ev.column}"),
            status_bar.set_text(
                f"左键选中第 {(ev.index or 0) + 1} 行：{ev.row[1] if ev.row and len(ev.row) > 1 else ''} ({ev.row[0] if ev.row else ''})"
            ),
        )
    )

    grid.on_double_click(
        lambda ev: (
            _open_edit_drawer_for_vis_row(ev.index or 0)
            if ev.column not in (1, 4, 5)
            else event_log_badge.set_text(f"双击原地编辑: 行 #{(ev.index or 0) + 1}")
        )
    )

    def _on_grid_right_click(ev: Event) -> None:
        vr = ev.index or 0
        last_right_clicked_vis_row[0] = vr
        emp = ev.row[0] if ev.row else ""
        nm = ev.row[1] if ev.row and len(ev.row) > 1 else ""
        event_log_badge.set_text(f"右键菜单: {emp}")
        status_bar.set_text(f"右键定位至 {nm} ({emp}) —— 可直接执行编辑、复制邮箱、切换启停或删除")

    grid.on_right_click(_on_grid_right_click)

    def _on_grid_check(_ev: Event) -> None:
        _sync_batch_buttons()
        event_log_badge.set_text(f"已勾选 {len(grid.checked_rows)} 行")

    grid.on_check(_on_grid_check)

    def _on_grid_action(ev: Event) -> None:
        vr = ev.index or 0
        act = str(ev.value or "")
        if act == "编辑":
            _open_edit_drawer_for_vis_row(vr)
        elif act == "启停":
            _toggle_vis_row_status(vr)
        elif act == "删除":
            _delete_vis_row(vr)

    grid.on_action(_on_grid_action)

    def _on_inline_cell_edit(ev: Event) -> None:
        parts = ev.value
        if isinstance(parts, list) and len(parts) == 4:
            r_s, c_s, old_v, new_v = parts
            vr, col = int(r_s), int(c_s)
            if 0 <= vr < len(page_record_indices):
                rec = records[page_record_indices[vr]]
                if col == 1 and new_v.strip():
                    rec.name = new_v.strip()
                elif col == 4:
                    rec.role = new_v
                elif col == 5:
                    digits = "".join(ch for ch in new_v if ch.isdigit())
                    if digits:
                        rec.quota_gb = max(10, int(digits))
                refresh_view()
                audit_timeline.add(
                    f"原地编辑 {rec.emp_id} (列 #{col})",
                    f"字段值由「{old_v}」更新为「{new_v}」",
                    "刚刚",
                    "info",
                    icon="edit",
                )
                event_log_badge.set_text(f"原地修改: {rec.emp_id}")

    grid.on_cell_edit(_on_inline_cell_edit)

    # Right-click ContextMenu items bound to the right-clicked row
    row_menu.add("在侧边抽屉中编辑该账号", lambda _e: _open_edit_drawer_for_vis_row(last_right_clicked_vis_row[0]), icon="edit")
    row_menu.add(
        "复制该成员企业邮箱",
        lambda _e: (
            App.clipboard_set(records[page_record_indices[last_right_clicked_vis_row[0]]].email)
            if 0 <= last_right_clicked_vis_row[0] < len(page_record_indices)
            else None
        ),
        icon="copy",
    )
    row_menu.add("快速切换启用 / 禁用状态", lambda _e: _toggle_vis_row_status(last_right_clicked_vis_row[0]), icon="refresh")
    row_menu.separator()
    row_menu.add("删除该成员账号", lambda _e: _delete_vis_row(last_right_clicked_vis_row[0]), icon="trash")

    def _toggle_theme() -> None:
        nxt = "zinc-light" if "dark" in app.theme_name else "zinc-dark"
        app.set_theme(nxt)
        theme_btn.set_text("深色" if "light" in nxt else "浅色")

    theme_btn.on_click(lambda _e: _toggle_theme())

    def _switch_to_checkbox_mode(_ev: Event) -> None:
        mode_seg.select(0)
        grid.selection_mode("checkbox")
        _sync_batch_buttons()

    def _switch_to_radio_mode(_ev: Event) -> None:
        mode_seg.select(1)
        grid.selection_mode("radio")
        _sync_batch_buttons()

    cmd_palette.add("crud.new", "新建成员账号 (打开右侧表单抽屉)", lambda _e: open_create_drawer(), group="CRUD", icon="plus", shortcut="Ctrl+N")
    cmd_palette.add("crud.chk", "表格模式：切换为复选框多选模式", _switch_to_checkbox_mode, group="表格视图", icon="check")
    cmd_palette.add("crud.rad", "表格模式：切换为单选框模式", _switch_to_radio_mode, group="表格视图")
    cmd_palette.add("crud.theme", "切换深色 / 浅色外观主题", lambda _e: _toggle_theme(), group="外观")
    cmd_palette.bind_shortcut(win, "Ctrl+K")

    refresh_view()

    return CrudManagerHandles(
        app=app,
        window=win,
        grid=grid,
        pager=pager,
        empty_state=empty_state,
        search_input=search_in,
        dept_combo=dept_cb,
        status_seg=status_seg,
        mode_seg=mode_seg,
        page_size_select=page_size_sel,
        batch_delete_btn=batch_delete_btn,
        batch_toggle_btn=batch_toggle_btn,
        create_btn=create_btn,
        editor_drawer=editor_drawer,
        name_field=name_ff,
        name_input=name_in,
        email_field=email_ff,
        email_input=email_in,
        dept_select=dept_sel,
        role_select=role_sel,
        quota_num=quota_num,
        perm_multiselect=perm_ms,
        status_radio=status_rg,
        save_drawer_btn=save_drawer_btn,
        workflow_drawer=workflow_drawer,
        approval_steps=approval_steps,
        perm_transfer=perm_transfer,
        audit_timeline=audit_timeline,
        event_log_badge=event_log_badge,
        summary_text=summary_txt,
        cmd_palette=cmd_palette,
        status_bar=status_bar,
        records=records,
        page_record_indices=page_record_indices,
        refresh_view=refresh_view,
        open_create_drawer=open_create_drawer,
        submit_drawer_form=submit_drawer_form,
        batch_delete_checked=batch_delete_checked,
    )


def main() -> None:
    app = App(theme="zinc-dark", locale="zh-CN")
    build_crud_manager(app)
    app.run()


if __name__ == "__main__":
    main()
