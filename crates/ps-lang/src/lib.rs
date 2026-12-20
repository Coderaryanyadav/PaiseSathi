//! Data-driven language pack loader and completeness validator (KSC-4, FR-39).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LangError {
    #[error("invalid language pack JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("language pack '{code}' is missing keys: {missing:?}")]
    MissingKeys { code: String, missing: Vec<String> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguagePack {
    pub code: String,
    pub display_name: String,
    pub strings: BTreeMap<String, String>,
}

impl LanguagePack {
    pub fn from_json(raw: &str) -> Result<Self, LangError> {
        Ok(serde_json::from_str(raw)?)
    }

    pub fn validate_against(&self, reference: &LanguagePack) -> Result<(), LangError> {
        let missing: Vec<String> = reference
            .strings
            .keys()
            .filter(|k| !self.strings.contains_key(*k))
            .cloned()
            .collect();
        if !missing.is_empty() {
            return Err(LangError::MissingKeys {
                code: self.code.clone(),
                missing,
            });
        }
        Ok(())
    }

    pub fn t<'a>(&'a self, key: &'a str) -> &'a str {
        self.strings.get(key).map(|s| s.as_str()).unwrap_or(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_four_language_packs_have_complete_matching_keys() {
        let en = LanguagePack::from_json(include_str!("../../../packs/lang/en.json")).unwrap();
        let hi = LanguagePack::from_json(include_str!("../../../packs/lang/hi.json")).unwrap();
        let mr = LanguagePack::from_json(include_str!("../../../packs/lang/mr.json")).unwrap();
        let gu = LanguagePack::from_json(include_str!("../../../packs/lang/gu.json")).unwrap();
        hi.validate_against(&en).unwrap();
        mr.validate_against(&en).unwrap();
        gu.validate_against(&en).unwrap();
        en.validate_against(&hi).unwrap();
        en.validate_against(&mr).unwrap();
        en.validate_against(&gu).unwrap();
    }
}
