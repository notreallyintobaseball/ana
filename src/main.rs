mod controllers;
mod models;

use axum::Router;

fn app() -> Router {
    Router::new()
        .merge(controllers::ping::routes())
        .merge(controllers::signup::routes())
}

#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app()).await.unwrap();
}
