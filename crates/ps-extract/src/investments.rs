//! Mutual fund CAS (CAMS / KFintech) and broker share tradebook/holdings readers (FR-6, FR-7).

use crate::model::{
    ExtractedMutualFundEntry, ExtractedShareEntry, SourceProvenance, ValidationStatus,
};
use crate::parse_util::{parse_amount_with_drcr, parse_decimal_strict, parse_indian_date};

pub fn parse_mutual_fund_rows(
    doc_name: &str,
    page_num: usize,
    rta_hint: Option<String>,
    headers: &[String],
    rows: &[Vec<String>],
) -> (Vec<ExtractedMutualFundEntry>, Vec<String>) {
    let mut entries = Vec::new();
    let mut warnings = Vec::new();

    let find = |kws: &[&str]| {
        headers.iter().position(|h| {
            let hl = h.to_lowercase();
            kws.iter().any(|k| hl.contains(k))
        })
    };

    let c_scheme = find(&["scheme", "fund"]);
    let c_type = find(&["type", "transaction", "activity"]);
    let c_date = find(&["date"]);
    let c_units = find(&["units"]);
    let c_nav = find(&["nav", "price"]);
    let c_cost = find(&["cost", "invested", "amount"]);
    let c_value = find(&["market value", "current value", "value"]);

    if c_scheme.is_none() {
        warnings.push("Missing scheme column in mutual fund statement.".into());
        return (entries, warnings);
    }

    for (i, row) in rows.iter().enumerate() {
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let scheme = c_scheme
            .and_then(|c| row.get(c))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        if scheme.is_empty() {
            continue;
        }
        let kind_raw = c_type
            .and_then(|c| row.get(c))
            .map(|s| s.trim().to_lowercase())
            .unwrap_or_else(|| "holding".into());
        let entry_kind = if kind_raw.contains("purchase") || kind_raw.contains("sip") || kind_raw.contains("buy") {
            "purchase"
        } else if kind_raw.contains("redemp") || kind_raw.contains("sell") {
            "redemption"
        } else if kind_raw.contains("div") || kind_raw.contains("idcw") {
            "dividend"
        } else {
            "holding"
        }
        .to_string();

        let units = c_units.and_then(|c| row.get(c)).and_then(|s| parse_decimal_strict(s));
        let nav = c_nav.and_then(|c| row.get(c)).and_then(|s| parse_decimal_strict(s));
        let cost = c_cost.and_then(|c| row.get(c)).and_then(|s| parse_amount_with_drcr(s)).map(|(m, _)| m);
        let value = c_value.and_then(|c| row.get(c)).and_then(|s| parse_amount_with_drcr(s)).map(|(m, _)| m);
        let txn_date = c_date.and_then(|c| row.get(c)).and_then(|s| parse_indian_date(s));

        let status = if units.is_none() && cost.is_none() && value.is_none() {
            ValidationStatus::NeedsReview
        } else {
            ValidationStatus::Valid
        };

        entries.push(ExtractedMutualFundEntry {
            scheme_name: scheme,
            rta: rta_hint.clone(),
            entry_kind,
            txn_date,
            units,
            nav,
            cost_paise: cost,
            market_value_paise: value,
            provenance: SourceProvenance {
                document_name: doc_name.to_string(),
                page_num,
                row_num: i + 2,
                original_text: row.join(" | "),
                confidence_bps: if status == ValidationStatus::Valid { 9300 } else { 5000 },
                validation_status: status,
            },
        });
    }

    (entries, warnings)
}

pub fn parse_share_rows(
    doc_name: &str,
    page_num: usize,
    is_holdings: bool,
    headers: &[String],
    rows: &[Vec<String>],
) -> (Vec<ExtractedShareEntry>, Vec<String>) {
    let mut entries = Vec::new();
    let mut warnings = Vec::new();

    let find = |kws: &[&str]| {
        headers.iter().position(|h| {
            let hl = h.to_lowercase();
            kws.iter().any(|k| hl.contains(k))
        })
    };

    let c_symbol = find(&["symbol", "stock", "scrip", "isin"]);
    let c_type = find(&["trade type", "side", "type"]);
    let c_date = find(&["trade date", "date"]);
    let c_qty = find(&["qty", "quantity"]);
    let c_price = find(&["price", "avg", "ltp"]);
    let c_cost = find(&["cost", "buy value", "invested"]);
    let c_value = find(&["current value", "market value", "value"]);
    let c_ref = find(&["order", "trade id", "ref"]);

    if c_symbol.is_none() {
        warnings.push("Missing symbol/scrip column in share statement.".into());
        return (entries, warnings);
    }

    for (i, row) in rows.iter().enumerate() {
        if row.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        let symbol = c_symbol
            .and_then(|c| row.get(c))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        if symbol.is_empty() {
            continue;
        }

        let entry_kind = if is_holdings {
            "holding".to_string()
        } else {
            let raw = c_type.and_then(|c| row.get(c)).map(|s| s.trim().to_lowercase()).unwrap_or_default();
            if raw.contains("sell") { "sell".to_string() } else { "buy".to_string() }
        };

        let qty = c_qty.and_then(|c| row.get(c)).and_then(|s| parse_decimal_strict(s));
        let price = c_price.and_then(|c| row.get(c)).and_then(|s| parse_decimal_strict(s));
        let cost = c_cost.and_then(|c| row.get(c)).and_then(|s| parse_amount_with_drcr(s)).map(|(m, _)| m);
        let value = c_value.and_then(|c| row.get(c)).and_then(|s| parse_amount_with_drcr(s)).map(|(m, _)| m);
        let trade_date = c_date.and_then(|c| row.get(c)).and_then(|s| parse_indian_date(s));
        let reference_no = c_ref.and_then(|c| row.get(c)).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());

        let status = if qty.is_none() {
            ValidationStatus::NeedsReview
        } else {
            ValidationStatus::Valid
        };

        entries.push(ExtractedShareEntry {
            symbol,
            entry_kind,
            trade_date,
            quantity: qty,
            price,
            cost_paise: cost,
            current_value_paise: value,
            reference_no,
            provenance: SourceProvenance {
                document_name: doc_name.to_string(),
                page_num,
                row_num: i + 2,
                original_text: row.join(" | "),
                confidence_bps: if status == ValidationStatus::Valid { 9400 } else { 5200 },
                validation_status: status,
            },
        });
    }

    (entries, warnings)
}
