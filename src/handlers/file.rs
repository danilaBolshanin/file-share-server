use axum::{
    Json, Router,
    body::Body,
    extract::{Multipart, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::post,
};
use validator::Validate;

use crate::{
    AppState,
    dtos::{FileUploadDtos, Response as ResponseDto, RetrieveFileDto},
    error::HttpError,
    extractors::AuthUser,
    service::{self, files::UploadFileInput},
};

pub fn file_handler() -> Router<AppState> {
    Router::new()
        .route("/upload", post(upload_file))
        .route("/retrieve", post(retrieve_file))
}

pub async fn upload_file(
    State(app_state): State<AppState>,
    AuthUser(user): AuthUser,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, HttpError> {
    let mut file_data: Option<Vec<u8>> = None;
    let mut file_name = "unknown_file".to_string();
    let mut form_data = FileUploadDtos {
        recipient_email: String::new(),
        password: String::new(),
        expiration_date: String::new(),
    };

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| HttpError::bad_request(format!("Invalid multipart field: {e}")))?
    {
        let Some(name) = field.name() else {
            continue;
        };

        match name {
            "fileUpload" => {
                if let Some(name) = field.file_name() {
                    file_name = name.to_owned();
                }
                let bytes = field.bytes().await.map_err(|e| {
                    HttpError::bad_request(format!("Failed to read file bytes: {e}"))
                })?;
                file_data = Some(bytes.to_vec());
            }
            "recipient_email" => {
                form_data.recipient_email = field
                    .text()
                    .await
                    .map_err(|e| HttpError::bad_request(format!("Invalid recipient_email: {e}")))?;
            }
            "password" => {
                form_data.password = field
                    .text()
                    .await
                    .map_err(|e| HttpError::bad_request(format!("Invalid password: {e}")))?;
            }
            "expiration_date" => {
                form_data.expiration_date = field
                    .text()
                    .await
                    .map_err(|e| HttpError::bad_request(format!("Invalid expiration_date: {e}")))?;
            }
            _ => {}
        }
    }

    form_data
        .validate()
        .map_err(|e| HttpError::bad_request(e.to_string()))?;

    let file_data = file_data.ok_or_else(|| HttpError::bad_request("Missing fileUpload field"))?;

    service::files::upload_encrypted_file(
        &app_state.pool,
        UploadFileInput {
            owner_id: user.id,
            recipient_email: form_data.recipient_email,
            password: form_data.password,
            expiration_date: form_data.expiration_date,
            file_name,
            file_data,
        },
    )
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(ResponseDto {
            message: "File uploaded and encrypted successfully".to_string(),
            status: "success",
        }),
    ))
}

pub async fn retrieve_file(
    State(app_state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<RetrieveFileDto>,
) -> Result<impl IntoResponse, HttpError> {
    body.validate()
        .map_err(|e| HttpError::bad_request(e.to_string()))?;

    let download = service::files::retrieve_decrypted_file(
        &app_state.pool,
        user.id,
        body.shared_id,
        body.password,
    )
    .await?;

    Response::builder()
        .status(StatusCode::OK)
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{}\"", download.file_name),
        )
        .header(header::CONTENT_TYPE, "application/octet-stream")
        .body(Body::from(download.bytes))
        .map_err(|e| HttpError::server_error(e.to_string()))
}
