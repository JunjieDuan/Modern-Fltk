"""Multilingual AI Chat, Streaming Markdown & Local RAG Studio built with ModernFltk.

Probes:
  1. Multi-threaded token-by-token AI streaming via App.spawn() + TaskContext +
     TaskHandle mid-stream cancellation, driving MarkdownView.stream_chunk(),
     live fenced-code extraction into CodeBlock, Spinner, and Skeleton shimmer.
  2. Dual backend: works 100% offline with a rich structured Markdown/Code
     knowledge simulator AND supports real OpenAI-compatible HTTP SSE endpoints
     (e.g., local Ollama http://127.0.0.1:11434/v1/chat/completions) via stdlib!
  3. Full Form Validation & RAG Configuration: FormField + .invalid() across
     ComboBox (allow_custom=True), Input (password & URL validation), Textarea,
     TagInput, FilePicker, FolderPicker, DatePicker, TimePicker, Calendar,
     NumberInput, Slider, RadioGroup, Switch, and Checkbox.
  4. Live 3-language hot-swap (zh-CN / en-US / ja-JP) via I18n + Avatar,
     EmptyState, Modal, State[T], AppStorage persistence, CommandPalette, and
     Notification.
"""

from __future__ import annotations

import json
import re
import time
import urllib.request
from dataclasses import dataclass, field
from typing import Any, Callable

from modernfltk import (
    Alert,
    App,
    AppStorage,
    Avatar,
    Badge,
    Button,
    Calendar,
    Card,
    Checkbox,
    CodeBlock,
    ComboBox,
    CommandPalette,
    DatePicker,
    EmptyState,
    Event,
    FilePicker,
    Flex,
    FolderPicker,
    FormField,
    I18n,
    Icon,
    Image,
    Input,
    Kbd,
    MarkdownView,
    Modal,
    Notification,
    NumberInput,
    PrimaryButton,
    ProgressBar,
    RadioGroup,
    Scroll,
    SecondaryButton,
    SegmentedControl,
    Separator,
    Sidebar,
    Skeleton,
    Slider,
    Spacer,
    Spinner,
    SplitPane,
    State,
    StatusBar,
    Switch,
    Tab,
    Tabs,
    TagInput,
    TaskContext,
    TaskHandle,
    Text,
    Textarea,
    TimePicker,
    TitleBar,
    Toast,
    Window,
)

