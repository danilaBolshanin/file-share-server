use axum::{
    extract::{FromRef, FromRequestParts},
    http::{header, request::Parts},
};
use axum_extra::extract::CookieJar;
use uuid::Uuid;

use crate::{
    AppState,
    domain::user::User,
    error::{ErrorMessage, HttpError},
    repo,
    utils::token,
};

#[derive(Debug, Clone)]
pub struct AuthUser(pub User);

impl<S> FromRequestParts<S> for AuthUser
where
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = HttpError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let app_state = AppState::from_ref(state);

        let token = CookieJar::from_headers(&parts.headers)
            .get("token")
            .map(|cookie| cookie.value().to_owned())
            .or_else(|| {
                parts
                    .headers
                    .get(header::AUTHORIZATION)
                    .and_then(|value| value.to_str().ok())
                    .and_then(|value| value.strip_prefix("Bearer "))
                    .map(str::to_owned)
            })
            .ok_or_else(|| HttpError::unauthorized(ErrorMessage::TokenNotProvided.to_string()))?;

        let sub = token::decode_token(&token, app_state.config.jwt_secret.as_bytes())?;

        let user_id = Uuid::parse_str(&sub)
            .map_err(|_| HttpError::unauthorized(ErrorMessage::InvalidToken.to_string()))?;

        let user = repo::users::find_by_id(&app_state.pool, user_id)
            .await
            .map_err(|e| HttpError::server_error(e.to_string()))?
            .ok_or_else(|| HttpError::unauthorized(ErrorMessage::UserNoLongerExist.to_string()))?;

        Ok(AuthUser(user))
    }
}
