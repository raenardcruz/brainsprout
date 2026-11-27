use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::error::AppError;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub is_admin: bool,
    pub exp: usize,
}

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("Password hashing failed: {e}")))
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, AppError> {
    let parsed = PasswordHash::new(hash)
        .map_err(|e| AppError::Internal(format!("Invalid password hash: {e}")))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}

pub fn create_jwt(user_id: Uuid, is_admin: bool, secret: &str) -> Result<String, AppError> {
    let exp = (Utc::now() + Duration::days(7)).timestamp() as usize;
    let claims = Claims {
        sub: user_id,
        is_admin,
        exp,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("JWT creation failed: {e}")))
}

pub fn verify_jwt(token: &str, secret: &str) -> Result<Claims, AppError> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map(|data| data.claims)
    .map_err(|_| AppError::Unauthorized("Invalid or expired session".to_string()))
}

fn derive_aes_key(app_key: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(app_key.as_bytes());
    let digest = hasher.finalize();
    let mut key = [0u8; 32];
    key.copy_from_slice(&digest);
    key
}

pub fn encrypt_secret(plaintext: &str, app_key: &str) -> Result<String, AppError> {
    let key = derive_aes_key(app_key);
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| AppError::Internal(format!("Cipher init failed: {e}")))?;
    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|e| AppError::Internal(format!("Secret encryption failed: {e}")))?;

    let mut combined = Vec::with_capacity(12 + ciphertext.len());
    combined.extend_from_slice(&nonce_bytes);
    combined.extend_from_slice(&ciphertext);
    Ok(B64.encode(combined))
}

pub fn decrypt_secret(encoded: &str, app_key: &str) -> Result<String, AppError> {
    let raw = B64
        .decode(encoded)
        .map_err(|e| AppError::Internal(format!("Corrupt encrypted secret: {e}")))?;
    if raw.len() <= 12 {
        return Err(AppError::Internal("Encrypted payload too short".to_string()));
    }
    let (nonce_bytes, ciphertext) = raw.split_at(12);
    let key = derive_aes_key(app_key);
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| AppError::Internal(format!("Cipher init failed: {e}")))?;
    let nonce = Nonce::from_slice(nonce_bytes);
    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| AppError::Internal("Failed to decrypt stored secret".to_string()))?;
    String::from_utf8(plaintext)
        .map_err(|e| AppError::Internal(format!("Invalid UTF-8 in secret: {e}")))
}

pub fn mask_secret(raw: &str) -> String {
    let trimmed = raw.trim();
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 8 {
        "••••".to_string()
    } else {
        let prefix: String = chars[..4].iter().collect();
        let suffix: String = chars[chars.len() - 4..].iter().collect();
        format!("{prefix}••••{suffix}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aes_gcm_roundtrip_and_wrong_key() {
        let secret = "AIzaSyTestSecretKey123456789";
        let encrypted = encrypt_secret(secret, "super-secret-app-key").unwrap();
        assert_ne!(encrypted, secret);
        let decrypted = decrypt_secret(&encrypted, "super-secret-app-key").unwrap();
        assert_eq!(decrypted, secret);
        assert!(decrypt_secret(&encrypted, "wrong-key").is_err());
    }

    #[test]
    fn password_hash_and_verify() {
        let hash = hash_password("my-strong-password").unwrap();
        assert!(verify_password("my-strong-password", &hash).unwrap());
        assert!(!verify_password("wrong-password", &hash).unwrap());
    }

    #[test]
    fn jwt_roundtrip() {
        let uid = Uuid::new_v4();
        let token = create_jwt(uid, true, "jwt-secret").unwrap();
        let claims = verify_jwt(&token, "jwt-secret").unwrap();
        assert_eq!(claims.sub, uid);
        assert!(claims.is_admin);
        assert!(verify_jwt(&token, "bad-secret").is_err());
    }

    #[test]
    fn mask_secret_formats_correctly() {
        assert_eq!(mask_secret("AIzaSyABC1239xQ2"), "AIza••••9xQ2");
        assert_eq!(mask_secret("short"), "••••");
    }
}
