use crate::error::{MfltkError, MfltkResult};
use crate::runtime;
use pyo3::prelude::*;
use pyo3::types::{PyAnyMethods, PyDict, PyMapping};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::Path;
use std::rc::Rc;

/// Reusable binding descriptor stored inside widgets supporting `.i18n(key, **kwargs)`.
#[derive(Debug, Clone)]
pub struct I18nBinding {
    pub key: String,
    pub params: Vec<(String, String)>,
}

impl I18nBinding {
    pub fn new(key: &str, params: Vec<(String, String)>) -> Self {
        Self {
            key: key.to_string(),
            params,
        }
    }

    pub fn resolve(&self) -> String {
        translate_with_params(&self.key, &self.params)
    }
}

pub fn extract_i18n_kwargs(kwargs: Option<&Bound<'_, PyDict>>) -> Vec<(String, String)> {
    let Some(dict) = kwargs else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(dict.len());
    for (k, v) in dict.iter() {
        let key_str = k
            .extract::<String>()
            .unwrap_or_else(|_| k.to_string());
        let val_str = v
            .str()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|_| v.to_string());
        out.push((key_str, val_str));
    }
    out
}

/// Registers (at most once) a window-scoped locale refresh hook for a single text slot on a widget,
/// immediately applying the current locale's resolved string and re-applying whenever `set_locale` runs.
pub fn bind_widget_i18n(
    window_id: u64,
    slot: &Rc<RefCell<Option<I18nBinding>>>,
    hook_registered: &Cell<bool>,
    binding: I18nBinding,
    apply_fn: impl Fn(String) + 'static,
) -> MfltkResult<()> {
    let initial = binding.resolve();
    *slot.borrow_mut() = Some(binding);
    apply_fn(initial);
    if !hook_registered.replace(true) {
        let slot_rc = Rc::clone(slot);
        runtime::register_window_locale_hook(window_id, move |_loc| {
            let maybe_txt = slot_rc.borrow().as_ref().map(I18nBinding::resolve);
            if let Some(txt) = maybe_txt {
                apply_fn(txt);
            }
        })?;
    }
    Ok(())
}

/// Canonicalizes common locale aliases (`'zh'` -> `'zh-CN'`, `'ja'`/`'jp'` -> `'ja-JP'`, `'en'` -> `'en-US'`).
pub fn normalize_locale_tag(raw: &str) -> MfltkResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(MfltkError::General(
            "Locale tag cannot be empty (expected e.g. 'zh-CN', 'en-US', or 'ja-JP').".to_string(),
        ));
    }
    let replaced = trimmed.replace('_', "-");
    let lower = replaced.to_ascii_lowercase();
    let canonical = match lower.as_str() {
        "zh" | "zh-cn" | "zh-hans" | "cn" => "zh-CN".to_string(),
        "zh-tw" | "zh-hant" | "zh-hk" | "tw" => "zh-TW".to_string(),
        "en" | "en-us" | "us" => "en-US".to_string(),
        "en-gb" | "uk" => "en-GB".to_string(),
        "ja" | "jp" | "ja-jp" => "ja-JP".to_string(),
        "ko" | "kr" | "ko-kr" => "ko-KR".to_string(),
        _ => {
            let parts: Vec<&str> = replaced.split('-').filter(|p| !p.is_empty()).collect();
            if parts.is_empty() || parts.iter().any(|p| !p.chars().all(|c| c.is_ascii_alphanumeric())) {
                return Err(MfltkError::General(format!(
                    "Invalid locale tag '{trimmed}': expected BCP-47 tag like 'zh-CN', 'en-US', or 'ja-JP'."
                )));
            }
            if parts.len() == 1 {
                parts[0].to_ascii_lowercase()
            } else {
                let mut norm = parts[0].to_ascii_lowercase();
                for (idx, seg) in parts.iter().enumerate().skip(1) {
                    norm.push('-');
                    if idx == 1 && seg.len() == 2 {
                        norm.push_str(&seg.to_ascii_uppercase());
                    } else {
                        norm.push_str(seg);
                    }
                }
                norm
            }
        }
    };
    Ok(canonical)
}

