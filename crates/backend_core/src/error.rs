use std::path::PathBuf;
use thiserror::Error;

/// Result alias for `backend_core` operations.
pub type Result<T> = std::result::Result<T, TrackerError>;

/// Strongly-typed error enum for all Nebulous `.tracker/` persistence, model, workflow, and sync operations.
#[derive(Debug, Error)]
pub enum TrackerError {
    #[error("I/O error at '{}': {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("I/O error: {0}")]
    RawIo(#[from] std::io::Error),

    #[error("TOML deserialization error{}: {source}", path.as_ref().map(|p| format!(" in '{}'", p.display())).unwrap_or_default())]
    TomlDeserialize {
        path: Option<PathBuf>,
        // Boxed so TrackerError stays under clippy's 128-byte large-error limit on Windows (where PathBuf is larger).
        #[source]
        source: Box<toml::de::Error>,
    },

    #[error("TOML serialization error: {0}")]
    TomlSerialize(#[from] toml::ser::Error),

    #[error("Invalid value '{value}' for {enum_name} (expected one of: {expected})")]
    InvalidEnumValue {
        enum_name: &'static str,
        value: String,
        expected: &'static str,
    },

    #[error("Invalid date/timestamp '{value}': {reason}")]
    InvalidDateTime { value: String, reason: String },

    #[error("{kind} '{id}' not found")]
    NotFound { kind: &'static str, id: String },

    #[error("{kind} '{id}' already exists")]
    AlreadyExists { kind: &'static str, id: String },

    #[error("Invalid status transition for '{item_id}' from '{from}' to '{to}': {reason}")]
    InvalidTransition {
        item_id: String,
        from: String,
        to: String,
        reason: String,
    },

    #[error("Timer is already running for item '{item_id}'")]
    TimerAlreadyRunning { item_id: String },

    #[error("No active timer is currently running")]
    NoActiveTimer,

    #[error(
        "Could not locate '.tracker' directory starting from '{}'. \
         Run 'neb init' to create one, or pass --root <PATH>.",
        .0.display()
    )]
    TrackerRootNotFound(PathBuf),

    #[error(
        "No '.tracker' workspace found starting from '{}' and no active project is registered \
         in projects.toml. Run 'neb init' here, 'neb project add <PATH>', \
         or 'neb --root <PATH>'.",
        .0.display()
    )]
    NoWorkspaceForTui(PathBuf),

    #[error("Git synchronization error: {0}")]
    GitError(String),

    #[error("Keyring credential error: {0}")]
    KeyringError(String),

    #[error("Filesystem watcher error: {0}")]
    WatcherError(String),

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error(
        "timed out after {waited_ms} ms waiting for tracker lock {}",
        path.display()
    )]
    LockTimeout { path: PathBuf, waited_ms: u64 },

    #[error(
        "{} has schema_version {found}; this Nebulous build supports up to {supported}. Upgrade Nebulous.",
        path.display()
    )]
    UnsupportedSchema {
        path: PathBuf,
        found: u32,
        supported: u32,
    },
}

impl From<toml::de::Error> for TrackerError {
    fn from(source: toml::de::Error) -> Self {
        Self::TomlDeserialize {
            path: None,
            source: Box::new(source),
        }
    }
}

impl From<git2::Error> for TrackerError {
    fn from(source: git2::Error) -> Self {
        Self::GitError(source.to_string())
    }
}

impl From<keyring::Error> for TrackerError {
    fn from(source: keyring::Error) -> Self {
        Self::KeyringError(source.to_string())
    }
}

impl From<notify::Error> for TrackerError {
    fn from(source: notify::Error) -> Self {
        Self::WatcherError(source.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toml_deserialize_error_keeps_message() {
        let err: TrackerError = toml::from_str::<toml::Value>("a = [").unwrap_err().into();
        assert!(matches!(
            err,
            TrackerError::TomlDeserialize { path: None, .. }
        ));
        assert!(err.to_string().starts_with("TOML deserialization error: "));
    }

    #[test]
    fn unsupported_schema_display_mentions_nebulous_not_cli_binary() {
        let err = TrackerError::UnsupportedSchema {
            path: PathBuf::from(".tracker/project.toml"),
            found: 9,
            supported: 1,
        };
        let msg = err.to_string();
        assert!(msg.contains(".tracker/project.toml"), "msg: {msg}");
        assert!(msg.contains("schema_version 9"), "msg: {msg}");
        assert!(msg.contains("up to 1"), "msg: {msg}");
        assert!(msg.contains("Nebulous"), "msg: {msg}");
        assert!(msg.contains("Upgrade Nebulous."), "msg: {msg}");
        assert!(!msg.contains("this neb"), "msg: {msg}");
        assert!(!msg.contains("neb"), "msg: {msg}");
    }

    #[test]
    fn pathbuf_error_variants_preserve_display_format() {
        let path = PathBuf::from("example/tracker.toml");

        let io_err = TrackerError::Io {
            path: path.clone(),
            source: std::io::Error::new(std::io::ErrorKind::NotFound, "file not found"),
        };
        assert_eq!(
            io_err.to_string(),
            "I/O error at 'example/tracker.toml': file not found"
        );

        let root_not_found = TrackerError::TrackerRootNotFound(path.clone());
        assert_eq!(
            root_not_found.to_string(),
            "Could not locate '.tracker' directory starting from 'example/tracker.toml'. \
             Run 'neb init' to create one, or pass --root <PATH>."
        );

        let no_workspace = TrackerError::NoWorkspaceForTui(path.clone());
        assert_eq!(
            no_workspace.to_string(),
            "No '.tracker' workspace found starting from 'example/tracker.toml' and no active project is registered \
             in projects.toml. Run 'neb init' here, 'neb project add <PATH>', \
             or 'neb --root <PATH>'."
        );

        let lock_timeout = TrackerError::LockTimeout {
            path: path.clone(),
            waited_ms: 5000,
        };
        assert_eq!(
            lock_timeout.to_string(),
            "timed out after 5000 ms waiting for tracker lock example/tracker.toml"
        );

        let unsupported_schema = TrackerError::UnsupportedSchema {
            path,
            found: 3,
            supported: 1,
        };
        assert_eq!(
            unsupported_schema.to_string(),
            "example/tracker.toml has schema_version 3; this Nebulous build supports up to 1. Upgrade Nebulous."
        );
    }
}
