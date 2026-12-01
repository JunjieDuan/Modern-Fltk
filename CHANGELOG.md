# Changelog

All notable changes to `ModernFltk` are documented in this file.

---

## [0.1.1] - 2026-12-01

- Fix UTF-8 encoding of Chinese README description rendered on PyPI and pass explicit `--repo` to `gh release` asset publisher.

---

## [0.1.0] - 2026-12-01 (v1.0 Release Candidate)

### Highlights

- **Memory-Safe Rust + PyO3 Core**: Built on `fltk = "=1.5.24"` and `pyo3 = "0.23"` (`abi3-py310` Stable ABI for Python 3.10–3.13+) with `#![forbid(unsafe_code)]`, zero `unwrap()`/`expect()`, single-GUI-thread `ThreadId` guards, GIL-releasing native event loop, and isolated Python callback exception handling.
- **High-Precision 2D Anti-Aliasing Pipeline**:
  - 4×4 supersampled (16-tap MSAA) rounded rectangles, capsules, badges, radio rings, focus rings, and `DonutChart` ring/pie sectors.
  - Analytical Signed Distance Field (SDF) round-cap thick arc compositor for `Gauge`, `Spinner`, and `Canvas` circular strokes.
  - Offscreen `AaRaster` plot compositor with translucent vertical-gradient area fills, joint-free continuous SDF polylines, and alpha-over data-point discs for `LineChart`, `Sparkline`, and `StatCard`.
- **98 Public Exports (76 Standalone UI & Desktop Shell Components)**:
  - **General & Layout**: `Button`, `PrimaryButton`, `SecondaryButton`, `Icon` (47 built-in Lucide vector icons + inline `<svg>`), `Text`, `Kbd`, `Flex`, `Grid`, `Card`, `SplitPane` (with double-click ratio reset & edge-snap collapse), `Scroll`, `Separator`, `Spacer`.
  - **Window & Desktop Shell**: `Window` (frameless Win11 DWM rounded corners, `persist()`, `capture_rgb()`, zero-dependency `save_png()`), `TitleBar`, `MenuBar`, `StatusBar`, `SystemTray`, `GlobalHotkey`.
  - **Navigation**: `Sidebar` (220px expanded ↔ 56px Icon Rail), `Tabs` / `Tab`, `SegmentedControl`, `Breadcrumb`, `Pagination` (constant 7-slot ellipsis), `Steps`, `CommandPalette` (`Ctrl+K`).
  - **Data Entry & Validation**: `Form` (batch dict serialization, `validate()`, `reset()`, `submit()`), `FormField` (automatic `.invalid()` red-border linkage), `Input`, `Textarea`, `NumberInput`, `TagInput`, `Checkbox`, `Switch`, `RadioGroup`, `Select`, `ComboBox`, `MultiSelect`, `Transfer`, `Slider`, `RangeSlider`, `DatePicker`, `Calendar`, `TimePicker`, `ColorPicker`, `FilePicker`, `FolderPicker`.
  - **Data Display**: `DataGrid` (100,000-row $O(1)$ virtualized rendering, checkbox/radio selection, row numbers, semantic badge & inline action columns, native IME inline cell editor with `Tab`/`Shift+Tab` jump, user column-resize persistence, and `Ctrl+C` / `copy_selection()` Excel TSV export), `Table`, `ListView`, `TreeView`, `Timeline`, `Accordion` / `Collapsible`, `Badge`, `Avatar`, `Image`, `EmptyState`, `CodeBlock`, `MarkdownView` (with `.stream_chunk()`).
  - **Charts & Canvas**: `StatCard`, `Sparkline`, `LineChart`, `BarChart`, `DonutChart`, `Gauge`, `Canvas` & `DrawContext`.
  - **Feedback & Overlays**: Dual-layer `WindowOverlayHost`, `Drawer`, `Popover`, `ContextMenu`, `Modal`, `Dialog`, `Alert`, stacked `Toast` queue, rounded `Tooltip` hover bubble, `Notification`, `ProgressBar`, and 0%-idle-CPU `Spinner` & `Skeleton`.
- **Trilingual Live Hot-Swap (`I18n`)**: Built-in `zh-CN`, `en-US`, and `ja-JP` system catalogs with locale-aware CJK font selection and zero-rebuild `.i18n()` relayout.
- **Concurrency & Persistence**: `App.spawn` (`TaskContext` / `TaskHandle`), `State[T]`, `Timer`, and atomic `AppStorage`.
- **Type Safety & Documentation**: 100% `mypy --strict` `.pyi` stubs (`py.typed`), 4 flagship reference applications, 76 single-component runnable examples, and a complete MkDocs Material documentation site.
