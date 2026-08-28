//! SQLite persistence with versioned, transactional migrations.
use retrohub_core::{GameProfile, Platform};
use rusqlite::{Connection, params};
use std::path::{Path, PathBuf};

const MIGRATION_1: &str = include_str!("../../../data/migrations/0001_initial.sql");

pub struct Database {
    connection: Connection,
}

#[derive(Debug, thiserror::Error)]
pub enum DatabaseError {
    #[error("database error: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("database path has no parent: {0}")]
    InvalidPath(PathBuf),
    #[error("cannot create database directory {path}: {source}")]
    CreateDirectory {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DatabaseError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(|source| DatabaseError::CreateDirectory {
                path: parent.into(),
                source,
            })?;
        }
        let mut connection = Connection::open(path)?;
        connection.pragma_update(None, "foreign_keys", true)?;
        Self::migrate(&mut connection)?;
        Ok(Self { connection })
    }
    pub fn in_memory() -> Result<Self, DatabaseError> {
        let mut connection = Connection::open_in_memory()?;
        connection.pragma_update(None, "foreign_keys", true)?;
        Self::migrate(&mut connection)?;
        Ok(Self { connection })
    }
    fn migrate(connection: &mut Connection) -> Result<(), DatabaseError> {
        let exists: bool = connection.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='schema_migrations')", [], |r| r.get(0))?;
        if !exists {
            connection.execute_batch(MIGRATION_1)?;
        }
        Ok(())
    }
    pub fn add_game(&self, game: &GameProfile) -> Result<(), DatabaseError> {
        self.connection.execute(
            "INSERT INTO games(id,title,edition,release_year,platform) VALUES (?1,?2,?3,?4,?5)",
            params![
                game.id.to_string(),
                game.title,
                game.edition,
                game.release_year,
                platform_name(game.platform)
            ],
        )?;
        Ok(())
    }
    pub fn game_count(&self) -> Result<u64, DatabaseError> {
        Ok(self
            .connection
            .query_row("SELECT COUNT(*) FROM games", [], |r| r.get(0))?)
    }
    pub fn schema_version(&self) -> Result<u32, DatabaseError> {
        Ok(self
            .connection
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |r| {
                r.get(0)
            })?)
    }
}
fn platform_name(p: Platform) -> &'static str {
    match p {
        Platform::Windows => "windows",
        Platform::Dos => "dos",
        Platform::ScummVm => "scummvm",
        Platform::Native => "native",
        Platform::Unknown => "unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use retrohub_core::{CompatibilityStatus, InstallStatus};
    use uuid::Uuid;
    #[test]
    fn migrates_and_persists_game() {
        let db = Database::in_memory().expect("db");
        assert_eq!(db.schema_version().expect("version"), 1);
        db.add_game(&GameProfile {
            id: Uuid::new_v4(),
            title: "Synthetic Game".into(),
            edition: None,
            release_year: Some(1998),
            platform: Platform::Windows,
            install_status: InstallStatus::Discovered,
            compatibility_status: CompatibilityStatus::Unknown,
        })
        .expect("insert");
        assert_eq!(db.game_count().expect("count"), 1);
    }
    #[test]
    fn all_required_foundation_tables_exist() {
        let db = Database::in_memory().expect("db");
        let count:u32=db.connection.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('games','editions','installations','sources','media','files','signatures','runners','runner_versions','prefixes','compatibility_profiles','manifests','dependencies','fixes','saves','artwork','play_sessions','jobs','diagnostics','settings')",[],|r|r.get(0)).expect("query");
        assert_eq!(count, 21);
    }
}
