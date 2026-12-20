//! Phase 12 IPC integration & security tests exercising every desktop command offline.

use ps_domain::{AccountType, RecordKind, TextSize, ViewMode};
use ps_engine::ipc::{
    AddReminderRequest, AskRequest, CreateAccountRequest, IpcService, UpdatePrefsRequest,
    UploadFilePayload,
};
use ps_query::AnswerStatus;
use std::time::Duration;
use tempfile::tempdir;

fn init_test_service() -> (tempfile::TempDir, IpcService, String) {
    let dir = tempdir().unwrap();
    let mut svc = IpcService::open(dir.path()).unwrap();
    // Use fast KDF params directly via engine for test speed.
    let (profile, _rec) = svc
        .engine
        .initialize_first_run_with_kdf("482910", "Shanti Devi", "en", 8_192, 1, 1)
        .unwrap();
    // Touch activity clock cleanly via unlock.
    svc.lock();
    svc.unlock("482910").unwrap();
    (dir, svc, profile.id.as_str().to_string())
}

#[test]
fn unauthorized_calls_and_session_expiry_are_rejected() {
    let dir = tempdir().unwrap();
    let mut svc = IpcService::open(dir.path()).unwrap();
    assert_eq!(svc.list_profiles().unwrap_err().code, "SESSION_LOCKED");
    assert_eq!(svc.list_rules().unwrap_err().code, "SESSION_LOCKED");

    let (profile, _) = svc
        .engine
        .initialize_first_run_with_kdf("482910", "Asha", "en", 8_192, 1, 1)
        .unwrap();
    svc.lock();
    svc.unlock("482910").unwrap();

    // Force expiry using zero TTL.
    svc.session_ttl = Duration::ZERO;
    std::thread::sleep(Duration::from_millis(5));
    assert_eq!(svc.list_accounts(profile.id.as_str()).unwrap_err().code, "SESSION_EXPIRED");
    assert!(!svc.status().unlocked);

    // Unauthorized cross-profile ID must be rejected server-side.
    svc.session_ttl = Duration::from_secs(60);
    svc.unlock("482910").unwrap();
    assert_eq!(svc.list_accounts("other-profile-id").unwrap_err().code, "UNAUTHORIZED_PROFILE");
    assert_eq!(svc.list_transactions("other-profile-id").unwrap_err().code, "UNAUTHORIZED_PROFILE");
    assert_eq!(svc.list_reminders("other-profile-id").unwrap_err().code, "UNAUTHORIZED_PROFILE");
    assert_eq!(svc.search_locker("other-profile-id", "fd").unwrap_err().code, "UNAUTHORIZED_PROFILE");
}

#[test]
fn path_traversal_invalid_inputs_and_duplicate_ingest_rejected() {
    let (_dir, mut svc, pid) = init_test_service();

    // Path traversal blocked!
    let bad_path = svc.ingest_files(vec![UploadFilePayload {
        filename: "../../etc/passwd".into(),
        bytes: b"x".to_vec(),
        password: None,
    }]);
    assert_eq!(bad_path.unwrap_err().code, "INVALID_FILENAME");

    // Bad last4 blocked!
    let bad_acct = svc.create_account(CreateAccountRequest {
        profile_id: pid.clone(),
        institution: "SBI".into(),
        display_name: "Savings".into(),
        last4: "1234567890".into(),
        account_type: AccountType::Savings,
        latest_value_paise: Some(1_000_000),
        record_kind: RecordKind::Statement,
    });
    assert_eq!(bad_acct.unwrap_err().code, "INVALID_LAST4");

    // Duplicate file detected cleanly across batch calls.
    let csv = b"Date,Narration,Debit,Credit,Balance\n01/04/2025,Pension,,50000,50000\n".to_vec();
    let r1 = svc
        .ingest_files(vec![UploadFilePayload {
            filename: "sbi.csv".into(),
            bytes: csv.clone(),
            password: None,
        }])
        .unwrap();
    assert_eq!(r1[0].status, "imported");
    assert_eq!(r1[0].saved_txn_count, 1);
    assert_eq!(svc.list_transactions(&pid).unwrap().len(), 1);
    let r2 = svc
        .ingest_files(vec![UploadFilePayload {
            filename: "sbi_copy.csv".into(),
            bytes: csv,
            password: None,
        }])
        .unwrap();
    assert_eq!(r2[0].status, "duplicate");

    // Two distinct accounts at the same institution with different last4 must NOT collide.
    let csv_a = b"Date,Narration,Debit,Credit,Balance\n02/04/2025,Salary,,10000,10000\n".to_vec();
    let csv_b = b"Date,Narration,Debit,Credit,Balance\n02/04/2025,Pension,,20000,20000\n".to_vec();
    let ra = svc
        .ingest_files(vec![UploadFilePayload {
            filename: "sbi_savings_4101_fy2025.csv".into(),
            bytes: csv_a,
            password: None,
        }])
        .unwrap();
    let rb = svc
        .ingest_files(vec![UploadFilePayload {
            filename: "sbi_savings_9988_fy2025.csv".into(),
            bytes: csv_b,
            password: None,
        }])
        .unwrap();
    assert_eq!(ra[0].status, "imported");
    assert_eq!(rb[0].status, "imported");
    assert_ne!(ra[0].saved_account_id, rb[0].saved_account_id);
}

