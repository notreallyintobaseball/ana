use async_trait::async_trait;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum IsUsernameAlreadyTakenError {
    #[error("failed to check whether username is taken: {0}")]
    Internal(String),
}

#[async_trait]
pub trait IsUsernameAlreadyTaken: Send + Sync {
    async fn is_username_already_taken(&self) -> Result<bool, IsUsernameAlreadyTakenError>;
}
