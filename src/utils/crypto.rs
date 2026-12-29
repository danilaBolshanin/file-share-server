use aes_gcm::{
    Aes256Gcm, Nonce,
    aead::{Aead, Generate, Key, KeyInit},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use rsa::{
    PrivateKey, PublicKey,
    pkcs8::{DecodePrivateKey, DecodePublicKey, EncodePrivateKey, EncodePublicKey, LineEnding},
    sha2::Sha256,
};

use crate::error::HttpError;

pub struct EncryptedPayload {
    pub encrypted_aes_key: Vec<u8>,
    pub encrypted_file: Vec<u8>,
    pub nonce: Vec<u8>,
}

pub struct GeneratedKeyPair {
    pub private_key_pem: String,
    pub public_key_b64: String,
}

pub fn encrypt_file(
    file_data: &[u8],
    recipient_public_key: &PublicKey,
) -> Result<EncryptedPayload, HttpError> {
    let aes_key = Key::<Aes256Gcm>::generate();
    let nonce = Nonce::generate();
    let cipher = Aes256Gcm::new(&aes_key);

    let encrypted_file = cipher
        .encrypt(&nonce, file_data)
        .map_err(|e| HttpError::server_error(format!("AES-GCM encrypt failed: {e}")))?;

    let encrypted_aes_key = recipient_public_key
        .oaep_encrypt::<Sha256>(aes_key.as_slice())
        .map_err(|e| HttpError::server_error(format!("RSA-OAEP encrypt failed: {e}")))?;

    Ok(EncryptedPayload {
        encrypted_aes_key,
        encrypted_file,
        nonce: nonce.to_vec(),
    })
}

pub fn decrypt_file(
    encrypted_aes_key: &[u8],
    encrypted_file: &[u8],
    nonce: &[u8],
    recipient_private_key: &PrivateKey,
) -> Result<Vec<u8>, HttpError> {
    let raw_key = recipient_private_key
        .oaep_decrypt::<Sha256>(encrypted_aes_key)
        .map_err(|_| HttpError::bad_request("Failed to decrypt file key"))?;

    let aes_key_bytes: [u8; 32] = raw_key
        .try_into()
        .map_err(|_| HttpError::bad_request("Invalid AES key length"))?;
    let nonce_bytes: [u8; 12] = nonce
        .try_into()
        .map_err(|_| HttpError::bad_request("Invalid nonce length"))?;

    let cipher = Aes256Gcm::new(&Key::<Aes256Gcm>::from(aes_key_bytes));
    let nonce = Nonce::from(nonce_bytes);

    cipher
        .decrypt(&nonce, encrypted_file)
        .map_err(|_| HttpError::bad_request("Failed to decrypt file data"))
}

pub fn generate_rsa_keypair() -> Result<GeneratedKeyPair, HttpError> {
    let private_key = PrivateKey::generate();
    let public_key = private_key.to_public_key();

    let private_key_pem = private_key
        .to_pkcs8_pem(LineEnding::LF)
        .map_err(|e| HttpError::server_error(format!("Failed to encode private key: {e}")))?
        .to_string();

    let public_key_pem = public_key
        .to_public_key_pem(LineEnding::LF)
        .map_err(|e| HttpError::server_error(format!("Failed to encode public key: {e}")))?;

    Ok(GeneratedKeyPair {
        private_key_pem,
        public_key_b64: STANDARD.encode(public_key_pem.as_bytes()),
    })
}

pub fn decode_public_key_b64(public_key_b64: &str) -> Result<PublicKey, HttpError> {
    let pem_bytes = STANDARD
        .decode(public_key_b64)
        .map_err(|_| HttpError::bad_request("Invalid base64 public key"))?;
    let pem = std::str::from_utf8(&pem_bytes)
        .map_err(|_| HttpError::bad_request("Public key is not valid UTF-8"))?;

    PublicKey::from_public_key_pem(pem)
        .map_err(|_| HttpError::bad_request("Invalid PEM public key"))
}

pub fn decode_private_key_pem(private_key_pem: &str) -> Result<PrivateKey, HttpError> {
    PrivateKey::from_pkcs8_pem(private_key_pem)
        .map_err(|e| HttpError::server_error(format!("Invalid stored private key: {e}")))
}
