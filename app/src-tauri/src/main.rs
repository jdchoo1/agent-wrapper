#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod context;
mod generation;
mod integration;

use agent_wrapper_core::session::{AutoTrigger, AutoTriggerKind, SessionRecord};
use agent_wrapper_core::{
    Candidate, Config, EnhanceMode, Language, ModelClient, ModelConfig, ModelProvider, ModelStatus,
};
use generation::EnhanceError;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tokio::sync::oneshot;

static FRONTEND_READY: AtomicBool = AtomicBool::new(false);
static WINDOW_HIDDEN: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct GenerationState {
    pending: HashMap<u64, oneshot::Sender<()>>,
    cancelled_before_start: HashSet<u64>,
}

#[derive(Default)]
struct GenerationRegistry {
    inner: Mutex<GenerationState>,
}

impl GenerationRegistry {
    fn register(
        &self,
        request_id: u64,
        language: Language,
    ) -> Result<oneshot::Receiver<()>, String> {
        let (sender, receiver) = oneshot::channel();
        let mut inner = self.inner.lock().map_err(|_| {
            language
                .pick("生成状态不可用", "Generation state unavailable")
                .to_string()
        })?;
        if inner.cancelled_before_start.remove(&request_id) {
            return Err(language
                .pick("已停止生成", "Generation stopped")
                .to_string());
        }
        if inner.pending.contains_key(&request_id) {
            return Err(language
                .pick("重复的生成请求", "Duplicate generation request")
                .to_string());
        }
        inner.pending.insert(request_id, sender);
        Ok(receiver)
    }

    fn cancel(&self, request_id: u64) {
        if let Ok(mut inner) = self.inner.lock() {
            if let Some(sender) = inner.pending.remove(&request_id) {
                let _ = sender.send(());
            } else {
                inner.cancelled_before_start.insert(request_id);
            }
        }
    }

    fn finish(&self, request_id: u64) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.pending.remove(&request_id);
            inner.cancelled_before_start.remove(&request_id);
        }
    }
}

#[derive(Default)]
struct AppState {
    hotkey_active: AtomicBool,
    generations: GenerationRegistry,
}

#[derive(Debug, Clone, Serialize)]
struct QuickSession {
    id: String,
    agent: String,
    project: String,
    cwd: String,
}

#[derive(Debug, Clone, Serialize)]
struct AutoTriggerInfo {
    kind: AutoTriggerKind,
    nonce: u64,
}

#[derive(Debug, Clone, Serialize)]
struct QuickEnhancePayload {
    text: String,
    source: String,
    session: Option<QuickSession>,
    auto: Option<AutoTriggerInfo>,
}

#[derive(Debug, Serialize)]
struct SessionDraft {
    draft: String,
    available: bool,
}

#[derive(Debug, Clone, Serialize)]
struct ModelReport {
    provider: ModelProvider,
    provider_label: String,
    checked: bool,
    reachable: bool,
    endpoint: String,
    api_style: String,
    models: Vec<String>,
    model: String,
    model_present: bool,
    error: Option<String>,
}

#[derive(Debug, Serialize)]
struct BootstrapStatus {
    config: Config,
    model: ModelReport,
    hotkey_active: bool,
}

fn configured_report(config: &Config) -> ModelReport {
    let client = ModelClient::from_config(config);
    ModelReport {
        provider: config.model.provider,
        provider_label: config.model.provider.label().to_string(),
        checked: false,
        reachable: false,
        endpoint: config.model.endpoint.clone(),
        api_style: client.api_style().to_string(),
        models: Vec::new(),
        model: config.model.model.clone(),
        model_present: true,
        error: None,
    }
}

fn checked_report(config: &Config, status: ModelStatus) -> ModelReport {
    let mut models = status.models;
    models.retain(|name| !is_embedding_model(name));
    ModelReport {
        provider: status.provider,
        provider_label: status.provider.label().to_string(),
        checked: true,
        reachable: status.reachable,
        endpoint: status.endpoint,
        api_style: status.api_style,
        models,
        model: config.model.model.clone(),
        model_present: status.configured_model_present,
        error: None,
    }
}

