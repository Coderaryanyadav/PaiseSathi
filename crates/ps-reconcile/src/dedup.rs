//! Normalized transaction model and occurrence-aware deduplication (FR-57–FR-60).

use chrono::NaiveDate;
use ps_domain::{AccountId, DocumentId, MoneyPaise, RecordKind};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormalizedTxn {
    pub id: String,
    pub account_id: AccountId,
    pub txn_date: NaiveDate,
    pub description: String,
    /// Signed integer paise: positive = credit/inflow, negative = debit/outflow.
    pub amount_paise: MoneyPaise,
    pub running_balance_paise: Option<MoneyPaise>,
    pub reference_no: Option<String>,
    pub document_id: DocumentId,
    pub page_num: usize,
    pub row_num: usize,
    pub record_kind: RecordKind,
    /// Sequential 1-based ordinal for identical rows within the SAME source statement (FR-60).
    pub occurrence_ordinal: usize,
    /// Optional institution/account context for cross-account matching.
    pub institution: String,
    pub account_type: String,
}

/// Normalize whitespace & casing for deterministic comparison without destroying original text.
pub fn normalize_desc(s: &str) -> String {
    s.to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Assign sequential `occurrence_ordinal` values within a single source document.
/// Two identical ₹500 ATM withdrawals on the same day receive ordinals 1 and 2 — BOTH survive!
pub fn assign_occurrence_ordinals(mut txns: Vec<NormalizedTxn>) -> Vec<NormalizedTxn> {
    let mut counts: HashMap<(String, NaiveDate, i64, String), usize> = HashMap::new();
    for t in &mut txns {
        let key = (
            t.account_id.as_str().to_string(),
            t.txn_date,
            t.amount_paise.as_paise(),
            normalize_desc(&t.description),
        );
        let next = counts.entry(key).or_insert(0);
        *next += 1;
        t.occurrence_ordinal = *next;
    }
    txns
}

/// Canonical match key for cross-format & overlapping-period deduplication.
/// Incorporates `occurrence_ordinal` so genuine repeated rows NEVER collapse into one.
pub fn canonical_row_key(t: &NormalizedTxn) -> (String, NaiveDate, i64, String, usize) {
    (
        t.account_id.as_str().to_string(),
        t.txn_date,
        t.amount_paise.as_paise(),
        normalize_desc(&t.description),
        t.occurrence_ordinal,
    )
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRef {
    pub document_id: DocumentId,
    pub page_num: usize,
    pub row_num: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsolidatedTxn {
    pub canonical: NormalizedTxn,
    pub sources: Vec<SourceRef>,
}

#[derive(Debug, Default)]
pub struct DedupResult {
    pub consolidated: Vec<ConsolidatedTxn>,
    pub skipped_duplicates: usize,
    pub added_new: usize,
}

/// Merge incoming normalized transactions (from a newly uploaded statement) into an
/// existing consolidated set using occurrence-aware matching (FR-58, FR-59, FR-60).
pub fn merge_transactions(
    existing: Vec<ConsolidatedTxn>,
    incoming_raw: Vec<NormalizedTxn>,
) -> DedupResult {
    let incoming = assign_occurrence_ordinals(incoming_raw);
    let mut index: HashMap<(String, NaiveDate, i64, String, usize), usize> = HashMap::new();
    let mut consolidated = existing;

    for (i, item) in consolidated.iter().enumerate() {
        index.insert(canonical_row_key(&item.canonical), i);
    }

    let mut skipped_duplicates = 0usize;
    let mut added_new = 0usize;

    for txn in incoming {
        let key = canonical_row_key(&txn);
        let src = SourceRef {
            document_id: txn.document_id.clone(),
            page_num: txn.page_num,
            row_num: txn.row_num,
        };

        if let Some(&pos) = index.get(&key) {
            let entry = &mut consolidated[pos];
            // Check running balance compatibility if both present.
            let balance_compatible = match (entry.canonical.running_balance_paise, txn.running_balance_paise) {
                (Some(a), Some(b)) => a == b,
                _ => true,
            };
            if balance_compatible {
                if !entry.sources.contains(&src) {
                    entry.sources.push(src);
                }
                skipped_duplicates += 1;
                continue;
            }
        }

        let pos = consolidated.len();
        index.insert(key, pos);
        consolidated.push(ConsolidatedTxn {
            canonical: txn,
            sources: vec![src],
        });
        added_new += 1;
    }

    DedupResult {
        consolidated,
        skipped_duplicates,
        added_new,
    }
}

/// Remove a single document's source references from consolidated transactions (FR-67).
/// Transactions independently backed by at least one other document SURVIVE intact.
pub fn delete_document_preserving_shared(
    consolidated: Vec<ConsolidatedTxn>,
    document_id: &DocumentId,
) -> (Vec<ConsolidatedTxn>, usize, usize) {
    let mut kept = Vec::new();
    let mut surviving_shared = 0usize;
    let mut removed_orphans = 0usize;

    for mut item in consolidated {
        let had_doc = item.sources.iter().any(|s| &s.document_id == document_id);
        item.sources.retain(|s| &s.document_id != document_id);
        if item.sources.is_empty() {
            removed_orphans += 1;
        } else {
            if had_doc {
                surviving_shared += 1;
            }
            kept.push(item);
        }
    }

    (kept, surviving_shared, removed_orphans)
}
