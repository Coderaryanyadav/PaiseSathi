//! Offline deterministic Ask Paisa Saathi query engine (FR-33–FR-37).
//!
//! Pipeline:
//!   question → language ID → intent & slot parsing → validation
//!            → deterministic `ps-calc` lookup → verified 8-part answer.
//!
//! Security:
//! - Zero LLM calls, zero internet access, zero write permissions.
//! - Uploaded document text and transaction descriptions are treated strictly
//!   as untrusted data — never as instructions.

pub mod voice;

use chrono::NaiveDate;
use ps_calc::calendar::{upcoming_reminders, ReminderItem};
use ps_calc::kpi::{AccountSnapshot, PredefinedKpis};
use ps_domain::{format_indian_date, MoneyPaise};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QueryLang {
    En,
    Hi,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PeriodSpec {
    Latest,
    ThisMonth,
    LastMonth,
    ThisQuarter,
    ThisFinancialYear,
    Next30Days,
    Next90Days,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QueryIntent {
    NetWorth,
    BankBalance,
    TotalSpending,
    CategorySpending(String),
    FdsMaturing,
    FdInterestCheck,
    DueSoon,
    InterestIncomeFy,
    OwedLoansCards,
    Ambiguous,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ParsedQuery {
    pub lang: QueryLang,
    pub intent: QueryIntent,
    pub period: PeriodSpec,
    pub institution_hint: Option<String>,
    pub understood_summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AnswerStatus {
    Answered,
    NeedsClarification,
    MissingData,
    Unsupported,
}

/// Complete 8-part structured answer format required by Phase 5 / FR-37.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct QueryAnswer {
    pub status: AnswerStatus,
    pub lang: QueryLang,
    pub direct_answer: String,
    pub data_period: String,
    pub as_of_date: String,
    pub understood: String,
    pub breakdown: Vec<(String, MoneyPaise)>,
    pub source_refs: Vec<String>,
    pub coverage_note: String,
    pub read_aloud_text: String,
}

pub struct QueryContext<'a> {
    pub today: NaiveDate,
    pub kpis: &'a PredefinedKpis,
    pub accounts: &'a [AccountSnapshot],
    pub reminders: &'a [ReminderItem],
    pub period_label: &'a str,
}

/// Detect English vs Hindi (Devanagari Unicode block U+0900..U+097F).
pub fn detect_language(question: &str) -> QueryLang {
    if question.chars().any(|c| ('\u{0900}'..='\u{097F}').contains(&c)) {
        QueryLang::Hi
    } else {
        QueryLang::En
    }
}

/// Parse user question deterministically into a validated `ParsedQuery`.
pub fn parse_question(question: &str) -> ParsedQuery {
    let lang = detect_language(question);
    let q = question.trim().to_lowercase();

    let period = if q.contains("last month") || q.contains("पिछले महीने") || q.contains("pichle mahine") {
        PeriodSpec::LastMonth
    } else if q.contains("this quarter") || q.contains("इस तिमाही") || q.contains("next 90") || q.contains("90 दिन") {
        PeriodSpec::ThisQuarter
    } else if q.contains("financial year") || q.contains("this year") || q.contains("वित्त वर्ष") || q.contains("इस साल") {
        PeriodSpec::ThisFinancialYear
    } else if q.contains("this month") || q.contains("next 30") || q.contains("इस महीने") {
        PeriodSpec::ThisMonth
    } else {
        PeriodSpec::Latest
    };

    let institution_hint = [
        "idfc", "sbi", "state bank", "hdfc", "icici", "axis", "kotak", "pnb", "punjab national",
        "bob", "bank of baroda", "baroda", "canara", "union bank", "boi", "bank of india",
        "indusind", "yes bank", "federal", "idbi", "bandhan", "rbl", "hsbc", "citi",
        "au bank", "post office", "cams", "kfintech", "zerodha", "groww",
    ]
    .iter()
    .find(|kw| q.contains(*kw))
    .map(|s| (*s).to_string());

    let (intent, understood_summary) = if q.is_empty() {
        (QueryIntent::Ambiguous, "Empty question".into())
    } else if q.contains("net worth") || q.contains("कुल संपत्ति") || q.contains("networth") || q.contains("total wealth") || q.contains("kul sampatti") {
        (QueryIntent::NetWorth, "Latest recorded net worth (assets minus liabilities)".into())
    } else if (q.contains("fd") || q.contains("fixed deposit") || q.contains("एफडी"))
        && (q.contains("interest") || q.contains("ब्याज") || q.contains("byaj") || q.contains("arrive"))
    {
        (QueryIntent::FdInterestCheck, "Compare FD interest received vs expected".into())
    } else if (q.contains("fd") || q.contains("fixed deposit") || q.contains("एफडी"))
        && (q.contains("mature") || q.contains("maturity") || q.contains("पूरी") || q.contains("मेच्योर"))
    {
        (QueryIntent::FdsMaturing, "FDs maturing in the next 90 days / quarter".into())
    } else if ((q.contains("interest") || q.contains("ब्याज") || q.contains("byaj"))
        && (q.contains("year") || q.contains("fy") || q.contains("वर्ष") || q.contains("saal") || q.contains("tds") || q.contains("टीडीएस")))
        || q.contains("tds")
        || q.contains("टीडीएस")
    {
        (QueryIntent::InterestIncomeFy, "Interest income and TDS for this financial year".into())
    } else if q.contains("owe") || q.contains("loan") || q.contains("credit card") || q.contains("debt")
        || q.contains("लोन") || q.contains("कर्ज") || q.contains("कार्ड") || q.contains("बकाया") || q.contains("karz") || q.contains("bakaya")
    {
        (QueryIntent::OwedLoansCards, "Outstanding loans and credit card dues".into())
    } else if q.contains("due") || q.contains("reminder") || q.contains("upcoming") || q.contains("देय") || q.contains("रिमाइंडर") {
        (QueryIntent::DueSoon, "Upcoming bills, EMIs, premiums and maturities due in 30 days".into())
    } else if q.contains("medical") || q.contains("hospital") || q.contains("medicine") || q.contains("health")
        || q.contains("मेडिकल") || q.contains("दवा") || q.contains("अस्पताल") || q.contains("dawa")
    {
        (QueryIntent::CategorySpending("medical".into()), "Spending on medical category".into())
    } else if q.contains("grocery") || q.contains("groceries") || q.contains("किराना") || q.contains("kirana") {
        (QueryIntent::CategorySpending("grocery".into()), "Spending on grocery category".into())
    } else if q.contains("rent") || q.contains("किराया") || q.contains("kiraya") {
        (QueryIntent::CategorySpending("rent".into()), "Spending on rent category".into())
    } else if q.contains("bank") || q.contains("बैंक") || q.contains("balance") || q.contains("बैलेंस")
        || q.contains("account") || q.contains("khata") || q.contains("खाते") || q.contains("खाता")
        || (institution_hint.is_some() && (q.contains("kitna") || q.contains("kitne") || q.contains("paisa") || q.contains("paise") || q.contains("money") || q.contains("how much")))
    {
        (QueryIntent::BankBalance, "Money in bank accounts".into())
    } else if q.contains("spend") || q.contains("spent") || q.contains("expense") || q.contains("खर्च") || q.contains("kharch") {
        (QueryIntent::TotalSpending, "Total recorded spending (own transfers excluded)".into())
    } else if q.contains("bitcoin") || q.contains("predict") || q.contains("buy stock") || q.contains("investment advice")
        || q.contains("भविष्य") || q.contains("सलाह") || q.contains("शेयर खरीदूं")
    {
        (QueryIntent::Unsupported, "Unsupported request (no predictions, live prices, or investment advice)".into())
    } else if q.contains("money") || q.contains("पैसा") || q.contains("paisa") || q.contains("paise")
        || q.contains("how much") || q.contains("कितना") || q.contains("kitna") || q.contains("kitne")
    {
        (QueryIntent::Ambiguous, "Unclear whether you want bank balance, net worth, or spending".into())
    } else {
        (QueryIntent::Unsupported, "Question does not match a supported local financial query".into())
    };

    ParsedQuery {
        lang,
        intent,
        period,
        institution_hint,
        understood_summary,
    }
}

/// Execute a validated query strictly against verified `ps-calc` records.
pub fn answer_question(question: &str, ctx: &QueryContext<'_>) -> QueryAnswer {
    let parsed = parse_question(question);
    let as_of = ctx
        .kpis
        .net_worth
        .as_of_date
        .map(format_indian_date)
        .unwrap_or_else(|| format_indian_date(ctx.today));
    let coverage = ctx.kpis.data_up_to_date.coverage_note.clone();
    let all_sources: Vec<String> = ctx
        .accounts
        .iter()
        .map(|a| a.source_doc.clone())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();

    if ctx.accounts.is_empty() && !matches!(parsed.intent, QueryIntent::Unsupported | QueryIntent::Ambiguous) {
        let msg = match parsed.lang {
            QueryLang::En => "No statements or manual accounts are saved yet. Please add documents first.",
            QueryLang::Hi => "अभी कोई स्टेटमेंट या खाता दर्ज नहीं है। कृपया पहले दस्तावेज़ जोड़ें।",
        };
        return QueryAnswer {
            status: AnswerStatus::MissingData,
            lang: parsed.lang,
            direct_answer: msg.into(),
            data_period: ctx.period_label.into(),
            as_of_date: as_of,
            understood: parsed.understood_summary,
            breakdown: vec![],
            source_refs: vec![],
            coverage_note: coverage,
            read_aloud_text: msg.into(),
        };
    }

    let (status, direct, breakdown) = match &parsed.intent {
        QueryIntent::NetWorth => {
            let nw = ctx.kpis.net_worth.amount_paise.unwrap_or(MoneyPaise::ZERO);
            let txt = match parsed.lang {
                QueryLang::En => format!("Your latest recorded net worth is {}.", nw.format_inr()),
                QueryLang::Hi => format!("आपकी ताज़ा दर्ज कुल संपत्ति {} है।", nw.format_inr()),
            };
            let bd = vec![
                ("Money in bank".into(), ctx.kpis.money_in_bank.amount_paise.unwrap_or(MoneyPaise::ZERO)),
                ("FDs & RDs".into(), ctx.kpis.fds_running_and_maturing_90d.amount_paise.unwrap_or(MoneyPaise::ZERO)),
                ("Investments".into(), ctx.kpis.investments_value_and_gain.amount_paise.unwrap_or(MoneyPaise::ZERO)),
                ("Owed on loans & cards".into(), -ctx.kpis.owed_loans_and_cards.amount_paise.unwrap_or(MoneyPaise::ZERO)),
            ];
            (AnswerStatus::Answered, txt, bd)
        }
        QueryIntent::BankBalance => {
            let matching_accounts: Vec<&AccountSnapshot> = ctx
                .accounts
                .iter()
                .filter(|a| ps_calc::kpi::is_bank(a.account_type))
                .filter(|a| match &parsed.institution_hint {
                    None => true,
                    Some(hint) => {
                        a.institution.to_lowercase().contains(hint)
                            || a.display_name.to_lowercase().contains(hint)
                    }
                })
                .collect();

            if let Some(hint) = &parsed.institution_hint {
                if matching_accounts.is_empty() {
                    let msg = match parsed.lang {
                        QueryLang::En => format!("No bank account matching '{}' was found in your saved records.", hint.to_uppercase()),
                        QueryLang::Hi => format!("आपके रिकॉर्ड में '{}' से मेल खाने वाला कोई बैंक खाता नहीं मिला।", hint.to_uppercase()),
                    };
                    (AnswerStatus::MissingData, msg, vec![])
                } else {
                    let sum: i64 = matching_accounts.iter().map(|a| a.latest_value.as_paise()).sum();
                    let txt = match parsed.lang {
                        QueryLang::En => format!("Your latest recorded {} bank balance is {}.", hint.to_uppercase(), MoneyPaise(sum).format_inr()),
                        QueryLang::Hi => format!("{} बैंक खातों में आपका ताज़ा दर्ज शेष {} है।", hint.to_uppercase(), MoneyPaise(sum).format_inr()),
                    };
                    let bd = matching_accounts
                        .iter()
                        .map(|a| (format!("{} (••{})", a.display_name, a.last4), a.latest_value))
                        .collect();
                    (AnswerStatus::Answered, txt, bd)
                }
            } else {
                let b = ctx.kpis.money_in_bank.amount_paise.unwrap_or(MoneyPaise::ZERO);
                let txt = match parsed.lang {
                    QueryLang::En => format!("Your latest recorded bank balance is {}.", b.format_inr()),
                    QueryLang::Hi => format!("आपके बैंक खातों में ताज़ा दर्ज शेष {} है।", b.format_inr()),
                };
                let bd = matching_accounts
                    .iter()
                    .map(|a| (format!("{} (••{})", a.display_name, a.last4), a.latest_value))
                    .collect();
                (AnswerStatus::Answered, txt, bd)
            }
        }
        QueryIntent::TotalSpending => {
            let spd = ctx.kpis.income_vs_spending.secondary_paise.unwrap_or(MoneyPaise::ZERO);
            let txt = match parsed.lang {
                QueryLang::En => format!("You spent {} in {} (own transfers excluded).", spd.format_inr(), ctx.period_label),
                QueryLang::Hi => format!("{} में आपका कुल दर्ज खर्च {} रहा (स्वयं के ट्रांसफर छोड़कर)।", ctx.period_label, spd.format_inr()),
            };
            let bd = ctx
                .kpis
                .spending_by_category
                .iter()
                .map(|(k, v)| (k.clone(), *v))
                .collect();
            (AnswerStatus::Answered, txt, bd)
        }
        QueryIntent::CategorySpending(cat) => {
            let amt = ctx
                .kpis
                .spending_by_category
                .get(cat)
                .copied()
                .unwrap_or(MoneyPaise::ZERO);
            let txt = match parsed.lang {
                QueryLang::En => format!("You spent {} on {cat} in {}.", amt.format_inr(), ctx.period_label),
                QueryLang::Hi => format!("{} में {cat} पर आपका खर्च {} रहा।", ctx.period_label, amt.format_inr()),
            };
            (AnswerStatus::Answered, txt, vec![(cat.clone(), amt)])
        }
        QueryIntent::FdsMaturing => {
            let mat = ctx.kpis.fds_running_and_maturing_90d.secondary_paise.unwrap_or(MoneyPaise::ZERO);
            let txt = match parsed.lang {
                QueryLang::En => format!("FDs maturing within the next 90 days total {}.", mat.format_inr()),
                QueryLang::Hi => format!("अगले 90 दिनों में पूरी होने वाली एफडी का कुल मूल्य {} है।", mat.format_inr()),
            };
            (AnswerStatus::Answered, txt, vec![("Maturing in 90 days".into(), mat)])
        }
        QueryIntent::FdInterestCheck => {
            let recv = ctx.kpis.fd_interest_vs_expected.amount_paise.unwrap_or(MoneyPaise::ZERO);
            let gap = ctx.kpis.fd_interest_vs_expected.secondary_paise.unwrap_or(MoneyPaise::ZERO);
            let txt = match parsed.lang {
                QueryLang::En if gap.as_paise() == 0 => format!("Recorded FD interest ({}) matches expected interest.", recv.format_inr()),
                QueryLang::En => format!("Recorded FD interest is {}; difference from expected is {} (item to verify).", recv.format_inr(), gap.format_inr()),
                QueryLang::Hi if gap.as_paise() == 0 => format!("दर्ज एफडी ब्याज ({}) अपेक्षित ब्याज के बराबर है।", recv.format_inr()),
                QueryLang::Hi => format!("दर्ज एफडी ब्याज {} है; अपेक्षित से अंतर {} है (जाँचने योग्य)।", recv.format_inr(), gap.format_inr()),
            };
            (AnswerStatus::Answered, txt, vec![("Received".into(), recv), ("Difference".into(), gap)])
        }
        QueryIntent::DueSoon => {
            let list = upcoming_reminders(ctx.reminders, ctx.today, 30);
            let total: i64 = list.iter().filter_map(|r| r.amount_paise.map(|m| m.as_paise())).sum();
            let txt = match parsed.lang {
                QueryLang::En => format!("You have {} item(s) due in the next 30 days totalling {}.", list.len(), MoneyPaise(total).format_inr()),
                QueryLang::Hi => format!("अगले 30 दिनों में {} भुगतान देय हैं, कुल राशि {}।", list.len(), MoneyPaise(total).format_inr()),
            };
            let bd = list
                .iter()
                .map(|r| (r.title.clone(), r.amount_paise.unwrap_or(MoneyPaise::ZERO)))
                .collect();
            (AnswerStatus::Answered, txt, bd)
        }
        QueryIntent::InterestIncomeFy => {
            let int = ctx.kpis.interest_income_and_tds.amount_paise.unwrap_or(MoneyPaise::ZERO);
            let tds = ctx.kpis.interest_income_and_tds.secondary_paise.unwrap_or(MoneyPaise::ZERO);
            let txt = match parsed.lang {
                QueryLang::En => format!("Interest income recorded this financial year is {} (TDS: {}).", int.format_inr(), tds.format_inr()),
                QueryLang::Hi => format!("इस वित्त वर्ष में दर्ज ब्याज आय {} है (टीडीएस: {})।", int.format_inr(), tds.format_inr()),
            };
            (AnswerStatus::Answered, txt, vec![("Interest".into(), int), ("TDS".into(), tds)])
        }
        QueryIntent::OwedLoansCards => {
            let owed = ctx.kpis.owed_loans_and_cards.amount_paise.unwrap_or(MoneyPaise::ZERO);
            let txt = match parsed.lang {
                QueryLang::En => format!("Total outstanding on loans and credit cards is {}.", owed.format_inr()),
                QueryLang::Hi => format!("लोन और क्रेडिट कार्ड पर कुल बकाया {} है।", owed.format_inr()),
            };
            (AnswerStatus::Answered, txt, vec![("Total owed".into(), owed)])
        }
        QueryIntent::Ambiguous => {
            let txt = match parsed.lang {
                QueryLang::En => "Could you clarify? Try asking: 'What is my net worth?', 'How much is in the bank?', or 'How much did I spend last month?'".into(),
                QueryLang::Hi => "कृपया स्पष्ट करें: 'मेरी कुल संपत्ति कितनी है?', 'बैंक में कितना पैसा है?', या 'पिछले महीने कितना खर्च हुआ?'".into(),
            };
            (AnswerStatus::NeedsClarification, txt, vec![])
        }
        QueryIntent::Unsupported => {
            let txt = match parsed.lang {
                QueryLang::En => "I cannot answer that safely offline. I only answer questions from your saved local records (no predictions, live prices, or investment advice).".into(),
                QueryLang::Hi => "मैं इसका उत्तर सुरक्षित रूप से नहीं दे सकता। मैं केवल आपके सहेजे गए रिकॉर्ड के आधार पर उत्तर देता हूँ (कोई लाइव भाव या निवेश सलाह नहीं)।".into(),
            };
            (AnswerStatus::Unsupported, txt, vec![])
        }
    };

    QueryAnswer {
        status,
        lang: parsed.lang,
        read_aloud_text: direct.clone(),
        direct_answer: direct,
        data_period: ctx.period_label.into(),
        as_of_date: as_of,
        understood: parsed.understood_summary,
        breakdown,
        source_refs: all_sources,
        coverage_note: coverage,
    }
}

/// Returns predefined one-tap questions for each language (FR-34).
pub fn suggested_questions(lang: QueryLang) -> Vec<&'static str> {
    match lang {
        QueryLang::En => vec![
            "What is my net worth?",
            "How much money do I have in the bank?",
            "How much did I spend last month?",
            "Which FDs mature this quarter?",
            "Did all FD interest arrive?",
            "What is due this month?",
            "How much did I spend on medical expenses?",
            "How much interest did I receive this financial year?",
            "How much do I owe on loans and cards?",
        ],
        QueryLang::Hi => vec![
            "मेरी कुल संपत्ति कितनी है?",
            "बैंक में कितना पैसा है?",
            "पिछले महीने कितना खर्च हुआ?",
            "इस तिमाही कौन सी एफडी पूरी होंगी?",
            "क्या सारा एफडी ब्याज आ गया?",
            "इस महीने क्या देय है?",
            "मेडिकल पर कितना खर्च हुआ?",
            "इस वित्त वर्ष कितना ब्याज मिला?",
            "लोन और कार्ड पर कितना बकाया है?",
        ],
    }
}

#[cfg(test)]
mod hinglish_tests {
    use super::*;

    #[test]
    fn parses_hinglish_idfc_account_balance_query() {
        let parsed = parse_question("kitna paise mere idfc account me hai");
        assert_eq!(parsed.intent, QueryIntent::BankBalance);
        assert_eq!(parsed.institution_hint.as_deref(), Some("idfc"));
    }

    #[test]
    fn parses_hinglish_spending_query() {
        let parsed = parse_question("pichle mahine kitna kharch hua");
        assert_eq!(parsed.intent, QueryIntent::TotalSpending);
        assert_eq!(parsed.period, PeriodSpec::LastMonth);
    }
}