fn failed_report(config: &Config, api_style: String, error: String) -> ModelReport {
    ModelReport {
        provider: config.model.provider,
        provider_label: config.model.provider.label().to_string(),
        checked: true,
        reachable: false,
        endpoint: config.model.endpoint.clone(),
        api_style,
        models: Vec::new(),
        model: config.model.model.clone(),
        model_present: false,
        error: Some(error),
    }
}

fn is_embedding_model(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    ["embed", "bge", "rerank", "e5-", "gte-"]
        .iter()
        .any(|marker| lower.contains(marker))
}

fn pick_model(models: &[String]) -> Option<String> {
    const PREFERENCES: &[&str] = &[
        "qwen3:8b", "qwen3:4b", "qwen3", "qwen2.5", "qwen", "llama3.1", "llama3", "gemma3",
        "mistral", "deepseek",
    ];
    let chat_models: Vec<&String> = models
        .iter()
        .filter(|model| !is_embedding_model(model))
        .collect();
    for preference in PREFERENCES {
        if let Some(model) = chat_models
            .iter()
            .find(|model| model.to_ascii_lowercase().contains(preference))
        {
            return Some((*model).clone());
        }
    }
    chat_models.first().map(|model| (*model).clone())
}

fn validate_hotkey(accelerator: &str, language: Language) -> Result<(), String> {
    accelerator
        .parse::<tauri_plugin_global_shortcut::Shortcut>()
        .map(|_| ())
        .map_err(|error| {
            format!(
                "{} {accelerator}: {error}",
                language.pick("全局热键无效", "Invalid global hotkey")
            )
        })
}

fn register_hotkey(
    app: &AppHandle,
    accelerator: &str,
    enabled: bool,
    language: Language,
) -> Result<(), String> {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;

    let manager = app.global_shortcut();
    let state = app.state::<AppState>();
    if !enabled {
        manager
            .unregister_all()
            .map_err(|error| error.to_string())?;
        state.hotkey_active.store(false, Ordering::Relaxed);
        return Ok(());
    }

    // Parse before unregistering so a typo does not remove a working shortcut.
    let shortcut = accelerator
        .parse::<tauri_plugin_global_shortcut::Shortcut>()
        .map_err(|error| {
            format!(
                "{} {accelerator}: {error}",
                language.pick("全局热键无效", "Invalid global hotkey")
            )
        })?;
    manager
        .unregister_all()
        .map_err(|error| error.to_string())?;
    let result = manager.register(shortcut);
    state.hotkey_active.store(result.is_ok(), Ordering::Relaxed);
    result.map_err(|error| {
        format!(
            "{} {accelerator}: {error}",
            language.pick("注册全局热键失败", "Failed to register global hotkey")
        )
    })
}

