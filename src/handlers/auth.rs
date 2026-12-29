use axum::{Json, Router, extract::State, http::StatusCode, response::IntoResponse, routing::post};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use validator::Validate;

use crate::{
    AppState,
    dtos::{LoginUserDto, RegisterUserDto, Response, UserLoginResponseDto},
    error::HttpError,
    service,
};

pub fn auth_handler() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
}

pub async fn register(
    State(app_state): State<AppState>,
    Json(body): Json<RegisterUserDto>,
) -> Result<impl IntoResponse, HttpError> {
    body.validate()
        .map_err(|e| HttpError::bad_request(e.to_string()))?;

    service::auth::register(&app_state.pool, &body.name, &body.email, body.password).await?;

    Ok((
        StatusCode::CREATED,
        Json(Response {
            message: "Registration successful!".to_string(),
            status: "success",
        }),
    ))
}

pub async fn login(
    State(app_state): State<AppState>,
    jar: CookieJar,
    Json(body): Json<LoginUserDto>,
) -> Result<impl IntoResponse, HttpError> {
    body.validate()
        .map_err(|e| HttpError::bad_request(e.to_string()))?;

    let token = service::auth::login(
        &app_state.pool,
        &app_state.config,
        &body.email,
        body.password,
    )
    .await?;

    let cookie = Cookie::build(("token", token.clone()))
        .path("/")
        .max_age(time::Duration::seconds(app_state.config.jwt_maxage))
        .http_only(true)
        .same_site(SameSite::Lax)
        .build();

    let body = Json(UserLoginResponseDto {
        status: "success".to_string(),
        token,
    });

    Ok((jar.add(cookie), body))
}
