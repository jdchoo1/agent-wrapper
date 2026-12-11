use clap::Parser;
use prompt_filter_core::{
    GenerateRequest, PromptFilterEngine, PromptFilterError, Result, TestResult, VERSION,
};
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "prompt-filter-mcp",
    version,
    about = "MCP stdio server for prompt-filter"
)]
struct Cli {
    #[arg(long, help = "Path to config.toml")]
    config: Option<PathBuf>,
}

fn main() {
    let cli = Cli::parse();
    let engine = match PromptFilterEngine::load(cli.config.as_deref()) {
        Ok(engine) => engine,
        Err(error) => {
            eprintln!("[prompt-filter-mcp] failed to load config: {error}");
            std::process::exit(1);
        }
    };
    eprintln!(
        "[prompt-filter-mcp] ready (endpoint={}, model={})",
        engine.config.ollama.endpoint, engine.config.ollama.model
    );

    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(line) => line,
            Err(error) => {
                eprintln!("[prompt-filter-mcp] stdin error: {error}");
                break;
            }
        };
        if line.trim().is_empty() {
            continue;
        }
        let request: Value = match serde_json::from_str(&line) {
            Ok(value) => value,
            Err(error) => {
                let response = rpc_error(Value::Null, -32700, format!("parse error: {error}"));
                write_response(&mut stdout, &response);
                continue;
            }
        };
        if let Some(response) = handle_request(&engine, &request) {
            write_response(&mut stdout, &response);
        }
    }
}

fn write_response(stdout: &mut io::Stdout, response: &Value) {
    if let Err(error) = writeln!(stdout, "{response}").and_then(|_| stdout.flush()) {
        eprintln!("[prompt-filter-mcp] stdout error: {error}");
    }
}

fn handle_request(engine: &PromptFilterEngine, request: &Value) -> Option<Value> {
    let id = request.get("id").cloned();
    let method = request.get("method").and_then(Value::as_str)?;
    let params = request.get("params").cloned().unwrap_or_else(|| json!({}));

    let result: Result<Value> = match method {
        "initialize" => Ok(json!({
            "protocolVersion": params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or("2024-11-05"),
            "capabilities": { "tools": { "listChanged": false } },
            "serverInfo": { "name": "prompt-filter", "version": VERSION },
            "instructions": "prompt-filter refines rough prompts locally before they reach an agent. Call prompt_filter_optimize with the raw prompt; optionally pass context, variant_count (1-5), and template_id. Use prompt_filter_evaluate to compare candidates on a test input. The server never uploads prompts; all model calls go to the configured local Ollama endpoint."
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(tools_list()),
        "tools/call" => match call_tool(engine, &params) {
            Ok(value) => Ok(value),
            Err(error) => Ok(json!({
                "content": [{ "type": "text", "text": error.to_string() }],
                "structuredContent": { "error": error.to_string() },
                "isError": true
            })),
        },
        "resources/list" => Ok(json!({ "resources": [] })),
        "prompts/list" => Ok(json!({ "prompts": [] })),
        "logging/setLevel" => Ok(json!({})),
        other => {
            let id = id.as_ref()?;
            return Some(rpc_error(
                id.clone(),
                -32601,
                format!("method not found: {other}"),
            ));
        }
    };

    let id = id?;
    match result {
        Ok(value) => Some(json!({ "jsonrpc": "2.0", "id": id, "result": value })),
        Err(error) => Some(rpc_error(id, -32603, error.to_string())),
    }
}

fn tools_list() -> Value {
    json!({
        "tools": [
            {
                "name": "prompt_filter_optimize",
                "description": "Generate 1-5 enhanced prompt candidates locally with Ollama. Use this before sending a rough prompt to an agent.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "raw_prompt": { "type": "string", "minLength": 1 },
                        "context": { "type": "string" },
                        "variant_count": { "type": "integer", "minimum": 1, "maximum": 5, "default": 3 },
                        "template_id": { "type": "string", "default": "default" },
                        "model": { "type": "string" },
                        "save_first": { "type": "boolean", "default": false }
                    },
                    "required": ["raw_prompt"],
                    "additionalProperties": false
                }
            },
            {
                "name": "prompt_filter_test",
                "description": "Run one candidate prompt against a test input using the configured local model.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "candidate": { "type": "string", "minLength": 1 },
                        "test_input": { "type": "string", "minLength": 1 },
                        "model": { "type": "string" }
                    },
                    "required": ["candidate", "test_input"],
                    "additionalProperties": false
                }
            },
            {
                "name": "prompt_filter_evaluate",
                "description": "Run two or more candidates on the same test input and ask a judge model to score their outputs.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "test_input": { "type": "string", "minLength": 1 },
                        "candidates": {
                            "type": "array",
                            "items": { "type": "string", "minLength": 1 },
                            "minItems": 1,
                            "maxItems": 5
                        },
                        "model": { "type": "string" },
                        "judge_model": { "type": "string" }
                    },
                    "required": ["test_input", "candidates"],
                    "additionalProperties": false
                }
            },
            {
                "name": "prompt_filter_save",
                "description": "Save a refined prompt to the local prompt library for reuse.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "content": { "type": "string", "minLength": 1 },
                        "title": { "type": "string", "minLength": 1 },
                        "tags": { "type": "array", "items": { "type": "string" } },
                        "origin": { "type": "string" }
                    },
                    "required": ["content", "title"],
                    "additionalProperties": false
                }
            },
            {
                "name": "prompt_filter_library",
                "description": "List, inspect, search, use, or delete saved prompts.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "operation": { "type": "string", "enum": ["list", "get", "search", "use", "delete"] },
                        "id": { "type": "string" },
                        "query": { "type": "string" }
                    },
                    "required": ["operation"],
                    "additionalProperties": false
                }
            },
            {
                "name": "prompt_filter_templates",
                "description": "List enhancement templates or get one template by id.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "operation": { "type": "string", "enum": ["list", "get"] },
                        "id": { "type": "string" }
                    },
                    "required": ["operation"],
                    "additionalProperties": false
                }
            },
            {
                "name": "prompt_filter_history",
                "description": "Browse or clear previous enhancement runs.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "operation": { "type": "string", "enum": ["list", "get", "clear"] },
                        "id": { "type": "string" },
                        "limit": { "type": "integer", "minimum": 1, "maximum": 200, "default": 20 }
                    },
                    "required": ["operation"],
                    "additionalProperties": false
                }
            }
        ]
    })
}

