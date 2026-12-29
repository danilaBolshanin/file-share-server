use sqlx::PgPool;

use crate::{
    config::RuntimeConfig,
    error::{ErrorMessage, HttpError},
    repo,
    service::keys,
    utils::{password, token},
};

pub async fn register(
    pool: &PgPool,
    name: &str,
    email: &str,
    raw_password: String,
) -> Result<(), HttpError> {
    let password_hash = tokio::task::spawn_blocking(move || password::hash(&raw_password))
        .await
        .map_err(|e| HttpError::server_error(format!("Password task failed: {e}")))?
        .map_err(map_password_error)?;

    let user = match repo::users::create(pool, name, email, &password_hash).await {
        Ok(user) => user,
        Err(sqlx::Error::Database(db_err)) if db_err.is_unique_violation() => {
            return Err(HttpError::unique_constraint_violation(
                ErrorMessage::EmailExist.to_string(),
            ));
        }
        Err(err) => return Err(HttpError::server_error(err.to_string())),
    };

    keys::generate_and_store_keypair(pool, user.id).await
}

pub async fn login(
    pool: &PgPool,
    config: &RuntimeConfig,
    email: &str,
    raw_password: String,
) -> Result<String, HttpError> {
    let user = repo::users::find_by_email(pool, email)
        .await
        .map_err(|e| HttpError::server_error(e.to_string()))?
        .ok_or_else(|| HttpError::bad_request(ErrorMessage::WrongCredentials.to_string()))?;

    let stored_hash = user.password.clone();
    let matched =
        tokio::task::spawn_blocking(move || password::compare(&raw_password, &stored_hash))
            .await
            .map_err(|e| HttpError::server_error(format!("Password verify task failed: {e}")))?
            .map_err(map_password_error)?;

    if !matched {
        return Err(HttpError::bad_request(
            ErrorMessage::WrongCredentials.to_string(),
        ));
    }

    token::create_token(
        &user.id.to_string(),
        config.jwt_secret.as_bytes(),
        config.jwt_maxage,
    )
    .map_err(|e| HttpError::server_error(e.to_string()))
}

pub(crate) fn map_password_error(err: ErrorMessage) -> HttpError {
    match err {
        ErrorMessage::EmptyPassword | ErrorMessage::ExceededMaxPasswordLength(_) => {
            HttpError::bad_request(err.to_string())
        }
        _ => HttpError::server_error(err.to_string()),
    }
}
