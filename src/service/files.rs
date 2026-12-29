use std::path::PathBuf;

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    domain::file::{NewEncryptedFile, ReceivedFileDetails, SentFileDetails},
    error::HttpError,
    repo,
    service::auth::map_password_error,
    utils::{crypto, password},
};

const PRIVATE_KEYS_DIR: &str = "assets/private_keys";

pub struct UploadFileInput {
    pub owner_id: Uuid,
    pub recipient_email: String,
    pub password: String,
    pub expiration_date: String,
    pub file_name: String,
    pub file_data: Vec<u8>,
}

pub struct DecryptedDownload {
    pub file_name: String,
    pub bytes: Vec<u8>,
}

pub async fn upload_encrypted_file(
    pool: &PgPool,
    input: UploadFileInput,
) -> Result<Uuid, HttpError> {
    let expiration_date = DateTime::parse_from_rfc3339(&input.expiration_date)
        .map_err(|_| HttpError::bad_request("expiration_date must be a valid RFC3339 timestamp"))?
        .with_timezone(&Utc);

    if expiration_date <= Utc::now() {
        return Err(HttpError::bad_request(
            "expiration_date must be in the future",
        ));
    }

    let recipient = repo::users::find_by_email(pool, &input.recipient_email)
        .await
        .map_err(|e| HttpError::server_error(e.to_string()))?
        .ok_or_else(|| HttpError::bad_request("Recipient user not found"))?;

    let public_key_b64 = recipient
        .public_key
        .as_deref()
        .ok_or_else(|| HttpError::bad_request("Recipient user has no public key"))?;
    let public_key = crypto::decode_public_key_b64(public_key_b64)?;

    let raw_password = input.password;
    let password_hash = tokio::task::spawn_blocking(move || password::hash(&raw_password))
        .await
        .map_err(|e| HttpError::server_error(format!("Password hash task failed: {e}")))?
        .map_err(map_password_error)?;

    let file_size = i64::try_from(input.file_data.len())
        .map_err(|_| HttpError::bad_request("File is too large"))?;
    let plain_bytes = input.file_data;
    let payload =
        tokio::task::spawn_blocking(move || crypto::encrypt_file(&plain_bytes, &public_key))
            .await
            .map_err(|e| HttpError::server_error(format!("Encryption task failed: {e}")))??;

    let clean_name = sanitize_file_name(&input.file_name);

    repo::files::save_encrypted(
        pool,
        NewEncryptedFile {
            owner_id: input.owner_id,
            recipient_id: recipient.id,
            file_name: &clean_name,
            file_size,
            password_hash: &password_hash,
            expiration_date,
            encrypted_aes_key: &payload.encrypted_aes_key,
            encrypted_file: &payload.encrypted_file,
            nonce: &payload.nonce,
        },
    )
    .await
    .map_err(|e| HttpError::server_error(e.to_string()))
}

pub async fn retrieve_decrypted_file(
    pool: &PgPool,
    recipient_id: Uuid,
    shared_id: Uuid,
    raw_password: String,
) -> Result<DecryptedDownload, HttpError> {
    let shared_link = repo::files::find_active_shared_link(pool, shared_id, recipient_id)
        .await
        .map_err(|e| HttpError::server_error(e.to_string()))?
        .ok_or_else(|| {
            HttpError::bad_request("The requested shared link either does not exist or has expired")
        })?;

    let stored_hash = shared_link.password.clone();
    let matched =
        tokio::task::spawn_blocking(move || password::compare(&raw_password, &stored_hash))
            .await
            .map_err(|e| HttpError::server_error(format!("Password verify task failed: {e}")))?
            .map_err(map_password_error)?;

    if !matched {
        return Err(HttpError::bad_request("The provided password is incorrect"));
    }

    let file_record = repo::files::find_by_id(pool, shared_link.file_id)
        .await
        .map_err(|e| HttpError::server_error(e.to_string()))?
        .ok_or_else(|| {
            HttpError::bad_request("The requested file either does not exist or has expired")
        })?;

    let key_path = PathBuf::from(PRIVATE_KEYS_DIR).join(format!("{recipient_id}.pem"));
    let private_key_pem = tokio::fs::read_to_string(&key_path)
        .await
        .map_err(|e| HttpError::server_error(format!("Failed to read private key: {e}")))?;
    let private_key = crypto::decode_private_key_pem(&private_key_pem)?;

    let encrypted_key = file_record.encrypted_aes_key;
    let encrypted_file = file_record.encrypted_file;
    let nonce = file_record.nonce;

    let decrypted = tokio::task::spawn_blocking(move || {
        crypto::decrypt_file(&encrypted_key, &encrypted_file, &nonce, &private_key)
    })
    .await
    .map_err(|e| HttpError::server_error(format!("Decryption task failed: {e}")))??;

    Ok(DecryptedDownload {
        file_name: sanitize_file_name(&file_record.file_name),
        bytes: decrypted,
    })
}

pub async fn list_sent(
    pool: &PgPool,
    owner_id: Uuid,
    page: u32,
    limit: usize,
) -> Result<(Vec<SentFileDetails>, i64), HttpError> {
    repo::files::list_sent(pool, owner_id, page, limit)
        .await
        .map_err(|e| HttpError::server_error(e.to_string()))
}

pub async fn list_received(
    pool: &PgPool,
    recipient_id: Uuid,
    page: u32,
    limit: usize,
) -> Result<(Vec<ReceivedFileDetails>, i64), HttpError> {
    repo::files::list_received(pool, recipient_id, page, limit)
        .await
        .map_err(|e| HttpError::server_error(e.to_string()))
}

fn sanitize_file_name(raw: &str) -> String {
    let base = raw.rsplit(['/', '\\']).next().unwrap_or("file");
    let cleaned: String = base
        .chars()
        .filter(|c| !c.is_control() && *c != '"')
        .collect();

    if cleaned.is_empty() {
        "file".to_string()
    } else {
        cleaned
    }
}
