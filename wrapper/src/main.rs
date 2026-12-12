mod input;
mod server;

use agent_wrapper_core::session::{SessionRecord, SESSION_PROTOCOL_VERSION};
use crossterm::terminal;
use portable_pty::{native_pty_system, CommandBuilder, MasterPty, PtySize};
use server::SessionHost;
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;
use uuid::Uuid;

fn main() {
    let code = match run() {
        Ok(code) => code,
        Err(error) => {
            let _ = terminal::disable_raw_mode();
            eprintln!("aw: {error}");
            1
        }
    };
    std::process::exit(code);
}

fn run() -> Result<i32, String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args
        .iter()
        .any(|argument| argument == "-h" || argument == "--help")
    {
        print_help();
        return Ok(0);
    }
    if args
        .iter()
        .any(|argument| argument == "-V" || argument == "--version")
    {
        println!("aw {}", agent_wrapper_core::VERSION);
        return Ok(0);
    }
    if args.first().is_some_and(|argument| argument == "--") {
        args.remove(0);
    }
    if args.is_empty() {
        print_help();
        return Ok(2);
    }

    let cwd = std::env::current_dir().map_err(|error| format!("无法读取当前目录：{error}"))?;
    let session_id = Uuid::new_v4().to_string();
    let prepared = prepare_command(args, &session_id, &cwd);

    let (cols, rows) = terminal::size().unwrap_or((80, 24));
    let pty_system = native_pty_system();
    let pair = pty_system
        .openpty(PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        })
        .map_err(|error| format!("无法创建 PTY：{error}"))?;

    let mut command = CommandBuilder::new(&prepared.args[0]);
    for argument in &prepared.args[1..] {
        command.arg(argument);
    }
    command.cwd(&cwd);
    let mut child = pair
        .slave
        .spawn_command(command)
        .map_err(|error| format!("无法启动 {}：{error}", prepared.args[0]))?;
    drop(pair.slave);

    let mut reader = pair
        .master
        .try_clone_reader()
        .map_err(|error| format!("无法读取终端输出：{error}"))?;
    let writer = pair
        .master
        .take_writer()
        .map_err(|error| format!("无法写入终端输入：{error}"))?;
    let writer = Arc::new(Mutex::new(writer));
    let master: Arc<Mutex<Box<dyn MasterPty + Send>>> = Arc::new(Mutex::new(pair.master));

    let record = SessionRecord {
        version: SESSION_PROTOCOL_VERSION,
        id: session_id,
        token: Uuid::new_v4().simple().to_string(),
        port: 0,
        pid: std::process::id(),
        agent: prepared.agent.clone(),
        command: prepared.display.clone(),
        cwd: cwd.to_string_lossy().into_owned(),
        started_at: SessionRecord::now_ms(),
        transcript_path: prepared.transcript_path.clone(),
    };
    let host = match SessionHost::start(record, Arc::clone(&writer)) {
        Ok(host) => Some(host),
        Err(error) => {
            eprintln!("aw: 会话注册失败，本次只做终端透传：{error}");
            None
        }
    };
    let shared = host.as_ref().map(SessionHost::shared);
    if let Some(shared) = shared.clone() {
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_millis(250));
            shared.tick_auto();
        });
    }

    let raw_mode = match RawModeGuard::enable() {
        Ok(guard) => guard,
        Err(error) => {
            let _ = child.kill();
            return Err(error);
        }
    };

    let (output_done, output_finished) = mpsc::channel();
    let output_shared = shared.clone();
    let _output_thread = std::thread::spawn(move || {
        let mut stdout = io::stdout().lock();
        let mut buf = [0u8; 8192];
        let mut tail = Vec::new();
        loop {
            match reader.read(&mut buf) {
                Ok(0) => break,
                Ok(read) => {
                    if stdout
                        .write_all(&buf[..read])
                        .and_then(|_| stdout.flush())
                        .is_err()
                    {
                        break;
                    }
                    if let Some(shared) = &output_shared {
                        detect_bracketed_paste(&buf[..read], &mut tail, shared);
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
        let _ = output_done.send(());
    });

    let input_shared = shared.clone();
    let input_writer = Arc::clone(&writer);
    let mut trace_file = std::env::var_os("AW_TRACE_INPUT").and_then(|path| {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = file.set_permissions(std::fs::Permissions::from_mode(0o600));
        }
        Some(file)
    });
    let _input_thread = std::thread::spawn(move || {
        let mut stdin = io::stdin().lock();
        let mut buf = [0u8; 8192];
        loop {
            match stdin.read(&mut buf) {
                Ok(0) => break,
                Ok(read) => {
                    let chunk = &buf[..read];
                    let now = SessionRecord::now_ms();
                    if let Some(file) = trace_file.as_mut() {
                        let _ = writeln!(file, "{now} bytes={chunk:02x?}");
                    }
                    let intercepted = if let Some(shared) = &input_shared {
                        shared.note_input();
                        input::is_plain_enter(chunk) && shared.try_begin_pending_enter(chunk, now)
                    } else {
                        false
                    };
                    if intercepted {
                        if let Some(file) = trace_file.as_mut() {
                            let _ = writeln!(file, "  intercepted=true");
                        }
                        continue;
                    }
                    if let Some(shared) = &input_shared {
                        if let Ok(mut tracker) = shared.tracker().lock() {
                            tracker.feed(chunk, now);
                        }
                    }
                    if let Some(file) = trace_file.as_mut() {
                        if let Some(shared) = &input_shared {
                            if let Ok(tracker) = shared.tracker().lock() {
                                let snapshot = tracker.snapshot();
                                let _ = writeln!(
                                    file,
                                    "  draft={:?} available={} state={}",
                                    snapshot.draft,
                                    snapshot.available,
                                    tracker.state_name()
                                );
                            }
                        }
                    }
                    if let Ok(mut writer) = input_writer.lock() {
                        if writer
                            .write_all(chunk)
                            .and_then(|_| writer.flush())
                            .is_err()
                        {
                            break;
                        }
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(_) => break,
            }
        }
    });

    let resize_stop = Arc::new(AtomicBool::new(false));
    let resize_stop_thread = Arc::clone(&resize_stop);
    let resize_master = Arc::clone(&master);
    let _resize_thread = std::thread::spawn(move || {
        let mut last = (cols, rows);
        while !resize_stop_thread.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(250));
            let Ok(size) = terminal::size() else {
                continue;
            };
            if size == last {
                continue;
            }
            last = size;
            if let Ok(master) = resize_master.lock() {
                let _ = master.resize(PtySize {
                    rows: size.1,
                    cols: size.0,
                    pixel_width: 0,
                    pixel_height: 0,
                });
            }
        }
    });

    let status = child
        .wait()
        .map_err(|error| format!("等待 {} 退出失败：{error}", prepared.display))?;

    resize_stop.store(true, Ordering::Relaxed);
    drop(raw_mode);
    drop(host);
    // Give the PTY reader a moment to flush the agent's final screen restore.
    let _ = output_finished.recv_timeout(Duration::from_secs(1));

    Ok(status.exit_code() as i32)
}

struct RawModeGuard;

impl RawModeGuard {
    fn enable() -> Result<Self, String> {
        terminal::enable_raw_mode().map_err(|error| format!("无法进入终端原始模式：{error}"))?;
        Ok(Self)
    }
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
    }
}

struct PreparedCommand {
    args: Vec<String>,
    agent: String,
    display: String,
    transcript_path: Option<String>,
}

const CLAUDE_SUBCOMMANDS: &[&str] = &[
    "agents",
    "attach",
    "auth",
    "doctor",
    "install",
    "logs",
    "mcp",
    "migrate-installer",
    "plugin",
    "rm",
    "setup",
    "setup-token",
    "stop",
    "update",
];

fn prepare_command(mut args: Vec<String>, session_id: &str, cwd: &Path) -> PreparedCommand {
    let program = args[0].clone();
    let agent = Path::new(&program)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or(&program)
        .to_ascii_lowercase();
    let display = truncate_command(&args);

    let mut transcript_path = None;
    if agent == "claude" {
        let explicit_session = find_flag_value(&args, "--session-id");
        let resumed_session =
            find_flag_value(&args, "--resume").or_else(|| find_flag_value(&args, "-r"));
        let has_continue = args
            .iter()
            .any(|argument| argument == "--continue" || argument == "-c");
        let has_fork = args.iter().any(|argument| argument == "--fork-session");
        let is_print = args
            .iter()
            .any(|argument| argument == "--print" || argument == "-p");
        let is_help = args
            .iter()
            .any(|argument| matches!(argument.as_str(), "-h" | "--help" | "-V" | "--version"));
        let has_subcommand = args.iter().skip(1).any(|argument| {
            !argument.starts_with('-') && CLAUDE_SUBCOMMANDS.contains(&argument.as_str())
        });

        let known_session = explicit_session.or(resumed_session);
        if known_session.is_none()
            && !has_continue
            && !has_fork
            && !is_print
            && !is_help
            && !has_subcommand
            && is_safe_session_id(session_id)
        {
            args.splice(1..1, ["--session-id".to_string(), session_id.to_string()]);
            transcript_path = claude_transcript_path(cwd, session_id);
        } else if let Some(id) = known_session {
            if !has_fork && is_safe_session_id(id) {
                transcript_path = claude_transcript_path(cwd, id);
            }
        }
    }

    PreparedCommand {
        args,
        agent,
        display,
        transcript_path,
    }
}

fn find_flag_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.iter()
        .position(|argument| argument == flag)
        .and_then(|index| args.get(index + 1))
        .map(String::as_str)
        .filter(|value| !value.starts_with('-'))
}

