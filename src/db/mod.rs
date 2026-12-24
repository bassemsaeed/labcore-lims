pub mod migrations;
pub mod repo;

use rusqlite::Connection;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Domain error: {0}")]
    Domain(String),
}

pub type DbResult<T> = Result<T, DbError>;

pub struct Database {
    pub conn: Connection,
    pub path: Option<PathBuf>,
}

impl Database {
    /// Opens a portable SQLite database file, runs migrations, and seeds initial data if empty.
    pub fn open<P: AsRef<Path>>(path: P) -> DbResult<Self> {
        let path_buf = path.as_ref().to_path_buf();
        if let Some(parent) = path_buf.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(&path_buf)?;
        Self::configure(&conn)?;
        let mut db = Self {
            conn,
            path: Some(path_buf),
        };
        migrations::run_migrations(&mut db.conn)?;
        Ok(db)
    }

    /// Opens an in-memory SQLite database (for automated tests).
    pub fn open_in_memory() -> DbResult<Self> {
        let conn = Connection::open_in_memory()?;
        Self::configure(&conn)?;
        let mut db = Self { conn, path: None };
        migrations::run_migrations(&mut db.conn)?;
        Ok(db)
    }

    fn configure(conn: &Connection) -> DbResult<()> {
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA busy_timeout = 5000;",
        )?;
        Ok(())
    }

    /// Creates a live, consistent backup of the SQLite database using SQLite's Online Backup API.
    pub fn backup_to<P: AsRef<Path>>(&self, dest: P) -> DbResult<()> {
        let mut dst = Connection::open(dest)?;
        let backup = rusqlite::backup::Backup::new(&self.conn, &mut dst)?;
        backup.run_to_completion(100, std::time::Duration::from_millis(5), None)?;
        Ok(())
    }

    /// Determines portable default database path next to the executable (or current working directory).
    pub fn default_db_path() -> PathBuf {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let candidate = dir.join("data");
                if std::fs::create_dir_all(&candidate).is_ok() {
                    return candidate.join("labcore.db");
                }
            }
        }
        PathBuf::from("data").join("labcore.db")
    }
}
