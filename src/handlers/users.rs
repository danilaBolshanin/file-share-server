use axum::{
    Json, Router,
    extract::{Query, State},
    response::IntoResponse,
    routing::{get, put},
};
use validator::Validate;

use crate::{
    AppState,
    dtos::{
        EmailListResponseDto, FilterEmailDto, FilterUserDto, NameUpdateDto, Response,
        SearchQueryByEmailDTO, UserData, UserPasswordUpdateDto, UserResponseDto,
    },
    error::HttpError,
    extractors::AuthUser,
    service,
};

pub fn users_handler() -> Router<AppState> {
    Router::new()
        .route("/me", get(get_me))
        .route("/name", put(update_user_name))
        .route("/password", put(update_user_password))
        .route("/search-emails", get(search_by_email))
}

pub async fn get_me(AuthUser(user): AuthUser) -> Result<impl IntoResponse, HttpError> {
    Ok(Json(UserResponseDto {
        status: "success".to_string(),
        data: UserData {
            user: FilterUserDto::filter_user(&user),
        },
    }))
}

pub async fn update_user_name(
    State(app_state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<NameUpdateDto>,
) -> Result<impl IntoResponse, HttpError> {
    body.validate()
        .map_err(|e| HttpError::bad_request(e.to_string()))?;

    let updated = service::users::update_name(&app_state.pool, user.id, &body.name).await?;

    Ok(Json(UserResponseDto {
        status: "success".to_string(),
        data: UserData {
            user: FilterUserDto::filter_user(&updated),
        },
    }))
}

pub async fn update_user_password(
    State(app_state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(body): Json<UserPasswordUpdateDto>,
) -> Result<impl IntoResponse, HttpError> {
    body.validate()
        .map_err(|e| HttpError::bad_request(e.to_string()))?;

    service::users::update_password(&app_state.pool, &user, body.old_password, body.new_password)
        .await?;

    Ok(Json(Response {
        message: "Password updated successfully".to_string(),
        status: "success",
    }))
}

pub async fn search_by_email(
    Query(params): Query<SearchQueryByEmailDTO>,
    State(app_state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<impl IntoResponse, HttpError> {
    params
        .validate()
        .map_err(|e| HttpError::bad_request(e.to_string()))?;

    let users = service::users::search_by_email(&app_state.pool, user.id, &params.query).await?;

    Ok(Json(EmailListResponseDto {
        status: "success".to_string(),
        emails: FilterEmailDto::filter_emails(&users),
    }))
}