fn call_tool(engine: &PromptFilterEngine, params: &Value) -> Result<Value> {
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| PromptFilterError::InvalidInput("missing tool name".to_string()))?;
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));

    let value = match name {
        "prompt_filter_optimize" => optimize(engine, &args)?,
        "prompt_filter_test" => test(engine, &args)?,
        "prompt_filter_evaluate" => evaluate(engine, &args)?,
        "prompt_filter_save" => save(engine, &args)?,
        "prompt_filter_library" => library(engine, &args)?,
        "prompt_filter_templates" => templates(engine, &args)?,
        "prompt_filter_history" => history(engine, &args)?,
        other => {
            return Err(PromptFilterError::InvalidInput(format!(
                "unknown tool: {other}"
            )))
        }
    };

    Ok(json!({
        "content": [{ "type": "text", "text": value.to_string() }],
        "structuredContent": value,
        "isError": false
    }))
}

fn optimize(engine: &PromptFilterEngine, args: &Value) -> Result<Value> {
    let raw_prompt = required_string(args, "raw_prompt")?;
    let context = optional_string(args, "context").unwrap_or_default();
    let count = optional_usize(args, "variant_count")
        .unwrap_or(engine.config.general.default_variant_count)
        .clamp(1, 5);
    let template_id = optional_string(args, "template_id")
        .unwrap_or_else(|| engine.config.templates.active_template.clone());
    let model = optional_string(args, "model");
    let outcome = engine.generate(GenerateRequest {
        raw_prompt: &raw_prompt,
        context_summary: &context,
        variant_count: count,
        template_id: &template_id,
        model: model.as_deref(),
    })?;

    let saved = if optional_bool(args, "save_first").unwrap_or(false) {
        outcome
            .candidates
            .first()
            .map(|candidate| {
                engine.save(
                    &default_title(&candidate.content),
                    &candidate.content,
                    vec!["candidate".to_string()],
                    "mcp",
                    Some(raw_prompt.clone()),
                )
            })
            .transpose()?
    } else {
        None
    };

    if engine.config.general.auto_save_history {
        let _ = engine.record_history(
            "mcp",
            None,
            &raw_prompt,
            &outcome.context_summary,
            &outcome.template_id,
            &outcome.candidates,
            saved.as_ref().and_then(|_| outcome.candidates.first()),
            &outcome.model,
        );
    }

    Ok(json!({
        "candidates": outcome.candidates,
        "context_summary": outcome.context_summary,
        "template_id": outcome.template_id,
        "model": outcome.model,
        "saved": saved,
    }))
}

fn test(engine: &PromptFilterEngine, args: &Value) -> Result<Value> {
    let candidate = required_string(args, "candidate")?;
    let test_input = required_string(args, "test_input")?;
    let model = optional_string(args, "model");
    let output = engine.test(&candidate, &test_input, model.as_deref())?;
    Ok(json!({ "output": output.output }))
}

