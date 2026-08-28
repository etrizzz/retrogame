//! Stable domain types shared by every RetroHub frontend and service.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GameProfile {
    pub id: Uuid,
    pub title: String,
    pub edition: Option<String>,
    pub release_year: Option<u16>,
    pub platform: Platform,
    pub install_status: InstallStatus,
    pub compatibility_status: CompatibilityStatus,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Platform {
    Windows,
    Dos,
    ScummVm,
    Native,
    Unknown,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InstallStatus {
    Discovered,
    Planned,
    Installing,
    Installed,
    Failed,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CompatibilityStatus {
    Platinum,
    Gold,
    Silver,
    Bronze,
    Broken,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScanRequest {
    pub root: PathBuf,
}

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("invalid path: {0}")]
    InvalidPath(PathBuf),
    #[error("operation is not available yet: {0}")]
    NotAvailable(&'static str),
}