AI_STUDIO_CATALOGS: dict[str, dict[str, Any]] = {
    "zh-CN": {
        "ai": {
            "title": "ModernFltk AI 智算工作台 · 流式 Markdown 与知识库",
            "nav": {
                "workspace": "智能工作台",
                "chat": "多轮流式对话",
                "rag": "知识库与定时索引",
                "settings": "模型与表单校验",
                "new_chat": "新建空白会话",
            },
            "empty": {
                "title": "开始一段新的技术探索对话",
                "desc": "支持多线程逐字流式 Markdown 渲染、代码块自动提取、中途打断生成与三语无缝热切换。",
                "action": "注入 Rust + PyO3 架构示例提问",
            },
            "chat": {
                "send": "发送提问",
                "stop": "停止生成",
                "clear": "清空当前会话",
                "export_modal": "导出会话预览",
                "thinking": "AI 正在推理并流式吐字...",
                "prompt_ph": "输入任何技术问题（如：如何设计十万行零卡顿虚拟表格？或粘贴代码片段）...",
                "artifact_title": "自动提取的代码产物 (Code Artifact)",
            },
            "rag": {
                "alert_title": "本地混合检索知识库 (Local RAG Pipeline)",
                "alert_desc": "选择本地文档目录与定时增量索引窗口，对话时将自动挂载命中的上下文标签。",
                "folder_lbl": "本地知识库根目录",
                "folder_desc": "支持 Markdown、Rust、Python 与 JSON 文档增量扫描",
                "file_lbl": "系统提示词模板文件 (System Prompt)",
                "file_desc": "可选挂载 .md / .txt 角色设定文件",
                "date_lbl": "下次全量重建日期",
                "time_lbl": "夜间低峰执行时间",
            },
            "form": {
                "endpoint_lbl": "OpenAI 兼容接口地址 (Base URL)",
                "endpoint_desc": "支持本地 Ollama (http://127.0.0.1:11434/v1) 或云端网关",
                "endpoint_err": "接口地址必须以 http:// 或 https:// 开头",
                "apikey_lbl": "访问密钥 (API Key)",
                "apikey_desc": "离线模拟模式下可留空；开启真实请求模式时必填",
                "apikey_err": "开启真实 HTTP 模式时必须填写有效密钥（至少 6 位）",
                "model_lbl": "推理模型选择 (ComboBox 可搜索/自定义)",
                "model_desc": "输入关键字即时过滤，也支持直接输入私有微调模型名",
                "model_err": "请选择或输入一个模型名称",
                "save": "校验并持久化保存配置",
            },
        }
    },
    "en-US": {
        "ai": {
            "title": "ModernFltk AI Studio · Streaming Markdown & Local RAG",
            "nav": {
                "workspace": "AI WORKSPACE",
                "chat": "Streaming Chat",
                "rag": "RAG & Schedule",
                "settings": "Model & Form Check",
                "new_chat": "New Empty Session",
            },
            "empty": {
                "title": "Start a New Engineering Conversation",
                "desc": "Powered by multi-threaded Markdown token streaming, live code extraction, instant cancellation, and live i18n.",
                "action": "Insert Sample Architecture Prompt",
            },
            "chat": {
                "send": "Send Prompt",
                "stop": "Stop Stream",
                "clear": "Clear Session",
                "export_modal": "Export Preview",
                "thinking": "Reasoning & streaming tokens...",
                "prompt_ph": "Ask an engineering question (e.g., How does O(1) DataGrid virtualization work?)...",
                "artifact_title": "Extracted Code Artifact",
            },
            "rag": {
                "alert_title": "Local Hybrid RAG Knowledge Base",
                "alert_desc": "Bind a local documentation folder and scheduled indexing window to ground model answers.",
                "folder_lbl": "Knowledge Root Directory",
                "folder_desc": "Indexes Markdown, Rust, Python, and JSON files incrementally",
                "file_lbl": "System Prompt Template File",
                "file_desc": "Optional .md / .txt system persona file",
                "date_lbl": "Next Full Re-index Date",
                "time_lbl": "Off-Peak Execution Time",
            },
            "form": {
                "endpoint_lbl": "OpenAI-Compatible Endpoint URL",
                "endpoint_desc": "Works with local Ollama (http://127.0.0.1:11434/v1) or cloud gateways",
                "endpoint_err": "Endpoint URL must start with http:// or https://",
                "apikey_lbl": "API Secret Key",
                "apikey_desc": "Optional in offline simulator mode; required when Live HTTP mode is enabled",
                "apikey_err": "Live HTTP mode requires an API key of at least 6 characters",
                "model_lbl": "Inference Model (Searchable ComboBox)",
                "model_desc": "Filter presets or type a custom fine-tuned model identifier",
                "model_err": "Please select or enter a model identifier",
                "save": "Validate & Persist Settings",
            },
        }
    },
    "ja-JP": {
        "ai": {
            "title": "ModernFltk AI スタジオ · ストリーミング Markdown & RAG",
            "nav": {
                "workspace": "AI ワークスペース",
                "chat": "ストリーミング対話",
                "rag": "知識ベースと予約",
                "settings": "モデルとフォーム検証",
                "new_chat": "新規チャット作成",
            },
            "empty": {
                "title": "新しい技術対話を始めましょう",
                "desc": "マルチスレッド Markdown ストリーミング、コード自動抽出、途中停止、日中英リアルタイム切替に対応。",
                "action": "アーキテクチャ質問サンプルを挿入",
            },
            "chat": {
                "send": "送信する",
                "stop": "生成を停止",
                "clear": "履歴をクリア",
                "export_modal": "エクスポート確認",
                "thinking": "推論およびトークン生成中...",
                "prompt_ph": "技術的な質問を入力してください（例：10万行仮想テーブルの設計方法）...",
                "artifact_title": "自動抽出コードアーティファクト",
            },
            "rag": {
                "alert_title": "ローカル RAG ナレッジパイプライン",
                "alert_desc": "ローカルドキュメントフォルダと夜間インデックス時刻を設定し、文脈タグを自動付与します。",
                "folder_lbl": "ナレッジルートフォルダ",
                "folder_desc": "Markdown・Rust・Python・JSON を増分スキャンします",
                "file_lbl": "システムプロンプトファイル",
                "file_desc": "任意の .md / .txt テンプレートを指定可能",
                "date_lbl": "次回フル再構築日",
                "time_lbl": "夜間バッチ実行時刻",
            },
            "form": {
                "endpoint_lbl": "OpenAI 互換エンドポイント URL",
                "endpoint_desc": "ローカル Ollama (http://127.0.0.1:11434/v1) またはクラウド API に対応",
                "endpoint_err": "URL は http:// または https:// で始まる必要があります",
                "apikey_lbl": "API シークレットキー",
                "apikey_desc": "オフライン模擬モードでは省略可。実 HTTP 通信時は必須です",
                "apikey_err": "実 HTTP モードでは 6 文字以上の API キーが必要です",
                "model_lbl": "推論モデル選択 (検索・カスタム入力対応)",
                "model_desc": "キーワード絞り込み、または独自モデル名の直接入力が可能",
                "model_err": "モデル名を選択または入力してください",
                "save": "検証して設定を保存",
            },
        }
    },
}

SVG_AI_SPARK = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">
  <rect x="2" y="2" width="28" height="28" rx="8" fill="#6366F1"/>
  <path d="M16 7 L18.6 13.4 L25 16 L18.6 18.6 L16 25 L13.4 18.6 L7 16 L13.4 13.4 Z" fill="#FFFFFF"/>
