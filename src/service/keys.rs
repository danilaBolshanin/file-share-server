use std::path::PathBuf;

use sqlx::PgPool;
use uuid::Uuid;

use crate::{error::HttpError, repo, utils::crypto};

const PRIVATE_KEYS_DIR: &str = "assets/private_keys";

pub async fn generate_and_store_keypair(pool: &PgPool, user_id: Uuid) -> Result<(), HttpError> {
    let keypair = tokio::task::spawn_blocking(crypto::generate_rsa_keypair)
        .await
        .map_err(|e| HttpError::server_error(format!("Key generation task failed: {e}")))??;

    tokio::fs::create_dir_all(PRIVATE_KEYS_DIR)
        .await
        .map_err(|e| HttpError::server_error(format!("Failed to create keys dir: {e}")))?;

    let key_path = PathBuf::from(PRIVATE_KEYS_DIR).join(format!("{user_id}.pem"));
    write_secret_file(&key_path, keypair.private_key_pem.as_bytes()).await?;

    repo::users::save_public_key(pool, user_id, &keypair.public_key_b64)
        .await
        .map_err(|e| HttpError::server_error(e.to_string()))?;

    Ok(())
}

async fn write_secret_file(path: &PathBuf, bytes: &[u8]) -> Result<(), HttpError> {
    #[cfg(unix)]
    {
        use tokio::io::AsyncWriteExt;

        let mut file = tokio::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(path)
            .await
            .map_err(|e| HttpError::server_error(format!("Failed to open key file: {e}")))?;

        file.write_all(bytes)
            .await
            .map_err(|e| HttpError::server_error(format!("Failed to write key file: {e}")))?;
    }

    #[cfg(not(unix))]
    {
        tokio::fs::write(path, bytes)
            .await
            .map_err(|e| HttpError::server_error(format!("Failed to write key file: {e}")))?;
    }

    Ok(())
}