fn primary_lang_prefix(locale: &str) -> &str {
    locale.split('-').next().unwrap_or(locale)
}

struct LocaleSubscriber {
    id: usize,
    callback: Py<PyAny>,
}

struct ThreadI18nStore {
    active_locale: String,
    fallback_locale: String,
    catalogs: HashMap<String, HashMap<String, String>>,
    subscribers: Vec<LocaleSubscriber>,
    next_sub_id: usize,
}

impl ThreadI18nStore {
    fn new_with_builtins() -> Self {
        let mut catalogs: HashMap<String, HashMap<String, String>> = HashMap::new();

        // 1. Built-in English (en-US)
        let mut en = HashMap::new();
        for (i, d) in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"].iter().enumerate() {
            en.insert(format!("@mfltk.calendar.dow.{i}"), (*d).to_string());
        }
        for (m, name) in [
            "January", "February", "March", "April", "May", "June", "July", "August",
            "September", "October", "November", "December",
        ]
        .iter()
        .enumerate()
        {
            en.insert(format!("@mfltk.calendar.month.{}", m + 1), (*name).to_string());
        }
        en.insert(
            "@mfltk.calendar.header_fmt".to_string(),
            "{month_name} {year}".to_string(),
        );
        en.insert("@mfltk.colorpicker.system".to_string(), "System...".to_string());
        en.insert("@mfltk.colorpicker.done".to_string(), "Done".to_string());
        en.insert("@mfltk.codeblock.copy".to_string(), "Copy".to_string());
        en.insert("@mfltk.codeblock.copied".to_string(), "Copied".to_string());
        en.insert("@mfltk.dialog.confirm".to_string(), "Confirm".to_string());
        en.insert("@mfltk.dialog.cancel".to_string(), "Cancel".to_string());
        en.insert(
            "@mfltk.filepicker.placeholder_file".to_string(),
            "Choose file...".to_string(),
        );
        en.insert(
            "@mfltk.filepicker.placeholder_folder".to_string(),
            "Choose folder...".to_string(),
        );
        en.insert("@mfltk.filepicker.browse".to_string(), "Browse...".to_string());
        en.insert(
            "@mfltk.filepicker.title_open".to_string(),
            "Open File".to_string(),
        );
        en.insert(
            "@mfltk.filepicker.title_save".to_string(),
            "Save File".to_string(),
        );
        en.insert(
            "@mfltk.filepicker.title_folder".to_string(),
            "Choose Folder".to_string(),
        );
        en.insert(
            "@mfltk.combobox.placeholder".to_string(),
            "Select or search...".to_string(),
        );
        en.insert(
            "@mfltk.combobox.search".to_string(),
            "Search options...".to_string(),
        );
        en.insert(
            "@mfltk.combobox.empty".to_string(),
            "No matching options".to_string(),
        );
        en.insert(
            "@mfltk.cmd.placeholder".to_string(),
            "Type a command or search...".to_string(),
        );
        en.insert(
            "@mfltk.cmd.empty".to_string(),
            "No matching commands".to_string(),
        );
        en.insert(
            "@mfltk.timepicker.placeholder".to_string(),
            "Select time...".to_string(),
        );
        en.insert("@mfltk.timepicker.now".to_string(), "Now".to_string());
        en.insert("@mfltk.timepicker.done".to_string(), "Done".to_string());
        en.insert(
            "@mfltk.multiselect.placeholder".to_string(),
            "Select items...".to_string(),
        );
        en.insert(
            "@mfltk.multiselect.select_all".to_string(),
            "Select all".to_string(),
        );
        en.insert(
            "@mfltk.multiselect.clear_all".to_string(),
            "Clear".to_string(),
        );
        en.insert("@mfltk.transfer.source".to_string(), "Available".to_string());
        en.insert("@mfltk.transfer.target".to_string(), "Selected".to_string());
        en.insert("@mfltk.transfer.search".to_string(), "Filter...".to_string());
        en.insert("@mfltk.form.required".to_string(), "This field is required.".to_string());
        en.insert("@mfltk.form.invalid".to_string(), "Invalid value.".to_string());
        en.insert("@mfltk.terminal.clear".to_string(), "Clear".to_string());
        en.insert("@mfltk.terminal.stop".to_string(), "Stop".to_string());
        en.insert("@mfltk.terminal.running".to_string(), "Running".to_string());
        en.insert("@mfltk.terminal.placeholder".to_string(), "Enter command and press Enter...".to_string());
        catalogs.insert("en-US".to_string(), en);

