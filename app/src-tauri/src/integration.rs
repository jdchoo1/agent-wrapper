use agent_wrapper_core::session::{SessionRecord, SessionStatus};
use std::path::Path;
use std::time::Duration;

/// Ignore terminal sessions whose last keystroke is older than this. The user
/// may have typed in a different window since; falling back to the clipboard is
/// less surprising than injecting into a stale prompt.
const MAX_IDLE: Duration = Duration::from_secs(10 * 60);

pub struct ActiveSession {
    pub record: SessionRecord,
    pub status: SessionStatus,
}

impl ActiveSession {
    pub fn project(&self) -> String {
        Path::new(&self.status.cwd)
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or(&self.status.cwd)
            .to_string()
    }
}

pub fn agent_label(agent: &str) -> String {
    match agent {
        "claude" => "Claude Code".to_string(),
        "opencode" => "OpenCode".to_string(),
        "hermes" => "Hermes".to_string(),
        other => other.to_string(),
    }
}

pub fn find_active_session() -> Option<ActiveSession> {
    let now = SessionRecord::now_ms();
    let max_idle = MAX_IDLE.as_millis() as u64;
    let mut best: Option<ActiveSession> = None;
    let mut records = SessionRecord::load_all().ok()?;
    records.sort_by_key(|record| std::cmp::Reverse(record.started_at));
    records.truncate(8);

    for record in records {
        let Ok(status) = record.status() else {
            continue;
        };
        if !status.draft_available || status.draft.trim().is_empty() {
            continue;
        }
        if now.saturating_sub(status.last_input_at) > max_idle {
            continue;
        }
        let is_newer = best
            .as_ref()
            .is_none_or(|current| status.last_input_at > current.status.last_input_at);
        if is_newer {
            best = Some(ActiveSession { record, status });
        }
    }

    best
}

pub fn inject_candidate_guarded(
    session_id: &str,
    text: &str,
    expected_draft: Option<&str>,
    auto_nonce: Option<u64>,
) -> Result<String, String> {
    let record = SessionRecord::load(session_id).map_err(|error| error.to_string())?;
    record
        .inject_guarded(text, expected_draft, auto_nonce)
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_wrapper_core::session::{SessionRequest, SessionResponse, SESSION_PROTOCOL_VERSION};
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    #[test]
    fn finds_and_injects_into_a_live_session() {
        let home = std::env::temp_dir().join(format!(
            "agent-wrapper-integration-{}-{}",
            std::process::id(),
            SessionRecord::now_ms()
        ));
        std::fs::create_dir_all(&home).unwrap();
        let previous_home = std::env::var_os("AGENT_WRAPPER_HOME");
        std::env::set_var("AGENT_WRAPPER_HOME", &home);

        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let injected = Arc::new(Mutex::new(None::<String>));
        let server_injected = Arc::clone(&injected);
        let server = std::thread::spawn(move || {
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                let mut line = String::new();
                BufReader::new(stream.try_clone().unwrap())
                    .read_line(&mut line)
                    .unwrap();
                let response = match serde_json::from_str::<SessionRequest>(line.trim()).unwrap() {
                    SessionRequest::Status { .. } => {
                        SessionResponse::status(agent_wrapper_core::session::SessionStatus {
                            id: "test-session".into(),
                            agent: "opencode".into(),
                            command: "opencode".into(),
                            cwd: "/tmp/demo".into(),
                            pid: 1,
                            draft: "terminal draft".into(),
                            draft_available: true,
                            bracketed_paste: true,
                            last_input_at: SessionRecord::now_ms(),
                        })
                    }
                    SessionRequest::Inject { text, .. } => {
                        *server_injected.lock().unwrap() = Some(text);
                        SessionResponse::method("typed")
                    }
                    SessionRequest::AcceptAuto { .. } | SessionRequest::ReleaseEnter { .. } => {
                        SessionResponse::ok()
                    }
                };
                let mut payload = serde_json::to_vec(&response).unwrap();
                payload.push(b'\n');
                stream.write_all(&payload).unwrap();
            }
        });

        let record = SessionRecord {
            version: SESSION_PROTOCOL_VERSION,
            id: "test-session".into(),
            token: "test-token".into(),
            port,
            pid: std::process::id(),
            agent: "opencode".into(),
            command: "opencode".into(),
            cwd: "/tmp/demo".into(),
            started_at: SessionRecord::now_ms(),
            transcript_path: None,
        };
        record.write().unwrap();

        let active = find_active_session().expect("active session");
        assert_eq!(active.status.draft, "terminal draft");
        assert_eq!(active.project(), "demo");

        inject_candidate_guarded("test-session", "chosen prompt", None, None).unwrap();
        server.join().unwrap();
        assert_eq!(injected.lock().unwrap().as_deref(), Some("chosen prompt"));

        record.remove();
        match previous_home {
            Some(value) => std::env::set_var("AGENT_WRAPPER_HOME", value),
            None => std::env::remove_var("AGENT_WRAPPER_HOME"),
        }
        let _ = std::fs::remove_dir_all(home);
    }
}
