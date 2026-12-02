use chrono::{DateTime, Utc};
use sqlx::FromRow;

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
}
