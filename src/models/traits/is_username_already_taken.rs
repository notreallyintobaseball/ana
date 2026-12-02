use async_trait::async_trait;
use sqlx::SqlitePool;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum IsUsernameAlreadyTakenError {
    #[error("failed to check whether username is taken: {0}")]
    Internal(String),
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

#[async_trait]
pub trait IsUsernameAlreadyTaken: Send + Sync {
    async fn is_username_already_taken(
        &self,
        pool: &SqlitePool,
    ) -> Result<bool, IsUsernameAlreadyTakenError>;
}