        // 2. Built-in Simplified Chinese (zh-CN)
        let mut zh = HashMap::new();
        for (i, d) in ["一", "二", "三", "四", "五", "六", "日"].iter().enumerate() {
            zh.insert(format!("@mfltk.calendar.dow.{i}"), (*d).to_string());
        }
        for m in 1..=12 {
            zh.insert(format!("@mfltk.calendar.month.{m}"), format!("{m}月"));
        }
        zh.insert(
            "@mfltk.calendar.header_fmt".to_string(),
            "{year}年 {month}月".to_string(),
        );
        zh.insert("@mfltk.colorpicker.system".to_string(), "系统取色…".to_string());
        zh.insert("@mfltk.colorpicker.done".to_string(), "确定".to_string());
        zh.insert("@mfltk.codeblock.copy".to_string(), "复制".to_string());
        zh.insert("@mfltk.codeblock.copied".to_string(), "已复制".to_string());
        zh.insert("@mfltk.dialog.confirm".to_string(), "确定".to_string());
        zh.insert("@mfltk.dialog.cancel".to_string(), "取消".to_string());
        zh.insert(
            "@mfltk.filepicker.placeholder_file".to_string(),
            "选择文件...".to_string(),
        );
        zh.insert(
            "@mfltk.filepicker.placeholder_folder".to_string(),
            "选择文件夹...".to_string(),
        );
        zh.insert("@mfltk.filepicker.browse".to_string(), "浏览...".to_string());
        zh.insert(
            "@mfltk.filepicker.title_open".to_string(),
            "打开文件".to_string(),
        );
        zh.insert(
            "@mfltk.filepicker.title_save".to_string(),
            "保存文件".to_string(),
        );
        zh.insert(
            "@mfltk.filepicker.title_folder".to_string(),
            "选择文件夹".to_string(),
        );
        zh.insert(
            "@mfltk.combobox.placeholder".to_string(),
            "请选择或搜索...".to_string(),
        );
        zh.insert(
            "@mfltk.combobox.search".to_string(),
            "搜索选项...".to_string(),
        );
        zh.insert(
            "@mfltk.combobox.empty".to_string(),
            "无匹配选项".to_string(),
        );
        zh.insert(
            "@mfltk.cmd.placeholder".to_string(),
            "输入命令或关键字搜索...".to_string(),
        );
        zh.insert(
            "@mfltk.cmd.empty".to_string(),
            "未找到匹配的命令".to_string(),
        );
        zh.insert(
            "@mfltk.timepicker.placeholder".to_string(),
            "选择时间...".to_string(),
        );
        zh.insert("@mfltk.timepicker.now".to_string(), "此刻".to_string());
        zh.insert("@mfltk.timepicker.done".to_string(), "确定".to_string());
        zh.insert(
            "@mfltk.multiselect.placeholder".to_string(),
            "请选择多项...".to_string(),
        );
        zh.insert(
            "@mfltk.multiselect.select_all".to_string(),
            "全选".to_string(),
        );
        zh.insert(
            "@mfltk.multiselect.clear_all".to_string(),
            "清空".to_string(),
        );
        zh.insert("@mfltk.transfer.source".to_string(), "候选列表".to_string());
        zh.insert("@mfltk.transfer.target".to_string(), "已选列表".to_string());
        zh.insert("@mfltk.transfer.search".to_string(), "搜索过滤...".to_string());
        zh.insert("@mfltk.form.required".to_string(), "此项为必填项".to_string());
        zh.insert("@mfltk.form.invalid".to_string(), "输入格式不正确".to_string());
        zh.insert("@mfltk.terminal.clear".to_string(), "清屏".to_string());
        zh.insert("@mfltk.terminal.stop".to_string(), "终止".to_string());
        zh.insert("@mfltk.terminal.running".to_string(), "运行中".to_string());
        zh.insert("@mfltk.terminal.placeholder".to_string(), "输入命令按回车执行（↑/↓ 切换历史）...".to_string());
        catalogs.insert("zh-CN".to_string(), zh);

