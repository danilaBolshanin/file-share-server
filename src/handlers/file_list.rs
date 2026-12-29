use axum::{
    Json, Router,
    extract::{Query, State},
    response::IntoResponse,
    routing::get,
};
use validator::Validate;

use crate::{
    AppState,
    dtos::{
        RequestQueryDto, UserReceiveFileDto, UserReceiveFileListResponseDto, UserSendFileDto,
        UserSendFileListResponseDto,
    },
    error::HttpError,
    extractors::AuthUser,
    service,
};

pub fn file_list_handler() -> Router<AppState> {
    Router::new()
        .route("/send", get(get_user_shared_files))
        .route("/receive", get(get_receive_shared_files))
}

pub async fn get_user_shared_files(
    Query(query_params): Query<RequestQueryDto>,
    State(app_state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<impl IntoResponse, HttpError> {
    query_params
        .validate()
        .map_err(|e| HttpError::bad_request(e.to_string()))?;

    let page = query_params.page.unwrap_or(1) as u32;
    let limit = query_params.limit.unwrap_or(10);

    let (shared_files, total_count) =
        service::files::list_sent(&app_state.pool, user.id, page, limit).await?;

    Ok(Json(UserSendFileListResponseDto {
        status: "success".to_string(),
        files: UserSendFileDto::filter_send_user_files(&shared_files),
        results: total_count,
    }))
}

pub async fn get_receive_shared_files(
    Query(query_params): Query<RequestQueryDto>,
    State(app_state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<impl IntoResponse, HttpError> {
    query_params
        .validate()
        .map_err(|e| HttpError::bad_request(e.to_string()))?;

    let page = query_params.page.unwrap_or(1) as u32;
    let limit = query_params.limit.unwrap_or(10);

    let (receive_files, total_count) =
        service::files::list_received(&app_state.pool, user.id, page, limit).await?;

    Ok(Json(UserReceiveFileListResponseDto {
        status: "success".to_string(),
        files: UserReceiveFileDto::filter_receive_user_files(&receive_files),
        results: total_count,
    }))
}