#[test]
fn full_desktop_ipc_roundtrip_and_restart_persistence() {
    let (dir, mut svc, pid) = init_test_service();

    // Create account + reminder + ask question + update/undo prefs.
    svc.create_account(CreateAccountRequest {
        profile_id: pid.clone(),
        institution: "SBI".into(),
        display_name: "Pension Account".into(),
        last4: "4321".into(),
        account_type: AccountType::Savings,
        latest_value_paise: Some(25_000_000), // ₹2,50,000
        record_kind: RecordKind::Statement,
    })
    .unwrap();

    let rem = svc
        .add_reminder(AddReminderRequest {
            title: "Insurance Premium".into(),
            due_date: chrono::Utc::now().date_naive().format("%Y-%m-%d").to_string(),
            amount_paise: Some(1_200_000),
            recurrence: Some("yearly".into()),
        })
        .unwrap();
    let toggled = svc.toggle_reminder_done(&rem.id).unwrap();
    assert_eq!(toggled.status, ps_calc::calendar::ReminderStatus::Done);

    let snap = svc.get_snapshot(&pid, "en", "April 2025").unwrap();
    assert_eq!(snap.kpis.net_worth.amount_paise, Some(ps_domain::MoneyPaise(25_000_000)));

    let ans = svc
        .ask_question(AskRequest {
            profile_id: pid.clone(),
            question: "What is my net worth?".into(),
            period_label: "April 2025".into(),
        })
        .unwrap();
    assert_eq!(ans.status, AnswerStatus::Answered);
    assert!(ans.direct_answer.contains("₹2,50,000"));

    let (_p, ug) = svc
        .update_preferences(UpdatePrefsRequest {
            profile_id: pid.clone(),
            preferred_lang: "hi".into(),
            view_mode: ViewMode::Detailed,
            text_size: TextSize::ExtraLarge,
        })
        .unwrap();
    let restored = svc.undo_preferences(&pid, &ug).unwrap();
    assert_eq!(restored.preferred_lang, "en");

    // Simulate full application restart & confirm encrypted persistence!
    drop(svc);
    let mut reopened = IpcService::open(dir.path()).unwrap();
    assert!(reopened.status().initialized);
    assert!(!reopened.status().unlocked);
    reopened.unlock("482910").unwrap();
    assert_eq!(reopened.list_accounts(&pid).unwrap().len(), 1);
}

#[test]
fn locker_rules_manual_cash_and_family_persist_across_restart() {
    use ps_engine::ipc::{LockerStoreRequest, ManualCashEntryRequest, SaveRuleRequest};
    let (dir, mut svc, pid) = init_test_service();

    // Manual cash entry rejects foreign/nonexistent account_id.
    let bad_cash = svc.record_manual_cash_entry(ManualCashEntryRequest {
        profile_id: pid.clone(),
        account_id: Some("foreign-acct-999".into()),
        txn_date: "2025-04-10".into(),
        description: "Vegetables".into(),
        amount_paise: -45_000,
        category: "household".into(),
    });
    assert_eq!(bad_cash.unwrap_err().code, "UNAUTHORIZED_ACCOUNT");

    // Manual cash entry with auto Cash Wallet succeeds & tags entered_by_you.
    let cash = svc
        .record_manual_cash_entry(ManualCashEntryRequest {
            profile_id: pid.clone(),
            account_id: None,
            txn_date: "2025-04-10".into(),
            description: "Apollo Pharmacy".into(),
            amount_paise: -120_000,
            category: "medical".into(),
        })
        .unwrap();
    assert_eq!(cash.record_kind, "entered_by_you");

    // Save custom rule & store encrypted Locker item.
    let updated_rules = svc
        .save_rule(SaveRuleRequest {
            id: None,
            priority: 5,
            enabled: true,
            keyword: "apollo".into(),
            target_category: "medical".into(),
        })
        .unwrap();
    assert!(updated_rules.iter().any(|r| r.keyword == "apollo"));

    let lk_item = svc
        .store_locker_item(LockerStoreRequest {
            profile_id: pid.clone(),
            title: "SBI FD 9012".into(),
            doc_type: "fd_certificate".into(),
            institution: "SBI".into(),
            document_date: "2025-04-01".into(),
            keywords: "senior fd".into(),
            bytes: b"PDF-CONTENT-SYNTHETIC".to_vec(),
        })
        .unwrap();

    // Family profile creation + 6-profile cap.
    for i in 1..=5 {
        svc.add_family_profile(&format!("Member {i}"), "hi").unwrap();
    }
    assert_eq!(svc.add_family_profile("Overflow", "en").unwrap_err().code, "PROFILE_LIMIT");

    // Zero plaintext metadata files must exist on disk (all in encrypted SQLCipher).
    assert!(!dir.path().join("custom_rules.json").exists());
    assert!(!dir.path().join("locker/locker_index.json").exists());
    let enc_blob = dir.path().join(format!("locker/{}.enc", lk_item.id));
    assert!(enc_blob.exists());

    // Simulate full restart and verify ALL 4 features persisted cleanly in SQLCipher.
    drop(svc);
    let mut reopened = IpcService::open(dir.path()).unwrap();
    reopened.unlock("482910").unwrap();
    assert_eq!(reopened.list_transactions(&pid).unwrap().len(), 1);
    assert!(reopened.list_rules().unwrap().iter().any(|r| r.keyword == "apollo"));
    let lk_list = reopened.list_locker_items(&pid, "SBI").unwrap();
    assert_eq!(lk_list.len(), 1);
    assert_eq!(lk_list[0].id, lk_item.id);
    assert_eq!(reopened.list_family_profiles().unwrap().len(), 6);

    // Secure delete after restart must remove BOTH SQLCipher metadata AND encrypted blob on disk.
    reopened.delete_locker_item(&pid, &lk_item.id).unwrap();
    assert!(!enc_blob.exists());
    drop(reopened);
    let mut reopened2 = IpcService::open(dir.path()).unwrap();
    reopened2.unlock("482910").unwrap();
    assert!(reopened2.list_locker_items(&pid, "").unwrap().is_empty());
}