fn show_main(app: &AppHandle) {
    WINDOW_HIDDEN.store(false, Ordering::Relaxed);
    #[cfg(target_os = "macos")]
    {
        // hide_main hides the whole app so focus returns to the terminal.
        let _ = app.show();
    }
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn trigger_enhance(app: &AppHandle, prefer_terminal: bool) {
    let clipboard = app.clipboard().read_text().unwrap_or_default();
    let app = app.clone();
    std::thread::spawn(move || {
        let active = if prefer_terminal {
            integration::find_active_session()
        } else {
            None
        };
        let (text, session) = match active {
            Some(active) if !active.status.draft.trim().is_empty() => {
                let session = QuickSession {
                    id: active.record.id.clone(),
                    agent: integration::agent_label(&active.status.agent),
                    project: active.project(),
                    cwd: active.status.cwd.clone(),
                };
                (active.status.draft, Some(session))
            }
            _ => (clipboard, None),
        };
        let source = if session.is_some() {
            "terminal"
        } else {
            "clipboard"
        };
        show_main(&app);
        let _ = app.emit(
            "quick-enhance",
            QuickEnhancePayload {
                text,
                source: source.to_string(),
                session,
                auto: None,
            },
        );
    });
}

fn notify(app: &AppHandle, title: &str, body: &str) {
    use tauri_plugin_notification::NotificationExt;

    if let Err(error) = app.notification().builder().title(title).body(body).show() {
        eprintln!("agent-wrapper: notification failed: {error}");
    }
}

/// True when the picker is not visible, so background generation should notify.
fn window_is_hidden(app: &AppHandle) -> bool {
    WINDOW_HIDDEN.load(Ordering::Relaxed)
        || app
            .get_webview_window("main")
            .map(|window| !window.is_visible().unwrap_or(true))
            .unwrap_or(true)
}

fn current_language() -> Language {
    Config::load(None)
        .map(|config| config.general.language)
        .unwrap_or_default()
}

fn write_heartbeat() {
    let Some(path) = Config::data_dir().ok().map(|dir| dir.join("app-heartbeat")) else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(&path, SessionRecord::now_ms().to_string());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
}

fn spawn_heartbeat() {
    std::thread::spawn(|| loop {
        write_heartbeat();
        std::thread::sleep(Duration::from_secs(2));
    });
}

fn spawn_auto_watcher(app: AppHandle) {
    std::thread::spawn(move || {
        // Let the webview mount its event listener before consuming triggers.
        std::thread::sleep(Duration::from_millis(800));
        loop {
            std::thread::sleep(Duration::from_millis(200));
            if !FRONTEND_READY.load(Ordering::Relaxed) {
                continue;
            }
            let triggers = match AutoTrigger::take_pending() {
                Ok(triggers) => triggers,
                Err(_) => continue,
            };
            for trigger in triggers {
                let Ok(record) = SessionRecord::load(&trigger.session_id) else {
                    continue;
                };
                if trigger.kind == AutoTriggerKind::Enter
                    && record.accept_auto(trigger.nonce).is_err()
                {
                    continue;
                }
                let status = match record.status() {
                    Ok(status) => status,
                    Err(_) => {
                        if trigger.kind == AutoTriggerKind::Enter {
                            let _ = record.release_enter(trigger.nonce);
                        }
                        continue;
                    }
                };
                if !status.draft_available || status.draft.trim().is_empty() {
                    if trigger.kind == AutoTriggerKind::Enter {
                        let _ = record.release_enter(trigger.nonce);
                    }
                    continue;
                }
                let project = Path::new(&status.cwd)
                    .file_name()
                    .and_then(|value| value.to_str())
                    .unwrap_or(&status.cwd)
                    .to_string();
                let payload = QuickEnhancePayload {
                    text: status.draft,
                    source: "terminal".to_string(),
                    session: Some(QuickSession {
                        id: record.id.clone(),
                        agent: integration::agent_label(&status.agent),
                        project,
                        cwd: status.cwd,
                    }),
                    auto: Some(AutoTriggerInfo {
                        kind: trigger.kind,
                        nonce: trigger.nonce,
                    }),
                };
                show_main(&app);
                if app.emit("quick-enhance", payload).is_err()
                    && trigger.kind == AutoTriggerKind::Enter
                {
                    let _ = record.release_enter(trigger.nonce);
                }
            }
        }
    });
}

fn apply_autostart(app: &AppHandle, enabled: bool) {
    use tauri_plugin_autostart::ManagerExt;

    if cfg!(debug_assertions) {
        return;
    }
    let manager = app.autolaunch();
    let _ = if enabled {
        manager.enable()
    } else {
        manager.disable()
    };
}

const TRAY_ID: &str = "main-tray";

fn tray_menu(app: &AppHandle, language: Language) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    use tauri::menu::{MenuBuilder, MenuItemBuilder};

    let show_item =
        MenuItemBuilder::with_id("show", language.pick("显示主窗口", "Show window")).build(app)?;
    let quick_item =
        MenuItemBuilder::with_id("quick", language.pick("增强剪贴板", "Enhance clipboard"))
            .build(app)?;
    let quit_item = MenuItemBuilder::with_id("quit", language.pick("退出", "Quit")).build(app)?;
    MenuBuilder::new(app)
        .item(&show_item)
        .item(&quick_item)
        .item(&quit_item)
        .build()
}