        // 3. Built-in Japanese (ja-JP)
        let mut ja = HashMap::new();
        for (i, d) in ["月", "火", "水", "木", "金", "土", "日"].iter().enumerate() {
            ja.insert(format!("@mfltk.calendar.dow.{i}"), (*d).to_string());
        }
        for m in 1..=12 {
            ja.insert(format!("@mfltk.calendar.month.{m}"), format!("{m}月"));
        }
        ja.insert(
            "@mfltk.calendar.header_fmt".to_string(),
            "{year}年 {month}月".to_string(),
        );
        ja.insert(
            "@mfltk.colorpicker.system".to_string(),
            "システム色…".to_string(),
        );
        ja.insert("@mfltk.colorpicker.done".to_string(), "完了".to_string());
        ja.insert("@mfltk.codeblock.copy".to_string(), "コピー".to_string());
        ja.insert("@mfltk.codeblock.copied".to_string(), "コピー済".to_string());
        ja.insert("@mfltk.dialog.confirm".to_string(), "確認".to_string());
        ja.insert("@mfltk.dialog.cancel".to_string(), "キャンセル".to_string());
        ja.insert(
            "@mfltk.filepicker.placeholder_file".to_string(),
            "ファイルを選択...".to_string(),
        );
        ja.insert(
            "@mfltk.filepicker.placeholder_folder".to_string(),
            "フォルダーを選択...".to_string(),
        );
        ja.insert("@mfltk.filepicker.browse".to_string(), "参照...".to_string());
        ja.insert(
            "@mfltk.filepicker.title_open".to_string(),
            "ファイルを開く".to_string(),
        );
        ja.insert(
            "@mfltk.filepicker.title_save".to_string(),
            "ファイルを保存".to_string(),
        );
        ja.insert(
            "@mfltk.filepicker.title_folder".to_string(),
            "フォルダーを選択".to_string(),
        );
        ja.insert(
            "@mfltk.combobox.placeholder".to_string(),
            "選択または検索...".to_string(),
        );
        ja.insert(
            "@mfltk.combobox.search".to_string(),
            "候補を検索...".to_string(),
        );
        ja.insert(
            "@mfltk.combobox.empty".to_string(),
            "一致する候補がありません".to_string(),
        );
        ja.insert(
            "@mfltk.cmd.placeholder".to_string(),
            "コマンドまたはキーワードを入力...".to_string(),
        );
        ja.insert(
            "@mfltk.cmd.empty".to_string(),
            "一致するコマンドが見つかりません".to_string(),
        );
        ja.insert(
            "@mfltk.timepicker.placeholder".to_string(),
            "時刻を選択...".to_string(),
        );
        ja.insert("@mfltk.timepicker.now".to_string(), "現在".to_string());
        ja.insert("@mfltk.timepicker.done".to_string(), "完了".to_string());
        ja.insert(
            "@mfltk.multiselect.placeholder".to_string(),
            "複数選択...".to_string(),
        );
        ja.insert(
            "@mfltk.multiselect.select_all".to_string(),
            "全選択".to_string(),
        );
        ja.insert(
            "@mfltk.multiselect.clear_all".to_string(),
            "クリア".to_string(),
        );
        ja.insert("@mfltk.transfer.source".to_string(), "候補リスト".to_string());
        ja.insert("@mfltk.transfer.target".to_string(), "選択済み".to_string());
        ja.insert("@mfltk.transfer.search".to_string(), "絞り込み...".to_string());
        ja.insert("@mfltk.form.required".to_string(), "この項目は必須です".to_string());
        ja.insert("@mfltk.form.invalid".to_string(), "入力値が正しくありません".to_string());
        ja.insert("@mfltk.terminal.clear".to_string(), "クリア".to_string());
        ja.insert("@mfltk.terminal.stop".to_string(), "停止".to_string());
        ja.insert("@mfltk.terminal.running".to_string(), "実行中".to_string());
        ja.insert("@mfltk.terminal.placeholder".to_string(), "コマンドを入力して Enter（↑/↓ 履歴）...".to_string());
        catalogs.insert("ja-JP".to_string(), ja);

