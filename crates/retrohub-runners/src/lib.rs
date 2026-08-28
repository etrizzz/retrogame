//! Runner abstraction. Implementations supervise external runtimes; they never use a shell.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RunnerDescriptor {
    pub id: String,
    pub kind: RunnerKind,
    pub version: String,
    pub executable: PathBuf,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RunnerKind {
    Wine,
    Umu,
    DosBox,
    DosBoxX,
    ScummVm,
    Native,
}
#[derive(Debug, thiserror::Error)]
pub enum RunnerError {
    #[error("runner executable is unavailable: {0}")]
    Unavailable(PathBuf),
}
pub trait Runner: Send + Sync {
    fn descriptor(&self) -> &RunnerDescriptor;
    fn detect(&self) -> Result<bool, RunnerError> {
        Ok(self.descriptor().executable.is_file())
    }
    fn prepare(&self, _game_root: &Path) -> Result<(), RunnerError>;
    fn launch(&self, _executable: &Path, _arguments: &[String]) -> Result<(), RunnerError>;
    fn stop(&self) -> Result<(), RunnerError>;
    fn diagnose(&self) -> Result<Vec<String>, RunnerError>;
}
