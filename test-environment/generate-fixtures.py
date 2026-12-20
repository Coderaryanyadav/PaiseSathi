#!/usr/bin/env python3
"""
Paisa Saathi — Synthetic Indian Family, Document Fixture & Independent Expected-Results Generator.

Guarantees:
- 100% synthetic fictional data (family_demo_001: Aarav Sharma & Meera Sharma).
- ZERO floating-point math for currency (strict integer paise everywhere).
- Generates REAL multi-page PDFs, valid XLSX workbooks (pure stdlib zipfile), CSVs,
  and all 19 safe, bounded edge-case fixtures.
- Computes `test-environment/expected-results.json` INDEPENDENTLY from Rust production code.
"""

from __future__ import annotations

import csv
import datetime
import hashlib
import json
import pathlib
import zipfile
from decimal import Decimal, ROUND_HALF_UP

ROOT = pathlib.Path(__file__).resolve().parent.parent
TEST_ENV = ROOT / "test-environment"
FAM_DIR = TEST_ENV / "families" / "family_demo_001"
EDGE_DIR = TEST_ENV / "edge-cases"


def fmt_inr_plain(paise: int) -> str:
    sign = "-" if paise < 0 else ""
    a = abs(paise)
    return f"{sign}{a // 100}.{a % 100:02d}"