        Self {
            active_locale: "en-US".to_string(),
            fallback_locale: "en-US".to_string(),
            catalogs,
            subscribers: Vec::new(),
            next_sub_id: 1,
        }
    }

    fn lookup_raw(&self, key: &str) -> Option<&str> {
        // 1. Exact active locale match
        if let Some(val) = self.catalogs.get(&self.active_locale).and_then(|m| m.get(key)) {
            return Some(val.as_str());
        }
        // 2. Primary language prefix match (e.g. "zh-TW" -> "zh-CN", "en-GB" -> "en-US")
        let active_prefix = primary_lang_prefix(&self.active_locale);
        for (loc, map) in &self.catalogs {
            if loc != &self.active_locale && primary_lang_prefix(loc) == active_prefix {
                if let Some(val) = map.get(key) {
                    return Some(val.as_str());
                }
            }
        }
        // 3. Fallback locale match
        if self.fallback_locale != self.active_locale {
            if let Some(val) = self
                .catalogs
                .get(&self.fallback_locale)
                .and_then(|m| m.get(key))
            {
                return Some(val.as_str());
            }
        }
        // 4. Built-in en-US safety net for @mfltk.* system keys
        if key.starts_with("@mfltk.") {
            if let Some(val) = self.catalogs.get("en-US").and_then(|m| m.get(key)) {
                return Some(val.as_str());
            }
        }
        None
    }
}

thread_local! {
    static I18N_STORE: RefCell<ThreadI18nStore> = RefCell::new(ThreadI18nStore::new_with_builtins());
}

fn interpolate_template(template: &str, params: &[(String, String)]) -> String {
    if params.is_empty() || !template.contains('{') {
        return template.to_string();
    }
    let mut out = template.to_string();
    for (k, v) in params {
        let token = format!("{{{k}}}");
        if out.contains(&token) {
            out = out.replace(&token, v);
        }
    }
    out
}

pub fn active_locale() -> String {
    I18N_STORE.with(|cell| cell.borrow().active_locale.clone())
}

pub fn set_store_locale_only(locale: &str) -> MfltkResult<String> {
    let norm = normalize_locale_tag(locale)?;
    I18N_STORE.with(|cell| {
        cell.borrow_mut().active_locale = norm.clone();
    });
    Ok(norm)
}

pub fn translate_key(key: &str) -> String {
    I18N_STORE.with(|cell| {
        let st = cell.borrow();
        st.lookup_raw(key).unwrap_or(key).to_string()
    })
}

pub fn translate_with_params(key: &str, params: &[(String, String)]) -> String {
    let raw = translate_key(key);
    interpolate_template(&raw, params)
}

pub fn format_calendar_header(year: i32, month: u32) -> String {
    let m = month.clamp(1, 12);
    let month_name = translate_key(&format!("@mfltk.calendar.month.{m}"));
    let params = [
        ("year".to_string(), format!("{year:04}")),
        ("month".to_string(), format!("{m:02}")),
        ("month_num".to_string(), m.to_string()),
        ("month_name".to_string(), month_name),
    ];
    translate_with_params("@mfltk.calendar.header_fmt", &params)
}

