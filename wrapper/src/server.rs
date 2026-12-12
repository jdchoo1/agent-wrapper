use crate::input::InputTracker;
use agent_wrapper_core::session::{
    AutoTrigger, AutoTriggerKind, SessionRecord, SessionRequest, SessionResponse, SessionStatus,
    AUTO_TRIGGER_VERSION, MAX_SESSION_MESSAGE_BYTES,
};
use agent_wrapper_core::{AgentWrapperError, Config, Result};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

const MAX_INJECT_CHARS: usize = 200_000;
const AUTO_IDLE_DELAY: Duration = Duration::from_millis(2500);
const AUTO_ACK_TIMEOUT: Duration = Duration::from_secs(5);
const AUTO_HOLD_TIMEOUT: Duration = Duration::from_secs(180);
const APP_HEARTBEAT_MAX_AGE: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Copy, Default)]
struct AutoSettings {
    auto_enter: bool,
    auto_idle: bool,
}

#[derive(Debug, Default)]
struct AutoSettingsCache {
    modified: Option<SystemTime>,
    settings: AutoSettings,
}

struct PendingEnter {
    nonce: u64,
    bytes: Vec<u8>,
    created_at: Instant,
    acked_at: Option<Instant>,
}

fn app_is_running() -> bool {
    Config::data_dir()
        .ok()
        .map(|dir| dir.join("app-heartbeat"))
        .and_then(|path| std::fs::metadata(path).ok())
        .and_then(|metadata| metadata.modified().ok())
        .and_then(|modified| modified.elapsed().ok())
        .is_some_and(|age| age < APP_HEARTBEAT_MAX_AGE)
}

pub struct SharedSession {
    pub record: SessionRecord,
    tracker: Mutex<InputTracker>,
    bracketed_paste: AtomicBool,
    writer: Arc<Mutex<Box<dyn Write + Send>>>,
    auto_cache: Mutex<AutoSettingsCache>,
    input_generation: AtomicU64,
    last_idle_generation: AtomicU64,
    pending_enter: Mutex<Option<PendingEnter>>,
    suppress_auto_enter: AtomicBool,
}

impl SharedSession {
    pub fn tracker(&self) -> &Mutex<InputTracker> {
        &self.tracker
    }

    pub fn bracketed_paste(&self) -> bool {
        self.bracketed_paste.load(Ordering::Relaxed)
    }

    pub fn set_bracketed_paste(&self, enabled: bool) {
        self.bracketed_paste.store(enabled, Ordering::Relaxed);
    }

    fn status(&self, record: &SessionRecord) -> SessionStatus {
        let snapshot = self
            .tracker
            .lock()
            .map(|tracker| tracker.snapshot())
            .unwrap_or_else(|_| crate::input::InputSnapshot {
                draft: String::new(),
                available: false,
                last_input_at: record.started_at,
            });
        SessionStatus {
            id: record.id.clone(),
            agent: record.agent.clone(),
            command: record.command.clone(),
            cwd: record.cwd.clone(),
            pid: record.pid,
            draft: snapshot.draft,
            draft_available: snapshot.available,
            bracketed_paste: self.bracketed_paste(),
            last_input_at: snapshot.last_input_at,
        }
    }

    pub fn note_input(&self) {
        self.input_generation.fetch_add(1, Ordering::Relaxed);
    }

    fn auto_settings(&self) -> AutoSettings {
        let modified = Config::resolve_config_path(None)
            .ok()
            .and_then(|path| std::fs::metadata(path).ok())
            .and_then(|metadata| metadata.modified().ok());
        let Ok(mut cache) = self.auto_cache.lock() else {
            return AutoSettings::default();
        };
        if cache.modified != modified {
            if let Ok(config) = Config::load(None) {
                cache.settings = AutoSettings {
                    auto_enter: config.general.auto_enter,
                    auto_idle: config.general.auto_idle,
                };
            }
            cache.modified = modified;
        }
        cache.settings
    }

    fn snapshot(&self) -> Option<crate::input::InputSnapshot> {
        self.tracker.lock().ok().map(|tracker| tracker.snapshot())
    }

    fn accepts_submit(&self) -> bool {
        self.tracker
            .lock()
            .map(|tracker| tracker.accepts_submit())
            .unwrap_or(false)
    }