fn setup_tray(app: &tauri::App, language: Language) -> tauri::Result<()> {
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

    let menu = tray_menu(app.handle(), language)?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .tooltip("agent-wrapper")
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => show_main(app),
            "quick" => trigger_enhance(app, false),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }
    builder.build(app)?;
    Ok(())
}

#[tauri::command]
async fn bootstrap(app: AppHandle) -> Result<BootstrapStatus, String> {
    // Auto-pick a chat model only on first run. Afterwards the saved model is
    // always respected, including names that are not installed yet.
    let first_run = Config::resolve_config_path(None)
        .map(|path| !path.exists())
        .unwrap_or(false);
    let mut config = Config::load(None).map_err(|error| format!("读取配置失败：{error}"))?;
    let language = config.general.language;
    config.ensure_dirs().map_err(|error| error.to_string())?;

    let mut model = if config.model.provider == ModelProvider::Ollama {
        let provider = config.model.provider;
        let endpoint = config.model.endpoint.clone();
        let model_name = config.model.model.clone();
        let api_key = config.model.api_key.clone();
        let (ping, api_style) = tauri::async_runtime::spawn_blocking(move || {
            let client = ModelClient::new(
                provider,
                &endpoint,
                &model_name,
                &api_key,
                Duration::from_secs(5),
            );
            let api_style = client.api_style().to_string();
            (client.ping(), api_style)
        })
        .await
        .map_err(|error| {
            format!(
                "{}: {error}",
                language.pick("检测模型服务失败", "Model service check failed")
            )
        })?;

        match ping {
            Ok(status) => checked_report(&config, status),
            Err(error) => failed_report(&config, api_style, error.to_string()),
        }
    } else {
        // External providers are not pinged at startup: that would spend API
        // requests on every launch. Settings can test the endpoint explicitly.
        configured_report(&config)
    };

    if first_run
        && config.model.provider == ModelProvider::Ollama
        && model.reachable
        && !model.model_present
    {
        if let Some(picked) = pick_model(&model.models) {
            config.model.model = picked;
            model.model = config.model.model.clone();
            model.model_present = true;
        }
    }
    config.save(None).map_err(|error| error.to_string())?;
    model.model = config.model.model.clone();

    let _ = register_hotkey(
        &app,
        &config.hotkey.enhance,
        config.hotkey.enabled,
        config.general.language,
    );
    apply_autostart(&app, config.general.auto_start);

    Ok(BootstrapStatus {
        hotkey_active: app
            .state::<AppState>()
            .hotkey_active
            .load(Ordering::Relaxed),
        config,
        model,
    })
}

#[tauri::command]
async fn fetch_models(model: ModelConfig) -> Result<ModelReport, String> {
    let language = current_language();
    let config = Config {
        model,
        ..Config::default()
    };
    config.validate().map_err(|error| error.to_string())?;
    let provider = config.model.provider;
    let endpoint = config.model.endpoint.clone();
    let model_name = config.model.model.clone();
    let api_key = config.model.api_key.clone();

    let (ping, api_style) = tauri::async_runtime::spawn_blocking(move || {
        let client = ModelClient::new(
            provider,
            &endpoint,
            &model_name,
            &api_key,
            Duration::from_secs(15),
        );
        let api_style = client.api_style().to_string();
        (client.ping(), api_style)
    })
    .await
    .map_err(|error| {
        format!(
            "{}: {error}",
            language.pick("检测模型服务失败", "Model service check failed")
        )
    })?;

    Ok(match ping {
        Ok(status) => checked_report(&config, status),
        Err(error) => failed_report(&config, api_style, error.to_string()),
    })
}