pub fn calendar_weekdays() -> [String; 7] {
    std::array::from_fn(|i| translate_key(&format!("@mfltk.calendar.dow.{i}")))
}

pub fn notify_locale_subscribers(new_locale: &str) {
    let callbacks: Vec<Py<PyAny>> = Python::with_gil(|py| {
        I18N_STORE.with(|cell| {
            cell.borrow()
                .subscribers
                .iter()
                .map(|s| s.callback.clone_ref(py))
                .collect()
        })
    });
    if callbacks.is_empty() {
        return;
    }
    Python::with_gil(|py| {
        for cb in callbacks {
            if let Err(err) = cb.bind(py).call1((new_locale,)) {
                err.print(py);
            }
        }
    });
}

fn flatten_py_mapping_into(
    prefix: &str,
    obj: &Bound<'_, PyAny>,
    dest: &mut HashMap<String, String>,
) -> MfltkResult<()> {
    if let Ok(dict) = obj.downcast::<PyDict>() {
        for (k, v) in dict.iter() {
            let seg = k.extract::<String>().map_err(|_| {
                MfltkError::General("I18n dictionary keys must be strings.".to_string())
            })?;
            let full_key = if prefix.is_empty() {
                seg
            } else {
                format!("{prefix}.{seg}")
            };
            if v.is_instance_of::<PyDict>() {
                flatten_py_mapping_into(&full_key, &v, dest)?;
            } else {
                let s = v
                    .extract::<String>()
                    .or_else(|_| v.str().map(|ps| ps.to_string_lossy().into_owned()))
                    .map_err(|_| {
                        MfltkError::General(format!(
                            "Invalid translation value for key '{full_key}'."
                        ))
                    })?;
                dest.insert(full_key, s);
            }
        }
        return Ok(());
    }
    if let Ok(mapping) = obj.downcast::<PyMapping>() {
        let items = mapping.items().map_err(|e| {
            MfltkError::General(format!("Failed to read I18n mapping items: {e}"))
        })?;
        for pair in items.iter() {
            let k = pair
                .get_item(0)
                .and_then(|x| x.extract::<String>())
                .map_err(|_| MfltkError::General("I18n mapping keys must be strings.".to_string()))?;
            let v = pair.get_item(1).map_err(|e| {
                MfltkError::General(format!("Invalid I18n mapping value for '{k}': {e}"))
            })?;
            let full_key = if prefix.is_empty() {
                k
            } else {
                format!("{prefix}.{k}")
            };
            if v.is_instance_of::<PyDict>() {
                flatten_py_mapping_into(&full_key, &v, dest)?;
            } else {
                let s = v
                    .extract::<String>()
                    .or_else(|_| v.str().map(|ps| ps.to_string_lossy().into_owned()))
                    .map_err(|_| {
                        MfltkError::General(format!(
                            "Invalid translation value for key '{full_key}'."
                        ))
                    })?;
                dest.insert(full_key, s);
            }
        }
        return Ok(());
    }
    Err(MfltkError::General(
        "Expected a mapping/dict of translation entries.".to_string(),
    ))
}

fn refresh_if_app_initialized() {
    if runtime::is_app_initialized() && runtime::ensure_gui_thread().is_ok() {
        let cur = active_locale();
        let _ = runtime::refresh_all_for_locale(&cur);
    }
}

/// Centralized Internationalization (`I18n`) registry supporting live hot-swapping across
/// `'zh-CN'`, `'en-US'`, `'ja-JP'`, and arbitrary custom LTR locales without rebuilding windows.
#[pyclass(module = "modernfltk", unsendable)]
pub struct I18n;

#[pymethods]
impl I18n {
    #[staticmethod]
    pub fn locale() -> String {
        active_locale()
    }

