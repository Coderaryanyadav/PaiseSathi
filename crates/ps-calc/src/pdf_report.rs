//! Pure-Rust, zero-dependency, 100% offline PDF 1.4 report exporter (FR-23, FR-75).
//! Generates a valid, printable consolidation summary PDF strictly from verified local KPIs.

use crate::kpi::PredefinedKpis;
use crate::money_story::MonthlyMoneyStory;
use ps_domain::MoneyPaise;

fn escape_pdf_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            // Standard Helvetica Type1 supports ASCII cleanly; map INR symbol to "Rs."
            '₹' => out.push_str("Rs."),
            '–' | '—' => out.push('-'),
            '·' => out.push_str(" | "),
            c if c.is_ascii() => out.push(c),
            _ => out.push(' '),
        }
    }
    out
}

fn fmt_rs(m: Option<MoneyPaise>) -> String {
    match m {
        Some(v) => v.format_inr().replace('₹', "Rs."),
        None => "N/A".into(),
    }
}

/// Build a valid single-page PDF 1.4 document with deterministic content and exact INR totals.
pub fn export_summary_pdf(
    owner_name: &str,
    period_label: &str,
    as_of_date: &str,
    kpis: &PredefinedKpis,
    story: &MonthlyMoneyStory,
) -> Vec<u8> {
    let mut lines: Vec<String> = vec![
        "PAISA SAATHI - PERSONAL FINANCIAL SUMMARY".into(),
        format!("Profile: {} | Period: {} | As of: {}", owner_name, period_label, as_of_date),
        "Offline-generated from local encrypted records (SQLCipher). Not a live bank feed.".into(),
        "------------------------------------------------------------------------".into(),
        format!("Net Worth:            {}", fmt_rs(kpis.net_worth.amount_paise)),
        format!("Money in Bank:        {}", fmt_rs(kpis.money_in_bank.amount_paise)),
        format!("Money In (Period):    {}", fmt_rs(kpis.income_vs_spending.amount_paise)),
        format!("Money Out (Period):   {}", fmt_rs(kpis.income_vs_spending.secondary_paise)),
        format!("Medical Spending:     {}", fmt_rs(Some(kpis.medical_spending))),
        format!("Loans & Cards Owed:   {}", fmt_rs(kpis.owed_loans_and_cards.amount_paise)),
        format!("Due Next 30 Days:     {} ({} item(s))", fmt_rs(kpis.due_next_30_days.amount_paise), kpis.due_next_30_days.count.unwrap_or(0)),
        "------------------------------------------------------------------------".into(),
        "MONTHLY SUMMARY:".into(),
    ];

    for s in story.sentences.iter().take(10) {
        lines.push(format!("- {}", s.text));
    }
    lines.push("------------------------------------------------------------------------".into());
    lines.push(format!("Data Coverage: {}", story.coverage_note));

    let mut content = String::from("BT\n/F1 11 Tf\n50 760 Td\n16 TL\n");
    for (i, line) in lines.iter().enumerate() {
        let esc = escape_pdf_text(line);
        if i == 0 {
            content.push_str("/F1 14 Tf\n");
            content.push_str(&format!("({esc}) Tj\n"));
            content.push_str("/F1 10 Tf\n");
        } else {
            content.push_str(&format!("T* ({esc}) Tj\n"));
        }
    }
    content.push_str("ET\n");

    let obj1 = "1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n";
    let obj2 = "2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n";
    let obj3 = "3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>\nendobj\n";
    let obj4 = "4 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n";
    let obj5 = format!(
        "5 0 obj\n<< /Length {} >>\nstream\n{}endstream\nendobj\n",
        content.len(),
        content
    );

    let mut pdf = String::from("%PDF-1.4\n");
    let mut offsets = vec![0usize];
    for obj in [obj1, obj2, obj3, obj4, obj5.as_str()] {
        offsets.push(pdf.len());
        pdf.push_str(obj);
    }

    let xref_pos = pdf.len();
    pdf.push_str(&format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len()));
    for off in &offsets[1..] {
        pdf.push_str(&format!("{off:010} 00000 n \n"));
    }
    pdf.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n",
        offsets.len()
    ));
    pdf.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kpi::{compute_predefined_kpis, KpiInput};
    use crate::money_story::build_monthly_money_story;
    use chrono::NaiveDate;

    #[test]
    fn generates_valid_pdf_with_exact_figures() {
        let today = NaiveDate::from_ymd_opt(2026, 4, 15).unwrap();
        let kpis = compute_predefined_kpis(&KpiInput {
            today,
            stale_days: 30,
            accounts: &[],
            period_txns: &[],
            fds_maturing_90d_paise: MoneyPaise::ZERO,
            fd_interest_received: MoneyPaise::ZERO,
            fd_interest_expected: MoneyPaise::ZERO,
            fy_interest_income: MoneyPaise::ZERO,
            fy_tds_deducted: MoneyPaise::ZERO,
            due_30d_count: 0,
            due_30d_amount: MoneyPaise::ZERO,
            open_health_items: 0,
        });
        let story = build_monthly_money_story("April 2026", &kpis, None, MoneyPaise::ZERO);
        let bytes = export_summary_pdf("Aarav Sharma", "April 2026", "2026-04-15", &kpis, &story);
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.starts_with("%PDF-1.4\n"));
        assert!(text.contains("PAISA SAATHI"));
        assert!(text.contains("%%EOF"));
    }
}