    /// Withhold a plain Enter when automatic enhancement is enabled and the
    /// mirrored draft is trustworthy. The app acknowledges, shows candidates,
    /// and either injects one or releases the original Enter.
    pub fn try_begin_pending_enter(&self, bytes: &[u8], now_ms: u64) -> bool {
        // The candidate that was just injected must be sendable with Enter
        // without being enhanced a second time.
        if self.suppress_auto_enter.swap(false, Ordering::Relaxed) {
            return false;
        }
        if !self.auto_settings().auto_enter || !app_is_running() || !self.accepts_submit() {
            return false;
        }
        let Some(snapshot) = self.snapshot() else {
            return false;
        };
        if !snapshot.available || snapshot.draft.trim().is_empty() {
            return false;
        }
        let Ok(mut pending) = self.pending_enter.lock() else {
            return false;
        };
        if pending.is_some() {
            return false;
        }
        let trigger = AutoTrigger {
            version: AUTO_TRIGGER_VERSION,
            session_id: self.record.id.clone(),
            kind: AutoTriggerKind::Enter,
            nonce: now_ms,
            created_at: now_ms,
        };
        if trigger.write().is_err() {
            return false;
        }
        *pending = Some(PendingEnter {
            nonce: now_ms,
            bytes: bytes.to_vec(),
            created_at: Instant::now(),
            acked_at: None,
        });
        true
    }

    pub fn accept_auto(&self, nonce: u64) -> Result<()> {
        let mut pending = self
            .pending_enter
            .lock()
            .map_err(|_| AgentWrapperError::Session("auto enhancement state unavailable".into()))?;
        match pending.as_mut() {
            Some(entry) if entry.nonce == nonce => {
                entry.acked_at = Some(Instant::now());
                Ok(())
            }
            _ => Err(AgentWrapperError::Session(
                "auto enhancement request expired".into(),
            )),
        }
    }

    pub fn release_enter(&self, nonce: u64) -> Result<()> {
        let pending = {
            let mut guard = self.pending_enter.lock().map_err(|_| {
                AgentWrapperError::Session("auto enhancement state unavailable".into())
            })?;
            match guard.as_ref() {
                Some(entry) if entry.nonce == nonce => guard.take(),
                Some(_) => {
                    return Err(AgentWrapperError::Session(
                        "auto enhancement nonce mismatch".into(),
                    ))
                }
                None => None,
            }
        };
        match pending {
            Some(entry) => self.forward_pending(entry),
            None => Ok(()),
        }
    }

    fn clear_pending_after_inject(&self, nonce: Option<u64>) {
        let Some(nonce) = nonce else {
            return;
        };
        if let Ok(mut pending) = self.pending_enter.lock() {
            if pending.as_ref().is_some_and(|entry| entry.nonce == nonce) {
                *pending = None;
            }
        }
    }

    fn forward_pending(&self, pending: PendingEnter) -> Result<()> {
        let mut writer = self
            .writer
            .lock()
            .map_err(|_| AgentWrapperError::Session("terminal writer is unavailable".into()))?;
        writer
            .write_all(&pending.bytes)
            .and_then(|_| writer.flush())
            .map_err(|error| AgentWrapperError::Session(error.to_string()))?;
        drop(writer);
        if let Ok(mut tracker) = self.tracker.lock() {
            tracker.feed(&pending.bytes, SessionRecord::now_ms());
        }
        Ok(())
    }

    /// Called periodically by the wrapper. Releases an Enter the app never
    /// acknowledged, and triggers idle enhancement after a typing pause.
    pub fn tick_auto(&self) {
        let expired = {
            let Ok(mut pending) = self.pending_enter.lock() else {
                return;
            };
            let expired = match pending.as_ref() {
                Some(entry) => match entry.acked_at {
                    Some(acked_at) => Instant::now().duration_since(acked_at) > AUTO_HOLD_TIMEOUT,
                    None => Instant::now().duration_since(entry.created_at) > AUTO_ACK_TIMEOUT,
                },
                None => false,
            };
            if expired {
                pending.take()
            } else {
                None
            }
        };
        if let Some(entry) = expired {
            let _ = self.forward_pending(entry);
        }

        if !self.auto_settings().auto_idle || !app_is_running() || !self.accepts_submit() {
            return;
        }
        if self
            .pending_enter
            .lock()
            .map(|pending| pending.is_some())
            .unwrap_or(true)
        {
            return;
        }
        let Some(snapshot) = self.snapshot() else {
            return;
        };
        if !snapshot.available || snapshot.draft.trim().is_empty() {
            return;
        }
        if SessionRecord::now_ms().saturating_sub(snapshot.last_input_at)
            < AUTO_IDLE_DELAY.as_millis() as u64
        {
            return;
        }
        let generation = self.input_generation.load(Ordering::Relaxed);
        if generation == 0 || generation == self.last_idle_generation.load(Ordering::Relaxed) {
            return;
        }
        let now = SessionRecord::now_ms();
        let trigger = AutoTrigger {
            version: AUTO_TRIGGER_VERSION,
            session_id: self.record.id.clone(),
            kind: AutoTriggerKind::Idle,
            nonce: now,
            created_at: now,
        };
        if trigger.write().is_ok() {
            self.last_idle_generation
                .store(generation, Ordering::Relaxed);
        }
    }

