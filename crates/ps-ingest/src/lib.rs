//! Offline multi-file batch ingestion engine (FR-1, FR-3, FR-4, SC-1, SC-2).
//!
//! Guarantees:
//! - Enforces batch file-count, batch-size, per-file-size, and page limits.
//! - Computes SHA-256 fingerprints to skip already-seen files without re-parsing.
//! - Supports pause and resume at file boundaries.
//! - Isolates every damaged, corrupt, or password-protected file so other files proceed.

use ps_extract::file_readers::FileReadError;
use ps_extract::model::ExtractedDocument;
use ps_rules::MatchingThresholds;
use ps_security::sha256_hex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::panic::{catch_unwind, AssertUnwindSafe};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum BatchError {
    #[error("batch exceeds file count limit ({count} > {limit})")]
    TooManyFiles { count: usize, limit: usize },
    #[error("batch exceeds total size limit ({mb} MB > {limit_mb} MB)")]
    BatchTooLarge { mb: usize, limit_mb: usize },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileItemStatus {
    Queued,
    Reading,
    NeedsPassword,
    NeedsReview,
    Duplicate { sha256_hex: String },
    Error { message: String },
}

#[derive(Debug, Clone)]
pub struct QueuedFile {
    pub filename: String,
    pub bytes: Vec<u8>,
    pub password: Option<String>,
    pub sha256_hex: String,
    pub status: FileItemStatus,
    pub extracted: Option<ExtractedDocument>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchProgress {
    pub total: usize,
    pub processed: usize,
    pub remaining: usize,
    pub needs_password: usize,
    pub duplicates: usize,
    pub errors: usize,
    pub paused: bool,
}

pub struct IngestionBatch {
    pub items: Vec<QueuedFile>,
    pub seen_fingerprints: HashSet<String>,
    pub paused: bool,
    limits: MatchingThresholds,
    cursor: usize,
}

impl IngestionBatch {
    pub fn new(
        files: Vec<(String, Vec<u8>)>,
        existing_fingerprints: HashSet<String>,
        limits: MatchingThresholds,
    ) -> Result<Self, BatchError> {
        let max_files = limits.max_files_per_batch as usize;
        if files.len() > max_files {
            return Err(BatchError::TooManyFiles {
                count: files.len(),
                limit: max_files,
            });
        }
        let total_bytes: usize = files.iter().map(|(_, b)| b.len()).sum();
        let max_batch_bytes = (limits.max_batch_mb as usize) * 1024 * 1024;
        if total_bytes > max_batch_bytes {
            return Err(BatchError::BatchTooLarge {
                mb: total_bytes / (1024 * 1024),
                limit_mb: limits.max_batch_mb as usize,
            });
        }

        let items = files
            .into_iter()
            .map(|(filename, bytes)| {
                let sha = sha256_hex(&bytes);
                QueuedFile {
                    filename,
                    bytes,
                    password: None,
                    sha256_hex: sha,
                    status: FileItemStatus::Queued,
                    extracted: None,
                }
            })
            .collect();

        Ok(Self {
            items,
            seen_fingerprints: existing_fingerprints,
            paused: false,
            limits,
            cursor: 0,
        })
    }

    pub fn pause(&mut self) {
        self.paused = true;
    }

    pub fn resume(&mut self) {
        self.paused = false;
    }

    pub fn supply_password(&mut self, index: usize, password: String) {
        if let Some(item) = self.items.get_mut(index) {
            item.password = Some(password);
            item.status = FileItemStatus::Queued;
            if index < self.cursor {
                self.cursor = index;
            }
        }
    }

    /// Process the next queued file (if not paused). Returns `true` if work was done.
    pub fn process_next(&mut self) -> bool {
        if self.paused {
            return false;
        }
        while self.cursor < self.items.len() {
            let idx = self.cursor;
            self.cursor += 1;

            if !matches!(self.items[idx].status, FileItemStatus::Queued) {
                continue;
            }

            let max_file_bytes = (self.limits.max_file_mb as usize) * 1024 * 1024;
            if self.items[idx].bytes.len() > max_file_bytes {
                self.items[idx].status = FileItemStatus::Error {
                    message: format!("File exceeds {} MB limit.", self.limits.max_file_mb),
                };
                return true;
            }

            let sha = self.items[idx].sha256_hex.clone();
            if self.seen_fingerprints.contains(&sha) {
                self.items[idx].status = FileItemStatus::Duplicate { sha256_hex: sha };
                return true;
            }

            self.items[idx].status = FileItemStatus::Reading;
            let filename = self.items[idx].filename.clone();
            let bytes = self.items[idx].bytes.clone();
            let password = self.items[idx].password.clone();
            let max_pages = self.limits.max_pages_per_file as usize;

            let outcome = catch_unwind(AssertUnwindSafe(|| {
                ps_extract::extract_document(&filename, &bytes, password.as_deref(), max_pages)
            }));

            match outcome {
                Ok(Ok(doc)) => {
                    self.seen_fingerprints.insert(sha);
                    self.items[idx].extracted = Some(doc);
                    self.items[idx].status = FileItemStatus::NeedsReview;
                }
                Ok(Err(FileReadError::PasswordRequired)) => {
                    self.items[idx].status = FileItemStatus::NeedsPassword;
                }
                Ok(Err(FileReadError::InvalidPassword)) => {
                    self.items[idx].status = FileItemStatus::NeedsPassword;
                }
                Ok(Err(err)) => {
                    self.items[idx].status = FileItemStatus::Error {
                        message: err.to_string(),
                    };
                }
                Err(_) => {
                    self.items[idx].status = FileItemStatus::Error {
                        message: "Unexpected parser failure; file skipped safely.".into(),
                    };
                }
            }
            return true;
        }
        false
    }

    pub fn process_all(&mut self) {
        while self.process_next() {}
    }

    pub fn progress(&self) -> BatchProgress {
        let total = self.items.len();
        let mut processed = 0;
        let mut needs_password = 0;
        let mut duplicates = 0;
        let mut errors = 0;
        for item in &self.items {
            match item.status {
                FileItemStatus::Queued | FileItemStatus::Reading => {}
                FileItemStatus::NeedsReview => processed += 1,
                FileItemStatus::NeedsPassword => {
                    processed += 1;
                    needs_password += 1;
                }
                FileItemStatus::Duplicate { .. } => {
                    processed += 1;
                    duplicates += 1;
                }
                FileItemStatus::Error { .. } => {
                    processed += 1;
                    errors += 1;
                }
            }
        }
        BatchProgress {
            total,
            processed,
            remaining: total.saturating_sub(processed),
            needs_password,
            duplicates,
            errors,
            paused: self.paused,
        }
    }
}
