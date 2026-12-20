//! Cryptographic primitives, envelope encryption, PIN verification,
//! and redacted logging for Paisa Saathi.
//!
//! Uses only established, audited crates: Argon2id, AES-256-GCM, HKDF-SHA256,
//! SHA-256, and `zeroize`.

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use hkdf::Hkdf;
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use zeroize::{Zeroize, ZeroizeOnDrop};

pub const KEY_LEN: usize = 32;
pub const NONCE_LEN: usize = 12;
pub const SALT_LEN: usize = 16;

/// Recommended production Argon2id parameters (64 MiB, 3 iterations, 1 lane).
pub const ARGON2_M_COST_KIB: u32 = 65_536;
pub const ARGON2_T_COST: u32 = 3;
pub const ARGON2_P_COST: u32 = 1;

#[derive(Debug, Error)]
pub enum SecurityError {
    #[error("PIN must be at least 4 digits/characters")]
    PinTooShort,
    #[error("invalid PIN or recovery key")]
    InvalidCredentials,
    #[error("key derivation failed")]
    KdfFailed,
    #[error("encryption failed")]
    EncryptFailed,
    #[error("decryption failed")]
    DecryptFailed,
    #[error("malformed keystore metadata")]
    MalformedKeystore,
    #[error("session is locked")]
    SessionLocked,
    #[error("too many failed attempts; wait {0} seconds")]
    RateLimited(u64),
}

/// 256-bit secret key buffer that zeroes itself from memory on drop.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct SecretKey([u8; KEY_LEN]);

impl SecretKey {
    pub fn random() -> Self {
        let mut bytes = [0u8; KEY_LEN];
        OsRng.fill_bytes(&mut bytes);
        Self(bytes)
    }

    pub fn from_bytes(bytes: [u8; KEY_LEN]) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; KEY_LEN] {
        &self.0
    }

    /// Format a 256-bit key as a hex string suitable for SQLCipher raw key pragma.
    pub fn to_sqlcipher_hex(&self) -> String {
        hex::encode(self.0)
    }

    /// Derive a subkey bound to a domain-separation context (e.g. per Locker document).
    pub fn derive_subkey(&self, info: &[u8]) -> Result<SecretKey, SecurityError> {
        let hk = Hkdf::<Sha256>::new(None, &self.0);
        let mut out = [0u8; KEY_LEN];
        hk.expand(info, &mut out).map_err(|_| SecurityError::KdfFailed)?;
        Ok(SecretKey(out))
    }
}

/// One-time printable recovery key generated during initialization (ADR-008).
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct RecoveryKey(String);

impl RecoveryKey {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Persisted keystore metadata (safe to store on disk — contains NO plaintext keys or PINs).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeystoreMetadata {
    pub version: u32,
    pub argon2_m_cost_kib: u32,
    pub argon2_t_cost: u32,
    pub argon2_p_cost: u32,
    pub pin_salt_b64: String,
    pub pin_wrapped_dek_b64: String,
    pub pin_nonce_b64: String,
    pub recovery_wrapped_dek_b64: String,
    pub recovery_nonce_b64: String,
    pub failed_attempts: u32,
    #[serde(default)]
    pub locked_until_epoch_secs: u64,
}

impl KeystoreMetadata {
    /// Initialize a fresh envelope keystore with a random 256-bit DEK wrapped by
    /// both the user's PIN (via Argon2id) and a one-time printable recovery key.
    pub fn initialize(pin: &str) -> Result<(Self, SecretKey, RecoveryKey), SecurityError> {
        Self::initialize_with_params(pin, ARGON2_M_COST_KIB, ARGON2_T_COST, ARGON2_P_COST)
    }

    /// Allows lower memory cost strictly in fast unit tests.
    pub fn initialize_with_params(
        pin: &str,
        m_cost: u32,
        t_cost: u32,
        p_cost: u32,
    ) -> Result<(Self, SecretKey, RecoveryKey), SecurityError> {
        if pin.trim().len() < 4 {
            return Err(SecurityError::PinTooShort);
        }

        let dek = SecretKey::random();

        let mut salt = [0u8; SALT_LEN];
        OsRng.fill_bytes(&mut salt);
        let pin_kek = derive_argon2id_key(pin.as_bytes(), &salt, m_cost, t_cost, p_cost)?;
        let (pin_wrapped, pin_nonce) = wrap_key(&pin_kek, &dek, b"paisa-saathi:dek:pin:v1")?;

        let raw_recovery = SecretKey::random();
        let recovery_b64 = B64.encode(raw_recovery.as_bytes());
        let recovery_kek = raw_recovery.derive_subkey(b"paisa-saathi:recovery-kek:v1")?;
        let (rec_wrapped, rec_nonce) = wrap_key(&recovery_kek, &dek, b"paisa-saathi:dek:recovery:v1")?;

        let meta = Self {
            version: 1,
            argon2_m_cost_kib: m_cost,
            argon2_t_cost: t_cost,
            argon2_p_cost: p_cost,
            pin_salt_b64: B64.encode(salt),
            pin_wrapped_dek_b64: B64.encode(pin_wrapped),
            pin_nonce_b64: B64.encode(pin_nonce),
            recovery_wrapped_dek_b64: B64.encode(rec_wrapped),
            recovery_nonce_b64: B64.encode(rec_nonce),
            failed_attempts: 0,
            locked_until_epoch_secs: 0,
        };
        Ok((meta, dek, RecoveryKey(recovery_b64)))
    }