fn claude_transcript_path(cwd: &Path, session_id: &str) -> Option<String> {
    let home = dirs::home_dir()?;
    let encoded: String = cwd
        .to_string_lossy()
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '-'
            }
        })
        .collect();
    Some(
        home.join(".claude")
            .join("projects")
            .join(encoded)
            .join(format!("{session_id}.jsonl"))
            .to_string_lossy()
            .into_owned(),
    )
}

fn is_safe_session_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
}

fn truncate_command(args: &[String]) -> String {
    let mut command = args.join(" ");
    if command.chars().count() > 300 {
        command = command.chars().take(299).collect::<String>() + "…";
    }
    command
}

fn detect_bracketed_paste(chunk: &[u8], tail: &mut Vec<u8>, shared: &server::SharedSession) {
    let mut data = std::mem::take(tail);
    data.extend_from_slice(chunk);
    if let Some(enabled) = next_bracketed_paste_state(&data) {
        shared.set_bracketed_paste(enabled);
    }
    let keep = data.len().min(32);
    *tail = data[data.len() - keep..].to_vec();
}

fn next_bracketed_paste_state(data: &[u8]) -> Option<bool> {
    match (rfind(data, b"\x1b[?2004h"), rfind(data, b"\x1b[?2004l")) {
        (Some(enable), Some(disable)) => Some(enable > disable),
        (Some(_), None) => Some(true),
        (None, Some(_)) => Some(false),
        (None, None) => None,
    }
}

