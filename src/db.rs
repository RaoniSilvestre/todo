use std::fmt::{Display, Formatter};

use rusqlite::Connection;

#[derive(Debug)]
pub struct Todo {
    id: u32,
    name: String,
    description: String,
    done: u32,
    created_at: String,
}

impl Default for Todo {
    fn default() -> Self {
        Self {
            id: u32::min_value(),
            name: "NAME".to_string(),
            description: "description".to_uppercase(),
            done: u32::min_value(),
            created_at: "created_at".to_uppercase(),
        }
    }
}

impl Display for Todo {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let status = if self.done == 1 { "[x]" } else { "[ ]" };

        write!(
            f,
            " {:<5}| {:<3} | {:<30} | {:<80} | {:<15}",
            status, self.id, self.name, self.description, self.created_at
        )
    }
}

#[derive(Debug)]
pub enum AppError {
    Database(rusqlite::Error),
}

impl Display for AppError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::Database(err) => write!(f, "Erro no banco de dados: {}", err),
        }
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(err: rusqlite::Error) -> Self {
        AppError::Database(err)
    }
}

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new() -> Result<Self, AppError> {
        let conn = Connection::open("todos.db")?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS tasks (
                id          INTEGER PRIMARY KEY,
                name        TEXT NOT NULL,
                description TEXT NOT NULL,
                done        BOOLEAN NOT NULL DEFAULT FALSE,
                created_at  TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
            )",
            [],
        )?;
        Ok(Self { conn })
    }

    pub fn add(&self, name: &str, description: &str) -> Result<(), AppError> {
        self.conn.execute(
            "INSERT INTO tasks (name, description, done) VALUES (?1, ?2, ?3)",
            &[name, description, "0"],
        )?;
        Ok(())
    }

    pub fn list(&self) -> Result<Vec<Todo>, AppError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, description, done, created_at FROM tasks")?;

        let todo_iter = stmt.query_map([], |row| {
            Ok(Todo {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                done: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;

        Ok(todo_iter
            .map(|res| match res {
                Ok(t) => Ok(t),
                Err(e) => Err(AppError::Database(e)),
            })
            .filter_map(|e| match e {
                Ok(t) => Some(t),
                Err(e) => {
                    eprintln!("{}", e);
                    None
                }
            })
            .collect())
    }

    pub fn done(&self, id: u32) -> Result<usize, AppError> {
        let rows_affected = self
            .conn
            .execute("UPDATE tasks SET done = TRUE WHERE id = ?", [id])?;
        Ok(rows_affected)
    }

    pub fn delete(&self, id: u32) -> Result<usize, AppError> {
        let rows_affected = self.conn.execute("DELETE FROM tasks WHERE id = ?", [id])?;

        Ok(rows_affected)
    }
}
