use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use chrono::Utc;
use serde::Deserialize;

use crate::models::tables::user::User;
use crate::models::traits::is_username_already_taken::IsUsernameAlreadyTaken;
use crate::password::hash_password;
use crate::state::AppState;

#[derive(Deserialize)]
pub struct SignupRequest {
    username: String,
    password: String,
}

impl From<SignupRequest> for User {
    fn from(req: SignupRequest) -> Self {
        let now = Utc::now();
        User {
            username: req.username,
            password: req.password,
            created_at: now,
            updated_at: now,
        }
    }
}

/// `T` is the type that answers "is this username taken?" for the mapped
/// `User`. Production uses `User` itself; tests plug in a fake.
///
/// When the username is free, the password is hashed with the salt from
/// `AppState`. The user is not stored yet.
pub async fn signup<T>(State(state): State<AppState>, Json(req): Json<SignupRequest>) -> StatusCode
where
    T: IsUsernameAlreadyTaken + From<User>,
{
    let user = User::from(req);

    let checker = T::from(user.clone());
    match checker.is_username_already_taken(&state.pool).await {
        Ok(false) => {}
        Ok(true) => return StatusCode::CONFLICT,
        Err(e) => {
            eprintln!("signup: {e}");
            return StatusCode::INTERNAL_SERVER_ERROR;
        }
    }

    // Argon2 is CPU and memory heavy, so keep it off the async workers.
    let password = user.password.clone();
    let salt = state.password_salt.clone();
    let hashed = match tokio::task::spawn_blocking(move || hash_password(&password, &salt)).await {
        Ok(Ok(hashed)) => hashed,
        Ok(Err(e)) => {
            eprintln!("signup: password hashing failed: {e}");
            return StatusCode::INTERNAL_SERVER_ERROR;
        }
        Err(e) => {
            eprintln!("signup: password hashing task failed: {e}");
            return StatusCode::INTERNAL_SERVER_ERROR;
        }
    };

    // Will be persisted in a later step.
    let _user = User {
        password: hashed,
        ..user
    };
    StatusCode::OK
}

pub fn routes<T>(state: AppState) -> Router
where
    T: IsUsernameAlreadyTaken + From<User> + 'static,
{
    Router::new()
        .route("/signup", post(signup::<T>))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::traits::is_username_already_taken::IsUsernameAlreadyTakenError;
    use async_trait::async_trait;
    use axum::{
        body::Body,
        http::{Request, header},
    };
    use http_body_util::BodyExt;
    use sqlx::SqlitePool;
    use tower::ServiceExt;

    /// Fake that always answers `TAKEN`, without touching the database.
    struct FakeIsUsernameAlreadyTaken<const TAKEN: bool>;

    impl<const TAKEN: bool> From<User> for FakeIsUsernameAlreadyTaken<TAKEN> {
        fn from(_: User) -> Self {
            Self
        }
    }

    #[async_trait]
    impl<const TAKEN: bool> IsUsernameAlreadyTaken for FakeIsUsernameAlreadyTaken<TAKEN> {
        async fn is_username_already_taken(
            &self,
            _pool: &SqlitePool,
        ) -> Result<bool, IsUsernameAlreadyTakenError> {
            Ok(TAKEN)
        }
    }

    struct FakeFailing;

    impl From<User> for FakeFailing {
        fn from(_: User) -> Self {
            Self
        }
    }

    #[async_trait]
    impl IsUsernameAlreadyTaken for FakeFailing {
        async fn is_username_already_taken(
            &self,
            _pool: &SqlitePool,
        ) -> Result<bool, IsUsernameAlreadyTakenError> {
            Err(IsUsernameAlreadyTakenError::Internal("boom".into()))
        }
    }

    // The fakes never use the pool, and a lazy pool does not connect.
    fn state_with_salt(salt: &str) -> AppState {
        AppState {
            pool: SqlitePool::connect_lazy("sqlite::memory:").unwrap(),
            password_salt: salt.into(),
        }
    }

    fn state() -> AppState {
        state_with_salt("test-salt-value")
    }

    fn post_json(body: &str) -> Request<Body> {
        Request::post("/signup")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_owned()))
            .unwrap()
    }

    const VALID: &str = r#"{"username":"alice","password":"secret"}"#;

    #[tokio::test]
    async fn signup_returns_200_with_empty_body_when_username_is_free() {
        let res = routes::<FakeIsUsernameAlreadyTaken<false>>(state())
            .oneshot(post_json(VALID))
            .await
            .unwrap();

        assert_eq!(res.status(), StatusCode::OK);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        assert!(body.is_empty());
    }

    #[tokio::test]
    async fn signup_returns_409_when_username_is_taken() {
        let res = routes::<FakeIsUsernameAlreadyTaken<true>>(state())
            .oneshot(post_json(VALID))
            .await
            .unwrap();

        assert_eq!(res.status(), StatusCode::CONFLICT);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        assert!(body.is_empty());
    }

    #[tokio::test]
    async fn signup_returns_500_when_check_fails() {
        let res = routes::<FakeFailing>(state())
            .oneshot(post_json(VALID))
            .await
            .unwrap();

        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn signup_returns_500_when_salt_is_invalid() {
        let res = routes::<FakeIsUsernameAlreadyTaken<false>>(state_with_salt("short"))
            .oneshot(post_json(VALID))
            .await
            .unwrap();

        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn signup_rejects_missing_field() {
        let res = routes::<FakeIsUsernameAlreadyTaken<false>>(state())
            .oneshot(post_json(r#"{"username":"alice"}"#))
            .await
            .unwrap();

        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn signup_rejects_malformed_json() {
        let res = routes::<FakeIsUsernameAlreadyTaken<false>>(state())
            .oneshot(post_json("{not json"))
            .await
            .unwrap();

        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn signup_rejects_get() {
        let res = routes::<FakeIsUsernameAlreadyTaken<false>>(state())
            .oneshot(Request::get("/signup").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(res.status(), StatusCode::METHOD_NOT_ALLOWED);
    }
}
