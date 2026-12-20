//! Deterministic configurable category & account-type rule engine (FR-40–FR-44).

use ps_domain::MoneyPaise;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategoryRule {
    pub id: String,
    pub priority: u32,
    pub enabled: bool,
    pub keyword: String,
    pub account_filter: Option<String>,
    pub min_abs_paise: Option<MoneyPaise>,
    pub max_abs_paise: Option<MoneyPaise>,
    pub target_category: String,
    pub is_builtin: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleTargetTxn {
    pub id: String,
    pub account_id: String,
    pub description: String,
    pub amount_paise: MoneyPaise,
    pub current_category: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleChangePreview {
    pub txn_id: String,
    pub before_category: String,
    pub after_category: String,
}

#[derive(Debug, Clone, Default)]
pub struct RuleEngine {
    pub rules: Vec<CategoryRule>,
    history: Vec<Vec<CategoryRule>>,
}

impl RuleEngine {
    pub fn with_builtins() -> Self {
        let rules = vec![
            CategoryRule { id: "r_med".into(), priority: 10, enabled: true, keyword: "clinic".into(), account_filter: None, min_abs_paise: None, max_abs_paise: None, target_category: "medical".into(), is_builtin: true },
            CategoryRule { id: "r_groc".into(), priority: 20, enabled: true, keyword: "grocery".into(), account_filter: None, min_abs_paise: None, max_abs_paise: None, target_category: "grocery".into(), is_builtin: true },
            CategoryRule { id: "r_elec".into(), priority: 30, enabled: true, keyword: "electricity".into(), account_filter: None, min_abs_paise: None, max_abs_paise: None, target_category: "utility".into(), is_builtin: true },
        ];
        Self { rules, history: Vec::new() }
    }

    pub fn snapshot_for_undo(&mut self) {
        self.history.push(self.rules.clone());
    }

    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.history.pop() {
            self.rules = prev;
            true
        } else {
            false
        }
    }

    pub fn restore_builtins(&mut self) {
        self.snapshot_for_undo();
        self.rules = Self::with_builtins().rules;
    }

    pub fn add_or_update(&mut self, rule: CategoryRule) {
        self.snapshot_for_undo();
        if let Some(pos) = self.rules.iter().position(|r| r.id == rule.id) {
            self.rules[pos] = rule;
        } else {
            self.rules.push(rule);
        }
        self.rules.sort_by_key(|r| r.priority);
    }

    /// Deterministically classify a single transaction using enabled rules in priority order.
    pub fn classify(&self, txn: &RuleTargetTxn) -> String {
        let mut sorted: Vec<&CategoryRule> = self.rules.iter().filter(|r| r.enabled).collect();
        sorted.sort_by_key(|r| r.priority);
        let desc = txn.description.to_lowercase();
        let abs = txn.amount_paise.as_paise().abs();

        for r in sorted {
            if let Some(ref acct) = r.account_filter {
                if &txn.account_id != acct {
                    continue;
                }
            }
            if let Some(min) = r.min_abs_paise {
                if abs < min.as_paise() {
                    continue;
                }
            }
            if let Some(max) = r.max_abs_paise {
                if abs > max.as_paise() {
                    continue;
                }
            }
            if desc.contains(&r.keyword.to_lowercase()) {
                return r.target_category.clone();
            }
        }
        txn.current_category.clone()
    }

    /// Preview which transactions would change before saving a rule change (FR-43).
    pub fn preview_changes(&self, txns: &[RuleTargetTxn]) -> Vec<RuleChangePreview> {
        txns.iter()
            .filter_map(|t| {
                let next = self.classify(t);
                if next != t.current_category {
                    Some(RuleChangePreview {
                        txn_id: t.id.clone(),
                        before_category: t.current_category.clone(),
                        after_category: next,
                    })
                } else {
                    None
                }
            })
            .collect()
    }
}
