use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct EncryptedFile {
    pub id: Uuid,
    pub user_id: Uuid,
    pub file_name: String,
    pub file_size: i64,
    pub encrypted_aes_key: Vec<u8>,
    pub encrypted_file: Vec<u8>,
    pub nonce: Vec<u8>,
    pub created_at: DateTime<Utc>,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct SharedLink {
    pub id: Uuid,
    pub file_id: Uuid,
    pub recipient_user_id: Uuid,
    pub password: String,
    pub expiration_date: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy)]
pub struct NewEncryptedFile<'a> {
    pub owner_id: Uuid,
    pub recipient_id: Uuid,
    pub file_name: &'a str,
    pub file_size: i64,
    pub password_hash: &'a str,
    pub expiration_date: DateTime<Utc>,
    pub encrypted_aes_key: &'a [u8],
    pub encrypted_file: &'a [u8],
    pub nonce: &'a [u8],
}

#[derive(Debug, Clone, Serialize)]
pub struct SentFileDetails {
    pub file_id: Uuid,
    pub file_name: String,
    pub recipient_email: String,
    pub expiration_date: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReceivedFileDetails {
    pub shared_link_id: Uuid,
    pub file_name: String,
    pub sender_email: String,
    pub expiration_date: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}
