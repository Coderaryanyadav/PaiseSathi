//! Phase 8 verification: deterministic rules, impact preview, amount/account filters,
//! undo, and restore built-in defaults (FR-40–FR-44).

use ps_domain::MoneyPaise;
use ps_rules::engine::{CategoryRule, RuleEngine, RuleTargetTxn};

#[test]
fn deterministic_rules_preview_filters_undo_and_restore() {
    let mut engine = RuleEngine::with_builtins();
    let txns = vec![
        RuleTargetTxn {
            id: "t1".into(),
            account_id: "sbi1".into(),
            description: "Apollo Clinic Pharmacy".into(),
            amount_paise: MoneyPaise(-150_000),
            current_category: "uncategorized".into(),
        },
        RuleTargetTxn {
            id: "t2".into(),
            account_id: "hdfc1".into(),
            description: "City Clinic".into(),
            amount_paise: MoneyPaise(-900_000),
            current_category: "uncategorized".into(),
        },
    ];

    let p1 = engine.preview_changes(&txns);
    let p2 = engine.preview_changes(&txns);
    assert_eq!(p1, p2); // Strict determinism!
    assert_eq!(p1.len(), 2);
    assert_eq!(p1[0].after_category, "medical");

    // Add higher-priority account+amount scoped rule overriding only t2.
    engine.add_or_update(CategoryRule {
        id: "r_high_hosp".into(),
        priority: 1,
        enabled: true,
        keyword: "clinic".into(),
        account_filter: Some("hdfc1".into()),
        min_abs_paise: Some(MoneyPaise(500_000)),
        max_abs_paise: None,
        target_category: "hospitalization".into(),
        is_builtin: false,
    });
    assert_eq!(engine.classify(&txns[0]), "medical");
    assert_eq!(engine.classify(&txns[1]), "hospitalization");

    // Undo restores prior rule set.
    assert!(engine.undo());
    assert_eq!(engine.classify(&txns[1]), "medical");

    // Restore built-ins always works.
    engine.restore_builtins();
    assert_eq!(engine.rules.len(), 3);
}
