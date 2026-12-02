use chrono::{DateTime, Utc};
use sqlx::{FromRow, SqlitePool};

/// Row of the `ana_user` SQLite table.
#[derive(Debug, Clone, FromRow)]
pub struct User {
    pub username: String,
    pub password: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl User {
    pub const TABLE_NAME: &'static str = "ana_user";

    pub async fn create_table(pool: &SqlitePool) -> Result<(), sqlx::Error> {
        sqlx::query(&format!(
            "CREATE TABLE IF NOT EXISTS {} (
                username TEXT NOT NULL PRIMARY KEY,
                password TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )",
            Self::TABLE_NAME
        ))
        .execute(pool)
        .await?;
        Ok(())
    }
}
