//! Family profiles, explicit revocable consent, and consent-aware combined overview (FR-45–FR-47).

use ps_domain::{AccountType, MoneyPaise, ProfileId};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use thiserror::Error;

pub const MAX_PROFILES_PER_INSTALL: usize = 6;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum FamilyError {
    #[error("maximum profile limit reached ({MAX_PROFILES_PER_INSTALL})")]
    ProfileLimitReached,
    #[error("profile not found")]
    ProfileNotFound,
    #[error("unauthorized: explicit consent required")]
    ConsentRequired,
    #[error("consent already active")]
    ConsentAlreadyActive,
    #[error("consent record not found")]
    ConsentNotFound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConsentScope {
    ViewCombined,
    ManageAssisted,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsentRecord {
    pub id: String,
    pub owner_profile_id: ProfileId,
    pub grantee_profile_id: ProfileId,
    pub scope: ConsentScope,
    pub granted_at: String,
    pub revoked_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsentAuditEvent {
    pub action: String, // "consent.grant" | "consent.revoke" | "profile.delete"
    pub owner_profile_id: ProfileId,
    pub grantee_profile_id: Option<ProfileId>,
    pub timestamp: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FamilyMember {
    pub id: ProfileId,
    pub display_name: String,
    pub has_pin: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FamilyAccountView {
    pub owner_id: ProfileId,
    pub owner_name: String,
    pub institution: String,
    pub last4: String,
    pub account_type: AccountType,
    pub balance_paise: MoneyPaise,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JointAccountSummary {
    pub institution: String,
    pub last4: String,
    pub account_type: AccountType,
    pub balance_paise: MoneyPaise,
    pub owners: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CombinedFamilyOverview {
    pub included_profile_ids: Vec<ProfileId>,
    pub total_assets_paise: MoneyPaise,
    pub total_liabilities_paise: MoneyPaise,
    pub net_worth_paise: MoneyPaise,
    pub by_person_net_worth: HashMap<String, MoneyPaise>,
    pub joint_accounts_counted_once: Vec<JointAccountSummary>,
}

#[derive(Debug, Default)]
pub struct FamilyRegistry {
    pub members: Vec<FamilyMember>,
    pub consents: Vec<ConsentRecord>,
    pub audit_log: Vec<ConsentAuditEvent>,
}

impl FamilyRegistry {
    pub fn add_member(&mut self, display_name: &str, has_pin: bool) -> Result<FamilyMember, FamilyError> {
        if self.members.len() >= MAX_PROFILES_PER_INSTALL {
            return Err(FamilyError::ProfileLimitReached);
        }
        let m = FamilyMember {
            id: ProfileId::new(),
            display_name: display_name.trim().to_string(),
            has_pin,
        };
        self.members.push(m.clone());
        Ok(m)
    }

    pub fn remove_member(&mut self, profile_id: &ProfileId, now: &str) -> Result<(), FamilyError> {
        let before = self.members.len();
        self.members.retain(|m| &m.id != profile_id);
        if self.members.len() == before {
            return Err(FamilyError::ProfileNotFound);
        }
        self.consents.retain(|c| &c.owner_profile_id != profile_id && &c.grantee_profile_id != profile_id);
        self.audit_log.push(ConsentAuditEvent {
            action: "profile.delete".into(),
            owner_profile_id: profile_id.clone(),
            grantee_profile_id: None,
            timestamp: now.to_string(),
        });
        Ok(())
    }

    pub fn grant_consent(
        &mut self,
        owner: &ProfileId,
        grantee: &ProfileId,
        scope: ConsentScope,
        now: &str,
    ) -> Result<String, FamilyError> {
        let exists = self.consents.iter().any(|c| {
            &c.owner_profile_id == owner
                && &c.grantee_profile_id == grantee
                && c.scope == scope
                && c.revoked_at.is_none()
        });
        if exists {
            return Err(FamilyError::ConsentAlreadyActive);
        }
        let id = uuid::Uuid::now_v7().to_string();
        self.consents.push(ConsentRecord {
            id: id.clone(),
            owner_profile_id: owner.clone(),
            grantee_profile_id: grantee.clone(),
            scope,
            granted_at: now.to_string(),
            revoked_at: None,
        });
        self.audit_log.push(ConsentAuditEvent {
            action: "consent.grant".into(),
            owner_profile_id: owner.clone(),
            grantee_profile_id: Some(grantee.clone()),
            timestamp: now.to_string(),
        });
        Ok(id)
    }

    pub fn revoke_consent(&mut self, consent_id: &str, now: &str) -> Result<(), FamilyError> {
        let rec = self
            .consents
            .iter_mut()
            .find(|c| c.id == consent_id && c.revoked_at.is_none())
            .ok_or(FamilyError::ConsentNotFound)?;
        rec.revoked_at = Some(now.to_string());
        self.audit_log.push(ConsentAuditEvent {
            action: "consent.revoke".into(),
            owner_profile_id: rec.owner_profile_id.clone(),
            grantee_profile_id: Some(rec.grantee_profile_id.clone()),
            timestamp: now.to_string(),
        });
        Ok(())
    }

    pub fn has_consent(&self, owner: &ProfileId, grantee: &ProfileId, scope: ConsentScope) -> bool {
        if owner == grantee {
            return true;
        }
        self.consents.iter().any(|c| {
            &c.owner_profile_id == owner
                && &c.grantee_profile_id == grantee
                && c.scope == scope
                && c.revoked_at.is_none()
        })
    }

    pub fn require_access(&self, owner: &ProfileId, requester: &ProfileId, scope: ConsentScope) -> Result<(), FamilyError> {
        if self.has_consent(owner, requester, scope) {
            Ok(())
        } else {
            Err(FamilyError::ConsentRequired)
        }
    }

    /// Build a strictly consent-aware combined family overview.
    /// Profiles without active `ViewCombined` consent are NEVER included.
    /// Joint accounts matching `(institution, last4, account_type)` are counted ONCE.
    pub fn build_combined_overview(
        &self,
        requester: &ProfileId,
        all_accounts: &[FamilyAccountView],
    ) -> CombinedFamilyOverview {
        let included: HashSet<String> = self
            .members
            .iter()
            .filter(|m| self.has_consent(&m.id, requester, ConsentScope::ViewCombined))
            .map(|m| m.id.as_str().to_string())
            .collect();

        let included_ids: Vec<ProfileId> = self
            .members
            .iter()
            .filter(|m| included.contains(m.id.as_str()))
            .map(|m| m.id.clone())
            .collect();

        let mut joint_map: HashMap<(String, String, String), (FamilyAccountView, Vec<String>)> =
            HashMap::new();
        let mut by_person: HashMap<String, i64> = HashMap::new();

        for acct in all_accounts {
            if !included.contains(acct.owner_id.as_str()) {
                continue; // STRICT PRIVACY GATE
            }
            let key = (
                acct.institution.to_lowercase(),
                acct.last4.clone(),
                acct.account_type.as_db_str().to_string(),
            );
            let entry = joint_map
                .entry(key)
                .or_insert_with(|| (acct.clone(), Vec::new()));
            if !entry.1.contains(&acct.owner_name) {
                entry.1.push(acct.owner_name.clone());
            }

            let is_liab = matches!(acct.account_type, AccountType::Loan | AccountType::CreditCard);
            let signed = if is_liab {
                -acct.balance_paise.as_paise().abs()
            } else {
                acct.balance_paise.as_paise()
            };
            *by_person.entry(acct.owner_name.clone()).or_insert(0) += signed;
        }

        let mut assets = 0i64;
        let mut liabilities = 0i64;
        let mut joints = Vec::new();

        for (acct, owners) in joint_map.into_values() {
            let is_liab = matches!(acct.account_type, AccountType::Loan | AccountType::CreditCard);
            if is_liab {
                liabilities += acct.balance_paise.as_paise().abs();
            } else {
                assets += acct.balance_paise.as_paise();
            }
            if owners.len() > 1 {
                joints.push(JointAccountSummary {
                    institution: acct.institution,
                    last4: acct.last4,
                    account_type: acct.account_type,
                    balance_paise: acct.balance_paise,
                    owners,
                });
            }
        }

        CombinedFamilyOverview {
            included_profile_ids: included_ids,
            total_assets_paise: MoneyPaise(assets),
            total_liabilities_paise: MoneyPaise(liabilities),
            net_worth_paise: MoneyPaise(assets - liabilities),
            by_person_net_worth: by_person.into_iter().map(|(k, v)| (k, MoneyPaise(v))).collect(),
            joint_accounts_counted_once: joints,
        }
    }
}
