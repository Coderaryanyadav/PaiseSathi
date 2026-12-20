//! Phase 23 — Failure-Injection & Recovery Test Suite.
//!
//! Verifies that realistic failure modes fail loudly and safely without
//! silently corrupting, wiping, or duplicating financial records.

use ps_engine::ipc::{IpcService, UploadFilePayload};
use ps_engine::PaisaEngine;
use ps_security::KeystoreMetadata;
use tempfile::tempdir;

#[test]
fn corrupted_database_file_fails_cleanly_without_silent_reset() {
    let dir = tempdir().unwrap();
    let mut engine = PaisaEngine::open_dir(dir.path()).unwrap();
    engine
        .initialize_first_run_with_kdf("482910", "Asha", "en", 8_192, 1, 1)
        .unwrap();
    engine.lock();

    // Corrupt encrypted database bytes on disk.
    let db_path = dir.path().join("paisa_saathi.db");
    std::fs::write(&db_path, b"corrupted-not-sqlcipher-data").unwrap();

    // Unlock must return Err — never panic and never silently overwrite with an empty DB.
    assert!(engine.unlock("482910").is_err());
    assert!(!engine.is_unlocked());
    assert_eq!(std::fs::read(&db_path).unwrap(), b"corrupted-not-sqlcipher-data");
}

#[test]
fn malformed_keystore_json_fails_cleanly_on_startup() {
    let dir = tempdir().unwrap();
    std::fs::write(dir.path().join("keystore.json"), b"{ not valid json").unwrap();
    assert!(PaisaEngine::open_dir(dir.path()).is_err());
}

#[test]
fn recovery_key_unwraps_dek_when_pin_is_forgotten() {
    let (meta, dek, recovery) = KeystoreMetadata::initialize_with_params("918273", 8_192, 1, 1).unwrap();
    assert!(meta.unlock_with_pin("000000").is_err());
    assert!(meta.unlock_with_recovery_key("wrong-recovery").is_err());
    let recovered = meta.unlock_with_recovery_key(recovery.as_str()).unwrap();
    assert_eq!(recovered.as_bytes(), dek.as_bytes());
}

#[test]
fn batch_upload_isolates_corrupt_and_empty_files_without_stopping_valid_ones() {
    let dir = tempdir().unwrap();
    let mut svc = IpcService::open(dir.path()).unwrap();
    svc.engine
        .initialize_first_run_with_kdf("482910", "Asha", "en", 8_192, 1, 1)
        .unwrap();
    svc.lock();
    svc.unlock("482910").unwrap();

    let good_csv = b"Date,Narration,Debit,Credit,Balance\n01/04/2025,Pension,,50000,50000\n".to_vec();
    let res = svc
        .ingest_files(vec![
            UploadFilePayload { filename: "empty.pdf".into(), bytes: vec![], password: None },
            UploadFilePayload { filename: "good.csv".into(), bytes: good_csv, password: None },
            UploadFilePayload { filename: "broken.pdf".into(), bytes: b"%PDF-bad".to_vec(), password: None },
        ])
        .unwrap();

    assert_eq!(res.len(), 3);
    assert_eq!(res[0].status, "error");
    assert_eq!(res[1].status, "imported");
    assert_eq!(res[1].saved_txn_count, 1);
    assert_eq!(res[1].record_count, 1);
    assert_eq!(res[2].status, "error");
}

#[test]
fn tampered_encrypted_backup_ciphertext_is_rejected_by_aead() {
    let dir = tempdir().unwrap();
    let mut svc = IpcService::open(dir.path()).unwrap();
    let _ = &mut svc;
    let payload = br#"{"backup":"synthetic","total_paise":100000}"#;
    let mut bundle = ps_family::transfer::export_encrypted_bundle_with_kdf(
        "backup-pass",
        payload,
        8_192,
        1,
        1,
    )
    .unwrap();
    // Flip one bit of ciphertext.
    bundle.ciphertext[0] ^= 0x01;
    assert!(ps_family::transfer::import_encrypted_bundle("backup-pass", &bundle).is_err());
    let _ = dir;
}
