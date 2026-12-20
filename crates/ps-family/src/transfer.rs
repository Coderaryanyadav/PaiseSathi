//! Local-only encrypted family data transfer envelope (FR-48, FR-54).
//! Zero cloud, zero network.

use ps_security::{decrypt_bytes, encrypt_bytes, KeystoreMetadata, SecurityError};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum TransferError {
    #[error(transparent)]
    Security(#[from] SecurityError),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedTransferBundle {
    pub version: u32,
    pub keystore: KeystoreMetadata,
    pub nonce: Vec<u8>,
    pub ciphertext: Vec<u8>,
}

const TRANSFER_AAD: &[u8] = b"paisa-saathi:local-transfer:v1";

pub fn export_encrypted_bundle(passphrase: &str, payload: &[u8]) -> Result<EncryptedTransferBundle, TransferError> {
    export_encrypted_bundle_with_kdf(
        passphrase,
        payload,
        ps_security::ARGON2_M_COST_KIB,
        ps_security::ARGON2_T_COST,
        ps_security::ARGON2_P_COST,
    )
}

/// Configurable KDF cost strictly for fast automated tests.
pub fn export_encrypted_bundle_with_kdf(
    passphrase: &str,
    payload: &[u8],
    m_cost: u32,
    t_cost: u32,
    p_cost: u32,
) -> Result<EncryptedTransferBundle, TransferError> {
    let (keystore, dek, _) = KeystoreMetadata::initialize_with_params(passphrase, m_cost, t_cost, p_cost)?;
    let (ciphertext, nonce) = encrypt_bytes(&dek, payload, TRANSFER_AAD)?;
    Ok(EncryptedTransferBundle {
        version: 1,
        keystore,
        nonce: nonce.to_vec(),
        ciphertext,
    })
}

pub fn import_encrypted_bundle(passphrase: &str, bundle: &EncryptedTransferBundle) -> Result<Vec<u8>, TransferError> {
    let dek = bundle.keystore.unlock_with_pin(passphrase)?;
    Ok(decrypt_bytes(&dek, &bundle.ciphertext, &bundle.nonce, TRANSFER_AAD)?)
}
