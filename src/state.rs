use std::sync::Arc;

use sqlx::SqlitePool;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    /// Salt used to hash passwords, read from `ANA_PASSWORD_SALT`.
    pub password_salt: Arc<str>,
}