fn rfind(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .rposition(|window| window == needle)
}

fn print_help() {
    println!(
        "agent-wrapper (aw) — run a terminal agent with pre-send prompt enhancement\n\
         \n\
         Usage: aw <command> [args...]\n\
         \n\
         Examples:\n\
           aw claude\n\
           aw opencode\n\
           aw pi\n\
         \n\
         Start the agent through aw, then use agent-wrapper's global hotkey.\n\
         The hotkey reads the current input of the most recently active aw\n\
         session before falling back to the clipboard. Selecting a candidate\n\
         fills it back into the agent input without pressing Enter.\n\
         \n\
         For Claude, aw adds --session-id when it is safe to do so, which lets\n\
         agent-wrapper attach the matching transcript as context. If --resume,\n\
         --continue or --print is used, the command is left unchanged."
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_a_claude_session_id_when_safe() {
        let cwd = Path::new("/tmp/project");
        let prepared = prepare_command(
            vec![
                "claude".to_string(),
                "--model".to_string(),
                "sonnet".to_string(),
            ],
            "11111111-1111-4111-8111-111111111111",
            cwd,
        );
        assert_eq!(prepared.args[0], "claude");
        assert_eq!(prepared.args[1], "--session-id");
        assert_eq!(prepared.args[2], "11111111-1111-4111-8111-111111111111");
        assert!(prepared.transcript_path.is_some());
    }

    #[test]
    fn respects_existing_session_flags() {
        let cwd = Path::new("/tmp/project");
        let prepared = prepare_command(
            vec![
                "claude".to_string(),
                "--resume".to_string(),
                "22222222-2222-4222-8222-222222222222".to_string(),
            ],
            "11111111-1111-4111-8111-111111111111",
            cwd,
        );
        assert!(!prepared
            .args
            .iter()
            .any(|argument| argument == "--session-id"));
        assert!(prepared
            .transcript_path
            .as_deref()
            .is_some_and(|path| path.ends_with("22222222-2222-4222-8222-222222222222.jsonl")));
    }

    #[test]
    fn leaves_claude_subcommands_unchanged() {
        let cwd = Path::new("/tmp/project");
        let prepared = prepare_command(
            vec!["claude".to_string(), "mcp".to_string(), "list".to_string()],
            "11111111-1111-4111-8111-111111111111",
            cwd,
        );
        assert!(!prepared
            .args
            .iter()
            .any(|argument| argument == "--session-id"));
        assert!(prepared.transcript_path.is_none());
    }

    #[test]
    fn leaves_other_agents_unchanged() {
        let cwd = Path::new("/tmp/project");
        let prepared = prepare_command(
            vec!["opencode".to_string(), "run".to_string()],
            "11111111-1111-4111-8111-111111111111",
            cwd,
        );
        assert_eq!(prepared.args, vec!["opencode", "run"]);
        assert!(prepared.transcript_path.is_none());
        assert_eq!(prepared.agent, "opencode");
    }

    #[test]
    fn detects_bracketed_paste_mode() {
        assert_eq!(next_bracketed_paste_state(b"\x1b[?2004h"), Some(true));
        assert_eq!(next_bracketed_paste_state(b"\x1b[?2004l"), Some(false));
        assert_eq!(
            next_bracketed_paste_state(b"\x1b[?2004h text \x1b[?2004l"),
            Some(false)
        );
        assert_eq!(next_bracketed_paste_state(b"plain output"), None);
    }
}
