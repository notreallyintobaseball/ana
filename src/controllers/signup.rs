use axum::{Json, Router, http::StatusCode, routing::post};
use serde::Deserialize;

// Fields are not used yet: signup does not persist anything.
#[allow(dead_code)]
#[derive(Deserialize)]
pub struct SignupRequest {
    username: String,
    password: String,
}

pub async fn signup(Json(_req): Json<SignupRequest>) -> StatusCode {
    StatusCode::OK
}

pub fn routes() -> Router {
    Router::new().route("/signup", post(signup))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, header},
    };
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    fn post_json(body: &str) -> Request<Body> {
        Request::post("/signup")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_owned()))
            .unwrap()
    }

    #[tokio::test]
    async fn signup_returns_200_with_empty_body() {
        let res = routes()
            .oneshot(post_json(r#"{"username":"alice","password":"secret"}"#))
            .await
            .unwrap();

        assert_eq!(res.status(), StatusCode::OK);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        assert!(body.is_empty());
    }

    #[tokio::test]
    async fn signup_rejects_missing_field() {
        let res = routes()
            .oneshot(post_json(r#"{"username":"alice"}"#))
            .await
            .unwrap();

        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn signup_rejects_malformed_json() {
        let res = routes().oneshot(post_json("{not json")).await.unwrap();

        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn signup_rejects_get() {
        let res = routes()
            .oneshot(Request::get("/signup").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(res.status(), StatusCode::METHOD_NOT_ALLOWED);
    }
}
