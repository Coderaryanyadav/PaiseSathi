//! Phase 7 Security & Functional Verification Suite.

use ps_domain::{AccountType, MoneyPaise};
use ps_family::family::{ConsentScope, FamilyAccountView, FamilyError, FamilyRegistry};
use ps_family::locker::FinancialLocker;
use ps_family::transfer::{export_encrypted_bundle, export_encrypted_bundle_with_kdf, import_encrypted_bundle};
use ps_security::SecretKey;
use tempfile::tempdir;

#[test]
fn enforces_6_profile_limit_and_consent_isolation_and_joint_dedup() {
    let mut reg = FamilyRegistry::default();
    let p1 = reg.add_member("Asha", true).unwrap();
    let p2 = reg.add_member("Mohan", true).unwrap();
    let p3 = reg.add_member("Priya", false).unwrap();
    let _p4 = reg.add_member("Rohan", false).unwrap();
    let _p5 = reg.add_member("Neha", false).unwrap();
    let _p6 = reg.add_member("Kabir", false).unwrap();
    assert_eq!(reg.add_member("Extra", false).unwrap_err(), FamilyError::ProfileLimitReached);

    // Unauthorized access without consent MUST fail.
    assert_eq!(
        reg.require_access(&p2.id, &p1.id, ConsentScope::ViewCombined).unwrap_err(),
        FamilyError::ConsentRequired
    );

    let accounts = vec![
        FamilyAccountView { owner_id: p1.id.clone(), owner_name: "Asha".into(), institution: "SBI".into(), last4: "1111".into(), account_type: AccountType::Savings, balance_paise: MoneyPaise(5_000_000) },
        // Joint FD held by both Asha and Mohan — MUST be counted ONCE when both consented!
        FamilyAccountView { owner_id: p1.id.clone(), owner_name: "Asha".into(), institution: "HDFC".into(), last4: "9999".into(), account_type: AccountType::Fd, balance_paise: MoneyPaise(20_000_000) },
        FamilyAccountView { owner_id: p2.id.clone(), owner_name: "Mohan".into(), institution: "HDFC".into(), last4: "9999".into(), account_type: AccountType::Fd, balance_paise: MoneyPaise(20_000_000) },
        // Priya has NOT consented — MUST NEVER leak into Asha's combined view!
        FamilyAccountView { owner_id: p3.id.clone(), owner_name: "Priya".into(), institution: "ICICI".into(), last4: "7777".into(), account_type: AccountType::Savings, balance_paise: MoneyPaise(99_999_000) },
    ];

    // Before Mohan grants consent: only Asha's own accounts visible.
    let before = reg.build_combined_overview(&p1.id, &accounts);
    assert_eq!(before.included_profile_ids.len(), 1);
    assert_eq!(before.net_worth_paise, MoneyPaise(25_000_000));

    // Grant consent: Mohan joins combined view; joint FD counted ONCE (25,000,000, NOT 45,000,000!).
    let cid = reg.grant_consent(&p2.id, &p1.id, ConsentScope::ViewCombined, "2026-12-21T00:00:00Z").unwrap();
    let after = reg.build_combined_overview(&p1.id, &accounts);
    assert_eq!(after.included_profile_ids.len(), 2);
    assert_eq!(after.joint_accounts_counted_once.len(), 1);
    assert_eq!(after.net_worth_paise, MoneyPaise(25_000_000));

    // Withdraw consent: Mohan immediately excluded again; audit log records grant + revoke.
    reg.revoke_consent(&cid, "2026-12-21T01:00:00Z").unwrap();
    let revoked = reg.build_combined_overview(&p1.id, &accounts);
    assert_eq!(revoked.included_profile_ids.len(), 1);
    assert_eq!(reg.audit_log.len(), 2);

    // Delete profile removes member cleanly.
    reg.remove_member(&p3.id, "2026-12-21T02:00:00Z").unwrap();
    assert_eq!(reg.members.len(), 5);
}

#[test]
fn locker_encryption_pin_isolation_search_and_secure_delete() {
    let dir = tempdir().unwrap();
    let mut locker = FinancialLocker::open(dir.path()).unwrap();
    let dek = SecretKey::random();
    let wrong_dek = SecretKey::random();
    let p1 = ps_domain::ProfileId::new();
    let p2 = ps_domain::ProfileId::new();

    let item = locker
        .store_document(
            &dek,
            &p1,
            "SBI FD Certificate 2025",
            "fd_certificate",
            "State Bank of India",
            Some("acct_fd1".into()),
            "2025-04-01",
            "retirement deposit",
            b"CONFIDENTIAL FD RECEIPT BYTES",
        )
        .unwrap();

    // Raw blob on disk must NOT contain plaintext.
    let raw = std::fs::read(dir.path().join(&item.blob_filename)).unwrap();
    assert!(!String::from_utf8_lossy(&raw).contains("CONFIDENTIAL"));

    // Owner with correct DEK reads cleanly.
    assert_eq!(
        locker.open_document(&dek, &p1, &item.id).unwrap(),
        b"CONFIDENTIAL FD RECEIPT BYTES"
    );
    // Wrong key rejected.
    assert!(locker.open_document(&wrong_dek, &p1, &item.id).is_err());
    // Other profile rejected (even with same DEK!).
    assert!(locker.open_document(&dek, &p2, &item.id).is_err());

    // Offline search scoped strictly to profile.
    assert_eq!(locker.search(&p1, "State Bank").len(), 1);
    assert_eq!(locker.search(&p2, "State Bank").len(), 0);

    // Secure delete removes blob & metadata.
    let blob_path = dir.path().join(&item.blob_filename);
    locker.secure_delete(&p1, &item.id).unwrap();
    assert!(!blob_path.exists());
    assert_eq!(locker.items.len(), 0);
}

#[test]
fn local_encrypted_family_transfer_roundtrip_and_wrong_passphrase() {
    let payload = br#"{"profile":"Asha","net_worth_paise":25000000}"#;
    // Fast KDF params verify roundtrip quickly.
    let bundle = export_encrypted_bundle_with_kdf("family-secret-99", payload, 8_192, 1, 1).unwrap();
    assert_eq!(import_encrypted_bundle("family-secret-99", &bundle).unwrap(), payload);
    assert!(import_encrypted_bundle("wrong-passphrase", &bundle).is_err());

    // Audit fix verification: production default MUST use hardened Argon2id params (64 MiB, t=3).
    let prod_bundle = export_encrypted_bundle("family-secret-99", payload).unwrap();
    assert_eq!(prod_bundle.keystore.argon2_m_cost_kib, ps_security::ARGON2_M_COST_KIB);
    assert_eq!(prod_bundle.keystore.argon2_t_cost, ps_security::ARGON2_T_COST);
}