def build_minimal_pdf(pages_lines: list[list[str]]) -> bytes:
    """Create a real, valid, multi-page digital PDF (Type1 Helvetica, line-preserving T*)."""
    objs: list[bytes] = []

    def add_obj(body: bytes) -> int:
        objs.append(body)
        return len(objs)

    def pdf_escape(s: str) -> str:
        return s.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)")

    font_id = add_obj(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>")
    pages_placeholder_id = add_obj(b"")  # filled after pages are created
    page_ids: list[int] = []

    for idx, lines in enumerate(pages_lines, start=1):
        stream_parts = [
            "BT",
            "/F1 10 Tf",
            "14 TL",
            "40 770 Td",
        ]
        for line in lines:
            stream_parts.append(f"({pdf_escape(line)}) Tj T*")
        if lines:
            stream_parts.append(f"(--- Page {idx} of {len(pages_lines)} | SYNTHETIC TEST DATA ---) Tj")
        stream_parts.append("ET")
        stream_bytes = "\n".join(stream_parts).encode("latin-1", errors="replace")
        content_id = add_obj(
            f"<< /Length {len(stream_bytes)} >>\nstream\n".encode("ascii")
            + stream_bytes
            + b"\nendstream"
        )
        page_id = add_obj(
            f"<< /Type /Page /Parent {pages_placeholder_id} 0 R "
            f"/MediaBox [0 0 612 792] /Resources << /Font << /F1 {font_id} 0 R >> >> "
            f"/Contents {content_id} 0 R >>".encode("ascii")
        )
        page_ids.append(page_id)

    kids = " ".join(f"{pid} 0 R" for pid in page_ids)
    objs[pages_placeholder_id - 1] = (
        f"<< /Type /Pages /Kids [ {kids} ] /Count {len(page_ids)} >>".encode("ascii")
    )
    catalog_id = add_obj(f"<< /Type /Catalog /Pages {pages_placeholder_id} 0 R >>".encode("ascii"))

    out = bytearray(b"%PDF-1.4\n")
    offsets = [0]
    for i, body in enumerate(objs, start=1):
        offsets.append(len(out))
        out.extend(f"{i} 0 obj\n".encode("ascii"))
        out.extend(body)
        out.extend(b"\nendobj\n")

    xref_pos = len(out)
    out.extend(f"xref\n0 {len(objs) + 1}\n".encode("ascii"))
    out.extend(b"0000000000 65535 f \n")
    for off in offsets[1:]:
        out.extend(f"{off:010d} 00000 n \n".encode("ascii"))
    out.extend(
        f"trailer\n<< /Size {len(objs) + 1} /Root {catalog_id} 0 R >>\n"
        f"startxref\n{xref_pos}\n%%EOF\n".encode("ascii")
    )
    return bytes(out)


def xml_escape(s: str) -> str:
    return (
        s.replace("&", "&amp;")
        .replace("<", "&lt;")
        .replace(">", "&gt;")
        .replace('"', "&quot;")
    )


def write_xlsx(path: pathlib.Path, sheets: list[tuple[str, list[list[str]]]]) -> None:
    """Create a valid, multi-sheet OOXML .xlsx file using pure Python stdlib."""
    with zipfile.ZipFile(path, "w", compression=zipfile.ZIP_DEFLATED) as zf:
        sheet_overrides = "".join(
            f'<Override PartName="/xl/worksheets/sheet{i}.xml" '
            f'ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>'
            for i in range(1, len(sheets) + 1)
        )
        zf.writestr(
            "[Content_Types].xml",
            '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
            '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
            '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
            '<Default Extension="xml" ContentType="application/xml"/>'
            '<Override PartName="/xl/workbook.xml" '
            'ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>'
            f"{sheet_overrides}</Types>",
        )
        zf.writestr(
            "_rels/.rels",
            '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
            '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
            '<Relationship Id="rId1" '
            'Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" '
            'Target="xl/workbook.xml"/></Relationships>',
        )
        sheet_tags = "".join(
            f'<sheet name="{xml_escape(name)}" sheetId="{i}" r:id="rId{i}"/>'
            for i, (name, _) in enumerate(sheets, start=1)
        )
        zf.writestr(
            "xl/workbook.xml",
            '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
            '<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" '
            'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">'
            f"<sheets>{sheet_tags}</sheets></workbook>",
        )
        rels = "".join(
            f'<Relationship Id="rId{i}" '
            'Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" '
            f'Target="worksheets/sheet{i}.xml"/>'
            for i in range(1, len(sheets) + 1)
        )
        zf.writestr(
            "xl/_rels/workbook.xml.rels",
            '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
            '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
            f"{rels}</Relationships>",
        )
        for i, (_, rows) in enumerate(sheets, start=1):
            row_xml = []
            for r_idx, row in enumerate(rows, start=1):
                cells = []
                for c_idx, val in enumerate(row):
                    col_letter = chr(ord("A") + c_idx)
                    cells.append(
                        f'<c r="{col_letter}{r_idx}" t="inlineStr"><is><t>{xml_escape(str(val))}</t></is></c>'
                    )
                row_xml.append(f'<row r="{r_idx}">{"".join(cells)}</row>')
            zf.writestr(
                f"xl/worksheets/sheet{i}.xml",
                '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
                '<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">'
                f'<sheetData>{"".join(row_xml)}</sheetData></worksheet>',
            )


def generate_family() -> dict:
    for sub in ["bank_statements", "fixed_deposits", "interest_certs", "mutual_funds", "shares", "loans_cards"]:
        (FAM_DIR / sub).mkdir(parents=True, exist_ok=True)
    EDGE_DIR.mkdir(parents=True, exist_ok=True)

    # 12 months: FY 2025-26 (Apr 2025 - Mar 2026)
    months = [
        (2025, 4), (2025, 5), (2025, 6), (2025, 7), (2025, 8), (2025, 9),
        (2025, 10), (2025, 11), (2025, 12), (2026, 1), (2026, 2), (2026, 3),
    ]

    # Exact integer paise opening balances
    sbi_open = 15_000_000   # Rs. 1,50,000.00 (Aarav Sharma, ••4101)
    hdfc_open = 9_500_000   # Rs.   95,000.00 (Meera Sharma, ••5202)
    icici_open = 6_000_000  # Rs.   60,000.00 (Aarav Sharma, ••6303)
    axis_open = 4_000_000   # Rs.   40,000.00 (Meera Sharma, ••7404)

    sbi_bal = sbi_open
    hdfc_bal = hdfc_open
    icici_bal = icici_open
    axis_bal = axis_open

    sbi_rows: list[list[str]] = []
    hdfc_rows: list[list[str]] = []
    icici_rows: list[list[str]] = []
    axis_rows: list[list[str]] = []

    total_external_income = 0
    total_external_expense = 0
    total_internal_transfers = 0
    monthly_totals: dict[str, dict[str, int]] = {}

    for (yr, mo) in months:
        mkey = f"{yr:04d}-{mo:02d}"
        m_inc = 0
        m_exp = 0
        m_tr = 0

        def post_sbi(day: int, desc: str, ref: str, amt: int, internal: bool = False):
            nonlocal sbi_bal, total_external_income, total_external_expense, total_internal_transfers, m_inc, m_exp, m_tr
            sbi_bal += amt
            dr = fmt_inr_plain(-amt) if amt < 0 else ""
            cr = fmt_inr_plain(amt) if amt > 0 else ""
            sbi_rows.append([f"{day:02d}/{mo:02d}/{yr}", desc, ref, dr, cr, fmt_inr_plain(sbi_bal)])
            if internal:
                if amt < 0:
                    total_internal_transfers += -amt
                    m_tr += -amt
            elif amt > 0:
                total_external_income += amt
                m_inc += amt
            else:
                total_external_expense += -amt
                m_exp += -amt

        def post_hdfc(day: int, desc: str, ref: str, amt: int, internal: bool = False):
            nonlocal hdfc_bal, total_external_income, total_external_expense, total_internal_transfers, m_inc, m_exp, m_tr
            hdfc_bal += amt
            hdfc_rows.append([f"{day:02d}/{mo:02d}/{yr}", desc, ref, fmt_inr_plain(amt), fmt_inr_plain(hdfc_bal)])
            if internal:
                if amt < 0:
                    total_internal_transfers += -amt
                    m_tr += -amt
            elif amt > 0:
                total_external_income += amt
                m_inc += amt
            else:
                total_external_expense += -amt
                m_exp += -amt

        def post_icici(day: int, desc: str, ref: str, amt: int):
            nonlocal icici_bal, total_external_income, total_external_expense, m_inc, m_exp
            icici_bal += amt
            dr = fmt_inr_plain(-amt) if amt < 0 else ""
            cr = fmt_inr_plain(amt) if amt > 0 else ""
            icici_rows.append([f"{day:02d}-{mo:02d}-{yr}", desc, ref, dr, cr, fmt_inr_plain(icici_bal)])
            if amt > 0:
                total_external_income += amt
                m_inc += amt
            else:
                total_external_expense += -amt
                m_exp += -amt

        def post_axis(day: int, desc: str, ref: str, amt: int):
            nonlocal axis_bal, total_external_income, total_external_expense, m_inc, m_exp
            axis_bal += amt
            marker = "Cr" if amt > 0 else "Dr"
            axis_rows.append([f"{day:02d}/{mo:02d}/{yr}", desc, ref, fmt_inr_plain(abs(amt)), marker, fmt_inr_plain(axis_bal)])
            if amt > 0:
                total_external_income += amt
                m_inc += amt
            else:
                total_external_expense += -amt
                m_exp += -amt

        # Regular income & core expenses
        post_sbi(1, "Pension Credit - Govt Treasury", f"PEN{yr}{mo:02d}", 6_500_000)       # Rs. 65,000
        post_hdfc(2, "Consulting Honorarium", f"SAL{yr}{mo:02d}", 3_500_000)              # Rs. 35,000
        # Internal transfer SBI -> HDFC (shared UTR, must NOT inflate income/expense!)
        post_sbi(5, "NEFT Transfer to HDFC Spouse Acct", f"UTR{yr}{mo:02d}TR", -1_000_000, internal=True)
        post_hdfc(5, "NEFT Transfer from SBI Primary Acct", f"UTR{yr}{mo:02d}TR", 1_000_000, internal=True)
        # Household & living
        post_sbi(7, "UPI Grocery Store", f"UPI{yr}{mo:02d}01", -650_000)                  # Rs. 6,500
        post_sbi(10, "Electricity & Water Bill", f"UTL{yr}{mo:02d}", -240_000)            # Rs. 2,400
        post_sbi(12, "Medical Clinic & Pharmacy", f"MED{yr}{mo:02d}", -320_000)           # Rs. 3,200
        # Twin genuine identical Rs. 500 ATM withdrawals on same day (MUST BOTH SURVIVE!)
        post_sbi(15, "ATM Cash Withdrawal", f"ATM{yr}{mo:02d}A", -50_000)                 # Rs. 500
        post_sbi(15, "ATM Cash Withdrawal", f"ATM{yr}{mo:02d}B", -50_000)                 # Rs. 500
        post_hdfc(18, "Transport & Fuel", f"TRN{yr}{mo:02d}", -180_000)                   # Rs. 1,800
        post_hdfc(20, "Household Supplies", f"HHD{yr}{mo:02d}", -220_000)                 # Rs. 2,200
        post_icici(22, "Home Loan EMI Auto-Debit", f"EMI{yr}{mo:02d}", -1_200_000)        # Rs. 12,000
        post_axis(25, "Credit Card Auto-Pay", f"CCB{yr}{mo:02d}", -450_000)               # Rs. 4,500
        # Quarterly interest credits
        if mo in (6, 9, 12, 3):
            post_sbi(28, "Savings Interest Credit", f"INT{yr}{mo:02d}", 120_000)          # Rs. 1,200
            post_hdfc(28, "FD Quarterly Interest Payout", f"FDINT{yr}{mo:02d}", 450_000)  # Rs. 4,500
        # Annual insurance, refund, reversal, and unusual review item
        if mo == 5:
            post_sbi(19, "Health Insurance Premium", "INS202505", -2_500_000)             # Rs. 25,000
        if mo == 8:
            post_hdfc(14, "Refund - Online Pharmacy", "REF202508", 85_000)                # Rs. 850
            post_sbi(21, "UPI Merchant Debit", "REV202508", -150_000)
            post_sbi(21, "UPI Merchant Reversal", "REV202508", 150_000)
        if mo == 11:
            post_sbi(26, "Large Cash Withdrawal (Verify)", "LRG202511", -3_000_000)       # Rs. 30,000

        monthly_totals[mkey] = {
            "external_income_paise": m_inc,
            "external_expense_paise": m_exp,
            "internal_transfer_paise": m_tr,
        }

    # Write SBI CSV (split Debit/Credit)
    sbi_csv = FAM_DIR / "bank_statements" / "sbi_savings_4101_fy2025_26.csv"
    with sbi_csv.open("w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["State Bank of India - Synthetic Savings Statement (Aarav Sharma, ****4101)"])
        w.writerow(["Date", "Narration", "Ref No", "Debit", "Credit", "Balance"])
        w.writerow(["01/04/2025", "Opening Balance", "", "", "", fmt_inr_plain(sbi_open)])
        w.writerows(sbi_rows)
        w.writerow(["31/03/2026", "Closing Balance", "", "", "", fmt_inr_plain(sbi_bal)])

    # Write HDFC XLSX (multi-sheet workbook, single signed amount)
    hdfc_xlsx = FAM_DIR / "bank_statements" / "hdfc_savings_5202_fy2025_26.xlsx"
    write_xlsx(
        hdfc_xlsx,
        [
            ("Summary", [
                ["HDFC Bank - Synthetic Statement (Meera Sharma, ****5202)"],
                ["Period", "01/04/2025 to 31/03/2026"],
                ["Opening Balance", fmt_inr_plain(hdfc_open)],
                ["Closing Balance", fmt_inr_plain(hdfc_bal)],
            ]),
            ("Transactions", [
                ["Date", "Description", "Ref No", "Amount", "Balance"],
                ["01/04/2025", "Opening Balance", "", "", fmt_inr_plain(hdfc_open)],
                *hdfc_rows,
                ["31/03/2026", "Closing Balance", "", "", fmt_inr_plain(hdfc_bal)],
            ]),
        ],
    )

    # Write ICICI CSV
    icici_csv = FAM_DIR / "bank_statements" / "icici_savings_6303_fy2025_26.csv"
    with icici_csv.open("w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["ICICI Bank - Synthetic Statement (Aarav Sharma, ****6303)"])
        w.writerow(["Date", "Particulars", "Ref", "Debit", "Credit", "Balance"])
        w.writerow(["01-04-2025", "Opening Balance", "", "", "", fmt_inr_plain(icici_open)])
        w.writerows(icici_rows)
        w.writerow(["31-03-2026", "Closing Balance", "", "", "", fmt_inr_plain(icici_bal)])

    # Write Axis CSV (Dr/Cr marker column)
    axis_csv = FAM_DIR / "bank_statements" / "axis_savings_7404_fy2025_26.csv"
    with axis_csv.open("w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["Axis Bank - Synthetic Statement (Meera Sharma, ****7404)"])
        w.writerow(["Date", "Description", "Ref No", "Amount", "Dr/Cr", "Balance"])
        w.writerow(["01/04/2025", "Opening Balance", "", "", "", fmt_inr_plain(axis_open)])
        w.writerows(axis_rows)
        w.writerow(["31/03/2026", "Closing Balance", "", "", "", fmt_inr_plain(axis_bal)])

    # Write multi-page realistic synthetic PDF bank statement (SBI)
    sbi_pdf_path = FAM_DIR / "bank_statements" / "sbi_savings_4101_fy2025_26.pdf"
    pdf_pages: list[list[str]] = []
    chunk_size = 38
    for start in range(0, len(sbi_rows), chunk_size):
        header = [
            "STATE BANK OF INDIA (SYNTHETIC TEST STATEMENT)",
            "Customer: Aarav Sharma | Account: ****4101 | Period: 01/04/2025 - 31/03/2026",
            f"Opening Balance: Rs. {fmt_inr_plain(sbi_open)} | Closing Balance: Rs. {fmt_inr_plain(sbi_bal)}",
            "Date       | Description                         | Ref         | Debit     | Credit    | Balance",
            "-" * 96,
        ]
        body = [
            f"{r[0]:10} | {r[1][:35]:35} | {r[2][:11]:11} | {r[3]:>9} | {r[4]:>9} | {r[5]:>10}"
            for r in sbi_rows[start : start + chunk_size]
        ]
        pdf_pages.append(header + body)
    sbi_pdf_path.write_bytes(build_minimal_pdf(pdf_pages))

    # Fixed Deposits (3 FDs: cumulative quarterly, quarterly payout, simple short-term)
    fd_specs = [
        ("FD-DEMO-1001", "State Bank of India", 50_000_000, 725, "01/04/2025", "01/04/2026", "Quarterly Cumulative"),
        ("FD-DEMO-1002", "HDFC Bank", 25_000_000, 720, "01/04/2025", "01/04/2026", "Quarterly Payout"),
        ("FD-DEMO-1003", "ICICI Bank", 10_000_000, 650, "01/10/2025", "01/04/2026", "Simple At Maturity"),
    ]
    fd_principal_total = sum(x[2] for x in fd_specs)
    # Independent Decimal calc for FD-DEMO-1001 (quarterly compounding, 4 full quarters)
    p1 = Decimal(50_000_000)
    r1_q = Decimal(725) / Decimal(10_000) / Decimal(4)
    fd1_int = int((p1 * ((Decimal(1) + r1_q) ** 4 - Decimal(1))).quantize(Decimal("1"), rounding=ROUND_HALF_UP))
    fd2_int = int((Decimal(25_000_000) * Decimal(720) / Decimal(10_000)).quantize(Decimal("1"), rounding=ROUND_HALF_UP))
    fd3_int = int((Decimal(10_000_000) * Decimal(650) / Decimal(10_000) * Decimal(182) / Decimal(365)).quantize(Decimal("1"), rounding=ROUND_HALF_UP))

    (FAM_DIR / "fixed_deposits" / "sbi_fd_receipt_1001.pdf").write_bytes(
        build_minimal_pdf([[
            "Fixed Deposit Receipt",
            "Institution: State Bank of India",
            "FD Number: FD-DEMO-1001",
            "Principal: Rs. 5,00,000.00",
            "Rate: 7.25%",
            "Start Date: 01/04/2025",
            "Maturity Date: 01/04/2026",
            f"Maturity Amount: Rs. {fmt_inr_plain(50_000_000 + fd1_int)}",
            "Payout: Quarterly Cumulative",
        ]])
    )
    (FAM_DIR / "fixed_deposits" / "hdfc_fd_receipt_1002.pdf").write_bytes(
        build_minimal_pdf([[
            "Fixed Deposit Receipt",
            "Institution: HDFC Bank",
            "FD Number: FD-DEMO-1002",
            "Principal: Rs. 2,50,000.00",
            "Rate: 7.20%",
            "Start Date: 01/04/2025",
            "Maturity Date: 01/04/2026",
            "Maturity Amount: Rs. 2,50,000.00",
            "Payout: Quarterly",
        ]])
    )
    (FAM_DIR / "interest_certs" / "sbi_interest_cert_fy2025_26.pdf").write_bytes(
        build_minimal_pdf([[
            "FD Interest Certificate",
            "Bank: State Bank of India",
            "Financial Year: 2025-26",
            f"Interest: Rs. {fmt_inr_plain(fd1_int)}",
            f"TDS: Rs. {fmt_inr_plain(fd1_int // 10)}",
        ]])
    )

    # Mutual Funds (CAMS CAS CSV)
    mf_csv = FAM_DIR / "mutual_funds" / "cams_cas_fy2025_26.csv"
    with mf_csv.open("w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["CAMS Consolidated Account Statement (SYNTHETIC)"])
        w.writerow(["Scheme", "Type", "Date", "Units", "NAV", "Cost", "Market Value"])
        w.writerow(["Nifty 50 Index Fund - Direct", "Purchase", "10/04/2025", "1000.000", "150.00", "150000.00", "168000.00"])
        w.writerow(["Short Duration Debt Fund", "SIP", "10/05/2025", "500.000", "40.00", "20000.00", "21200.00"])
        w.writerow(["Hybrid Equity Fund", "Dividend", "20/09/2025", "0", "0", "3500.00", ""])
    mf_value_paise = 16_800_000 + 2_120_000  # Rs. 1,89,200.00

    # Shares (Zerodha Tradebook & Holdings CSV)
    eq_csv = FAM_DIR / "shares" / "zerodha_tradebook_fy2025_26.csv"
    with eq_csv.open("w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["Zerodha Tradebook (SYNTHETIC)"])
        w.writerow(["Symbol", "Trade Type", "Trade Date", "Qty", "Price", "Order ID"])
        w.writerow(["INFY-SYN", "Buy", "05/04/2025", "20", "1450.00", "ORD-DEMO-1"])
        w.writerow(["TCS-SYN", "Buy", "12/06/2025", "10", "3800.00", "ORD-DEMO-2"])
        w.writerow(["HDFCBANK-SYN", "Sell", "15/09/2025", "5", "1600.00", "ORD-DEMO-3"])
    shares_value_paise = (20 * 145_000) + (10 * 380_000)  # Rs. 67,000.00 illustrative cost basis

    # Liabilities
    home_loan_paise = 120_000_000  # Rs. 12,00,000.00 outstanding
    card_due_paise = 450_000       # Rs. 4,500.00 current due

    # Family JSON profile manifest
    family_meta = {
        "family_id": "family_demo_001",
        "synthetic": True,
        "members": [
            {"id": "demo_aarav", "name": "Aarav Sharma", "role": "primary", "lang": "en"},
            {"id": "demo_meera", "name": "Meera Sharma", "role": "spouse", "lang": "hi"},
        ],
        "joint_accounts": [{"institution": "HDFC Bank", "last4": "5202", "account_type": "savings"}],
    }
    (FAM_DIR / "family_profile.json").write_text(json.dumps(family_meta, indent=2), encoding="utf-8")

    # Edge-case library (19 safe, bounded fixtures)
    (EDGE_DIR / "01_valid.pdf").write_bytes(build_minimal_pdf([["Valid PDF Test", "Bank: SBI", "Balance: Rs. 10,000.00"]]))
    (EDGE_DIR / "02_scanned_style_no_text.pdf").write_bytes(build_minimal_pdf([[]]))
    (EDGE_DIR / "03_multipage.pdf").write_bytes(build_minimal_pdf([["Page 1 content"], ["Page 2 content"], ["Page 3 content"]]))
    (EDGE_DIR / "04_corrupted.pdf").write_bytes(b"%PDF-1.4-CORRUPTED-TRUNCATED-GARBAGE")
    (EDGE_DIR / "05_empty.pdf").write_bytes(b"")
    (EDGE_DIR / "06_large_bounded.pdf").write_bytes(build_minimal_pdf([[f"Row {p}-{i}: Synthetic entry" for i in range(15)] for p in range(1, 21)]))
    write_xlsx(EDGE_DIR / "07_valid.xlsx", [("Sheet1", [["Date", "Description", "Amount"], ["01/04/2025", "Test", "100.00"]])])
    (EDGE_DIR / "08_malformed.xlsx").write_bytes(b"PK\x03\x04-NOT-A-VALID-XLSX-ARCHIVE")
    (EDGE_DIR / "09_unsupported.xyz").write_bytes(b"unsupported binary format")
    (EDGE_DIR / "10_unusual_dates.csv").write_text("Date,Description,Amount\n15-Apr-2025,Test A,100.00\n2025-04-16,Test B,-50.00\n", encoding="utf-8")
    (EDGE_DIR / "11_missing_values.csv").write_text("Date,Description,Debit,Credit,Balance\n01/04/2025,Missing Amt,,,5000.00\n", encoding="utf-8")
    (EDGE_DIR / "12_duplicate_rows.csv").write_text("Date,Description,Amount,Balance\n05/04/2025,ATM Cash,-500.00,4500.00\n05/04/2025,ATM Cash,-500.00,4000.00\n", encoding="utf-8")
    (EDGE_DIR / "13_negative_amounts.csv").write_text("Date,Description,Amount,Balance\n02/04/2025,Fee,-125.50,4874.50\n", encoding="utf-8")
    (EDGE_DIR / "14_inconsistent_balance.csv").write_text("Date,Description,Debit,Credit,Balance\n01/04/2025,Opening Balance,,,10000.00\n02/04/2025,Credit,,5000.00,12000.00\n", encoding="utf-8")
    (EDGE_DIR / "15_bad_encoding.csv").write_bytes(b"\xff\xfeinvalid-utf8\x80\x81")
    (EDGE_DIR / "16_reordered_columns.csv").write_text("Balance,Credit,Debit,Description,Date\n15000.00,5000.00,,Deposit,01/04/2025\n", encoding="utf-8")
    (EDGE_DIR / "17_ambiguous_drcr.csv").write_text("Date,Description,Amount,Dr/Cr,Balance\n03/04/2025,Mystery,500.00,??,4500.00\n", encoding="utf-8")
    # Safe bounded high-compression test (200 KB zeroes -> tiny, safely below 100 MB cap)
    with zipfile.ZipFile(EDGE_DIR / "18_bounded_zip_check.xlsx", "w", compression=zipfile.ZIP_DEFLATED) as zf:
        zf.writestr("xl/workbook.xml", "<workbook/>")
        zf.writestr("xl/worksheets/sheet1.xml", "0" * 200_000)

    # Independent expected results (ZERO calls to Rust production code!)
    bank_total = sbi_bal + hdfc_bal + icici_bal + axis_bal
    total_assets = bank_total + fd_principal_total + mf_value_paise + shares_value_paise
    total_liabilities = home_loan_paise + card_due_paise
    expected_net_worth = total_assets - total_liabilities

    expected = {
        "schema_version": 1,
        "synthetic": True,
        "computed_by": "scripts/generate-demo-fixtures.py (independent integer paise)",
        "family_id": "family_demo_001",
        "period": "FY 2025-26 (2025-04-01 to 2026-03-31)",
        "opening_balances_paise": {
            "sbi_4101": sbi_open,
            "hdfc_5202": hdfc_open,
            "icici_6303": icici_open,
            "axis_7404": axis_open,
        },
        "closing_balances_paise": {
            "sbi_4101": sbi_bal,
            "hdfc_5202": hdfc_bal,
            "icici_6303": icici_bal,
            "axis_7404": axis_bal,
            "total_bank_paise": bank_total,
        },
        "cashflow_paise": {
            "total_external_income_paise": total_external_income,
            "total_external_expense_paise": total_external_expense,
            "total_internal_transfers_excluded_paise": total_internal_transfers,
            "net_cash_movement_paise": total_external_income - total_external_expense,
        },
        "fixed_deposits_paise": {
            "total_principal_paise": fd_principal_total,
            "fd_1001_quarterly_compound_interest_paise": fd1_int,
            "fd_1002_quarterly_payout_interest_paise": fd2_int,
            "fd_1003_simple_interest_paise": fd3_int,
        },
        "investments_paise": {
            "mutual_fund_value_paise": mf_value_paise,
            "shares_cost_basis_paise": shares_value_paise,
        },
        "liabilities_paise": {
            "home_loan_paise": home_loan_paise,
            "credit_card_due_paise": card_due_paise,
            "total_liabilities_paise": total_liabilities,
        },
        "consolidated_net_worth_paise": expected_net_worth,
        "monthly_totals_paise": monthly_totals,
    }
    (TEST_ENV / "expected-results.json").write_text(json.dumps(expected, indent=2), encoding="utf-8")

    # Machine-readable test manifest
    manifest_files = []
    for p in sorted(TEST_ENV.rglob("*")):
        if p.is_file() and p.name != "manifest.json":
            data = p.read_bytes()
            manifest_files.append({
                "path": str(p.relative_to(ROOT)),
                "bytes": len(data),
                "sha256": hashlib.sha256(data).hexdigest(),
            })
    manifest = {
        "schema_version": 1,
        "synthetic": True,
        "generated_at": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "fixture_count": len(manifest_files),
        "files": manifest_files,
    }
    (TEST_ENV / "manifest.json").write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    return expected


if __name__ == "__main__":
    res = generate_family()
    print(f"GENERATED family_demo_001 + edge-cases successfully.")
    print(f"  Total bank closing:   Rs. {fmt_inr_plain(res['closing_balances_paise']['total_bank_paise'])}")
    print(f"  External income:      Rs. {fmt_inr_plain(res['cashflow_paise']['total_external_income_paise'])}")
    print(f"  External expense:     Rs. {fmt_inr_plain(res['cashflow_paise']['total_external_expense_paise'])}")
    print(f"  Internal transfers:   Rs. {fmt_inr_plain(res['cashflow_paise']['total_internal_transfers_excluded_paise'])}")
    print(f"  Consolidated NW:      Rs. {fmt_inr_plain(res['consolidated_net_worth_paise'])}")
