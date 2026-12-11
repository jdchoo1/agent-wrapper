use clap::{Parser, Subcommand};
use prompt_filter_core::util::{new_id, now_millis, read_text_argument};
use prompt_filter_core::{
    format_candidates, ChatClient, Config, GenerateRequest, PromptFilterEngine, PromptFilterError,
    Result, Template, TestResult,
};
use prompt_filter_wrapper::selector::edit_text;
use prompt_filter_wrapper::{run as run_wrapper, WrapperOptions};
use serde_json::json;
use std::path::{Path, PathBuf};

#[derive(Debug, Parser)]
#[command(
    name = "prompt-filter",
    version,
    about = "prompt-filter: refine your prompt locally, before it hits your agent.",
    subcommand_required = true,
    arg_required_else_help = true
)]
struct Cli {
    #[arg(long, global = true, help = "Path to config.toml")]
    config: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Generate enhanced prompt candidates once.
    Enhance(EnhanceArgs),
    /// Start the terminal wrapper.
    Run(RunArgs),
    /// Manage enhancement templates.
    Template(TemplateArgs),
    /// Test the Ollama connection and list models.
    Ollama(OllamaArgs),
    /// Run one candidate against a test input.
    Test(TestArgs),
    /// Run candidates and ask the judge model to compare the outputs.
    Evaluate(EvaluateArgs),
    /// Save a prompt to the local library.
    Save(SaveArgs),
    /// Browse or reuse saved prompts.
    Library(LibraryArgs),
    /// Browse previous enhancement runs.
    History(HistoryArgs),
    /// Inspect or edit the configuration.
    Config(ConfigArgs),
}

#[derive(Debug, clap::Args)]
struct EnhanceArgs {
    /// Raw prompt. Use @file or - for stdin.
    #[arg(value_name = "RAW_PROMPT")]
    raw_prompt: Option<String>,

    #[arg(long, help = "Optional context or session summary")]
    context: Option<String>,

    #[arg(
        long,
        default_value_t = 0,
        help = "Candidate count (0 = config default)"
    )]
    count: usize,

    #[arg(long, help = "Template id (default: config active_template)")]
    template: Option<String>,

    #[arg(long, help = "Ollama model override")]
    model: Option<String>,

    #[arg(long, help = "Ollama endpoint override")]
    endpoint: Option<String>,

    #[arg(long, help = "Print machine-readable JSON")]
    json: bool,

    #[arg(long, help = "Save the first candidate to the library")]
    save: bool,

    #[arg(long, help = "Title to use with --save")]
    title: Option<String>,

    #[arg(long, help = "Do not write a history entry")]
    no_history: bool,
}

#[derive(Debug, clap::Args)]
struct RunArgs {
    #[arg(
        long,
        help = "Harness name: claude-code, codex, deepseek, cursor, pi, hermes, none"
    )]
    harness: String,

    #[arg(long, help = "Agent command, e.g. claude or \"codex --full-auto\"")]
    cmd: String,

    #[arg(long, help = "Disable session context")]
    no_context: bool,

    #[arg(long, help = "Candidate count override")]
    count: Option<usize>,

    #[arg(long, help = "Template id override")]
    template: Option<String>,

    #[arg(long, help = "Ollama model override")]
    model: Option<String>,

    #[arg(long, help = "Ollama endpoint override")]
    endpoint: Option<String>,

    #[arg(long, help = "Do not write history entries")]
    no_history: bool,
}

#[derive(Debug, clap::Args)]
struct TemplateArgs {
    #[command(subcommand)]
    command: TemplateCommand,
}

#[derive(Debug, Subcommand)]
enum TemplateCommand {
    /// List built-in and user templates.
    List,
    /// Print a template's content.
    Show { id: String },
    /// Print the user template directory.
    Path,
    /// Create a user template. Content comes from --file or stdin.
    Add {
        id: String,
        name: String,
        #[arg(long)]
        description: Option<String>,
        #[arg(long)]
        file: Option<PathBuf>,
    },
    /// Edit a user template in $VISUAL / $EDITOR.
    Edit { id: String },
    /// Delete a user template.
    Remove { id: String },
    /// Export a template as TOML.
    Export { id: String, output: PathBuf },
    /// Import a template from TOML.
    Import { file: PathBuf },
    /// Save a concrete prompt as a reusable template.
    SaveCandidate {
        title: String,
        #[arg(long)]
        file: Option<PathBuf>,
    },
}