fn evaluate(engine: &PromptFilterEngine, args: &Value) -> Result<Value> {
    let test_input = required_string(args, "test_input")?;
    let candidates = args
        .get("candidates")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            PromptFilterError::InvalidInput("candidates must be an array".to_string())
        })?;
    if candidates.is_empty() || candidates.len() > 5 {
        return Err(PromptFilterError::InvalidInput(
            "candidates must contain 1-5 items".to_string(),
        ));
    }
    let model = optional_string(args, "model");
    let judge_model = optional_string(args, "judge_model");
    let mut results = Vec::new();
    for (position, candidate) in candidates.iter().enumerate() {
        let content = candidate.as_str().ok_or_else(|| {
            PromptFilterError::InvalidInput("candidate items must be strings".to_string())
        })?;
        let output = engine.test(content, &test_input, model.as_deref())?;
        results.push(TestResult {
            candidate_index: position + 1,
            candidate_label: format!("候选 {}", position + 1),
            output: output.output,
        });
    }
    let evaluation = engine.evaluate(&test_input, &results, judge_model.as_deref())?;
    Ok(json!({ "results": results, "evaluation": evaluation }))
}

fn save(engine: &PromptFilterEngine, args: &Value) -> Result<Value> {
    let content = required_string(args, "content")?;
    let title = required_string(args, "title")?;
    let tags = args
        .get("tags")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let origin = optional_string(args, "origin");
    let saved = engine.save(&title, &content, tags, "mcp", origin)?;
    Ok(json!({ "saved": saved }))
}

fn library(engine: &PromptFilterEngine, args: &Value) -> Result<Value> {
    let operation = required_string(args, "operation")?;
    match operation.as_str() {
        "list" => Ok(json!({ "items": engine.library().list()? })),
        "get" => {
            let id = required_string(args, "id")?;
            Ok(json!({ "item": engine.library().get(&id)? }))
        }
        "search" => {
            let query = required_string(args, "query")?;
            Ok(json!({ "items": engine.library().search(&query)? }))
        }
        "use" => {
            let id = required_string(args, "id")?;
            let item = engine.library().touch(&id)?;
            let content = item.content.clone();
            Ok(json!({ "item": item, "content": content }))
        }
        "delete" => {
            let id = required_string(args, "id")?;
            engine.library().delete(&id)?;
            Ok(json!({ "deleted": id }))
        }
        other => Err(PromptFilterError::InvalidInput(format!(
            "unknown library operation: {other}"
        ))),
    }
}

fn templates(engine: &PromptFilterEngine, args: &Value) -> Result<Value> {
    let operation = required_string(args, "operation")?;
    match operation.as_str() {
        "list" => Ok(json!({ "templates": engine.templates_list()? })),
        "get" => {
            let id = required_string(args, "id")?;
            Ok(json!({ "template": engine.template(&id)? }))
        }
        other => Err(PromptFilterError::InvalidInput(format!(
            "unknown templates operation: {other}"
        ))),
    }
}

fn history(engine: &PromptFilterEngine, args: &Value) -> Result<Value> {
    let operation = required_string(args, "operation")?;
    match operation.as_str() {
        "list" => {
            let limit = optional_usize(args, "limit").unwrap_or(20).clamp(1, 200);
            Ok(json!({ "items": engine.history().list(limit)? }))
        }
        "get" => {
            let id = required_string(args, "id")?;
            let entry = engine
                .history()
                .get(&id)?
                .ok_or_else(|| PromptFilterError::NotFound(format!("history entry '{id}'")))?;
            Ok(json!({ "entry": entry }))
        }
        "clear" => {
            engine.history().clear()?;
            Ok(json!({ "cleared": true }))
        }
        other => Err(PromptFilterError::InvalidInput(format!(
            "unknown history operation: {other}"
        ))),
    }
}

fn required_string(args: &Value, key: &str) -> Result<String> {
    args.get(key)
        .and_then(Value::as_str)
        .map(|value| value.to_string())
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| PromptFilterError::InvalidInput(format!("'{key}' is required")))
}

fn optional_string(args: &Value, key: &str) -> Option<String> {
    args.get(key)
        .and_then(Value::as_str)
        .map(|value| value.to_string())
        .filter(|value| !value.trim().is_empty())
}

fn optional_usize(args: &Value, key: &str) -> Option<usize> {
    args.get(key)
        .and_then(Value::as_u64)
        .map(|value| value as usize)
}

fn optional_bool(args: &Value, key: &str) -> Option<bool> {
    args.get(key).and_then(Value::as_bool)
}

fn default_title(content: &str) -> String {
    let first_line = content.lines().next().unwrap_or("Saved prompt").trim();
    let title: String = first_line.chars().take(50).collect();
    if title.trim().is_empty() {
        "Saved prompt".to_string()
    } else {
        title
    }
}

fn rpc_error(id: Value, code: i64, message: impl Into<String>) -> Value {
    let message: String = message.into();
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message }
    })
}
