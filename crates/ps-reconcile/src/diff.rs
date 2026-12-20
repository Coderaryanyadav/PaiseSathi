//! Preview-before-correction diff generator for replacement statements (FR-68).

use crate::dedup::{normalize_desc, NormalizedTxn};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangedRow {
    pub before: NormalizedTxn,
    pub after: NormalizedTxn,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatementDiff {
    pub added: Vec<NormalizedTxn>,
    pub removed: Vec<NormalizedTxn>,
    pub changed: Vec<ChangedRow>,
}

/// Compare an existing period's rows against a candidate replacement statement.
/// Keys rows by `(date, occurrence_ordinal, normalized_description)` to surface edits cleanly.
pub fn compute_statement_diff(existing: &[NormalizedTxn], replacement: &[NormalizedTxn]) -> StatementDiff {
    let mut old_map: HashMap<(chrono::NaiveDate, usize, String), &NormalizedTxn> = HashMap::new();
    for t in existing {
        old_map.insert((t.txn_date, t.occurrence_ordinal, normalize_desc(&t.description)), t);
    }
    let mut new_map: HashMap<(chrono::NaiveDate, usize, String), &NormalizedTxn> = HashMap::new();
    for t in replacement {
        new_map.insert((t.txn_date, t.occurrence_ordinal, normalize_desc(&t.description)), t);
    }

    let mut diff = StatementDiff::default();
    for (k, new_t) in &new_map {
        match old_map.get(k) {
            None => diff.added.push((*new_t).clone()),
            Some(old_t) => {
                if old_t.amount_paise != new_t.amount_paise
                    || old_t.running_balance_paise != new_t.running_balance_paise
                {
                    diff.changed.push(ChangedRow {
                        before: (*old_t).clone(),
                        after: (*new_t).clone(),
                    });
                }
            }
        }
    }
    for (k, old_t) in &old_map {
        if !new_map.contains_key(k) {
            diff.removed.push((*old_t).clone());
        }
    }
    diff
}
