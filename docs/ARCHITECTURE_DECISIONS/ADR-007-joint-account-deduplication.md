# ADR-007: Joint Account Deduplication Across Consented Profiles
- **Status:** Proposed
- **Context:** FR-45/NFR-11 isolate family profiles; FR-46 requires joint accounts to be counted once in the combined family view.
- **Decision:** Only when both profiles grant explicit `view_combined` consent, propose `joint_account` matches on `(institution, last4, account_type)`. Never auto-merge silently. Upon confirmation, individual profiles keep their views and the combined view counts the account once with both owners labelled.
