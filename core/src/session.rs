//! Local session registry used by the optional terminal wrapper (`aw`).
//!
//! The wrapper listens on a loopback TCP port and writes a private record to
//! `~/.agent-wrapper/sessions/<id>.json`. The desktop app reads those records,
//! asks the most recently active wrapper for its current draft, and can send a
//! chosen candidate back to be injected into the agent's input line.

use crate::config::Config;
use crate::error::{AgentWrapperError, Result};
use crate::util::atomic_write;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const SESSION_PROTOCOL_VERSION: u32 = 1;
pub const MAX_SESSION_MESSAGE_BYTES: u64 = 4 * 1024 * 1024;

const CONNECT_TIMEOUT: Duration = Duration::from_millis(250);
const IO_TIMEOUT: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SessionRecord {
    pub version: u32,
    pub id: String,
    pub token: String,
    pub port: u16,
    pub pid: u32,
    pub agent: String,
    pub command: String,
    pub cwd: String,
    pub started_at: u64,
    /// Optional agent-specific transcript path. Claude sessions started through
    /// the wrapper use `--session-id`, which makes this path exact.
    #[serde(default)]
    pub transcript_path: Option<String>,
}

impl SessionRecord {
    pub fn now_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_millis() as u64)
            .unwrap_or_default()
    }

    pub fn sessions_dir() -> Result<PathBuf> {
        let dir = Config::data_dir()?.join("sessions");
        std::fs::create_dir_all(&dir).map_err(|error| AgentWrapperError::io(&dir, error))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
        }
        Ok(dir)
    }

    pub fn path(&self) -> Result<PathBuf> {
        Ok(Self::sessions_dir()?.join(format!("{}.json", self.id)))
    }

    pub fn write(&self) -> Result<()> {
        let path = self.path()?;
        let contents = serde_json::to_vec_pretty(self)
            .map_err(|error| AgentWrapperError::Session(error.to_string()))?;
        atomic_write(&path, &contents)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
        }
        Ok(())
    }

    pub fn remove(&self) {
        if let Ok(path) = self.path() {
            let _ = std::fs::remove_file(path);
        }
    }

    pub fn load_all() -> Result<Vec<Self>> {
        let dir = Self::sessions_dir()?;
        let mut records = Vec::new();
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(records),
            Err(error) => return Err(AgentWrapperError::io(&dir, error)),
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|value| value.to_str()) != Some("json") {
                continue;
            }
            let Ok(contents) = std::fs::read_to_string(&path) else {
                continue;
            };
            let Ok(record) = serde_json::from_str::<Self>(&contents) else {
                continue;
            };
            if record.version == SESSION_PROTOCOL_VERSION
                && is_safe_id(&record.id)
                && record.port != 0
                && !record.token.is_empty()
            {
                records.push(record);
            }
        }
        Ok(records)
    }

    pub fn load(id: &str) -> Result<Self> {
        if !is_safe_id(id) {
            return Err(AgentWrapperError::Session("invalid session id".into()));
        }
        let path = Self::sessions_dir()?.join(format!("{id}.json"));
        let contents =
            std::fs::read_to_string(&path).map_err(|error| AgentWrapperError::io(&path, error))?;
        let record: Self = serde_json::from_str(&contents)
            .map_err(|error| AgentWrapperError::Session(error.to_string()))?;
        if record.version != SESSION_PROTOCOL_VERSION || record.id != id {
            return Err(AgentWrapperError::Session(
                "unsupported session record".into(),
            ));
        }
        Ok(record)
    }

    pub fn status(&self) -> Result<SessionStatus> {
        let response = self.request(SessionRequest::Status {
            token: self.token.clone(),
        })?;
        response
            .status
            .ok_or_else(|| AgentWrapperError::Session("session returned no status".into()))
    }

    pub fn inject(&self, text: &str) -> Result<String> {
        self.inject_guarded(text, None, None)
    }

    /// Inject a candidate, optionally refusing when the terminal draft no
    /// longer matches the draft the candidate was generated from.
    pub fn inject_guarded(
        &self,
        text: &str,
        expected_draft: Option<&str>,
        auto_nonce: Option<u64>,
    ) -> Result<String> {
        let response = self.request(SessionRequest::Inject {
            token: self.token.clone(),
            text: text.to_string(),
            expected_draft: expected_draft.map(str::to_string),
            auto_nonce,
        })?;
        response
            .method
            .ok_or_else(|| AgentWrapperError::Session("session returned no inject method".into()))
    }

    pub fn accept_auto(&self, nonce: u64) -> Result<()> {
        self.request(SessionRequest::AcceptAuto {
            token: self.token.clone(),
            nonce,
        })?;
        Ok(())
    }

    pub fn release_enter(&self, nonce: u64) -> Result<()> {
        self.request(SessionRequest::ReleaseEnter {
            token: self.token.clone(),
            nonce,
        })?;
        Ok(())
    }

    fn request(&self, request: SessionRequest) -> Result<SessionResponse> {
        let address = SocketAddr::from(([127, 0, 0, 1], self.port));
        let mut stream =
            TcpStream::connect_timeout(&address, CONNECT_TIMEOUT).map_err(|error| {
                AgentWrapperError::Session(format!("could not reach session {}: {error}", self.id))
            })?;
        stream
            .set_read_timeout(Some(IO_TIMEOUT))
            .map_err(|error| AgentWrapperError::Session(error.to_string()))?;
        stream
            .set_write_timeout(Some(IO_TIMEOUT))
            .map_err(|error| AgentWrapperError::Session(error.to_string()))?;

        let mut payload = serde_json::to_vec(&request)
            .map_err(|error| AgentWrapperError::Session(error.to_string()))?;
        payload.push(b'\n');
        stream
            .write_all(&payload)
            .map_err(|error| AgentWrapperError::Session(error.to_string()))?;

        let reader = BufReader::new(stream);
        let mut line = String::new();
        reader
            .take(MAX_SESSION_MESSAGE_BYTES)
            .read_line(&mut line)
            .map_err(|error| AgentWrapperError::Session(error.to_string()))?;
        if line.trim().is_empty() {
            return Err(AgentWrapperError::Session(
                "session closed without a response".into(),
            ));
        }
        let response: SessionResponse = serde_json::from_str(line.trim())
            .map_err(|error| AgentWrapperError::Session(error.to_string()))?;
        if !response.ok {
            return Err(AgentWrapperError::Session(
                response
                    .error
                    .unwrap_or_else(|| "session request failed".into()),
            ));
        }
        Ok(response)
    }
}

