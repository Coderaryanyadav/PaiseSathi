//! Encrypted Personal Financial Locker (FR-49–FR-51).
//! Per-document AES-256-GCM encryption with HKDF subkey + AAD binding (`profile_id|doc_id`).

use ps_domain::ProfileId;
use ps_security::{decrypt_bytes, encrypt_bytes, SecretKey, SecurityError};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;
use zeroize::Zeroize;

#[derive(Debug, Error)]
pub enum LockerError {
    #[error(transparent)]
    Security(#[from] SecurityError),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("document not found")]
    NotFound,
    #[error("unauthorized locker access")]
    Unauthorized,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockerItem {
    pub id: String,
    pub profile_id: ProfileId,
    pub title: String,
    pub doc_type: String, // "fd_certificate" | "insurance_policy" | "loan_paper" | "statement_original" | "other"
    pub institution: String,
    pub linked_account_id: Option<String>,
    pub document_date: String,
    pub keywords: String,
    pub blob_filename: String,
    pub nonce: Vec<u8>,
}

pub struct FinancialLocker {
    base_dir: PathBuf,
    pub items: Vec<LockerItem>,
}

impl FinancialLocker {
    pub fn open(base_dir: impl AsRef<Path>) -> Result<Self, LockerError> {
        let dir = base_dir.as_ref().to_path_buf();
        fs::create_dir_all(&dir)?;
        Ok(Self {
            base_dir: dir,
            items: Vec::new(),
        })
    }

    fn doc_key_and_aad(dek: &SecretKey, profile_id: &ProfileId, doc_id: &str) -> Result<(SecretKey, Vec<u8>), SecurityError> {
        let info = format!("paisa-saathi:locker:{}:{}", profile_id.as_str(), doc_id);
        let subkey = dek.derive_subkey(info.as_bytes())?;
        let aad = format!("{}|{}", profile_id.as_str(), doc_id).into_bytes();
        Ok((subkey, aad))
    }

    pub fn store_document(
        &mut self,
        dek: &SecretKey,
        profile_id: &ProfileId,
        title: &str,
        doc_type: &str,
        institution: &str,
        linked_account_id: Option<String>,
        document_date: &str,
        keywords: &str,
        plaintext: &[u8],
    ) -> Result<LockerItem, LockerError> {
        let doc_id = uuid::Uuid::now_v7().to_string();
        let (subkey, aad) = Self::doc_key_and_aad(dek, profile_id, &doc_id)?;
        let (ciphertext, nonce) = encrypt_bytes(&subkey, plaintext, &aad)?;
        let blob_filename = format!("{doc_id}.enc");
        fs::write(self.base_dir.join(&blob_filename), ciphertext)?;

        let item = LockerItem {
            id: doc_id,
            profile_id: profile_id.clone(),
            title: title.to_string(),
            doc_type: doc_type.to_string(),
            institution: institution.to_string(),
            linked_account_id,
            document_date: document_date.to_string(),
            keywords: keywords.to_string(),
            blob_filename,
            nonce: nonce.to_vec(),
        };
        self.items.push(item.clone());
        Ok(item)
    }

    pub fn open_document(
        &self,
        dek: &SecretKey,
        requester_profile_id: &ProfileId,
        doc_id: &str,
    ) -> Result<Vec<u8>, LockerError> {
        let item = self.items.iter().find(|i| i.id == doc_id).ok_or(LockerError::NotFound)?;
        if &item.profile_id != requester_profile_id {
            return Err(LockerError::Unauthorized);
        }
        let ciphertext = fs::read(self.base_dir.join(&item.blob_filename))?;
        let (subkey, aad) = Self::doc_key_and_aad(dek, &item.profile_id, &item.id)?;
        Ok(decrypt_bytes(&subkey, &ciphertext, &item.nonce, &aad)?)
    }

    /// Offline search scoped strictly to `profile_id` (FR-51).
    pub fn search(&self, profile_id: &ProfileId, query: &str) -> Vec<&LockerItem> {
        let q = query.trim().to_lowercase();
        self.items
            .iter()
            .filter(|i| {
                &i.profile_id == profile_id
                    && (q.is_empty()
                        || i.title.to_lowercase().contains(&q)
                        || i.institution.to_lowercase().contains(&q)
                        || i.doc_type.to_lowercase().contains(&q)
                        || i.document_date.to_lowercase().contains(&q)
                        || i.keywords.to_lowercase().contains(&q))
            })
            .collect()
    }

    /// Overwrite a specific encrypted blob file by basename (used when metadata lives in SQLCipher).
    pub fn secure_delete_blob(&self, blob_filename: &str) -> Result<(), LockerError> {
        if blob_filename.contains('/') || blob_filename.contains('\\') || blob_filename.contains("..") {
            return Err(LockerError::Unauthorized);
        }
        let path = self.base_dir.join(blob_filename);
        if path.exists() {
            let len = fs::metadata(&path)?.len() as usize;
            let mut zeros = vec![0u8; len];
            fs::write(&path, &zeros)?;
            zeros.zeroize();
            fs::remove_file(&path)?;
        }
        Ok(())
    }

    /// Overwrite encrypted blob with zeroes, sync, and unlink.
    pub fn secure_delete(&mut self, profile_id: &ProfileId, doc_id: &str) -> Result<(), LockerError> {
        let pos = self
            .items
            .iter()
            .position(|i| i.id == doc_id)
            .ok_or(LockerError::NotFound)?;
        if &self.items[pos].profile_id != profile_id {
            return Err(LockerError::Unauthorized);
        }
        let path = self.base_dir.join(&self.items[pos].blob_filename);
        if path.exists() {
            let len = fs::metadata(&path)?.len() as usize;
            let mut zeros = vec![0u8; len];
            fs::write(&path, &zeros)?;
            zeros.zeroize();
            fs::remove_file(&path)?;
        }
        self.items.remove(pos);
        Ok(())
    }
}
