#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use prompt_filter_core::{
    enhance, Candidate, Config, EnhanceMode, ModelClient, ModelConfig, ModelProvider, ModelStatus,
};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_clipboard_manager::ClipboardExt;

#[derive(Default)]
struct AppState {
    hotkey_active: AtomicBool,
}

#[derive(Debug, Clone, Serialize)]
struct QuickEnhancePayload {
    text: String,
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

fn validate_hotkey(accelerator: &str) -> Result<(), String> {
    accelerator
        .parse::<tauri_plugin_global_shortcut::Shortcut>()
        .map(|_| ())
        .map_err(|error| format!("全局热键 {accelerator} 无效：{error}"))
}

fn register_hotkey(app: &AppHandle, accelerator: &str, enabled: bool) -> Result<(), String> {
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
        .map_err(|error| format!("全局热键 {accelerator} 无效：{error}"))?;
    manager
        .unregister_all()
        .map_err(|error| error.to_string())?;
    let result = manager.register(shortcut);
    state.hotkey_active.store(result.is_ok(), Ordering::Relaxed);
    result.map_err(|error| format!("注册全局热键 {accelerator} 失败：{error}"))
}

fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn trigger_quick(app: &AppHandle) {
    let text = app.clipboard().read_text().unwrap_or_default();
    show_main(app);
    let _ = app.emit("quick-enhance", QuickEnhancePayload { text });
}

fn notify(app: &AppHandle, title: &str, body: &str) {
    use tauri_plugin_notification::NotificationExt;

    let _ = app.notification().builder().title(title).body(body).show();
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

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    use tauri::menu::{MenuBuilder, MenuItemBuilder};
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

    let show_item = MenuItemBuilder::with_id("show", "显示主窗口").build(app)?;
    let quick_item = MenuItemBuilder::with_id("quick", "增强剪贴板").build(app)?;
    let quit_item = MenuItemBuilder::with_id("quit", "退出").build(app)?;
    let menu = MenuBuilder::new(app)
        .item(&show_item)
        .item(&quick_item)
        .item(&quit_item)
        .build()?;

    let mut builder = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("prompt-filter")
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => show_main(app),
            "quick" => trigger_quick(app),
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
        .map_err(|error| format!("检测模型服务失败：{error}"))?;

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

    let _ = register_hotkey(&app, &config.hotkey.enhance, config.hotkey.enabled);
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
    .map_err(|error| format!("检测模型服务失败：{error}"))?;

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
) -> Result<Vec<Candidate>, String> {
    let config = Config::load(None).map_err(|error| error.to_string())?;
    let mode = mode.unwrap_or(config.general.mode);
    let model = config.model.model.clone();

    let outcome = tauri::async_runtime::spawn_blocking(move || {
        let client = ModelClient::from_config(&config);
        enhance(&client, &config, mode, &draft)
    })
    .await
    .map_err(|error| {
        let message = format!("增强任务失败：{error}");
        notify(&app, "prompt-filter", &message);
        message
    })?;

    match &outcome {
        Ok(candidates) => notify(
            &app,
            "prompt-filter",
            &format!("{model} 已生成 {} 个候选", candidates.len()),
        ),
        Err(error) => notify(&app, "prompt-filter", &format!("生成失败：{error}")),
    }

    outcome.map_err(|error| error.to_string())
}

#[tauri::command]
fn get_config() -> Result<Config, String> {
    Config::load(None).map_err(|error| error.to_string())
}

#[tauri::command]
fn save_config(app: AppHandle, config: Config) -> Result<Config, String> {
    config.validate().map_err(|error| error.to_string())?;
    validate_hotkey(&config.hotkey.enhance)?;
    config.ensure_dirs().map_err(|error| error.to_string())?;

    // Register before writing so an unavailable shortcut does not leave a
    // config that fails to bind on every launch.
    let previous = Config::load(None).ok();
    if let Err(error) = register_hotkey(&app, &config.hotkey.enhance, config.hotkey.enabled) {
        if let Some(previous) = &previous {
            let _ = register_hotkey(&app, &previous.hotkey.enhance, previous.hotkey.enabled);
        }
        return Err(error);
    }

    if let Err(error) = config.save(None) {
        if let Some(previous) = &previous {
            let _ = register_hotkey(&app, &previous.hotkey.enhance, previous.hotkey.enabled);
        }
        return Err(error.to_string());
    }

    apply_autostart(&app, config.general.auto_start);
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
        register_hotkey(&app, &config.hotkey.enhance, config.hotkey.enabled)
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
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

#[tauri::command]
fn open_data_dir() -> Result<(), String> {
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

    command
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("打开 {} 失败：{error}", dir.display()))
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
                        trigger_quick(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            app.manage(AppState::default());
            let config = Config::load(None).unwrap_or_default();
            let _ = register_hotkey(app.handle(), &config.hotkey.enhance, config.hotkey.enabled);
            setup_tray(app)?;
            if std::env::args().any(|argument| argument == "--hidden") {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            bootstrap,
            enhance_draft,
            fetch_models,
            get_config,
            save_config,
            set_hotkey_capture,
            copy_to_clipboard,
            hide_main,
            open_data_dir
        ])
        .run(tauri::generate_context!())
        .expect("error while running the prompt-filter desktop app");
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
        validate_hotkey("CmdOrCtrl+Shift+Space").unwrap();
        assert!(validate_hotkey("not a shortcut").is_err());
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