</svg>"""

FENCED_CODE_RE = re.compile(r"```([a-zA-Z0-9_+-]*)\n(.*?)```", re.DOTALL)


@dataclass
class ChatSession:
    session_id: str
    title: str
    transcript_md: str = ""
    turn_count: int = 0
    last_code: str = ""
    last_code_lang: str = "python"
    tags: list[str] = field(default_factory=lambda: ["@architecture", "@rust", "@pyo3"])


def _build_offline_markdown_reply(
    prompt: str,
    model_name: str,
    persona: str,
    tags: list[str],
    locale: str,
) -> str:
    tag_line = " ".join(f"`{t}`" for t in tags) if tags else "`@general`"
    if locale == "en-US":
        return (
            f"### Assistant ({model_name} · {persona})\n\n"
            f"Context Tags: {tag_line}\n\n"
            f"Here is a structured analysis for **\"{prompt[:68]}\"**:\n\n"
            f"- **Thread Isolation**: Keep GUI widgets strictly on the `ThreadId` that created `App`, and offload heavy I/O via `app.spawn(...)`.\n"
            f"- **Viewport Virtualization**: Render only the visible ~20 rows in `DataGrid` so 100,000 rows take `< 1 ms`.\n"
            f"- **Incremental Streaming**: Append token deltas via `MarkdownView.stream_chunk()` with automatic bottom pinning.\n\n"
            f"> Tip: Press `Ctrl+K` at any time to switch models, locales, or sessions.\n\n"
            f"```python\n"
            f"from modernfltk import App, Window, DataGrid\n\n"
            f"app = App(theme=\"zinc-dark\")\n"
            f"with Window(\"Virtualized 100k Grid\", width=720, height=420):\n"
            f"    grid = DataGrid([\"ID\", \"Subsystem\", \"Payload\"]).flex(1.0)\n"
            f"    grid.set_virtual_source(100_000, lambda r, c: f\"cell-{{r}}-{{c}}\")\n"
            f"```\n"
        )
    if locale == "ja-JP":
        return (
            f"### アシスタント回答 ({model_name} · {persona})\n\n"
            f"参照タグ: {tag_line}\n\n"
            f"**「{prompt[:60]}」** に対する設計ポイントは以下の通りです：\n\n"
            f"- **単一 GUI スレッド保護**: `#[pyclass(unsendable)]` と `App.spawn` により GIL 競合を防止します。\n"
            f"- **O(1) 仮想スクロール**: `DataGrid.set_virtual_source` で 10 万行データも瞬時に描画します。\n"
            f"- **部分再描画ガード**: `Damage::Child` 判定で背景の過剰塗りつぶしを抑止します。\n\n"
            f"```rust\n"
            f"pub fn ensure_gui_thread() -> MfltkResult<()> {{\n"
            f"    if std::thread::current().id() != gui_thread_id() {{\n"
            f"        return Err(MfltkError::Thread(\"GUI thread required\".into()));\n"
            f"    }}\n"
            f"    Ok(())\n"
            f"}}\n"
            f"```\n"
        )
    return (
        f"### 智能助手回答 ({model_name} · {persona})\n\n"
        f"命中知识标签：{tag_line}\n\n"
        f"针对您的提问 **「{prompt[:60]}」**，核心工程建议如下：\n\n"
        f"- **主线程确定性安全**：所有控件句柄声明为 `unsendable`，后台推理通过 `app.spawn()` 投递进度并在主线程安全刷新。\n"
        f"- **十万行 O(1) 视口虚拟化**：`DataGrid.set_virtual_source` 仅按需拉取当前可视区约 20 行单元格，内存与帧率恒定。\n"
        f"- **流式 Markdown 渲染**：通过 `MarkdownView.stream_chunk()` 逐块拼接并自动锁定底部视口，支持随时点击 **停止生成** 打断任务。\n\n"
        f"> 架构提示：右侧代码面板已自动从流式响应中提取代码块，支持一键复制。\n\n"
        f"```python\n"
        f"from modernfltk import App, MarkdownView, TaskContext\n\n"
        f"def stream_worker(ctx: TaskContext) -> str:\n"
        f"    for idx, tok in enumerate([\"# 标题\\n\", \"- 高性能流式渲染\\n\"]):\n"
        f"        if ctx.is_cancelled:\n"
        f"            return \"cancelled\"\n"
        f"        ctx.report((idx + 1) / 2.0, tok)\n"
        f"    return \"done\"\n"
        f"```\n"
    )


def _stream_response_worker(
    ctx: TaskContext,
    prompt: str,
    model_name: str,
    persona: str,
    tags: list[str],
    locale: str,
    live_http: bool,
    endpoint_url: str,
    api_key: str,
    step_delay_sec: float,
) -> str:
    """Worker thread: either queries an OpenAI-compatible HTTP endpoint or streams deterministic chunks."""
    if live_http:
        url = endpoint_url.rstrip("/") + "/chat/completions"
        payload = json.dumps(
            {
                "model": model_name,
                "messages": [
                    {"role": "system", "content": f"Persona: {persona}. Reply in Markdown ({locale})."},
                    {"role": "user", "content": prompt},
                ],
                "stream": False,
            }
        ).encode("utf-8")
        headers = {"Content-Type": "application/json"}
        if api_key:
            headers["Authorization"] = f"Bearer {api_key}"
        req = urllib.request.Request(url, data=payload, headers=headers, method="POST")
        ctx.report(0.1, "")
        with urllib.request.urlopen(req, timeout=15.0) as resp:
            body = json.loads(resp.read().decode("utf-8"))
            full_text = str(body["choices"][0]["message"]["content"])
    else:
        full_text = _build_offline_markdown_reply(prompt, model_name, persona, tags, locale)

    # Tokenize into smooth ~10-16 char chunks for streaming UI delivery
    chunk_size = 14
    chunks = [full_text[i : i + chunk_size] for i in range(0, len(full_text), chunk_size)]
    total = max(1, len(chunks))
    emitted = 0
    for idx, piece in enumerate(chunks):
        if ctx.is_cancelled:
            return f"cancelled:{emitted}"
        if step_delay_sec > 0.0:
            time.sleep(step_delay_sec)
        emitted += len(piece)
        ctx.report((idx + 1) / total, piece)
    return f"completed:{emitted}"


@dataclass
class AiChatHandles:
    app: App
    window: Window
    storage: AppStorage
    sidebar: Sidebar
    tabs: Tabs
    empty_state: EmptyState
    markdown_view: MarkdownView
    artifact_code: CodeBlock
    prompt_input: Textarea
    tag_input: TagInput
    attachment_picker: FilePicker
    send_btn: PrimaryButton
    stop_btn: Button
    thinking_spinner: Spinner
    thinking_skeleton: Skeleton
    stream_progress: ProgressBar
    rag_folder: FolderPicker
    rag_prompt_file: FilePicker
    rag_date: DatePicker
    rag_time: TimePicker
    rag_calendar: Calendar
    endpoint_field: FormField
    endpoint_input: Input
    apikey_field: FormField
    apikey_input: Input
    model_field: FormField
    model_combo: ComboBox
    live_http_switch: Switch
    temp_slider: Slider
    ctx_num: NumberInput
    persona_radio: RadioGroup
    cmd_palette: CommandPalette
    status_bar: StatusBar
    token_state: State[int]
    sessions: list[ChatSession]
    send_prompt_now: Callable[[str | None], TaskHandle | None]
    validate_and_save_settings: Callable[[], bool]


def build_ai_chat_client(
    app: App,
    *,
    storage_path: str | None = None,
    stream_step_delay_sec: float = 0.018,
    dispatch_os_notifications: bool = False,
) -> AiChatHandles:
    """Construct the Multilingual AI Chat & Local RAG Studio and return handles."""
    I18n.load(AI_STUDIO_CATALOGS)
    storage = AppStorage("modernfltk_ai_chat_studio", custom_path=storage_path)
    token_state: State[int] = State(int(storage.get("total_tokens", 1280)))

    sessions: list[ChatSession] = [
        ChatSession(
            session_id="s1",
            title="ModernFltk 架构问答",
            transcript_md=(
                "## 👤 用户提问\n"
                "请简述 ModernFltk 如何兼顾 Python 易用性与 Rust 内存安全？\n\n"
                "### 智能助手回答 (deepseek-r1-32b · 架构专家)\n\n"
                "- **零 `unsafe` 铁律**：Rust 核心开启 `#![forbid(unsafe_code)]`，杜绝悬垂指针与双重释放。\n"
                "- **单线程所有权**：所有暴露给 Python 的控件均标记 `#[pyclass(unsendable)]`，跨线程误调用立即抛出 `ModernFltkThreadError`。\n"
                "- **声明式上下文树**：通过 `with Window / Flex / Tabs:` 自动管理容器压栈与弹栈，隐藏底层 `begin()/end()`。\n\n"
                "```python\n"
                "with Window(title=\"Hello\", frameless=True) as win:\n"
                "    PrimaryButton(\"Run\").on_click(lambda ev: print(ev.widget_id))\n"
                "```\n"
            ),
            turn_count=1,
            last_code='with Window(title="Hello", frameless=True) as win:\n    PrimaryButton("Run").on_click(lambda ev: print(ev.widget_id))',
            last_code_lang="python",
        ),
        ChatSession(
            session_id="s2",
            title="空白探索会话 (Empty)",
            transcript_md="",
            turn_count=0,
        ),
    ]
    active_idx = [0]
    active_handle: list[TaskHandle | None] = [None]

    cmd_palette = CommandPalette()

    with Window(
        title=I18n.t("ai.title"),
        width=1240,
        height=790,
        frameless=True,
        corner_radius=8,
    ) as win:
        win.min_size(960, 620).icon("globe").i18n_title("ai.title")
        if storage_path is not None:
            win.persist(storage, "chat_window")

        # 1. Frameless TitleBar with 3-language live switcher + Avatar + Token counter
        with TitleBar(height=44, gap=8):
            Image.from_svg(SVG_AI_SPARK, width=22, height=22)
            Text(I18n.t("ai.title")).i18n("ai.title").size(13).weight("bold")
            Spacer()
            tok_badge = Badge(f"Tokens: {token_state.get():,}", variant="secondary")
            Spacer(size=6)
            lang_seg = SegmentedControl(
                ["中文", "English", "日本語"],
                value={"zh-CN": "中文", "en-US": "English", "ja-JP": "日本語"}.get(app.locale, "中文"),
            )
            Spacer(size=6)
            Kbd("Ctrl+K")
            Button("Cmd", variant="ghost", icon="search").padding((8, 4)).on_click(
                lambda _e: cmd_palette.toggle(win)
            )
            theme_btn = Button("浅色", variant="ghost").padding((8, 4))
            Avatar(text="JD", size=28, status="online", color="#6366F1")

        # 2. Main Body: Sidebar + Multi-Tab AI Studio
        with Flex.column(padding=0, gap=0, fill=True):
            with Flex.row(padding=0, gap=0, fill=True).flex(1.0):
                sidebar = (
                    Sidebar(width=216, collapsed_width=56)
                    .section(I18n.t("ai.nav.workspace"), i18n_key="ai.nav.workspace")
                    .item("chat", I18n.t("ai.nav.chat"), icon="code", badge="S1", i18n_key="ai.nav.chat")
                    .item("rag", I18n.t("ai.nav.rag"), icon="database", i18n_key="ai.nav.rag")
                    .item("settings", I18n.t("ai.nav.settings"), icon="settings", i18n_key="ai.nav.settings")
                    .footer_item("new_chat", I18n.t("ai.nav.new_chat"), icon="plus", i18n_key="ai.nav.new_chat")
                )

                with Flex.column(padding=(14, 10, 14, 10), gap=10, fill=True).flex(1.0):
                    with Tabs(active=0, fill=True) as main_tabs:
                        # ==================== TAB 0: STREAMING CHAT ====================
                        with Tab(I18n.t("ai.nav.chat"), padding=10, gap=10) as tab_chat:
                            tab_chat.i18n("ai.nav.chat")

                            # Session selector bar
                            with Flex.row(align="center", gap=8, fill=False):
                                Avatar(text="AI", size=30, shape="rounded", status="online", color="#10B981")
                                session_seg = SegmentedControl(
                                    ["会话 1 · 架构问答", "会话 2 · 新对话"],
                                    value="会话 1 · 架构问答",
                                )
                                model_pill = Badge(
                                    str(storage.get("model", "deepseek-r1-32b")),
                                    variant="default",
                                )
                                Spacer()
                                clear_btn = SecondaryButton(I18n.t("ai.chat.clear"), icon="trash").i18n("ai.chat.clear").padding((10, 5))
                                export_btn = Button(I18n.t("ai.chat.export_modal"), variant="outline", icon="download").i18n("ai.chat.export_modal").padding((10, 5))

                            # EmptyState (visible when active session has 0 turns)
                            empty_state = (
                                EmptyState(
                                    title=I18n.t("ai.empty.title"),
                                    description=I18n.t("ai.empty.desc"),
                                    icon="zap",
                                    action_label=I18n.t("ai.empty.action"),
                                )
                                .i18n("ai.empty.title", "ai.empty.desc", "ai.empty.action")
                                .height(220)
                                .visible(False)
                            )

                            # Streaming status strip (Spinner + Skeleton + ProgressBar)
                            with Flex.row(align="center", gap=10, fill=False) as thinking_row:
                                thinking_spinner = Spinner(
                                    size=18,
                                    label=I18n.t("ai.chat.thinking"),
                                    spinning=False,
                                ).width(240)
                                thinking_skeleton = Skeleton(height=14, animated=False).flex(1.0)
                                stream_progress = ProgressBar(value=0.0).width(160).height(8)
                            thinking_row.visible(False)

                            # Split: Left Streaming MarkdownView | Right Extracted CodeBlock
                            with SplitPane(direction="horizontal", ratio=0.63, fill=True):
                                md_view = MarkdownView(
                                    markdown=sessions[0].transcript_md,
                                    scrollable=True,
                                ).flex(1.0)

                                with Flex.column(padding=0, gap=6, fill=True):
                                    with Flex.row(align="center", gap=6, fill=False):
                                        Icon("code", size=15, color="primary")
                                        Text(I18n.t("ai.chat.artifact_title")).i18n("ai.chat.artifact_title").size(12).weight("bold")
                                        Spacer()
                                        code_lang_badge = Badge("python", variant="outline")
                                    artifact_code = CodeBlock(
                                        code=sessions[0].last_code,
                                        language=sessions[0].last_code_lang,
                                        line_numbers=True,
                                        wrap=True,
                                    ).flex(1.0)

                            # Prompt Composer Card
                            with Card(padding=10, gap=8):
                                with Flex.row(align="center", gap=8, fill=False):
                                    tag_in = TagInput(
                                        tags=sessions[0].tags,
                                        placeholder="输入知识标签回车...",
                                        max_tags=6,
                                    ).flex(1.0)
                                    attach_picker = FilePicker(
                                        placeholder="附加参考代码/文档...",
                                        filter="*.py;*.rs;*.md;*.json",
                                    ).width(260)

                                with Flex.row(align="stretch", gap=8, fill=False):
                                    prompt_in = (
                                        Textarea(
                                            value="",
                                            placeholder=I18n.t("ai.chat.prompt_ph"),
                                        )
                                        .i18n_placeholder("ai.chat.prompt_ph")
                                        .height(74)
                                        .flex(1.0)
                                    )
                                    with Flex.column(gap=6, width=136, fill=False):
                                        send_btn = PrimaryButton(I18n.t("ai.chat.send"), icon="play").i18n("ai.chat.send")
                                        stop_btn = (
                                            Button(I18n.t("ai.chat.stop"), variant="danger", icon="close")
                                            .i18n("ai.chat.stop")
                                            .disabled(True)
                                        )

                        # ==================== TAB 1: RAG & SCHEDULE ====================
                        with Tab(I18n.t("ai.nav.rag"), padding=12, gap=12) as tab_rag:
                            tab_rag.i18n("ai.nav.rag")
                            with Scroll(direction="vertical", gap=12, fill=True):
                                Alert(
                                    title=I18n.t("ai.rag.alert_title"),
                                    description=I18n.t("ai.rag.alert_desc"),
                                    variant="info",
                                ).i18n("ai.rag.alert_title", "ai.rag.alert_desc")

                                with SplitPane(direction="horizontal", ratio=0.58, height=340, fill=False):
                                    with Card(padding=14, gap=12):
                                        with FormField(
                                            label=I18n.t("ai.rag.folder_lbl"),
                                            description=I18n.t("ai.rag.folder_desc"),
                                            required=True,
                                        ) as folder_ff:
                                            folder_ff.i18n("ai.rag.folder_lbl", "ai.rag.folder_desc")
                                            rag_folder = FolderPicker(
                                                value=str(storage.get("rag_folder", "D:/codes/rust/Modern-Fltk/docs")),
                                            )

                                        with FormField(
                                            label=I18n.t("ai.rag.file_lbl"),
                                            description=I18n.t("ai.rag.file_desc"),
                                        ) as file_ff:
                                            file_ff.i18n("ai.rag.file_lbl", "ai.rag.file_desc")
                                            rag_file = FilePicker(
                                                value=str(storage.get("rag_prompt_file", "D:/codes/rust/Modern-Fltk/README.md")),
                                                filter="*.md;*.txt",
                                            )

                                        with Flex.row(gap=12):
                                            with FormField(label=I18n.t("ai.rag.date_lbl")) as date_ff:
                                                date_ff.i18n("ai.rag.date_lbl")
                                                rag_date = DatePicker(value="2026-05-01")
                                            with FormField(label=I18n.t("ai.rag.time_lbl")) as time_ff:
                                                time_ff.i18n("ai.rag.time_lbl")
                                                rag_time = TimePicker(value="02:30", step_minutes=15)

                                        Checkbox("启用代码 AST 语义分块 (Rust / Python Symbol Chunking)", checked=True)

                                    with Card(padding=14, gap=8):
                                        Text("索引排期日历视图 (Calendar)").size(13).weight("bold")
                                        rag_cal = Calendar(value="2026-05-01")

                        # ==================== TAB 2: MODEL & FORM VALIDATION ====================
                        with Tab(I18n.t("ai.nav.settings"), padding=12, gap=12) as tab_set:
                            tab_set.i18n("ai.nav.settings")
                            with Scroll(direction="vertical", gap=12, fill=True):
                                with Card(padding=16, gap=12):
                                    live_http_sw = Switch(
                                        "开启真实 OpenAI 兼容 HTTP 接口请求（关闭则使用内置离线多线程流式引擎）",
                                        checked=bool(storage.get("live_http", False)),
                                    )

                                    with FormField(
                                        label=I18n.t("ai.form.endpoint_lbl"),
                                        description=I18n.t("ai.form.endpoint_desc"),
                                        required=True,
                                    ) as endpoint_ff:
                                        endpoint_ff.i18n("ai.form.endpoint_lbl", "ai.form.endpoint_desc")
                                        endpoint_in = Input(
                                            value=str(storage.get("endpoint", "http://127.0.0.1:11434/v1")),
                                        )

                                    with FormField(
                                        label=I18n.t("ai.form.apikey_lbl"),
                                        description=I18n.t("ai.form.apikey_desc"),
                                    ) as apikey_ff:
                                        apikey_ff.i18n("ai.form.apikey_lbl", "ai.form.apikey_desc")
                                        apikey_in = Input(
                                            value=str(storage.get("api_key", "")),
                                            password=True,
                                            placeholder="sk-...",
                                        )

                                    with FormField(
                                        label=I18n.t("ai.form.model_lbl"),
                                        description=I18n.t("ai.form.model_desc"),
                                        required=True,
                                    ) as model_ff:
                                        model_ff.i18n("ai.form.model_lbl", "ai.form.model_desc")
                                        model_cb = ComboBox(
                                            options=[
                                                "deepseek-r1-32b",
                                                "qwen2.5-coder-32b-instruct",
                                                "claude-sonnet-4",
                                                "gpt-4.1",
                                                "llama-3.3-70b-versatile",
                                            ],
                                            value=str(storage.get("model", "deepseek-r1-32b")),
                                            allow_custom=True,
                                            clearable=True,
                                        )

                                    with Flex.row(gap=16, align="center"):
                                        with FormField(label="采样温度 (Temperature 0.0 ~ 1.5)").flex(1.0):
                                            temp_sl = Slider(
                                                min=0.0,
                                                max=1.5,
                                                value=float(storage.get("temperature", 0.3)),
                                                step=0.1,
                                            )
                                        with FormField(label="上下文窗口上限 (Context Window)"):
                                            ctx_num = NumberInput(
                                                value=float(storage.get("ctx_window", 32768)),
                                                min=2048.0,
                                                max=131072.0,
                                                step=2048.0,
                                                precision=0,
                                            ).width(160)

                                    with FormField(label="回答角色风格 (Persona Style)"):
                                        persona_rg = RadioGroup(
                                            options=["架构专家", "精简代码优先", "循序渐进教学"],
                                            value=str(storage.get("persona", "架构专家")),
                                            direction="row",
                                            gap=18,
                                        )

                                    with Flex.row(gap=10):
                                        save_cfg_btn = PrimaryButton(I18n.t("ai.form.save"), icon="save").i18n("ai.form.save")
                                        test_invalid_btn = SecondaryButton("模拟非法地址触发红框校验", icon="warning")

            status_bar = StatusBar("就绪 · 离线多线程流式推理已激活 | 支持中文 / English / 日本語实时热切换")

    # ==================== SESSION & STREAMING CONTROLLERS ====================
    token_state.subscribe(lambda total: tok_badge.set_text(f"Tokens: {total:,}"))

    def _extract_latest_code(md_text: str) -> tuple[str, str] | None:
        matches = FENCED_CODE_RE.findall(md_text)
        if not matches:
            return None
        lang, body = matches[-1]
        return (lang.strip() or "text", body.strip())

    def _sync_session_ui() -> None:
        sess = sessions[active_idx[0]]
        is_empty = len(sess.transcript_md.strip()) == 0
        empty_state.visible(is_empty)
        md_view.set_markdown(sess.transcript_md if not is_empty else "*等待发送首条提问...*")
        if not is_empty:
            md_view.scroll_to_bottom()
        artifact_code.set_code(sess.last_code or "# 代码产物将在流式回复包含 ``` 代码块时自动提取", language=sess.last_code_lang)
        code_lang_badge.set_text(sess.last_code_lang)
        tag_in.set_tags(sess.tags)
        sidebar.set_badge("chat", f"S{active_idx[0] + 1}")

    def _switch_session(idx: int) -> None:
        if 0 <= idx < len(sessions):
            active_idx[0] = idx
            session_seg.select(idx)
            _sync_session_ui()

    session_seg.on_change(lambda ev: _switch_session(ev.index or 0))

    def _insert_sample_prompt(_ev: Event) -> None:
        sample = {
            "zh-CN": "请演示如何使用 ModernFltk 实现十万行虚拟表格与后台多线程进度汇报？",
            "en-US": "How do I combine 100k-row DataGrid virtualization with App.spawn background streaming?",
            "ja-JP": "ModernFltk で 10 万行の仮想 DataGrid と非同期バックグラウンド処理を連携する方法は？",
        }.get(app.locale, "请演示 ModernFltk 架构设计要点")
        prompt_in.set_value(sample)
        send_prompt_now(sample)

    empty_state.on_action(_insert_sample_prompt)

    def _set_streaming_ui(running: bool) -> None:
        thinking_row.visible(running)
        thinking_spinner.set_spinning(running)
        thinking_skeleton.set_animated(running)
        send_btn.disabled(running)
        stop_btn.disabled(not running)

    def send_prompt_now(override_prompt: str | None = None) -> TaskHandle | None:
        if active_handle[0] is not None and active_handle[0].is_running:
            return active_handle[0]
        raw_prompt = (override_prompt if override_prompt is not None else prompt_in.value).strip()
        if not raw_prompt:
            prompt_in.invalid(True)
            Toast.show(win, "请先输入提问内容再发送", variant="warning")
            return None
        prompt_in.invalid(False)
        prompt_in.set_value("")

        sess = sessions[active_idx[0]]
        sess.tags = tag_in.tags
        attach_note = f"\n\n📎 附件: `{attach_picker.value}`" if attach_picker.value else ""
        header_block = (
            ("\n\n---\n\n" if sess.transcript_md.strip() else "")
            + f"## 👤 {raw_prompt}{attach_note}\n\n"
        )
        sess.transcript_md += header_block
        sess.turn_count += 1
        empty_state.visible(False)
        md_view.set_markdown(sess.transcript_md)
        md_view.scroll_to_bottom()

        stream_progress.set_value(2.0)
        _set_streaming_ui(True)

        chosen_model = model_cb.value or "deepseek-r1-32b"
        chosen_persona = persona_rg.value or "架构专家"

        def _on_chunk(pct: float, delta: str) -> None:
            stream_progress.set_value(pct * 100.0)
            if delta:
                sess.transcript_md += delta
                md_view.stream_chunk(delta)
                token_state.set(token_state.get() + max(1, len(delta) // 4))
                extracted = _extract_latest_code(sess.transcript_md)
                if extracted is not None:
                    sess.last_code_lang, sess.last_code = extracted
                    code_lang_badge.set_text(sess.last_code_lang)
                    artifact_code.set_code(sess.last_code, language=sess.last_code_lang)

        def _on_done(result: str) -> None:
            _set_streaming_ui(False)
            storage.set("total_tokens", token_state.get())
            if result.startswith("cancelled:"):
                sess.transcript_md += "\n\n> *[已由用户手动中断流式生成]*\n"
                md_view.set_markdown(sess.transcript_md).scroll_to_bottom()
                status_bar.set_text("已中断当前 AI 流式生成任务")
            else:
                status_bar.set_text(f"流式回复完成 · 累计消耗 {token_state.get():,} Tokens")
                Notification.send(
                    "ModernFltk AI 回复已完成",
                    f"模型 {chosen_model} 已完成回答并提取代码片段",
                    level="info",
                    dispatch_os=dispatch_os_notifications,
                )

        def _on_err(err: str) -> None:
            _set_streaming_ui(False)
            Toast.show(win, f"推理请求异常: {err}", variant="danger")
            status_bar.set_text(f"请求失败: {err}")

        handle = app.spawn(
            _stream_response_worker,
            raw_prompt,
            chosen_model,
            chosen_persona,
            list(sess.tags),
            app.locale,
            live_http_sw.checked,
            endpoint_in.value.strip(),
            apikey_in.value.strip(),
            stream_step_delay_sec,
            window=win,
            on_progress=_on_chunk,
            on_done=_on_done,
            on_error=_on_err,
        )
        active_handle[0] = handle
        return handle

    def _stop_generation(_ev: Event) -> None:
        if active_handle[0] is not None and active_handle[0].is_running:
            active_handle[0].cancel()
            status_bar.set_text("正在发送原子取消信号至后台推理线程...")

    send_btn.on_click(lambda _e: send_prompt_now(None))
    stop_btn.on_click(_stop_generation)
    prompt_in.on_change(lambda _e: prompt_in.invalid(False) if prompt_in.is_invalid and prompt_in.value.strip() else None)

    def _clear_current_session(_ev: Event) -> None:
        sess = sessions[active_idx[0]]
        sess.transcript_md = ""
        sess.last_code = ""
        sess.turn_count = 0
        _sync_session_ui()

    clear_btn.on_click(_clear_current_session)

    def _open_export_modal(_ev: Event) -> None:
        sess = sessions[active_idx[0]]
        with Modal(title="导出会话 Markdown 预览", width=560, height=380, resizable=True) as modal:
            with Flex.column(padding=16, gap=10, fill=True):
                Text(f"会话：{sess.title}（共 {sess.turn_count} 轮问答）").size(14).weight("bold")
                CodeBlock(
                    code=sess.transcript_md or "# 当前会话为空",
                    language="markdown",
                    wrap=True,
                ).flex(1.0)
                with Flex.row(gap=8):
                    Spacer()
                    PrimaryButton("复制全文并关闭", icon="copy").on_click(
                        lambda _e: (App.clipboard_set(sess.transcript_md), modal.close())
                    )
                    SecondaryButton("关闭").on_click(lambda _e: modal.close())

    export_btn.on_click(_open_export_modal)

    # ==================== FORM VALIDATION & PERSISTENCE ====================
    def validate_and_save_settings() -> bool:
        ok = True
        ep = endpoint_in.value.strip()
        if not (ep.startswith("http://") or ep.startswith("https://")):
            endpoint_ff.i18n_error("ai.form.endpoint_err")
            ok = False
        else:
            endpoint_ff.clear_error()

        key_val = apikey_in.value.strip()
        if live_http_sw.checked and len(key_val) < 6:
            apikey_ff.i18n_error("ai.form.apikey_err")
            ok = False
        else:
            apikey_ff.clear_error()

        mdl = (model_cb.value or "").strip()
        if not mdl:
            model_ff.i18n_error("ai.form.model_err")
            ok = False
        else:
            model_ff.clear_error()

        if not rag_folder.value.strip():
            folder_ff.set_error("知识库目录不能为空")
            ok = False
        else:
            folder_ff.clear_error()

        if not ok:
            Toast.show(win, "配置存在校验未通过项，请根据红框提示修正", variant="danger")
            return False

        storage.set("live_http", live_http_sw.checked, auto_save=False)
        storage.set("endpoint", ep, auto_save=False)
        storage.set("api_key", key_val, auto_save=False)
        storage.set("model", mdl, auto_save=False)
        storage.set("temperature", temp_sl.value, auto_save=False)
        storage.set("ctx_window", int(ctx_num.value), auto_save=False)
        storage.set("persona", persona_rg.value or "架构专家", auto_save=False)
        storage.set("rag_folder", rag_folder.value.strip(), auto_save=False)
        storage.set("rag_prompt_file", rag_file.value.strip(), auto_save=False)
        storage.save()

        model_pill.set_text(mdl)
        Toast.show(win, f"配置已校验通过并持久化至本地 JSON ({mdl})", variant="success")
        return True

    save_cfg_btn.on_click(lambda _e: validate_and_save_settings())

    def _trigger_invalid_demo(_ev: Event) -> None:
        endpoint_in.set_value("ftp://invalid-endpoint")
        validate_and_save_settings()

    test_invalid_btn.on_click(_trigger_invalid_demo)

    # Sync Calendar <-> DatePicker
    rag_cal.on_change(lambda _e: rag_date.set_value(rag_cal.value))
    rag_date.on_change(lambda _e: rag_cal.set_value(rag_date.value))

    # Navigation & Locale Switching
    nav_keys = ["chat", "rag", "settings"]

    def _on_sidebar(ev: Event) -> None:
        key = str(ev.value or "")
        if key == "new_chat":
            main_tabs.set_active(0)
            _switch_session(1)
            return
        if key in nav_keys:
            main_tabs.set_active(nav_keys.index(key))

    sidebar.on_change(_on_sidebar)
    main_tabs.on_change(
        lambda ev: sidebar.select(nav_keys[ev.index]) if ev.index is not None and 0 <= ev.index < len(nav_keys) else None
    )

    locale_codes = ["zh-CN", "en-US", "ja-JP"]
    lang_seg.on_change(
        lambda ev: (
            app.set_locale(locale_codes[ev.index])
            if ev.index is not None and 0 <= ev.index < len(locale_codes)
            else None
        )
    )
    sub_id = I18n.on_change(
        lambda _loc: (
            thinking_spinner.set_label(I18n.t("ai.chat.thinking"))
            if not win.is_closed
            else None
        )
    )
    win.on_close(lambda _ev: (I18n.unsubscribe(sub_id), None)[1])

    def _toggle_theme() -> None:
        nxt = "zinc-light" if "dark" in app.theme_name else "zinc-dark"
        app.set_theme(nxt)
        theme_btn.set_text("深色" if "light" in nxt else "浅色")

    theme_btn.on_click(lambda _e: _toggle_theme())

    # CommandPalette (Ctrl+K)
    cmd_palette.add("nav.chat", "切换至：多轮流式对话工作台", lambda _e: main_tabs.set_active(0), group="导航", icon="code")
    cmd_palette.add("nav.rag", "切换至：本地 RAG 知识库与排期", lambda _e: main_tabs.set_active(1), group="导航", icon="database")
    cmd_palette.add("nav.cfg", "切换至：模型参数与表单校验", lambda _e: main_tabs.set_active(2), group="导航", icon="settings")
    cmd_palette.add("chat.sample", "对话：立即发送架构示例流式提问", _insert_sample_prompt, group="AI 操作", icon="play")
    cmd_palette.add("lang.zh", "语言：切换为简体中文 (zh-CN)", lambda _e: (lang_seg.select(0), app.set_locale("zh-CN")), group="多国语", icon="globe")
    cmd_palette.add("lang.en", "Language: Switch to English (en-US)", lambda _e: (lang_seg.select(1), app.set_locale("en-US")), group="多国语", icon="globe")
    cmd_palette.add("lang.ja", "言語：日本語に切り替え (ja-JP)", lambda _e: (lang_seg.select(2), app.set_locale("ja-JP")), group="多国语", icon="globe")
    cmd_palette.bind_shortcut(win, "Ctrl+K")

    sidebar.select("chat")
    _sync_session_ui()

    return AiChatHandles(
        app=app,
        window=win,
        storage=storage,
        sidebar=sidebar,
        tabs=main_tabs,
        empty_state=empty_state,
        markdown_view=md_view,
        artifact_code=artifact_code,
        prompt_input=prompt_in,
        tag_input=tag_in,
        attachment_picker=attach_picker,
        send_btn=send_btn,
        stop_btn=stop_btn,
        thinking_spinner=thinking_spinner,
        thinking_skeleton=thinking_skeleton,
        stream_progress=stream_progress,
        rag_folder=rag_folder,
        rag_prompt_file=rag_file,
        rag_date=rag_date,
        rag_time=rag_time,
        rag_calendar=rag_cal,
        endpoint_field=endpoint_ff,
        endpoint_input=endpoint_in,
        apikey_field=apikey_ff,
        apikey_input=apikey_in,
        model_field=model_ff,
        model_combo=model_cb,
        live_http_switch=live_http_sw,
        temp_slider=temp_sl,
        ctx_num=ctx_num,
        persona_radio=persona_rg,
        cmd_palette=cmd_palette,
        status_bar=status_bar,
        token_state=token_state,
        sessions=sessions,
        send_prompt_now=send_prompt_now,
        validate_and_save_settings=validate_and_save_settings,
    )


def main() -> None:
    app = App(theme="zinc-dark", locale="zh-CN")
    build_ai_chat_client(app, dispatch_os_notifications=False)
    app.run()


if __name__ == "__main__":
    main()
