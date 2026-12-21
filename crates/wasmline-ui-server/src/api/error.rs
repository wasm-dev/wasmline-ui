use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    pub(crate) fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self { status, message: message.into() }
    }

    pub(crate) fn bad_request(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, message)
    }

    pub(crate) fn not_found(message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, message)
    }

    pub(crate) fn internal(error: impl std::fmt::Display) -> Self {
        let context = format!("{error:#}");
        tracing::error!(error = %context, "API operation failed");
        // Keep diagnostic paths/SQL context on the server instead of returning
        // arbitrary internal errors to browsers. The public shape/status stay.
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "internal server error")
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self { Self::internal(error) }
}

impl From<serde_json::Error> for ApiError {
    fn from(error: serde_json::Error) -> Self { Self::bad_request(error.to_string()) }
}

impl From<anyhow::Error> for ApiError {
    fn from(error: anyhow::Error) -> Self { Self::internal(error) }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({ "error": self.message }))).into_response()
    }
}

pub type ApiResult<T> = Result<T, ApiError>;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[tokio::test]
    async fn error_responses_preserve_shape_status_and_internal_redaction() {
        for (error, status, message) in [
            (ApiError::bad_request("invalid input"), StatusCode::BAD_REQUEST, "invalid input"),
            (ApiError::not_found("missing"), StatusCode::NOT_FOUND, "missing"),
            (ApiError::internal("private diagnostic path"), StatusCode::INTERNAL_SERVER_ERROR, "internal server error"),
        ] {
            let response = error.into_response();
            assert_eq!(response.status(), status);
            let bytes = axum::body::to_bytes(response.into_body(), 1024).await.unwrap();
            let body: Value = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(body, json!({ "error": message }));
        }
    }
}
