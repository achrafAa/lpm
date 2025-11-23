use anyhow::Result;
use rusqlite::{Connection, params};
use std::path::PathBuf;
use crate::config::get_lpm_dir;

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new() -> Result<Self> {
        let db_dir = get_lpm_dir()?.join("db");
        std::fs::create_dir_all(&db_dir)?;
        let db_path = db_dir.join("state.db");
        let conn = Connection::open(&db_path)?;

        let db = Database { conn };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<()> {
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS packages (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                version TEXT NOT NULL,
                install_path TEXT NOT NULL,
                installed_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                recipe_source TEXT,
                recipe_commit TEXT,
                UNIQUE(name, version)
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS dependencies (
                package_id INTEGER,
                depends_on_name TEXT,
                depends_on_version TEXT,
                constraint_spec TEXT,
                FOREIGN KEY(package_id) REFERENCES packages(id)
            )",
            [],
        )?;

        Ok(())
    }

    pub fn add_package(
        &self,
        name: &str,
        version: &str,
        install_path: &PathBuf,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO packages (name, version, install_path) VALUES (?1, ?2, ?3)",
            params![name, version, install_path.to_string_lossy()],
        )?;
        Ok(())
    }

    pub fn list_packages(&self) -> Result<Vec<(String, String, String)>> {
        let mut stmt = self.conn.prepare(
            "SELECT name, version, install_path FROM packages ORDER BY name, version"
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;

        let mut packages = Vec::new();
        for row in rows {
            packages.push(row?);
        }
        Ok(packages)
    }

    pub fn remove_package(&self, name: &str, version: Option<&str>) -> Result<()> {
        if let Some(version) = version {
            self.conn.execute(
                "DELETE FROM packages WHERE name = ?1 AND version = ?2",
                params![name, version],
            )?;
        } else {
            self.conn.execute(
                "DELETE FROM packages WHERE name = ?1",
                params![name],
            )?;
        }
        Ok(())
    }
}