#[tauri::command]
async fn enhance_draft(
    app: AppHandle,
    draft: String,
    mode: Option<EnhanceMode>,
    session_id: Option<String>,
    request_id: u64,
) -> Result<Vec<Candidate>, String> {
    let config = Config::load(None).map_err(|error| error.to_string())?;
    let mode = mode.unwrap_or(config.general.mode);
    let model = config.model.model.clone();
    let language = config.general.language;
    let include_context = config.general.include_agent_context;
    let cancel = app
        .state::<AppState>()
        .generations
        .register(request_id, language)?;

    let context = if include_context {
        tauri::async_runtime::spawn_blocking(move || {
            session_id
                .as_deref()
                .and_then(|id| SessionRecord::load(id).ok())
                .and_then(|record| context::build_context(&record))
        })
        .await
        .ok()
        .flatten()
    } else {
        None
    };

    let outcome = generation::enhance(&config, mode, &draft, context.as_deref(), cancel).await;
    app.state::<AppState>().generations.finish(request_id);
    let background = window_is_hidden(&app);

    match outcome {
        Ok(candidates) => {
            if background {
                notify(
                    &app,
                    "agent-wrapper",
                    &match language {
                        Language::Zh => {
                            format!("{model} 已生成 {} 个候选，点击托盘查看", candidates.len())
                        }
                        Language::En => format!(
                            "{model} generated {} candidates — click the tray icon to review",
                            candidates.len()
                        ),
                    },
                );
            }
            Ok(candidates)
        }
        Err(EnhanceError::Cancelled) => Err(language
            .pick("已停止生成", "Generation stopped")
            .to_string()),
        Err(EnhanceError::Failed(error)) => {
            if background {
                notify(
                    &app,
                    "agent-wrapper",
                    &match language {
                        Language::Zh => format!("生成失败：{error}"),
                        Language::En => format!("Generation failed: {error}"),
                    },
                );
            }
            Err(error)
        }
    }
}

#[tauri::command]
fn cancel_enhance(app: AppHandle, request_id: u64) {
    app.state::<AppState>().generations.cancel(request_id);
}

#[tauri::command]
async fn inject_candidate(
    session_id: String,
    text: String,
    expected_draft: Option<String>,
    auto_nonce: Option<u64>,
) -> Result<(), String> {
    let language = current_language();
    let result = tauri::async_runtime::spawn_blocking(move || {
        integration::inject_candidate_guarded(
            &session_id,
            &text,
            expected_draft.as_deref(),
            auto_nonce,
        )
    })
    .await
    .map_err(|error| {
        format!(
            "{}: {error}",
            language.pick("回填任务失败", "Could not inject the candidate")
        )
    })?;
    result.map(|_| ())
}

#[tauri::command]
fn frontend_ready() {
    FRONTEND_READY.store(true, Ordering::Relaxed);
}

#[tauri::command]
async fn session_draft(session_id: String) -> Result<SessionDraft, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let record = SessionRecord::load(&session_id).map_err(|error| error.to_string())?;
        let status = record.status().map_err(|error| error.to_string())?;
        Ok(SessionDraft {
            draft: status.draft,
            available: status.draft_available,
        })
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
async fn release_auto_enter(session_id: String, nonce: u64) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let record = SessionRecord::load(&session_id).map_err(|error| error.to_string())?;
        record
            .release_enter(nonce)
            .map_err(|error| error.to_string())
    })
    .await
    .map_err(|error| error.to_string())?
}

#[tauri::command]
fn get_config() -> Result<Config, String> {
    Config::load(None).map_err(|error| error.to_string())
}