    #[staticmethod]
    pub fn set_locale(locale: &str) -> PyResult<String> {
        if runtime::is_app_initialized() {
            Ok(runtime::set_active_locale(locale)?)
        } else {
            let prev = active_locale();
            let norm = set_store_locale_only(locale)?;
            if norm != prev {
                notify_locale_subscribers(&norm);
            }
            Ok(norm)
        }
    }

    #[staticmethod]
    pub fn fallback_locale() -> String {
        I18N_STORE.with(|cell| cell.borrow().fallback_locale.clone())
    }

    #[staticmethod]
    pub fn set_fallback_locale(locale: &str) -> PyResult<String> {
        let norm = normalize_locale_tag(locale)?;
        I18N_STORE.with(|cell| {
            cell.borrow_mut().fallback_locale = norm.clone();
        });
        refresh_if_app_initialized();
        Ok(norm)
    }

    #[staticmethod]
    pub fn available_locales() -> Vec<String> {
        I18N_STORE.with(|cell| {
            let st = cell.borrow();
            let set: BTreeSet<String> = st.catalogs.keys().cloned().collect();
            set.into_iter().collect()
        })
    }

    /// Loads and merges a multi-locale dictionary `{ "zh-CN": {...}, "en-US": {...}, "ja-JP": {...} }`.
    /// Nested dictionaries are automatically flattened to dot-separated keys (`"nav.settings"`).
    #[staticmethod]
    pub fn load(catalog: &Bound<'_, PyAny>) -> PyResult<()> {
        let mapping = catalog.downcast::<PyMapping>().map_err(|_| {
            MfltkError::General(
                "I18n.load expects a mapping `{locale: {key: translation}}`.".to_string(),
            )
        })?;
        let items = mapping
            .items()
            .map_err(|e| MfltkError::General(format!("Invalid I18n catalog mapping: {e}")))?;

        let mut parsed_batches: Vec<(String, HashMap<String, String>)> = Vec::new();
        for pair in items.iter() {
            let loc_raw = pair
                .get_item(0)
                .and_then(|x| x.extract::<String>())
                .map_err(|_| MfltkError::General("Locale key must be a string.".to_string()))?;
            let norm_loc = normalize_locale_tag(&loc_raw)?;
            let sub_obj = pair
                .get_item(1)
                .map_err(|e| MfltkError::General(format!("Invalid entries for '{norm_loc}': {e}")))?;
            let mut flat = HashMap::new();
            flatten_py_mapping_into("", &sub_obj, &mut flat)?;
            parsed_batches.push((norm_loc, flat));
        }

        I18N_STORE.with(|cell| {
            let mut st = cell.borrow_mut();
            for (loc, flat) in parsed_batches {
                let target = st.catalogs.entry(loc).or_default();
                target.extend(flat);
            }
        });
        refresh_if_app_initialized();
        Ok(())
    }

    /// Loads and merges entries for a single `locale` (e.g. `"ja-JP"`).
    #[staticmethod]
    pub fn load_locale(locale: &str, entries: &Bound<'_, PyAny>) -> PyResult<()> {
        let norm_loc = normalize_locale_tag(locale)?;
        let mut flat = HashMap::new();
        flatten_py_mapping_into("", entries, &mut flat)?;
        I18N_STORE.with(|cell| {
            cell.borrow_mut()
                .catalogs
                .entry(norm_loc)
                .or_default()
                .extend(flat);
        });
        refresh_if_app_initialized();
        Ok(())
    }