#[derive(Debug, clap::Args)]
struct OllamaArgs {
    #[command(subcommand)]
    command: OllamaCommand,
}

#[derive(Debug, Subcommand)]
enum OllamaCommand {
    /// Check connectivity and whether the configured model is present.
    Ping {
        #[arg(long)]
        json: bool,
    },
    /// List models reported by Ollama.
    Models,
}

#[derive(Debug, clap::Args)]
struct TestArgs {
    /// Candidate prompt. Use @file or - for stdin.
    #[arg(long)]
    candidate: String,
    /// Test input. Use @file or - for stdin.
    #[arg(long)]
    input: String,
    #[arg(long)]
    model: Option<String>,
    #[arg(long)]
    endpoint: Option<String>,
    #[arg(long)]
    json: bool,
}

#[derive(Debug, clap::Args)]
struct EvaluateArgs {
    /// Test input. Use @file or - for stdin.
    #[arg(long)]
    input: String,
    /// Candidate prompt. Repeat for multiple candidates. Use @file or - for stdin.
    #[arg(long = "candidate", required = true)]
    candidates: Vec<String>,
    /// Model used to run the candidates.
    #[arg(long)]
    model: Option<String>,
    /// Judge model (defaults to config ollama.judge_model or ollama.model).
    #[arg(long)]
    judge_model: Option<String>,
    #[arg(long)]
    endpoint: Option<String>,
    #[arg(long)]
    json: bool,
}

#[derive(Debug, clap::Args)]
struct SaveArgs {
    /// Content to save. Use @file or - for stdin.
    #[arg(long)]
    content: String,
    #[arg(long)]
    title: String,
    #[arg(long, help = "Comma-separated tags")]
    tags: Option<String>,
    #[arg(long, help = "Original raw prompt for provenance")]
    origin: Option<String>,
    #[arg(long)]
    json: bool,
}

#[derive(Debug, clap::Args)]
struct LibraryArgs {
    #[command(subcommand)]
    command: LibraryCommand,
}

#[derive(Debug, Subcommand)]
enum LibraryCommand {
    List,
    Show {
        id: String,
    },
    /// Print a saved prompt and increment its use count.
    Use {
        id: String,
    },
    Delete {
        id: String,
    },
    Search {
        query: String,
    },
    Export {
        output: PathBuf,
    },
    Import {
        file: PathBuf,
    },
}

#[derive(Debug, clap::Args)]
struct HistoryArgs {
    #[command(subcommand)]
    command: HistoryCommand,
}

