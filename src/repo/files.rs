use sqlx::{PgExecutor, PgPool};
use uuid::Uuid;

use crate::domain::file::{
    EncryptedFile, NewEncryptedFile, ReceivedFileDetails, SentFileDetails, SharedLink,
};

pub async fn save_encrypted(
    pool: &PgPool,
    input: NewEncryptedFile<'_>,
) -> Result<Uuid, sqlx::Error> {
    let mut tx = pool.begin().await?;

    let file_id = sqlx::query_scalar!(
        r#"
        INSERT INTO files (user_id, file_name, file_size, encrypted_aes_key, encrypted_file, nonce)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING id
        "#,
        input.owner_id,
        input.file_name,
        input.file_size,
        input.encrypted_aes_key,
        input.encrypted_file,
        input.nonce
    )
    .fetch_one(&mut *tx)
    .await?;

    let shared_link_id = sqlx::query_scalar!(
        r#"
        INSERT INTO shared_links (file_id, recipient_user_id, password, expiration_date)
        VALUES ($1, $2, $3, $4)
        RETURNING id
        "#,
        file_id,
        input.recipient_id,
        input.password_hash,
        input.expiration_date
    )
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(shared_link_id)
}

pub async fn find_active_shared_link<'e>(
    executor: impl PgExecutor<'e>,
    shared_id: Uuid,
    recipient_id: Uuid,
) -> Result<Option<SharedLink>, sqlx::Error> {
    sqlx::query_as!(
        SharedLink,
        r#"
        SELECT id, file_id, recipient_user_id, password, expiration_date, created_at
        FROM shared_links
        WHERE id = $1
          AND recipient_user_id = $2
          AND expiration_date > NOW()
        "#,
        shared_id,
        recipient_id
    )
    .fetch_optional(executor)
    .await
}

pub async fn find_by_id<'e>(
    executor: impl PgExecutor<'e>,
    file_id: Uuid,
) -> Result<Option<EncryptedFile>, sqlx::Error> {
    sqlx::query_as!(
        EncryptedFile,
        r#"
        SELECT id, user_id, file_name, file_size, encrypted_aes_key, encrypted_file, nonce, created_at
        FROM files
        WHERE id = $1
        "#,
        file_id
    )
    .fetch_optional(executor)
    .await
}

pub async fn list_sent(
    pool: &PgPool,
    owner_id: Uuid,
    page: u32,
    limit: usize,
) -> Result<(Vec<SentFileDetails>, i64), sqlx::Error> {
    let limit = limit.clamp(1, 100) as i64;
    let offset = i64::from(page.max(1) - 1) * limit;

    let files = sqlx::query_as!(
        SentFileDetails,
        r#"
        SELECT
            f.id AS file_id,
            f.file_name,
            u.email AS recipient_email,
            sl.expiration_date,
            sl.created_at
        FROM shared_links sl
        JOIN files f ON sl.file_id = f.id
        JOIN users u ON sl.recipient_user_id = u.id
        WHERE f.user_id = $1
        ORDER BY sl.created_at DESC
        LIMIT $2
        OFFSET $3
        "#,
        owner_id,
        limit,
        offset
    )
    .fetch_all(pool)
    .await?;

    let total_count = sqlx::query_scalar!(
        r#"
        SELECT COUNT(*)
        FROM shared_links sl
        JOIN files f ON sl.file_id = f.id
        WHERE f.user_id = $1
        "#,
        owner_id
    )
    .fetch_one(pool)
    .await?
    .unwrap_or(0);

    Ok((files, total_count))
}

pub async fn list_received(
    pool: &PgPool,
    recipient_id: Uuid,
    page: u32,
    limit: usize,
) -> Result<(Vec<ReceivedFileDetails>, i64), sqlx::Error> {
    let limit = limit.clamp(1, 100) as i64;
    let offset = i64::from(page.max(1) - 1) * limit;

    let files = sqlx::query_as!(
        ReceivedFileDetails,
        r#"
        SELECT
            sl.id AS shared_link_id,
            f.file_name,
            u.email AS sender_email,
            sl.expiration_date,
            sl.created_at
        FROM shared_links sl
        JOIN files f ON sl.file_id = f.id
        JOIN users u ON f.user_id = u.id
        WHERE sl.recipient_user_id = $1
        ORDER BY sl.created_at DESC
        LIMIT $2
        OFFSET $3
        "#,
        recipient_id,
        limit,
        offset
    )
    .fetch_all(pool)
    .await?;

    let total_count = sqlx::query_scalar!(
        r#"
        SELECT COUNT(*)
        FROM shared_links sl
        JOIN files f ON sl.file_id = f.id
        WHERE sl.recipient_user_id = $1
        "#,
        recipient_id
    )
    .fetch_one(pool)
    .await?
    .unwrap_or(0);

    Ok((files, total_count))
}

pub async fn delete_expired(pool: &PgPool) -> Result<u64, sqlx::Error> {
    let mut tx = pool.begin().await?;

    sqlx::query!("DELETE FROM shared_links WHERE expiration_date < NOW()")
        .execute(&mut *tx)
        .await?;

    let deleted = sqlx::query!(
        r#"
        DELETE FROM files f
        WHERE NOT EXISTS (
            SELECT 1 FROM shared_links sl WHERE sl.file_id = f.id
        )
        "#
    )
    .execute(&mut *tx)
    .await?
    .rows_affected();

    tx.commit().await?;
    Ok(deleted)
}
