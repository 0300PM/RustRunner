use std::path::PathBuf;
use std::sync::Mutex;

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

use crate::benchmark::BenchmarkResult;
use crate::core::error::{AppError, AppResult};
use crate::core::executor::RunSummary;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunRecord {
    pub id: String,
    pub created_at: String,
    pub language: String,
    pub file_name: String,
    pub compile_time_ms: f64,
    pub execution_time_ms: f64,
    pub memory_mb: f64,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HistoryFilter {
    pub language: Option<String>,
    pub file_name: Option<String>,
    pub limit: Option<u32>,
}

pub struct Database {
    connection: Mutex<Connection>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkRecord {
    pub id: String,
    pub created_at: String,
    pub language: String,
    pub file_name: String,
    pub result: BenchmarkResult,
}

impl Database {
    pub fn open(path: &PathBuf) -> AppResult<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(AppError::Io)?;
        }
        let connection = Connection::open(path).map_err(|e| AppError::Database(e.to_string()))?;
        let db = Self {
            connection: Mutex::new(connection),
        };
        db.migrate()?;
        Ok(db)
    }

    pub fn open_in_memory() -> AppResult<Self> {
        let connection =
            Connection::open_in_memory().map_err(|e| AppError::Database(e.to_string()))?;
        let db = Self {
            connection: Mutex::new(connection),
        };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> AppResult<()> {
        let conn = self
            .connection
            .lock()
            .map_err(|_| AppError::Database("brak dostępu do bazy".into()))?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS runs (
                id TEXT PRIMARY KEY,
                created_at TEXT NOT NULL,
                language TEXT NOT NULL,
                file_name TEXT NOT NULL,
                compile_time_ms REAL NOT NULL,
                execution_time_ms REAL NOT NULL,
                memory_mb REAL NOT NULL,
                exit_code INTEGER,
                stdout TEXT NOT NULL,
                stderr TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS benchmark_sets (
                id TEXT PRIMARY KEY,
                created_at TEXT NOT NULL,
                language TEXT NOT NULL,
                file_name TEXT NOT NULL,
                payload TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                applied_at TEXT NOT NULL
            );",
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        conn.execute(
            "INSERT OR IGNORE INTO schema_migrations (version, applied_at) VALUES (1, ?1)",
            params![chrono::Utc::now().to_rfc3339()],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn schema_version(&self) -> AppResult<i64> {
        let conn = self
            .connection
            .lock()
            .map_err(|_| AppError::Database("brak dostępu do bazy".into()))?;
        let version: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
                [],
                |row| row.get(0),
            )
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(version)
    }

    pub fn insert_run(&self, run: &RunSummary) -> AppResult<()> {
        let conn = self
            .connection
            .lock()
            .map_err(|_| AppError::Database("brak dostępu do bazy".into()))?;
        conn.execute(
            "INSERT OR REPLACE INTO runs (id, created_at, language, file_name, compile_time_ms, execution_time_ms, memory_mb, exit_code, stdout, stderr)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                run.id,
                run.created_at,
                run.language,
                run.file_name,
                run.compile_time_ms,
                run.execution_time_ms,
                run.memory_mb,
                run.exit_code,
                run.stdout,
                run.stderr
            ],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn list_runs(&self, filter: &HistoryFilter) -> AppResult<Vec<RunRecord>> {
        let conn = self
            .connection
            .lock()
            .map_err(|_| AppError::Database("brak dostępu do bazy".into()))?;
        let limit = filter.limit.unwrap_or(200) as i64;
        let mut stmt = conn
            .prepare(
                "SELECT id, created_at, language, file_name, compile_time_ms, execution_time_ms, memory_mb, exit_code, stdout, stderr
                 FROM runs
                 WHERE (?1 IS NULL OR language = ?1)
                   AND (?2 IS NULL OR file_name LIKE '%' || ?2 || '%')
                 ORDER BY created_at DESC
                 LIMIT ?3",
            )
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(
                params![filter.language, filter.file_name, limit],
                |row| {
                    Ok(RunRecord {
                        id: row.get(0)?,
                        created_at: row.get(1)?,
                        language: row.get(2)?,
                        file_name: row.get(3)?,
                        compile_time_ms: row.get(4)?,
                        execution_time_ms: row.get(5)?,
                        memory_mb: row.get(6)?,
                        exit_code: row.get(7)?,
                        stdout: row.get(8)?,
                        stderr: row.get(9)?,
                    })
                },
            )
            .map_err(|e| AppError::Database(e.to_string()))?;
        let mut records = Vec::new();
        for row in rows {
            records.push(row.map_err(|e| AppError::Database(e.to_string()))?);
        }
        Ok(records)
    }

    pub fn delete_run(&self, id: &str) -> AppResult<bool> {
        let conn = self
            .connection
            .lock()
            .map_err(|_| AppError::Database("brak dostępu do bazy".into()))?;
        let affected = conn
            .execute("DELETE FROM runs WHERE id = ?1", params![id])
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(affected > 0)
    }

    pub fn save_benchmark_set(&self, result: &BenchmarkResult) -> AppResult<String> {
        let conn = self
            .connection
            .lock()
            .map_err(|_| AppError::Database("brak dostępu do bazy".into()))?;
        let id = uuid::Uuid::new_v4().to_string();
        let payload = serde_json::to_string(result)?;
        conn.execute(
            "INSERT INTO benchmark_sets (id, created_at, language, file_name, payload)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                id,
                chrono::Utc::now().to_rfc3339(),
                result.language,
                result.file_name,
                payload
            ],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(id)
    }

    pub fn list_benchmark_sets(&self, limit: Option<u32>) -> AppResult<Vec<BenchmarkRecord>> {
        let conn = self
            .connection
            .lock()
            .map_err(|_| AppError::Database("brak dostępu do bazy".into()))?;
        let limit = limit.unwrap_or(100) as i64;
        let mut stmt = conn
            .prepare(
                "SELECT id, created_at, language, file_name, payload
                 FROM benchmark_sets ORDER BY created_at DESC LIMIT ?1",
            )
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![limit], |row| {
                let payload: String = row.get(4)?;
                let result: BenchmarkResult = serde_json::from_str(&payload).map_err(|e| {
                    rusqlite::Error::FromSqlConversionFailure(
                        4,
                        rusqlite::types::Type::Text,
                        Box::new(e),
                    )
                })?;
                Ok(BenchmarkRecord {
                    id: row.get(0)?,
                    created_at: row.get(1)?,
                    language: row.get(2)?,
                    file_name: row.get(3)?,
                    result,
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        let mut records = Vec::new();
        for row in rows {
            records.push(row.map_err(|e| AppError::Database(e.to_string()))?);
        }
        Ok(records)
    }

    pub fn delete_benchmark_set(&self, id: &str) -> AppResult<bool> {
        let conn = self
            .connection
            .lock()
            .map_err(|_| AppError::Database("brak dostępu do bazy".into()))?;
        let affected = conn
            .execute("DELETE FROM benchmark_sets WHERE id = ?1", params![id])
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(affected > 0)
    }

    pub fn clear_history(&self) -> AppResult<()> {
        let conn = self
            .connection
            .lock()
            .map_err(|_| AppError::Database("brak dostępu do bazy".into()))?;
        conn.execute("DELETE FROM runs", [])
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }
}

pub fn database_path() -> PathBuf {
    directories::ProjectDirs::from("com", "rustrunner", "RustRunner")
        .map(|d| d.data_dir().join("history.db"))
        .unwrap_or_else(|| PathBuf::from("rustrunner-history.db"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_run(id: &str) -> RunSummary {
        RunSummary {
            id: id.to_string(),
            created_at: "2026-01-01T00:00:00Z".to_string(),
            language: "python".to_string(),
            file_name: "main.py".to_string(),
            compile_time_ms: 0.0,
            execution_time_ms: 12.0,
            memory_mb: 20.0,
            exit_code: Some(0),
            stdout: "ok".to_string(),
            stderr: String::new(),
        }
    }

    #[test]
    fn inserts_and_lists_runs() {
        let db = Database::open_in_memory().expect("db");
        db.insert_run(&sample_run("a")).expect("insert");
        let runs = db.list_runs(&HistoryFilter::default()).expect("list");
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].id, "a");
    }

    #[test]
    fn filters_by_language() {
        let db = Database::open_in_memory().expect("db");
        db.insert_run(&sample_run("a")).expect("insert");
        let filter = HistoryFilter {
            language: Some("rust".to_string()),
            ..Default::default()
        };
        assert!(db.list_runs(&filter).expect("list").is_empty());
    }

    #[test]
    fn records_schema_version() {
        let db = Database::open_in_memory().expect("db");
        assert_eq!(db.schema_version().expect("version"), 1);
    }

    #[test]
    fn saves_and_lists_benchmark_sets() {
        let db = Database::open_in_memory().expect("db");
        let result = BenchmarkResult {
            language: "python".into(),
            file_name: "main.py".into(),
            stats: crate::benchmark::compute_stats(&[1.0, 2.0], 0),
            samples_ms: vec![1.0, 2.0],
            error: None,
        };
        let id = db.save_benchmark_set(&result).expect("save");
        let sets = db.list_benchmark_sets(None).expect("list");
        assert_eq!(sets.len(), 1);
        assert_eq!(sets[0].id, id);
        assert_eq!(sets[0].result.stats.runs, 2);
        assert!(db.delete_benchmark_set(&id).expect("delete"));
        assert!(db.list_benchmark_sets(None).expect("list").is_empty());
    }

    #[test]
    fn deletes_run() {
        let db = Database::open_in_memory().expect("db");
        db.insert_run(&sample_run("a")).expect("insert");
        assert!(db.delete_run("a").expect("delete"));
        assert!(db.list_runs(&HistoryFilter::default()).expect("list").is_empty());
    }
}
