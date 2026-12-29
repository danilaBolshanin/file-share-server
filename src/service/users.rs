use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    domain::user::User, error::HttpError, repo, service::auth::map_password_error, utils::password,
};

pub async fn update_name(pool: &PgPool, user_id: Uuid, name: &str) -> Result<User, HttpError> {
    repo::users::update_name(pool, user_id, name)
        .await
        .map_err(|e| HttpError::server_error(e.to_string()))
}

pub async fn update_password(
    pool: &PgPool,
    user: &User,
    old_password: String,
    new_password: String,
) -> Result<(), HttpError> {
    let current_hash = user.password.clone();
    let matched =
        tokio::task::spawn_blocking(move || password::compare(&old_password, &current_hash))
            .await
            .map_err(|e| HttpError::server_error(format!("Password verify task failed: {e}")))?
            .map_err(map_password_error)?;

    if !matched {
        return Err(HttpError::bad_request("Old password is incorrect"));
    }

    let new_hash = tokio::task::spawn_blocking(move || password::hash(&new_password))
        .await
        .map_err(|e| HttpError::server_error(format!("Password hash task failed: {e}")))?
        .map_err(map_password_error)?;

    repo::users::update_password(pool, user.id, &new_hash)
        .await
        .map_err(|e| HttpError::server_error(e.to_string()))?;

    Ok(())
}

pub async fn search_by_email(
    pool: &PgPool,
    exclude_user_id: Uuid,
    query: &str,
) -> Result<Vec<User>, HttpError> {
    let pattern = format!("%{query}%");
    repo::users::search_by_email(pool, exclude_user_id, &pattern)
        .await
        .map_err(|e| HttpError::server_error(e.to_string()))
}
