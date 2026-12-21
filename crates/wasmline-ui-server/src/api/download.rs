use std::path::Path;

use axum::body::Body;
use axum::http::{header, StatusCode};
use axum::response::Response;

use super::error::{ApiError, ApiResult};

pub(super) async fn download(path: &Path, filename: &str, missing_message: &str) -> ApiResult<Response> {
    let bytes = tokio::fs::read(path).await.map_err(|_| ApiError::not_found(missing_message))?;
    attachment(bytes, filename)
}

fn attachment(bytes: Vec<u8>, filename: &str) -> ApiResult<Response> {
    Response::builder().status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .header(header::CONTENT_DISPOSITION, format!("attachment; filename=\"{filename}\""))
        .body(Body::from(bytes)).map_err(ApiError::internal)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn attachment_headers_and_bytes_are_unchanged() {
        let response = attachment(vec![0, 1, 2], "manifest.wlm").unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CONTENT_TYPE], "application/octet-stream");
        assert_eq!(response.headers()[header::CONTENT_DISPOSITION], "attachment; filename=\"manifest.wlm\"");
        let bytes = axum::body::to_bytes(response.into_body(), 1024).await.unwrap();
        assert_eq!(&bytes[..], &[0, 1, 2]);
    }
}