    /// Verify the PIN and unwrap the DEK.
    pub fn unlock_with_pin(&self, pin: &str) -> Result<SecretKey, SecurityError> {
        let salt = B64.decode(&self.pin_salt_b64).map_err(|_| SecurityError::MalformedKeystore)?;
        let wrapped = B64.decode(&self.pin_wrapped_dek_b64).map_err(|_| SecurityError::MalformedKeystore)?;
        let nonce = B64.decode(&self.pin_nonce_b64).map_err(|_| SecurityError::MalformedKeystore)?;
        let kek = derive_argon2id_key(
            pin.as_bytes(),
            &salt,
            self.argon2_m_cost_kib,
            self.argon2_t_cost,
            self.argon2_p_cost,
        )?;
        unwrap_key(&kek, &wrapped, &nonce, b"paisa-saathi:dek:pin:v1")
            .map_err(|_| SecurityError::InvalidCredentials)
    }

    /// Recover the DEK using the one-time recovery key (no cloud backdoor).
    pub fn unlock_with_recovery_key(&self, recovery_key_b64: &str) -> Result<SecretKey, SecurityError> {
        let raw_bytes = B64.decode(recovery_key_b64.trim()).map_err(|_| SecurityError::InvalidCredentials)?;
        if raw_bytes.len() != KEY_LEN {
            return Err(SecurityError::InvalidCredentials);
        }
        let mut arr = [0u8; KEY_LEN];
        arr.copy_from_slice(&raw_bytes);
        let raw_key = SecretKey::from_bytes(arr);
        let rkek = raw_key.derive_subkey(b"paisa-saathi:recovery-kek:v1")?;
        let wrapped = B64.decode(&self.recovery_wrapped_dek_b64).map_err(|_| SecurityError::MalformedKeystore)?;
        let nonce = B64.decode(&self.recovery_nonce_b64).map_err(|_| SecurityError::MalformedKeystore)?;
        unwrap_key(&rkek, &wrapped, &nonce, b"paisa-saathi:dek:recovery:v1")
            .map_err(|_| SecurityError::InvalidCredentials)
    }

    /// Re-wrap the existing DEK with a new PIN (instant PIN change, zero DB re-encryption).
    pub fn rotate_pin(&mut self, old_pin: &str, new_pin: &str) -> Result<(), SecurityError> {
        if new_pin.trim().len() < 4 {
            return Err(SecurityError::PinTooShort);
        }
        let dek = self.unlock_with_pin(old_pin)?;
        let mut new_salt = [0u8; SALT_LEN];
        OsRng.fill_bytes(&mut new_salt);
        let new_kek = derive_argon2id_key(
            new_pin.as_bytes(),
            &new_salt,
            self.argon2_m_cost_kib,
            self.argon2_t_cost,
            self.argon2_p_cost,
        )?;
        let (wrapped, nonce) = wrap_key(&new_kek, &dek, b"paisa-saathi:dek:pin:v1")?;
        self.pin_salt_b64 = B64.encode(new_salt);
        self.pin_wrapped_dek_b64 = B64.encode(wrapped);
        self.pin_nonce_b64 = B64.encode(nonce);
        self.failed_attempts = 0;
        self.locked_until_epoch_secs = 0;
        Ok(())
    }