#[tauri::command]
fn save_config(app: AppHandle, config: Config) -> Result<Config, String> {
    config.validate().map_err(|error| error.to_string())?;
    validate_hotkey(&config.hotkey.enhance, config.general.language)?;
    config.ensure_dirs().map_err(|error| error.to_string())?;

    // Register before writing so an unavailable shortcut does not leave a
    // config that fails to bind on every launch.
    let previous = Config::load(None).ok();
    if let Err(error) = register_hotkey(
        &app,
        &config.hotkey.enhance,
        config.hotkey.enabled,
        config.general.language,
    ) {
        if let Some(previous) = &previous {
            let _ = register_hotkey(
                &app,
                &previous.hotkey.enhance,
                previous.hotkey.enabled,
                previous.general.language,
            );
        }
        return Err(error);
    }

    if let Err(error) = config.save(None) {
        if let Some(previous) = &previous {
            let _ = register_hotkey(
                &app,
                &previous.hotkey.enhance,
                previous.hotkey.enabled,
                previous.general.language,
            );
        }
        return Err(error.to_string());
    }

    apply_autostart(&app, config.general.auto_start);

    let language_changed = previous
        .as_ref()
        .is_none_or(|previous| previous.general.language != config.general.language);
    if language_changed {
        if let Some(tray) = app.tray_by_id(TRAY_ID) {
            if let Ok(menu) = tray_menu(&app, config.general.language) {
                let _ = tray.set_menu(Some(menu));
            }
        }
    }

    Ok(config)
}

#[tauri::command]
fn set_hotkey_capture(app: AppHandle, active: bool) -> Result<(), String> {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;

    if active {
        app.global_shortcut()
            .unregister_all()
            .map_err(|error| error.to_string())?;
        app.state::<AppState>()
            .hotkey_active
            .store(false, Ordering::Relaxed);
        Ok(())
    } else {
        let config = Config::load(None).map_err(|error| error.to_string())?;
        register_hotkey(
            &app,
            &config.hotkey.enhance,
            config.hotkey.enabled,
            config.general.language,
        )
    }
}

#[tauri::command]
fn copy_to_clipboard(app: AppHandle, text: String) -> Result<(), String> {
    app.clipboard()
        .write_text(text)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn hide_main(app: AppHandle) {
    WINDOW_HIDDEN.store(true, Ordering::Relaxed);
    // On macOS, hiding only the window leaves the app active with no visible
    // window, so the terminal does not regain keyboard focus. Hiding the whole
    // accessory app returns focus to the previous application.
    #[cfg(target_os = "macos")]
    {
        let _ = app.hide();
    }
    #[cfg(not(target_os = "macos"))]
    {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.hide();
        }
    }
}

#[tauri::command]
fn clear_cache(app: AppHandle) -> Result<(), String> {
    let dir = Config::data_dir().map_err(|error| error.to_string())?;
    let mut failures = Vec::new();
    for name in [
        "history.jsonl",
        "library",
        "templates",
        "auto",
        "config.toml",
    ] {
        let path = dir.join(name);
        let result = if path.is_dir() {
            std::fs::remove_dir_all(&path)
        } else if path.exists() {
            std::fs::remove_file(&path)
        } else {
            Ok(())
        };
        if let Err(error) = result {
            failures.push(format!("{}: {error}", path.display()));
        }
    }
    let _ = std::fs::create_dir_all(&dir);

    if failures.is_empty() {
        let language = Config::load(None)
            .map(|config| config.general.language)
            .unwrap_or_default();
        if let Some(tray) = app.tray_by_id(TRAY_ID) {
            if let Ok(menu) = tray_menu(&app, language) {
                let _ = tray.set_menu(Some(menu));
            }
        }
        Ok(())
    } else {
        Err(failures.join("; "))
    }
}

