#![forbid(unsafe_code)]

pub mod bus;
pub mod engine;
pub mod model;
pub mod skills;
pub mod store;

use std::path::PathBuf;
use thiserror::Error;

pub const MAX_IDENT_LEN: usize = 256;

#[derive(Debug, Error)]
pub enum SleepError {
    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error("access denied: {0}")]
    AccessDenied(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

pub type SleepResult<T> = Result<T, SleepError>;

pub fn default_db_path() -> PathBuf {
    if let Ok(explicit) = std::env::var("SLEEPCRAFT_DB") {
        let trimmed = explicit.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let mut p = PathBuf::from(local);
        p.push("SleepCraft");
        p.push("sleepcraft.db");
        return p;
    }
    if let Ok(home) = std::env::var("HOME") {
        let mut p = PathBuf::from(home);
        p.push(".local");
        p.push("share");
        p.push("sleepcraft");
        p.push("sleepcraft.db");
        return p;
    }
    PathBuf::from("sleepcraft.db")
}
