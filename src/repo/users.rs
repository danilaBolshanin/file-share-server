use sqlx::PgExecutor;
use uuid::Uuid;

use crate::domain::user::User;

pub async fn find_by_id<'e>(
    executor: impl PgExecutor<'e>,
    user_id: Uuid,
) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as!(
        User,
        r#"
        SELECT id, name, email, password, public_key, created_at, updated_at
        FROM users
        WHERE id = $1
        "#,
        user_id
    )
    .fetch_optional(executor)
    .await
}

pub async fn find_by_email<'e>(
    executor: impl PgExecutor<'e>,
    email: &str,
) -> Result<Option<User>, sqlx::Error> {
    sqlx::query_as!(
        User,
        r#"
        SELECT id, name, email, password, public_key, created_at, updated_at
        FROM users
        WHERE email = $1
        "#,
        email
    )
    .fetch_optional(executor)
    .await
}

pub async fn create<'e>(
    executor: impl PgExecutor<'e>,
    name: &str,
    email: &str,
    password_hash: &str,
) -> Result<User, sqlx::Error> {
    sqlx::query_as!(
        User,
        r#"
        INSERT INTO users (name, email, password)
        VALUES ($1, $2, $3)
        RETURNING id, name, email, password, public_key, created_at, updated_at
        "#,
        name,
        email,
        password_hash
    )
    .fetch_one(executor)
    .await
}

pub async fn update_name<'e>(
    executor: impl PgExecutor<'e>,
    user_id: Uuid,
    new_name: &str,
) -> Result<User, sqlx::Error> {
    sqlx::query_as!(
        User,
        r#"
        UPDATE users
        SET name = $1, updated_at = NOW()
        WHERE id = $2
        RETURNING id, name, email, password, public_key, created_at, updated_at
        "#,
        new_name,
        user_id
    )
    .fetch_one(executor)
    .await
}

pub async fn update_password<'e>(
    executor: impl PgExecutor<'e>,
    user_id: Uuid,
    password_hash: &str,
) -> Result<User, sqlx::Error> {
    sqlx::query_as!(
        User,
        r#"
        UPDATE users
        SET password = $1, updated_at = NOW()
        WHERE id = $2
        RETURNING id, name, email, password, public_key, created_at, updated_at
        "#,
        password_hash,
        user_id
    )
    .fetch_one(executor)
    .await
}

pub async fn save_public_key<'e>(
    executor: impl PgExecutor<'e>,
    user_id: Uuid,
    public_key: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        UPDATE users
        SET public_key = $1, updated_at = NOW()
        WHERE id = $2
        "#,
        public_key,
        user_id
    )
    .execute(executor)
    .await?;

    Ok(())
}

pub async fn search_by_email<'e>(
    executor: impl PgExecutor<'e>,
    exclude_user_id: Uuid,
    pattern: &str,
) -> Result<Vec<User>, sqlx::Error> {
    sqlx::query_as!(
        User,
        r#"
        SELECT id, name, email, password, public_key, created_at, updated_at
        FROM users
        WHERE email ILIKE $1
          AND public_key IS NOT NULL
          AND id != $2
        "#,
        pattern,
        exclude_user_id
    )
    .fetch_all(executor)
    .await
}