    /// Loads translations from a UTF-8 JSON file. If `locale` is provided, treats the JSON root
    /// as entries for that locale; otherwise treats top-level keys as locale tags (`"zh-CN"`, etc.).
    #[staticmethod]
    #[pyo3(signature = (path, locale=None))]
    pub fn load_json(py: Python<'_>, path: &str, locale: Option<&str>) -> PyResult<()> {
        let p = Path::new(path);
        if !p.is_file() {
            return Err(MfltkError::General(format!(
                "I18n JSON file does not exist: '{path}'."
            ))
            .into());
        }
        let raw_bytes = fs::read(p).map_err(|e| {
            MfltkError::General(format!("Failed to read I18n JSON file '{path}': {e}"))
        })?;
        let raw_text = String::from_utf8(raw_bytes).map_err(|e| {
            MfltkError::General(format!("I18n JSON file '{path}' is not valid UTF-8: {e}"))
        })?;
        let clean_text = raw_text.strip_prefix('\u{feff}').unwrap_or(&raw_text);
        let json_mod = py.import("json")?;
        let parsed = json_mod.call_method1("loads", (clean_text,))?;
        match locale {
            Some(loc) => Self::load_locale(loc, &parsed),
            None => Self::load(&parsed),
        }
    }

    /// Translates `key` in the active locale with 4-level fallback (`active -> fallback -> default -> key`)
    /// and `{name}` keyword interpolation.
    #[staticmethod]
    #[pyo3(signature = (key, default=None, **kwargs))]
    pub fn t(key: &str, default: Option<&str>, kwargs: Option<&Bound<'_, PyDict>>) -> String {
        let params = extract_i18n_kwargs(kwargs);
        let raw = I18N_STORE.with(|cell| {
            let st = cell.borrow();
            st.lookup_raw(key)
                .map(str::to_string)
                .or_else(|| default.map(str::to_string))
                .unwrap_or_else(|| key.to_string())
        });
        interpolate_template(&raw, &params)
    }

    /// Checks whether `key` is defined in `locale` (or the current active locale when `None`).
    #[staticmethod]
    #[pyo3(signature = (key, locale=None))]
    pub fn has_key(key: &str, locale: Option<&str>) -> PyResult<bool> {
        let target = match locale {
            Some(l) => normalize_locale_tag(l)?,
            None => active_locale(),
        };
        Ok(I18N_STORE.with(|cell| {
            cell.borrow()
                .catalogs
                .get(&target)
                .is_some_and(|m| m.contains_key(key))
        }))
    }

    /// Clears all user-registered translation entries while preserving built-in `@mfltk.*` catalogs.
    #[staticmethod]
    pub fn clear_user_catalogs() {
        I18N_STORE.with(|cell| {
            let mut st = cell.borrow_mut();
            let active = st.active_locale.clone();
            let fallback = st.fallback_locale.clone();
            let subs = std::mem::take(&mut st.subscribers);
            let next_id = st.next_sub_id;
            *st = ThreadI18nStore::new_with_builtins();
            st.active_locale = active;
            st.fallback_locale = fallback;
            st.subscribers = subs;
            st.next_sub_id = next_id;
        });
        refresh_if_app_initialized();
    }

    /// Subscribes a callback `fn(new_locale: str)` invoked whenever the active locale changes.
    #[staticmethod]
    pub fn on_change(callback: &Bound<'_, PyAny>) -> PyResult<usize> {
        if runtime::is_app_initialized() {
            runtime::ensure_gui_thread()?;
        }
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "I18n.on_change expects a callable accepting a locale string.".to_string(),
            )
            .into());
        }
        let id = I18N_STORE.with(|cell| {
            let mut st = cell.borrow_mut();
            let sid = st.next_sub_id;
            st.next_sub_id += 1;
            st.subscribers.push(LocaleSubscriber {
                id: sid,
                callback: callback.clone().unbind(),
            });
            sid
        });
        Ok(id)
    }

    #[staticmethod]
    pub fn unsubscribe(subscription_id: usize) -> PyResult<bool> {
        if runtime::is_app_initialized() {
            runtime::ensure_gui_thread()?;
        }
        let removed = I18N_STORE.with(|cell| {
            let mut st = cell.borrow_mut();
            let before = st.subscribers.len();
            st.subscribers.retain(|s| s.id != subscription_id);
            st.subscribers.len() != before
        });
        Ok(removed)
    }
}
