#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use prompt_filter_core::{
    Config, GenerateOutcome, GenerateRequest, HistoryEntry, OllamaStatus, PromptFilterEngine,
    SavedPrompt, Template,
};

fn engine() -> Result<PromptFilterEngine, String> {
    PromptFilterEngine::load(None).map_err(|error| error.to_string())
}

#[tauri::command(rename_all = "snake_case")]
fn get_config() -> Result<Config, String> {
    Config::load(None).map_err(|error| error.to_string())
}

#[tauri::command(rename_all = "snake_case")]
fn save_config(config: Config) -> Result<Config, String> {
    config.validate().map_err(|error| error.to_string())?;
    config.save(None).map_err(|error| error.to_string())?;
    Ok(config)
}

#[tauri::command(rename_all = "snake_case")]
fn list_templates() -> Result<Vec<Template>, String> {
    engine()?
        .templates_list()
        .map_err(|error| error.to_string())
}

#[tauri::command(rename_all = "snake_case")]
fn get_template(id: String) -> Result<Template, String> {
    engine()?.template(&id).map_err(|error| error.to_string())
}

#[tauri::command(rename_all = "snake_case")]
fn save_template(template: Template) -> Result<Template, String> {
    engine()?
        .save_template(template)
        .map_err(|error| error.to_string())
}

#[tauri::command(rename_all = "snake_case")]
fn delete_template(id: String) -> Result<(), String> {
    engine()?
        .delete_template(&id)
        .map_err(|error| error.to_string())
}

#[tauri::command(rename_all = "snake_case")]
fn generate_candidates(
    raw_prompt: String,
    context: Option<String>,
    variant_count: Option<usize>,
    template_id: Option<String>,
    model: Option<String>,
) -> Result<GenerateOutcome, String> {
    let engine = engine()?;
    let count = variant_count.unwrap_or(engine.config.general.default_variant_count);
    let template_id =
        template_id.unwrap_or_else(|| engine.config.templates.active_template.clone());
    let outcome = engine
        .generate(GenerateRequest {
            raw_prompt: &raw_prompt,
            context_summary: context.as_deref().unwrap_or(""),
            variant_count: count,
            template_id: &template_id,
            model: model.as_deref(),
        })
        .map_err(|error| error.to_string())?;
    if engine.config.general.auto_save_history {
        let _ = engine.record_history(
            "tauri",
            None,
            &raw_prompt,
            &outcome.context_summary,
            &outcome.template_id,
            &outcome.candidates,
            None,
            &outcome.model,
        );
    }
    Ok(outcome)
}

#[tauri::command(rename_all = "snake_case")]
fn list_history(limit: Option<usize>) -> Result<Vec<HistoryEntry>, String> {
    engine()?
        .history()
        .list(limit.unwrap_or(30))
        .map_err(|error| error.to_string())
}

#[tauri::command(rename_all = "snake_case")]
fn clear_history() -> Result<(), String> {
    engine()?
        .history()
        .clear()
        .map_err(|error| error.to_string())
}

#[tauri::command(rename_all = "snake_case")]
fn save_prompt(title: String, content: String, tags: Vec<String>) -> Result<SavedPrompt, String> {
    engine()?
        .save(&title, &content, tags, "tauri", None)
        .map_err(|error| error.to_string())
}

#[tauri::command(rename_all = "snake_case")]
fn list_library() -> Result<Vec<SavedPrompt>, String> {
    engine()?
        .library()
        .list()
        .map_err(|error| error.to_string())
}

#[tauri::command(rename_all = "snake_case")]
fn reuse_prompt(id: String) -> Result<SavedPrompt, String> {
    engine()?
        .library()
        .touch(&id)
        .map_err(|error| error.to_string())
}

#[tauri::command(rename_all = "snake_case")]
fn delete_prompt(id: String) -> Result<(), String> {
    engine()?
        .library()
        .delete(&id)
        .map_err(|error| error.to_string())
}

#[tauri::command(rename_all = "snake_case")]
fn ping_ollama() -> Result<OllamaStatus, String> {
    engine()?.ping().map_err(|error| error.to_string())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_config,
            list_templates,
            get_template,
            save_template,
            delete_template,
            generate_candidates,
            list_history,
            clear_history,
            save_prompt,
            list_library,
            reuse_prompt,
            delete_prompt,
            ping_ollama
        ])
        .run(tauri::generate_context!())
        .expect("error while running prompt-filter desktop app");
}
