//! Error types for Nexterm
//!
//! This module defines error types for all subsystems using thiserror.
//! Each subsystem has its own error type that can be converted to the main NexTermError.

use thiserror::Error;
use std::io;
use std::path::PathBuf;

/// Main error type for Nexterm
#[derive(Error, Debug)]
pub enum NexTermError {
    /// PTY-related errors
    #[error("PTY error: {0}")]
    Pty(#[from] PtyError),

    /// AI provider errors
    #[error("AI provider error: {0}")]
    AiProvider(#[from] AiProviderError),

    /// Configuration errors
    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),

    /// UI errors
    #[error("UI error: {0}")]
    Ui(#[from] UiError),

    /// File I/O errors
    #[error("File I/O error: {0}")]
    FileIo(#[from] FileIoError),

    /// Generic I/O error
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    /// Generic error
    #[error("{0}")]
    Other(String),
}

/// PTY subsystem errors
#[derive(Error, Debug)]
pub enum PtyError {
    /// Child process terminated unexpectedly
    #[error("Child process terminated unexpectedly with exit code {exit_code:?}")]
    ChildTerminated { exit_code: Option<i32> },

    /// Failed to send signal to child process
    #[error("Failed to send signal {signal} to child process: {source}")]
    SignalFailed {
        signal: String,
        #[source]
        source: io::Error,
    },

    /// Failed to resize PTY
    #[error("Failed to resize PTY to {rows}x{cols}: {source}")]
    ResizeFailed {
        rows: u16,
        cols: u16,
        #[source]
        source: io::Error,
    },

    /// Failed to create PTY
    #[error("Failed to create PTY: {0}")]
    CreationFailed(String),

    /// Failed to read from PTY
    #[error("Failed to read from PTY: {0}")]
    ReadFailed(#[source] io::Error),

    /// Failed to write to PTY
    #[error("Failed to write to PTY: {0}")]
    WriteFailed(#[source] io::Error),
}

/// AI provider subsystem errors
#[derive(Error, Debug)]
pub enum AiProviderError {
    /// Network request timeout
    #[error("AI request timed out after {timeout_secs} seconds")]
    Timeout { timeout_secs: u64 },

    /// API error from provider
    #[error("AI API error: {message} (status: {status_code:?})")]
    ApiError {
        message: String,
        status_code: Option<u16>,
    },

    /// Invalid response from provider
    #[error("Invalid response from AI provider: {0}")]
    InvalidResponse(String),

    /// Rate limit exceeded
    #[error("AI API rate limit exceeded, retry after {retry_after_secs} seconds")]
    RateLimitExceeded { retry_after_secs: u64 },

    /// Network error
    #[error("Network error: {0}")]
    Network(#[source] reqwest::Error),

    /// Feature disabled
    #[error("AI feature '{feature}' is disabled")]
    FeatureDisabled { feature: String },

    /// Sensitive directory
    #[error("AI features are disabled in sensitive directory: {path}")]
    SensitiveDirectory { path: PathBuf },
}

/// Configuration subsystem errors
#[derive(Error, Debug)]
pub enum ConfigError {
    /// Config file not found
    #[error("Config file not found at {path}")]
    FileNotFound { path: PathBuf },

    /// Invalid TOML syntax
    #[error("Invalid TOML syntax in config file at line {line}: {message}")]
    InvalidToml { line: usize, message: String },

    /// Schema validation failed
    #[error("Config validation failed for setting '{setting}': {reason}")]
    ValidationFailed { setting: String, reason: String },

    /// Failed to parse config
    #[error("Failed to parse config: {0}")]
    ParseFailed(#[source] toml::de::Error),

    /// Failed to serialize config
    #[error("Failed to serialize config: {0}")]
    SerializeFailed(#[source] toml::ser::Error),

    /// Failed to create config directory
    #[error("Failed to create config directory at {path}: {source}")]
    DirectoryCreationFailed {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    /// Keybinding conflict
    #[error("Keybinding conflict: {key} is bound to both '{action1}' and '{action2}'")]
    KeybindingConflict {
        key: String,
        action1: String,
        action2: String,
    },
}

/// UI subsystem errors
#[derive(Error, Debug)]
pub enum UiError {
    /// Rendering failed
    #[error("Failed to render UI component '{component}': {reason}")]
    RenderFailed { component: String, reason: String },

    /// Input handling error
    #[error("Failed to handle input: {0}")]
    InputHandlingFailed(String),

    /// Terminal initialization failed
    #[error("Failed to initialize terminal: {0}")]
    TerminalInitFailed(#[source] io::Error),

    /// Terminal cleanup failed
    #[error("Failed to cleanup terminal: {0}")]
    TerminalCleanupFailed(#[source] io::Error),

    /// Layout error
    #[error("Layout error: {0}")]
    LayoutError(String),
}

/// File I/O subsystem errors
#[derive(Error, Debug)]
pub enum FileIoError {
    /// Failed to persist history
    #[error("Failed to persist command history to {path}: {source}")]
    HistoryPersistFailed {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    /// Failed to load history
    #[error("Failed to load command history from {path}: {source}")]
    HistoryLoadFailed {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    /// Failed to write log
    #[error("Failed to write log to {path}: {source}")]
    LogWriteFailed {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    /// Failed to create file
    #[error("Failed to create file at {path}: {source}")]
    FileCreationFailed {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

impl From<anyhow::Error> for NexTermError {
    fn from(err: anyhow::Error) -> Self {
        NexTermError::Other(err.to_string())
    }
}