    /// Exponential backoff delay (seconds) after consecutive wrong PIN attempts.
    pub fn backoff_seconds(&self) -> u64 {
        match self.failed_attempts {
            0..=3 => 0,
            4 => 5,
            5 => 15,
            6 => 60,
            _ => 300,
        }
    }
}

fn derive_argon2id_key(
    secret: &[u8],
    salt: &[u8],
    m_cost: u32,
    t_cost: u32,
    p_cost: u32,
) -> Result<SecretKey, SecurityError> {
    let params = Params::new(m_cost, t_cost, p_cost, Some(KEY_LEN)).map_err(|_| SecurityError::KdfFailed)?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut out = [0u8; KEY_LEN];
    argon2
        .hash_password_into(secret, salt, &mut out)
        .map_err(|_| SecurityError::KdfFailed)?;
    Ok(SecretKey(out))
}

fn wrap_key(kek: &SecretKey, dek: &SecretKey, aad: &[u8]) -> Result<(Vec<u8>, [u8; NONCE_LEN]), SecurityError> {
    encrypt_bytes(kek, dek.as_bytes(), aad)
}

fn unwrap_key(kek: &SecretKey, ciphertext: &[u8], nonce: &[u8], aad: &[u8]) -> Result<SecretKey, SecurityError> {
    let mut plain = decrypt_bytes(kek, ciphertext, nonce, aad)?;
    if plain.len() != KEY_LEN {
        plain.zeroize();
        return Err(SecurityError::MalformedKeystore);
    }
    let mut arr = [0u8; KEY_LEN];
    arr.copy_from_slice(&plain);
    plain.zeroize();
    Ok(SecretKey(arr))
}

/// Encrypt arbitrary bytes (e.g., Locker document) with AES-256-GCM and AAD binding.
pub fn encrypt_bytes(
    key: &SecretKey,
    plaintext: &[u8],
    aad: &[u8],
) -> Result<(Vec<u8>, [u8; NONCE_LEN]), SecurityError> {
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key.as_bytes()));
    let mut nonce_bytes = [0u8; NONCE_LEN];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, Payload { msg: plaintext, aad })
        .map_err(|_| SecurityError::EncryptFailed)?;
    Ok((ciphertext, nonce_bytes))
}

/// Decrypt bytes encrypted by `encrypt_bytes`, verifying authentication tag and AAD.
pub fn decrypt_bytes(
    key: &SecretKey,
    ciphertext: &[u8],
    nonce_bytes: &[u8],
    aad: &[u8],
) -> Result<Vec<u8>, SecurityError> {
    if nonce_bytes.len() != NONCE_LEN {
        return Err(SecurityError::MalformedKeystore);
    }
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key.as_bytes()));
    let nonce = Nonce::from_slice(nonce_bytes);
    cipher
        .decrypt(nonce, Payload { msg: ciphertext, aad })
        .map_err(|_| SecurityError::DecryptFailed)
}

/// Compute lowercase hex SHA-256 content fingerprint (FR-57).
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

/// Structured audit/diagnostic log entry containing ONLY allow-listed non-sensitive fields.
#[derive(Debug, Clone, Serialize)]
pub struct SafeLogEvent {
    pub event_code: &'static str,
    pub module: &'static str,
    pub status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_keystore_roundtrip_and_wrong_pin_rejected() {
        let (meta, dek, rec) = KeystoreMetadata::initialize_with_params("482910", 8_192, 1, 1).unwrap();
        let unwrapped = meta.unlock_with_pin("482910").unwrap();
        assert_eq!(unwrapped.as_bytes(), dek.as_bytes());
        assert!(meta.unlock_with_pin("000000").is_err());

        let recovered = meta.unlock_with_recovery_key(rec.as_str()).unwrap();
        assert_eq!(recovered.as_bytes(), dek.as_bytes());
        assert!(meta.unlock_with_recovery_key("invalid-key").is_err());
    }

    #[test]
    fn pin_rotation_preserves_dek_and_invalidates_old_pin() {
        let (mut meta, dek, _) = KeystoreMetadata::initialize_with_params("1234", 8_192, 1, 1).unwrap();
        meta.rotate_pin("1234", "987654").unwrap();
        assert!(meta.unlock_with_pin("1234").is_err());
        assert_eq!(meta.unlock_with_pin("987654").unwrap().as_bytes(), dek.as_bytes());
    }

    #[test]
    fn locker_blob_aad_prevents_swapping() {
        let dek = SecretKey::random();
        let doc_key = dek.derive_subkey(b"locker:doc-1").unwrap();
        let (ct, nonce) = encrypt_bytes(&doc_key, b"synthetic FD certificate", b"profile-a|doc-1").unwrap();
        let pt = decrypt_bytes(&doc_key, &ct, &nonce, b"profile-a|doc-1").unwrap();
        assert_eq!(pt, b"synthetic FD certificate");
        // Swapping AAD (wrong profile or doc) must fail authentication
        assert!(decrypt_bytes(&doc_key, &ct, &nonce, b"profile-b|doc-1").is_err());
    }

    #[test]
    fn backoff_increases_after_repeated_failures() {
        let (mut meta, _, _) = KeystoreMetadata::initialize_with_params("1234", 8_192, 1, 1).unwrap();
        assert_eq!(meta.backoff_seconds(), 0);
        meta.failed_attempts = 4;
        assert_eq!(meta.backoff_seconds(), 5);
        meta.failed_attempts = 7;
        assert_eq!(meta.backoff_seconds(), 300);
    }
}
