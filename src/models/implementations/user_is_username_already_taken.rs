use async_trait::async_trait;
use sqlx::SqlitePool;

use crate::models::tables::user::User;
use crate::models::traits::is_username_already_taken::{
    IsUsernameAlreadyTaken, IsUsernameAlreadyTakenError,
};

#[async_trait]
impl IsUsernameAlreadyTaken for User {
    async fn is_username_already_taken(
        &self,
        pool: &SqlitePool,
    ) -> Result<bool, IsUsernameAlreadyTakenError> {
        let taken: bool = sqlx::query_scalar(&format!(
            "SELECT EXISTS(SELECT 1 FROM {} WHERE username = ?)",
            User::TABLE_NAME
        ))
        .bind(&self.username)
        .fetch_one(pool)
        .await?;
        Ok(taken)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use sqlx::sqlite::SqlitePoolOptions;

    fn user(username: &str) -> User {
        let now = Utc::now();
        User {
            username: username.to_owned(),
            password: "secret".to_owned(),
            created_at: now,
            updated_at: now,
        }
    }

    #[tokio::test]
    async fn detects_existing_and_missing_username() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        User::create_table(&pool).await.unwrap();
        sqlx::query("INSERT INTO ana_user (username, password, created_at, updated_at) VALUES ('alice', 'x', '', '')")
            .execute(&pool)
            .await
            .unwrap();

        assert!(
            user("alice")
                .is_username_already_taken(&pool)
                .await
                .unwrap()
        );
        assert!(!user("bob").is_username_already_taken(&pool).await.unwrap());
    }
}