#[derive(Debug, Subcommand)]
enum HistoryCommand {
    List {
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    Show {
        id: String,
    },
    Clear,
}

#[derive(Debug, clap::Args)]
struct ConfigArgs {
    #[command(subcommand)]
    command: ConfigCommand,
}

#[derive(Debug, Subcommand)]
enum ConfigCommand {
    Show,
    Path,
    Init {
        #[arg(long)]
        force: bool,
    },
    Set {
        key: String,
        value: String,
    },
}

fn main() {
    let mut args: Vec<String> = std::env::args().collect();
    const COMMANDS: &[&str] = &[
        "enhance", "run", "template", "ollama", "test", "evaluate", "save", "library", "history",
        "config", "help",
    ];
    if args.len() >= 2 {
        let first = args[1].as_str();
        if first == "-" || (!first.starts_with('-') && !COMMANDS.contains(&first)) {
            args.insert(1, "enhance".to_string());
        }
    }
    let cli = Cli::parse_from(args);
    if let Err(error) = run(cli) {
        eprintln!("prompt-filter: {error}");
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Command::Enhance(args) => run_enhance(cli.config.as_deref(), args),
        Command::Run(args) => run_wrapper_cmd(cli.config.as_deref(), args),
        Command::Template(args) => run_template(cli.config.as_deref(), args),
        Command::Ollama(args) => run_ollama(cli.config.as_deref(), args),
        Command::Test(args) => run_test(cli.config.as_deref(), args),
        Command::Evaluate(args) => run_evaluate(cli.config.as_deref(), args),
        Command::Save(args) => run_save(cli.config.as_deref(), args),
        Command::Library(args) => run_library(cli.config.as_deref(), args),
        Command::History(args) => run_history(cli.config.as_deref(), args),
        Command::Config(args) => run_config(cli.config.as_deref(), args),
    }
}

fn load_engine(
    config_path: Option<&Path>,
    endpoint: Option<&str>,
    model: Option<&str>,
) -> Result<PromptFilterEngine> {
    let mut config = Config::load(config_path)?;
    if let Some(endpoint) = endpoint {
        config.ollama.endpoint = endpoint.to_string();
    }
    if let Some(model) = model {
        config.ollama.model = model.to_string();
    }
    config.validate()?;
    PromptFilterEngine::from_config(config)
}

fn run_enhance(config_path: Option<&Path>, args: EnhanceArgs) -> Result<()> {
    if args.count > 5 {
        return Err(PromptFilterError::InvalidInput(
            "--count must be between 0 and 5".to_string(),
        ));
    }
    let engine = load_engine(config_path, args.endpoint.as_deref(), args.model.as_deref())?;
    let raw_prompt = match args.raw_prompt {
        Some(value) => read_text_argument(&value)?,
        None => read_text_argument("-")?,
    };
    let context = match args.context {
        Some(value) => read_text_argument(&value)?,
        None => String::new(),
    };
    let template_id = args
        .template
        .as_deref()
        .unwrap_or(&engine.config.templates.active_template);
    let count = if args.count == 0 {
        engine.config.general.default_variant_count
    } else {
        args.count
    };

    let outcome = engine.generate(GenerateRequest {
        raw_prompt: &raw_prompt,
        context_summary: &context,
        variant_count: count,
        template_id,
        model: args.model.as_deref(),
    })?;

    let saved = if args.save {
        let candidate = outcome
            .candidates
            .first()
            .ok_or(PromptFilterError::NoCandidates)?;
        let title = args
            .title
            .clone()
            .unwrap_or_else(|| default_title(&candidate.content));
        Some(engine.save(
            &title,
            &candidate.content,
            vec!["candidate".to_string()],
            "cli",
            Some(raw_prompt.clone()),
        )?)
    } else {
        None
    };

    let history_id = if !args.no_history && engine.config.general.auto_save_history {
        let selected = if args.save {
            outcome.candidates.first()
        } else {
            None
        };
        Some(
            engine
                .record_history(
                    "cli",
                    None,
                    &raw_prompt,
                    &outcome.context_summary,
                    &outcome.template_id,
                    &outcome.candidates,
                    selected,
                    &outcome.model,
                )?
                .id,
        )
    } else {
        None
    };

    if args.json {
        print_json(&json!({
            "outcome": outcome,
            "saved": saved,
            "historyId": history_id,
        }))?;
    } else {
        println!(
            "template={} model={} candidates={}",
            outcome.template_id,
            outcome.model,
            outcome.candidates.len()
        );
        println!();
        println!("{}", format_candidates(&outcome.candidates));
        if let Some(saved) = saved {
            println!("\nSaved: {} (id={})", saved.title, saved.id);
        }
    }
    Ok(())
}

fn run_wrapper_cmd(config_path: Option<&Path>, args: RunArgs) -> Result<()> {
    run_wrapper(WrapperOptions {
        harness: args.harness,
        command: shlex::split(&args.cmd).unwrap_or_default(),
        no_context: args.no_context,
        variant_count: args.count,
        template_id: args.template,
        model: args.model,
        endpoint: args.endpoint,
        no_history: args.no_history,
        config_path: config_path.map(Path::to_path_buf),
    })
}

fn run_template(config_path: Option<&Path>, args: TemplateArgs) -> Result<()> {
    let engine = load_engine(config_path, None, None)?;
    match args.command {
        TemplateCommand::List => {
            for template in engine.templates_list()? {
                let kind = if template.builtin { "builtin" } else { "user" };
                println!(
                    "{}  [{}]  {}{}",
                    template.id,
                    kind,
                    template.name,
                    if template.description.trim().is_empty() {
                        String::new()
                    } else {
                        format!(" — {}", template.description)
                    }
                );
            }
        }
        TemplateCommand::Show { id } => {
            let template = engine.template(&id)?;
            println!("id: {}", template.id);
            println!("name: {}", template.name);
            println!("builtin: {}", template.builtin);
            println!("description: {}", template.description);
            println!("---");
            println!("{}", template.content);
        }
        TemplateCommand::Path => println!("{}", engine.templates().root().display()),
        TemplateCommand::Add {
            id,
            name,
            description,
            file,
        } => {
            let content = match file {
                Some(path) => {
                    std::fs::read_to_string(&path).map_err(|e| PromptFilterError::io(&path, e))?
                }
                None => read_text_argument("-")?,
            };
            if content.trim().is_empty() {
                return Err(PromptFilterError::InvalidInput(
                    "template content is empty; pass --file or pipe it on stdin".to_string(),
                ));
            }
            let template = Template {
                id,
                name,
                description: description.unwrap_or_default(),
                content,
                builtin: false,
                tags: Vec::new(),
                created_at: now_millis(),
                updated_at: now_millis(),
                metadata: Default::default(),
            };
            let saved = engine.save_template(template)?;
            println!(
                "saved template {} at {}",
                saved.id,
                engine.templates().root().display()
            );
        }
        TemplateCommand::Edit { id } => {
            let template = engine.template(&id)?;
            let was_builtin = template.builtin;
            let edited = edit_text(&template.content)?;
            let mut updated = template;
            updated.content = edited;
            updated.updated_at = now_millis();
            engine.save_template(updated)?;
            if was_builtin {
                println!("saved user override for built-in template {id}");
            } else {
                println!("updated template {id}");
            }
        }
        TemplateCommand::Remove { id } => {
            engine.delete_template(&id)?;
            println!("removed template {id}");
        }
        TemplateCommand::Export { id, output } => {
            engine.templates().export(&id, &output)?;
            println!("exported {id} to {}", output.display());
        }
        TemplateCommand::Import { file } => {
            let template = engine.templates().import(&file)?;
            println!("imported template {} ({})", template.id, template.name);
        }
        TemplateCommand::SaveCandidate { title, file } => {
            let content = match file {
                Some(path) => {
                    std::fs::read_to_string(&path).map_err(|e| PromptFilterError::io(&path, e))?
                }
                None => read_text_argument("-")?,
            };
            let template = engine.templates().save_candidate(&title, &content)?;
            println!(
                "saved candidate as template {} at {}",
                template.id,
                engine.templates().root().display()
            );
        }
    }
    Ok(())
}

fn run_ollama(config_path: Option<&Path>, args: OllamaArgs) -> Result<()> {
    let engine = load_engine(config_path, None, None)?;
    match args.command {
        OllamaCommand::Ping { json } => {
            let status = engine.ping()?;
            if json {
                print_json(&status)?;
            } else {
                println!("endpoint: {}", status.endpoint);
                println!("api style: {}", status.api_style);
                println!("reachable: {}", status.reachable);
                println!(
                    "configured model '{}' present: {}",
                    engine.config.ollama.model, status.configured_model_present
                );
                println!("models: {}", status.models.join(", "));
            }
        }
        OllamaCommand::Models => {
            let models = engine.client().list_models()?;
            for model in models {
                println!("{model}");
            }
        }
    }
    Ok(())
}

fn run_test(config_path: Option<&Path>, args: TestArgs) -> Result<()> {
    let engine = load_engine(config_path, args.endpoint.as_deref(), args.model.as_deref())?;
    let candidate = read_text_argument(&args.candidate)?;
    let input = read_text_argument(&args.input)?;
    let result = engine.test(&candidate, &input, args.model.as_deref())?;
    if args.json {
        print_json(&result)?;
    } else {
        println!("{}", result.output);
    }
    Ok(())
}

fn run_evaluate(config_path: Option<&Path>, args: EvaluateArgs) -> Result<()> {
    if args.candidates.is_empty() {
        return Err(PromptFilterError::InvalidInput(
            "at least one --candidate is required".to_string(),
        ));
    }
    let engine = load_engine(config_path, args.endpoint.as_deref(), args.model.as_deref())?;
    let test_input = read_text_argument(&args.input)?;
    let mut results = Vec::new();
    for (position, candidate) in args.candidates.iter().enumerate() {
        let content = read_text_argument(candidate)?;
        let output = engine.test(&content, &test_input, args.model.as_deref())?;
        results.push(TestResult {
            candidate_index: position + 1,
            candidate_label: format!("候选 {}", position + 1),
            output: output.output,
        });
    }
    let evaluation = engine.evaluate(&test_input, &results, args.judge_model.as_deref())?;
    if args.json {
        print_json(&json!({
            "results": results,
            "evaluation": evaluation,
        }))?;
    } else {
        for result in &results {
            println!(
                "=== 候选 {}（{}）===\n{}\n",
                result.candidate_index, result.candidate_label, result.output
            );
        }
        println!("===== prompt-filter 评估 =====");
        for score in &evaluation.scores {
            println!("[{}] {}/10 — {}", score.index, score.score, score.reason);
        }
        if let Some(winner) = evaluation.winner {
            println!("winner: {winner}");
        }
        println!("summary: {}", evaluation.summary);
    }
    Ok(())
}

fn run_save(config_path: Option<&Path>, args: SaveArgs) -> Result<()> {
    let engine = load_engine(config_path, None, None)?;
    let content = read_text_argument(&args.content)?;
    let tags = args
        .tags
        .as_deref()
        .map(prompt_filter_core::util::split_csv)
        .unwrap_or_default();
    let saved = engine.save(&args.title, &content, tags, "cli", args.origin)?;
    if args.json {
        print_json(&saved)?;
    } else {
        println!("saved: {} (id={})", saved.title, saved.id);
        println!(
            "path: {}",
            engine
                .library()
                .root()
                .join(format!("{}.toml", saved.id))
                .display()
        );
    }
    Ok(())
}

fn run_library(config_path: Option<&Path>, args: LibraryArgs) -> Result<()> {
    let engine = load_engine(config_path, None, None)?;
    match args.command {
        LibraryCommand::List => {
            for item in engine.library().list()? {
                println!(
                    "{}  {}  tags=[{}] uses={}",
                    item.id,
                    item.title,
                    item.tags.join(","),
                    item.use_count
                );
            }
        }
        LibraryCommand::Show { id } => {
            let item = engine.library().get(&id)?;
            println!("{}", item.content);
        }
        LibraryCommand::Use { id } => {
            let item = engine.library().touch(&id)?;
            println!("{}", item.content);
        }
        LibraryCommand::Delete { id } => {
            engine.library().delete(&id)?;
            println!("deleted {id}");
        }
        LibraryCommand::Search { query } => {
            for item in engine.library().search(&query)? {
                println!(
                    "{}  {}  tags=[{}]",
                    item.id,
                    item.title,
                    item.tags.join(",")
                );
            }
        }
        LibraryCommand::Export { output } => {
            let count = engine.library().export_all(&output)?;
            println!("exported {count} saved prompts to {}", output.display());
        }
        LibraryCommand::Import { file } => {
            let count = engine.library().import_all(&file)?;
            println!("imported {count} saved prompts from {}", file.display());
        }
    }
    Ok(())
}

fn run_history(config_path: Option<&Path>, args: HistoryArgs) -> Result<()> {
    let engine = load_engine(config_path, None, None)?;
    match args.command {
        HistoryCommand::List { limit } => {
            for entry in engine.history().list(limit)? {
                let selected = entry
                    .selected
                    .as_ref()
                    .map(|candidate| format!("[{}] {}", candidate.index, candidate.label))
                    .unwrap_or_else(|| "raw/none".to_string());
                println!(
                    "{}  {}  {}  selected={}  raw={}",
                    entry.id,
                    entry.timestamp,
                    entry.source,
                    selected,
                    prompt_filter_core::util::truncate_chars(entry.raw_prompt.trim(), 80)
                );
            }
        }
        HistoryCommand::Show { id } => {
            let entry = engine
                .history()
                .get(&id)?
                .ok_or_else(|| PromptFilterError::NotFound(format!("history entry '{id}'")))?;
            print_json(&entry)?;
        }
        HistoryCommand::Clear => {
            engine.history().clear()?;
            println!("history cleared");
        }
    }
    Ok(())
}

fn run_config(config_path: Option<&Path>, args: ConfigArgs) -> Result<()> {
    let path = Config::resolve_config_path(config_path)?;
    match args.command {
        ConfigCommand::Path => println!("{}", path.display()),
        ConfigCommand::Show => {
            let config = Config::load(config_path)?;
            print!("{}", toml::to_string_pretty(&config)?);
        }
        ConfigCommand::Init { force } => {
            if path.exists() && !force {
                println!("config already exists at {}", path.display());
                return Ok(());
            }
            Config::default().save(Some(&path))?;
            println!("wrote default config to {}", path.display());
        }
        ConfigCommand::Set { key, value } => {
            let mut config = Config::load(config_path)?;
            match key.as_str() {
                "ollama.endpoint" => config.ollama.endpoint = value,
                "ollama.model" => config.ollama.model = value,
                "ollama.judge_model" => {
                    config.ollama.judge_model = if value.trim().is_empty() {
                        None
                    } else {
                        Some(value)
                    }
                }
                "ollama.timeout_secs" => {
                    config.ollama.timeout_secs = value.parse().map_err(|_| {
                        PromptFilterError::InvalidInput(
                            "ollama.timeout_secs must be an integer".to_string(),
                        )
                    })?
                }
                "ollama.temperature" => {
                    config.ollama.temperature = value.parse().map_err(|_| {
                        PromptFilterError::InvalidInput(
                            "ollama.temperature must be a number".to_string(),
                        )
                    })?
                }
                "general.default_variant_count" => {
                    config.general.default_variant_count = value.parse().map_err(|_| {
                        PromptFilterError::InvalidInput(
                            "general.default_variant_count must be an integer".to_string(),
                        )
                    })?
                }
                "general.context_max_tokens" => {
                    config.general.context_max_tokens = value.parse().map_err(|_| {
                        PromptFilterError::InvalidInput(
                            "general.context_max_tokens must be an integer".to_string(),
                        )
                    })?
                }
                "general.history_limit" => {
                    config.general.history_limit = value.parse().map_err(|_| {
                        PromptFilterError::InvalidInput(
                            "general.history_limit must be an integer".to_string(),
                        )
                    })?
                }
                "general.auto_save_history" => {
                    config.general.auto_save_history =
                        prompt_filter_core::util::parse_boolish(&value, true)
                }
                "templates.active_template" => config.templates.active_template = value,
                other => {
                    return Err(PromptFilterError::InvalidInput(format!(
                        "unknown config key '{other}'; supported: ollama.endpoint, ollama.model, ollama.judge_model, ollama.timeout_secs, ollama.temperature, general.default_variant_count, general.context_max_tokens, general.history_limit, general.auto_save_history, templates.active_template"
                    )))
                }
            }
            config.validate()?;
            config.save(Some(&path))?;
            println!("updated {} ({key})", path.display());
        }
    }
    Ok(())
}

fn print_json<T: serde::Serialize>(value: &T) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

fn default_title(content: &str) -> String {
    let first_line = content.lines().next().unwrap_or("Saved prompt").trim();
    let title: String = first_line.chars().take(50).collect();
    if title.trim().is_empty() {
        let suffix = new_id("p");
        format!("Saved prompt {}", &suffix[2..8])
    } else {
        title
    }
}