    fn inject(
        &self,
        text: &str,
        expected_draft: Option<&str>,
        auto_nonce: Option<u64>,
    ) -> Result<String> {
        if let Some(expected) = expected_draft {
            let current = self
                .tracker
                .lock()
                .map(|tracker| tracker.snapshot().draft)
                .unwrap_or_default();
            if current != expected {
                return Err(AgentWrapperError::Session(
                    "terminal draft changed; candidate was not injected".into(),
                ));
            }
        }
        let text = sanitize_injection(text, self.bracketed_paste())?;
        let mut writer = self
            .writer
            .lock()
            .map_err(|_| AgentWrapperError::Session("terminal writer is unavailable".into()))?;
        writer
            .write_all(b"\x15")
            .and_then(|_| writer.flush())
            .map_err(|error| AgentWrapperError::Session(error.to_string()))?;
        std::thread::sleep(Duration::from_millis(20));
        if self.bracketed_paste() {
            writer
                .write_all(b"\x1b[200~")
                .and_then(|_| writer.write_all(text.as_bytes()))
                .and_then(|_| writer.write_all(b"\x1b[201~"))
                .and_then(|_| writer.flush())
                .map_err(|error| AgentWrapperError::Session(error.to_string()))?;
        } else {
            writer
                .write_all(text.as_bytes())
                .and_then(|_| writer.flush())
                .map_err(|error| AgentWrapperError::Session(error.to_string()))?;
        }
        drop(writer);
        let now = SessionRecord::now_ms();
        if let Ok(mut tracker) = self.tracker.lock() {
            tracker.set_text(&text, now);
        }
        self.suppress_auto_enter.store(true, Ordering::Relaxed);
        self.last_idle_generation.store(
            self.input_generation.load(Ordering::Relaxed),
            Ordering::Relaxed,
        );
        self.clear_pending_after_inject(auto_nonce);
        Ok(if self.bracketed_paste() {
            "bracketed-paste".to_string()
        } else {
            "typed".to_string()
        })
    }
}

pub struct SessionHost {
    shared: Arc<SharedSession>,
    stop: Arc<AtomicBool>,
}

impl SessionHost {
    pub fn start(
        mut record: SessionRecord,
        writer: Arc<Mutex<Box<dyn Write + Send>>>,
    ) -> Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", record.port))
            .map_err(|error| AgentWrapperError::Session(error.to_string()))?;
        listener
            .set_nonblocking(true)
            .map_err(|error| AgentWrapperError::Session(error.to_string()))?;
        record.port = listener
            .local_addr()
            .map_err(|error| AgentWrapperError::Session(error.to_string()))?
            .port();
        record.write()?;

        let shared = Arc::new(SharedSession {
            record,
            tracker: Mutex::new(InputTracker::default()),
            bracketed_paste: AtomicBool::new(false),
            writer,
            auto_cache: Mutex::new(AutoSettingsCache::default()),
            input_generation: AtomicU64::new(0),
            last_idle_generation: AtomicU64::new(0),
            pending_enter: Mutex::new(None),
            suppress_auto_enter: AtomicBool::new(false),
        });
        let stop = Arc::new(AtomicBool::new(false));
        let thread_state = Arc::clone(&shared);
        let thread_stop = Arc::clone(&stop);
        std::thread::spawn(move || {
            while !thread_stop.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let _ = handle_connection(stream, &thread_state);
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(40));
                    }
                    Err(_) => break,
                }
            }
        });

        Ok(Self { shared, stop })
    }

    pub fn shared(&self) -> Arc<SharedSession> {
        Arc::clone(&self.shared)
    }
}

