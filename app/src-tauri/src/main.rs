#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use prompt_filter_core::{enhance, Candidate, Config, EnhanceMode, OllamaClient};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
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
struct OllamaReport {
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
    ollama: OllamaReport,
    hotkey_active: bool,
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
fn bootstrap(app: AppHandle) -> Result<BootstrapStatus, String> {
    let mut config = Config::load(None).map_err(|error| format!("读取配置失败：{error}"))?;
    config.ensure_dirs().map_err(|error| error.to_string())?;

    let client = OllamaClient::new(
        &config.ollama.endpoint,
        &config.ollama.model,
        std::time::Duration::from_secs(5),
    );
    let mut ollama = match client.ping() {
        Ok(status) => OllamaReport {
            reachable: true,
            endpoint: status.endpoint,
            api_style: status.api_style,
            models: status.models,
            model: config.ollama.model.clone(),
            model_present: status.configured_model_present,
            error: None,
        },
        Err(error) => OllamaReport {
            reachable: false,
            endpoint: config.ollama.endpoint.clone(),
            api_style: client.api_style().to_string(),
            models: Vec::new(),
            model: config.ollama.model.clone(),
            model_present: false,
            error: Some(error.to_string()),
        },
    };

    if ollama.reachable && !ollama.model_present {
        if let Some(model) = pick_model(&ollama.models) {
            config.ollama.model = model;
            ollama.model_present = true;
        }
    }
    config.save(None).map_err(|error| error.to_string())?;
    ollama.model = config.ollama.model.clone();

    let _ = register_hotkey(&app, &config.hotkey.enhance, config.hotkey.enabled);
    apply_autostart(&app, config.general.auto_start);

    Ok(BootstrapStatus {
        hotkey_active: app
            .state::<AppState>()
            .hotkey_active
            .load(Ordering::Relaxed),
        config,
        ollama,
    })
}

#[tauri::command]
fn enhance_draft(draft: String, mode: Option<EnhanceMode>) -> Result<Vec<Candidate>, String> {
    let config = Config::load(None).map_err(|error| error.to_string())?;
    let client = OllamaClient::from_config(&config);
    let mode = mode.unwrap_or(config.general.mode);
    enhance(&client, &config, mode, &draft).map_err(|error| error.to_string())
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
}