pub const AUTO_TRIGGER_VERSION: u32 = 1;
pub const AUTO_TRIGGER_MAX_AGE_MS: u64 = 30_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AutoTriggerKind {
    /// The wrapper withheld Enter and waits for the app to show candidates.
    Enter,
    /// The wrapper noticed a typing pause and asks the app to pre-generate.
    Idle,
}

/// Local request written by `aw` when an automatic enhancement should start.
/// The app polls this directory, so it never needs a public port.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoTrigger {
    pub version: u32,
    pub session_id: String,
    pub kind: AutoTriggerKind,
    pub nonce: u64,
    pub created_at: u64,
}

impl AutoTrigger {
    pub fn dir() -> Result<PathBuf> {
        let dir = Config::data_dir()?.join("auto");
        std::fs::create_dir_all(&dir).map_err(|error| AgentWrapperError::io(&dir, error))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
        }
        Ok(dir)
    }

    pub fn write(&self) -> Result<PathBuf> {
        let dir = Self::dir()?;
        let path = dir.join(format!("{}-{}.json", self.session_id, self.nonce));
        let contents = serde_json::to_vec(self)
            .map_err(|error| AgentWrapperError::Session(error.to_string()))?;
        atomic_write(&path, &contents)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
        }
        Ok(path)
    }

    /// Read and remove pending requests, dropping stale or malformed files.
    pub fn take_pending() -> Result<Vec<Self>> {
        let dir = Self::dir()?;
        let now = SessionRecord::now_ms();
        let mut triggers = Vec::new();
        let entries = match std::fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(triggers),
            Err(error) => return Err(AgentWrapperError::io(&dir, error)),
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|value| value.to_str()) != Some("json") {
                continue;
            }
            let contents = std::fs::read_to_string(&path).ok();
            let _ = std::fs::remove_file(&path);
            let Some(contents) = contents else {
                continue;
            };
            let Ok(trigger) = serde_json::from_str::<Self>(&contents) else {
                continue;
            };
            if trigger.version != AUTO_TRIGGER_VERSION
                || now.saturating_sub(trigger.created_at) > AUTO_TRIGGER_MAX_AGE_MS
            {
                continue;
            }
            triggers.push(trigger);
        }
        triggers.sort_by_key(|trigger| trigger.created_at);
        Ok(triggers)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum SessionRequest {
    Status {
        token: String,
    },
    Inject {
        token: String,
        text: String,
        #[serde(default)]
        expected_draft: Option<String>,
        #[serde(default)]
        auto_nonce: Option<u64>,
    },
    AcceptAuto {
        token: String,
        nonce: u64,
    },
    ReleaseEnter {
        token: String,
        nonce: u64,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionStatus {
    pub id: String,
    pub agent: String,
    pub command: String,
    pub cwd: String,
    pub pid: u32,
    pub draft: String,
    pub draft_available: bool,
    pub bracketed_paste: bool,
    pub last_input_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionResponse {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<SessionStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
}

impl SessionResponse {
    pub fn ok() -> Self {
        Self {
            ok: true,
            error: None,
            status: None,
            method: None,
        }
    }

    pub fn status(status: SessionStatus) -> Self {
        Self {
            ok: true,
            status: Some(status),
            ..Self::ok()
        }
    }

    pub fn method(method: impl Into<String>) -> Self {
        Self {
            ok: true,
            method: Some(method.into()),
            ..Self::ok()
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            ok: false,
            error: Some(message.into()),
            ..Self::ok()
        }
    }
}

fn is_safe_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_protocol_roundtrips() {
        let status = SessionStatus {
            id: "abc".into(),
            agent: "claude".into(),
            command: "claude".into(),
            cwd: "/tmp/project".into(),
            pid: 42,
            draft: "hello".into(),
            draft_available: true,
            bracketed_paste: true,
            last_input_at: 123,
        };
        let json = serde_json::to_string(&SessionResponse::status(status)).unwrap();
        let response: SessionResponse = serde_json::from_str(&json).unwrap();
        assert!(response.ok);
        assert_eq!(response.status.unwrap().draft, "hello");
    }

    #[test]
    fn auto_requests_roundtrip() {
        let trigger = AutoTrigger {
            version: AUTO_TRIGGER_VERSION,
            session_id: "abc".into(),
            kind: AutoTriggerKind::Enter,
            nonce: 42,
            created_at: 123,
        };
        let encoded = serde_json::to_string(&trigger).unwrap();
        let decoded: AutoTrigger = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded.kind, AutoTriggerKind::Enter);
        assert_eq!(decoded.nonce, 42);

        let accept = serde_json::to_value(SessionRequest::AcceptAuto {
            token: "t".into(),
            nonce: 7,
        })
        .unwrap();
        assert_eq!(accept["cmd"], "accept_auto");
        assert_eq!(accept["nonce"], 7);

        let release = serde_json::to_value(SessionRequest::ReleaseEnter {
            token: "t".into(),
            nonce: 8,
        })
        .unwrap();
        assert_eq!(release["cmd"], "release_enter");

        let inject = serde_json::to_value(SessionRequest::Inject {
            token: "t".into(),
            text: "candidate".into(),
            expected_draft: Some("draft".into()),
            auto_nonce: Some(9),
        })
        .unwrap();
        assert_eq!(inject["expected_draft"], "draft");
        assert_eq!(inject["auto_nonce"], 9);
    }

    #[test]
    fn unsafe_session_ids_are_rejected() {
        assert!(!is_safe_id("../config"));
        assert!(!is_safe_id(""));
        assert!(is_safe_id("0b5ab8dd-5a38-4a08-90e8-6a0f94f1c000"));
    }
}
