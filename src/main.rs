mod controllers;
mod models;
mod password;
mod state;

use axum::Router;
use sqlx::SqlitePool;

use models::tables::user::User;
use state::AppState;

fn app(state: AppState) -> Router {
    Router::new()
        .merge(controllers::ping::routes())
        .merge(controllers::signup::routes::<User>(state))
}

#[tokio::main]
async fn main() {
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://ana.db?mode=rwc".to_owned());
    let password_salt = std::env::var("ANA_PASSWORD_SALT").expect("ANA_PASSWORD_SALT must be set");
    // Fail at startup instead of on the first signup.
    password::hash_password("", &password_salt)
        .expect("ANA_PASSWORD_SALT must be at least 8 bytes long");
    let pool = SqlitePool::connect(&database_url).await.unwrap();
    User::create_table(&pool).await.unwrap();

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("listening on {}", listener.local_addr().unwrap());
    let state = AppState {
        pool,
        password_salt: password_salt.into(),
    };
    axum::serve(listener, app(state)).await.unwrap();
}
