//! Passive, non-executing source inspection.
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DirectoryReport {
    pub root: PathBuf,
    pub file_count: u64,
    pub total_bytes: u64,
    pub executables: Vec<PathBuf>,
    pub installers: Vec<PathBuf>,
    pub extensions: BTreeMap<String, u64>,
    pub warnings: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum DetectionError {
    #[error("scan source does not exist: {0}")]
    Missing(PathBuf),
    #[error("scan source is not a directory: {0}")]
    NotDirectory(PathBuf),
    #[error("cannot inspect {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

pub fn scan_directory(root: impl AsRef<Path>) -> Result<DirectoryReport, DetectionError> {
    let root = root.as_ref();
    if !root.exists() {
        return Err(DetectionError::Missing(root.to_owned()));
    }
    if !root.is_dir() {
        return Err(DetectionError::NotDirectory(root.to_owned()));
    }
    let canonical = fs::canonicalize(root).map_err(|source| DetectionError::Io {
        path: root.into(),
        source,
    })?;
    let mut report = DirectoryReport {
        root: canonical,
        file_count: 0,
        total_bytes: 0,
        executables: vec![],
        installers: vec![],
        extensions: BTreeMap::new(),
        warnings: vec![],
    };
    for item in WalkDir::new(&report.root).follow_links(false) {
        let entry = match item {
            Ok(v) => v,
            Err(e) => {
                report.warnings.push(e.to_string());
                continue;
            }
        };
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let metadata = match entry.metadata() {
            Ok(v) => v,
            Err(e) => {
                report.warnings.push(e.to_string());
                continue;
            }
        };
        report.file_count += 1;
        report.total_bytes = report.total_bytes.saturating_add(metadata.len());
        let extension = path
            .extension()
            .and_then(|v| v.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if !extension.is_empty() {
            *report.extensions.entry(extension.clone()).or_default() += 1;
        }
        if matches!(extension.as_str(), "exe" | "com" | "bat" | "msi") {
            report.executables.push(path.to_owned());
        }
        let name = path
            .file_name()
            .and_then(|v| v.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if extension == "msi"
            || matches!(name.as_str(), "setup.exe" | "install.exe" | "installer.exe")
        {
            report.installers.push(path.to_owned());
        }
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_installers_without_executing_them() {
        let root = std::env::temp_dir().join(format!("retrohub-scan-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("data")).expect("fixture dir");
        fs::write(root.join("SETUP.EXE"), b"MZ synthetic").expect("fixture");
        fs::write(root.join("data/readme.txt"), b"hello").expect("fixture");
        let report = scan_directory(&root).expect("scan succeeds");
        assert_eq!(report.file_count, 2);
        assert_eq!(report.installers.len(), 1);
        assert_eq!(report.executables.len(), 1);
        fs::remove_dir_all(root).expect("cleanup");
    }
    #[test]
    fn rejects_files_as_directory_sources() {
        let file = std::env::temp_dir().join(format!("retrohub-file-{}", std::process::id()));
        fs::write(&file, b"fixture").expect("fixture");
        assert!(matches!(
            scan_directory(&file),
            Err(DetectionError::NotDirectory(_))
        ));
        fs::remove_file(file).expect("cleanup");
    }
}