impl Drop for SessionHost {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.shared.record.remove();
    }
}

fn handle_connection(mut stream: TcpStream, shared: &SharedSession) -> std::io::Result<()> {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));

    let reader_stream = stream.try_clone()?;
    let reader = BufReader::new(reader_stream);
    let mut line = String::new();
    reader
        .take(MAX_SESSION_MESSAGE_BYTES)
        .read_line(&mut line)?;
    if line.trim().is_empty() {
        return Ok(());
    }

    let response = match serde_json::from_str::<SessionRequest>(line.trim()) {
        Ok(request) => {
            let token = match &request {
                SessionRequest::Status { token }
                | SessionRequest::Inject { token, .. }
                | SessionRequest::AcceptAuto { token, .. }
                | SessionRequest::ReleaseEnter { token, .. } => token,
            };
            if token != &shared.record.token {
                SessionResponse::error("invalid session token")
            } else {
                match request {
                    SessionRequest::Status { .. } => {
                        SessionResponse::status(shared.status(&shared.record))
                    }
                    SessionRequest::Inject {
                        text,
                        expected_draft,
                        auto_nonce,
                        ..
                    } => match shared.inject(&text, expected_draft.as_deref(), auto_nonce) {
                        Ok(method) => SessionResponse::method(method),
                        Err(error) => SessionResponse::error(error.to_string()),
                    },
                    SessionRequest::AcceptAuto { nonce, .. } => match shared.accept_auto(nonce) {
                        Ok(()) => SessionResponse::ok(),
                        Err(error) => SessionResponse::error(error.to_string()),
                    },
                    SessionRequest::ReleaseEnter { nonce, .. } => {
                        match shared.release_enter(nonce) {
                            Ok(()) => SessionResponse::ok(),
                            Err(error) => SessionResponse::error(error.to_string()),
                        }
                    }
                }
            }
        }
        Err(error) => SessionResponse::error(format!("invalid session request: {error}")),
    };

    let mut payload = serde_json::to_vec(&response)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    payload.push(b'\n');
    stream.write_all(&payload)?;
    stream.flush()
}

fn sanitize_injection(text: &str, bracketed_paste: bool) -> Result<String> {
    if text.trim().is_empty() {
        return Err(AgentWrapperError::Session("empty candidate".into()));
    }
    if text.chars().count() > MAX_INJECT_CHARS {
        return Err(AgentWrapperError::Session(
            "candidate is too large to inject".into(),
        ));
    }
    if text.contains('\0') || text.contains('\x1b') {
        return Err(AgentWrapperError::Session(
            "candidate contains terminal control characters".into(),
        ));
    }
    if text.contains('\r') {
        return Err(AgentWrapperError::Session(
            "candidate contains carriage returns".into(),
        ));
    }
    if text
        .chars()
        .any(|character| character.is_control() && character != '\n' && character != '\t')
    {
        return Err(AgentWrapperError::Session(
            "candidate contains unsupported control characters".into(),
        ));
    }
    if !bracketed_paste && text.contains('\n') {
        return Err(AgentWrapperError::Session(
            "agent does not support bracketed paste; candidate was copied instead".into(),
        ));
    }
    if !bracketed_paste && text.contains('\t') {
        return Err(AgentWrapperError::Session(
            "candidate contains tabs that cannot be typed safely".into(),
        ));
    }
    Ok(text.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_escape_sequences_and_control_characters() {
        assert!(sanitize_injection("normal prompt", false).is_ok());
        assert!(sanitize_injection("normal\nmultiline", true).is_ok());
        assert!(sanitize_injection("bad\x1b[2J", true).is_err());
        assert!(sanitize_injection("bad\0", true).is_err());
        assert!(sanitize_injection("bad\rtext", true).is_err());
    }

    #[test]
    fn multiline_requires_bracketed_paste() {
        assert!(sanitize_injection("line one\nline two", false).is_err());
        assert!(sanitize_injection("line one\nline two", true).is_ok());
    }

    #[test]
    fn tabs_are_only_safe_with_bracketed_paste() {
        assert!(sanitize_injection("a\tb", false).is_err());
        assert!(sanitize_injection("a\tb", true).is_ok());
    }
}