#[tauri::command]
fn open_data_dir() -> Result<(), String> {
    let language = current_language();
    let dir = Config::data_dir().map_err(|error| error.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;

    #[cfg(target_os = "macos")]
    let mut command = {
        let mut command = std::process::Command::new("open");
        command.arg(&dir);
        command
    };
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut command = std::process::Command::new("explorer");
        command.arg(&dir);
        command
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = {
        let mut command = std::process::Command::new("xdg-open");
        command.arg(&dir);
        command
    };

    command.spawn().map(|_| ()).map_err(|error| {
        format!(
            "{} {}: {error}",
            language.pick("打开失败", "Could not open"),
            dir.display()
        )
    })
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        trigger_enhance(app, true);
                    }
                })
                .build(),
        )
        .setup(|app| {
            app.manage(AppState::default());
            write_heartbeat();
            spawn_heartbeat();
            spawn_auto_watcher(app.handle().clone());
            let config = Config::load(None).unwrap_or_default();
            let _ = register_hotkey(
                app.handle(),
                &config.hotkey.enhance,
                config.hotkey.enabled,
                config.general.language,
            );
            setup_tray(app, config.general.language)?;
            if std::env::args().any(|argument| argument == "--hidden") {
                WINDOW_HIDDEN.store(true, Ordering::Relaxed);
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                WINDOW_HIDDEN.store(true, Ordering::Relaxed);
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            bootstrap,
            enhance_draft,
            cancel_enhance,
            fetch_models,
            get_config,
            inject_candidate,
            save_config,
            set_hotkey_capture,
            copy_to_clipboard,
            hide_main,
            open_data_dir,
            clear_cache,
            frontend_ready,
            session_draft,
            release_auto_enter
        ])
        .run(tauri::generate_context!())
        .expect("error while running the agent-wrapper desktop app");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_embedding_models_when_picking_a_chat_model() {
        let models = vec![
            "nomic-embed-text:latest".to_string(),
            "qwen3-embedding:0.6b-q8_0".to_string(),
            "qwen3.5:9b".to_string(),
        ];
        assert_eq!(pick_model(&models).as_deref(), Some("qwen3.5:9b"));
    }

    #[test]
    fn prefers_smaller_qwen_when_available() {
        let models = vec!["qwen3.5:9b".to_string(), "qwen3:8b".to_string()];
        assert_eq!(pick_model(&models).as_deref(), Some("qwen3:8b"));
    }

    #[test]
    fn validates_hotkey_syntax() {
        validate_hotkey("CmdOrCtrl+Shift+Space", Language::Zh).unwrap();
        assert!(validate_hotkey("not a shortcut", Language::Zh).is_err());
    }

    #[test]
    fn external_provider_starts_configured_but_unchecked() {
        let mut config = Config::default();
        config.model.provider = ModelProvider::OpenAi;
        config.model.endpoint = "https://api.example.com/v1".to_string();
        config.model.model = "test-model".to_string();
        let report = configured_report(&config);
        assert_eq!(report.provider, ModelProvider::OpenAi);
        assert_eq!(report.provider_label, "OpenAI Compatible");
        assert!(!report.checked);
        assert!(!report.reachable);
        assert!(report.model_present);
        assert_eq!(report.api_style, "openai-compatible");
    }

    #[test]
    fn checked_ollama_report_keeps_model_presence() {
        let config = Config::default();
        let status = ModelStatus {
            reachable: true,
            provider: ModelProvider::Ollama,
            endpoint: config.model.endpoint.clone(),
            api_style: "ollama-native".to_string(),
            models: vec![config.model.model.clone()],
            configured_model_present: true,
        };
        let report = checked_report(&config, status);
        assert!(report.checked);
        assert!(report.reachable);
        assert!(report.model_present);
    }

    #[test]
    fn generation_cancel_before_start_is_remembered() {
        let registry = GenerationRegistry::default();
        registry.cancel(42);
        assert!(registry.register(42, Language::Zh).is_err());
        registry.finish(42);
        assert!(registry.register(43, Language::Zh).is_ok());
    }

    #[test]
    fn generation_cancel_signals_the_active_request() {
        let registry = GenerationRegistry::default();
        let mut receiver = registry.register(7, Language::Zh).unwrap();
        assert!(receiver.try_recv().is_err());
        registry.cancel(7);
        assert!(receiver.try_recv().is_ok());
        registry.finish(7);
    }

    #[test]
    fn checked_report_filters_embedding_models() {
        let config = Config::default();
        let status = ModelStatus {
            reachable: true,
            provider: ModelProvider::Ollama,
            endpoint: config.model.endpoint.clone(),
            api_style: "ollama-native".to_string(),
            models: vec![
                config.model.model.clone(),
                "nomic-embed-text:latest".to_string(),
            ],
            configured_model_present: true,
        };
        let report = checked_report(&config, status);
        assert_eq!(report.models, vec![config.model.model.clone()]);
    }
}
