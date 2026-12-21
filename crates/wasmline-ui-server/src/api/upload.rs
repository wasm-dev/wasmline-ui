//! One multipart reader for build, Wasm-analysis and manifest-inspection inputs.
//! The router's DefaultBodyLimit remains the upload-size boundary.

use axum::extract::Multipart;

use super::error::{ApiError, ApiResult};

pub(super) struct UploadedFile {
    pub file_name: String,
    pub bytes: Vec<u8>,
}

pub(super) struct MultipartInput {
    pub file: Option<UploadedFile>,
    pub text: Option<String>,
}

pub(super) async fn read_multipart(mut multipart: Multipart, text_field: Option<&str>) -> ApiResult<MultipartInput> {
    let mut input = MultipartInput { file: None, text: None };
    while let Some(field) = multipart.next_field().await
        .map_err(|error| ApiError::bad_request(format!("invalid multipart body: {error}")))?
    {
        let name = field.name().unwrap_or("").to_string();
        if name == "file" {
            let file_name = field.file_name().unwrap_or("input.wasm").to_string();
            let bytes = field.bytes().await
                .map_err(|error| ApiError::bad_request(format!("reading upload failed: {error}")))?;
            input.file = Some(UploadedFile { file_name, bytes: bytes.to_vec() });
        } else if text_field == Some(name.as_str()) {
            input.text = Some(if name == "url" {
                // Preserve the previous URL-field fallback, including file-first
                // precedence when both file and URL are supplied.
                field.text().await.unwrap_or_default()
            } else {
                field.text().await.map_err(|error| ApiError::bad_request(format!("reading request field failed: {error}")))?
            });
        }
    }
    // Existing handlers accept the last occurrence of each supported field.
    Ok(input)
}

pub(super) fn require_file(file: Option<UploadedFile>) -> ApiResult<UploadedFile> {
    file.ok_or_else(|| ApiError::bad_request("multipart field 'file' is required"))
}
