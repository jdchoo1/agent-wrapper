use clap::{Parser, Subcommand};
use prompt_filter_wrapper::{run, WrapperOptions};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "prompt-filter-wrapper",
    version,
    about = "Terminal wrapper that refines a prompt before forwarding it to an agent"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    #[arg(
        long,
        global = true,
        help = "Harness name (claude-code, codex, deepseek, cursor, pi, hermes, none)"
    )]
    harness: Option<String>,

    #[arg(
        long,
        global = true,
        help = "Agent command, e.g. \"claude\" or \"codex --full-auto\""
    )]
    cmd: Option<String>,

    #[arg(long, global = true, help = "Disable session context")]
    no_context: bool,

    #[arg(long, global = true, help = "Number of candidates (1-5)")]
    count: Option<usize>,

    #[arg(long, global = true, help = "Enhancement template id")]
    template: Option<String>,

    #[arg(long, global = true, help = "Ollama model override")]
    model: Option<String>,

    #[arg(long, global = true, help = "Ollama endpoint override")]
    endpoint: Option<String>,

    #[arg(long, global = true, help = "Do not write history entries")]
    no_history: bool,

    #[arg(long, global = true, help = "Path to config.toml")]
    config: Option<PathBuf>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Start the wrapper.
    Run,
    /// Print the supported harness names.
    Harnesses,
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Some(Command::Harnesses) => {
            println!("claude-code\ncodex\ndeepseek\ncursor\npi\noh-my-pi\nhermes\ngeneric\nnone");
        }
        Some(Command::Run) => {
            let options = WrapperOptions {
                harness: cli.harness.unwrap_or_else(|| "none".to_string()),
                command: split_command(cli.cmd),
                no_context: cli.no_context,
                variant_count: cli.count,
                template_id: cli.template,
                model: cli.model,
                endpoint: cli.endpoint,
                no_history: cli.no_history,
                config_path: cli.config,
            };
            if let Err(error) = run(options) {
                eprintln!("[prompt-filter] {error}");
                std::process::exit(1);
            }
        }
        None => {
            let Some(cmd) = cli.cmd else {
                eprintln!("[prompt-filter] --cmd is required; try --help");
                std::process::exit(2);
            };
            let options = WrapperOptions {
                harness: cli.harness.unwrap_or_else(|| "none".to_string()),
                command: split_command(Some(cmd)),
                no_context: cli.no_context,
                variant_count: cli.count,
                template_id: cli.template,
                model: cli.model,
                endpoint: cli.endpoint,
                no_history: cli.no_history,
                config_path: cli.config,
            };
            if let Err(error) = run(options) {
                eprintln!("[prompt-filter] {error}");
                std::process::exit(1);
            }
        }
    }
}

fn split_command(command: Option<String>) -> Vec<String> {
    command
        .as_deref()
        .and_then(shlex::split)
        .unwrap_or_default()
}
