import { useEffect, useMemo, useState } from 'react';
import { applyRulesExisting, type CategoryRuleDto, formatPaiseInr, restoreBuiltinRules, saveRule, type StoredTransactionDto, undoRules } from '../api';

export function RulesPanel({
  native,
  profileId,
  rules,
  txns,
  onRulesChanged,
  onAppliedExisting,
  onNotice,
}: {
  native: boolean;
  profileId: string | null;
  rules: CategoryRuleDto[];
  txns: StoredTransactionDto[];
  onRulesChanged: (next: CategoryRuleDto[]) => void;
  onAppliedExisting: () => Promise<void>;
  onNotice: (msg: string | null) => void;
}) {
  const [editingId, setEditingId] = useState<string | null>(null);
  const [keyword, setKeyword] = useState('');
  const [debouncedKeyword, setDebouncedKeyword] = useState('');
  const [category, setCategory] = useState('medical');
  const [priority, setPriority] = useState('40');

  useEffect(() => {
    const id = window.setTimeout(() => setDebouncedKeyword(keyword), 300);
    return () => window.clearTimeout(id);
  }, [keyword]);

  // Live impact preview computed automatically (300ms debounce) as user types
  const liveMatches = useMemo(() => {
    const q = debouncedKeyword.trim().toLowerCase();
    if (!q) return [];
    return txns.filter((t) => t.description.toLowerCase().includes(q));
  }, [debouncedKeyword, txns]);

  const liveImpactPaise = useMemo(
    () => liveMatches.reduce((sum, t) => sum + Math.abs(t.amount_paise), 0),
    [liveMatches]
  );

  const ruleMatchCount = (kw: string) => {
    const q = kw.trim().toLowerCase();
    if (!q) return 0;
    return txns.filter((t) => t.description.toLowerCase().includes(q)).length;
  };

  const handleSave = async () => {
    if (!native) {
      onNotice('Native SQLCipher IPC is not attached in standalone browser preview.');
      return;
    }
    if (!keyword.trim() || !category.trim()) {
      onNotice('Enter both a keyword and a target category.');
      return;
    }
    try {
      const next = await saveRule({
        id: editingId,
        priority: Number(priority) || 40,
        enabled: true,
        keyword: keyword.trim(),
        target_category: category.trim(),
      });
      onRulesChanged(next);
      setKeyword('');
      setEditingId(null);
      onNotice('Rule saved to encrypted SQLCipher.');
    } catch (err) {
      onNotice((err as { message?: string })?.message ?? String(err));
    }
  };

  return (
    <>
      <section className="ps-page-header">
        <div>
          <h2>Rules Editor &amp; Preview</h2>
          <p>Deterministic keyword rules organize your transactions the same way every time — no cloud AI.</p>
        </div>
        {native && (
          <div className="ps-page-actions">
            {profileId && (
              <button
                type="button"
                className="ps-btn-primary"
                onClick={async () => {
                  try {
                    const count = await applyRulesExisting(profileId);
                    await onAppliedExisting();
                    onNotice(`Applied active rules to ${count} existing transaction${count === 1 ? '' : 's'}.`);
                  } catch (err) {
                    onNotice((err as { message?: string })?.message ?? String(err));
                  }
                }}
              >
                Apply to Existing
              </button>
            )}
            <button type="button" className="ps-btn-secondary" onClick={async () => onRulesChanged(await undoRules())}>
              Undo
            </button>
            <button type="button" className="ps-btn-secondary" onClick={async () => onRulesChanged(await restoreBuiltinRules())}>
              Restore Built-in
            </button>
          </div>
        )}
      </section>

      <section className="ps-two-col-stretch">
        {native && (
          <article className="ps-panel">
            <div className="ps-panel-header">
              <h3>{editingId ? 'Edit Rule' : 'Add Category Rule'}</h3>
              {editingId && (
                <button type="button" className="ps-btn-link" onClick={() => { setEditingId(null); setKeyword(''); }}>
                  Cancel Edit
                </button>
              )}
            </div>
            <div>
              <label htmlFor="ps-rule-kw" className="ps-label">If description contains</label>
              <input id="ps-rule-kw" className="ps-input" value={keyword} onChange={(e) => setKeyword(e.target.value)} placeholder="Type a keyword (e.g., APOLLO, EMI, ATM)" />
            </div>
            <div className="ps-field-grid-2">
              <div>
                <label htmlFor="ps-rule-cat" className="ps-label">Category</label>
                <select id="ps-rule-cat" className="ps-input" value={category} onChange={(e) => setCategory(e.target.value)}>
                  <option value="medical">Medical &amp; Pharmacy</option>
                  <option value="grocery">Groceries &amp; Household</option>
                  <option value="utility">Electricity, Gas &amp; Bills</option>
                  <option value="emi">Loan EMI</option>
                  <option value="income">Pension &amp; Interest</option>
                </select>
              </div>
              <div>
                <label htmlFor="ps-rule-pri" className="ps-label">Priority</label>
                <input id="ps-rule-pri" type="number" className="ps-input" value={priority} onChange={(e) => setPriority(e.target.value)} />
              </div>
            </div>
            <div style={{ marginTop: 'auto' }}>
              <button type="button" className="ps-btn-primary" style={{ width: '100%' }} onClick={() => void handleSave()}>
                {editingId ? 'Update Rule' : 'Save Rule'}
              </button>
            </div>
          </article>
        )}

        <article className="ps-panel">
          <div className="ps-panel-header">
            <div>
              <h3>Impact Preview</h3>
              <p className="ps-row-meta">
                {debouncedKeyword.trim()
                  ? `${liveMatches.length} of ${txns.length} transactions match "${debouncedKeyword.trim()}"`
                  : 'Type a keyword on the left to preview matches'}
              </p>
            </div>
            <span className="ps-quiet-meta">
              <span className="ps-live-dot" aria-hidden="true" />
              {keyword.trim() !== debouncedKeyword.trim() ? 'Updating…' : 'Live preview'}
            </span>
          </div>
          {liveMatches.length > 0 && (
            <div className="ps-kpi-row ps-divider-top" style={{ fontSize: '0.88rem' }}>
              <span className="ps-row-title">
                {liveMatches.length} matching transaction{liveMatches.length === 1 ? '' : 's'}
              </span>
              <span className="ps-row-amount">{formatPaiseInr(liveImpactPaise)} total impact</span>
            </div>
          )}
          {liveMatches.length > 0 ? (
            <ul className="ps-list">
              {liveMatches.slice(0, 6).map((tx) => (
                <li key={tx.id} className="ps-list-row">
                  <div>
                    <div className="ps-row-title">{tx.description}</div>
                    <div className="ps-row-meta">
                      {tx.txn_date} · &rarr; {category}
                    </div>
                  </div>
                  <span className={`ps-row-amount ${tx.amount_paise >= 0 ? 'ps-money-in' : 'ps-money-out'}`}>
                    {tx.amount_paise >= 0 ? '+' : ''}
                    {formatPaiseInr(tx.amount_paise)}
                  </span>
                </li>
              ))}
            </ul>
          ) : (
            <div className="ps-empty-centered" style={{ flex: 1, padding: '2rem 1rem' }}>
              <div className="ps-empty-icon" aria-hidden="true">
                <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
                  <circle cx="11" cy="11" r="7" />
                  <path d="m20 20-3.5-3.5" />
                </svg>
              </div>
              <p className="ps-row-title" style={{ margin: 0 }}>
                {debouncedKeyword.trim() ? 'No matching transactions found' : 'Preview matches live as you type'}
              </p>
              <p className="ps-meta-label" style={{ margin: 0, maxWidth: 320 }}>
                {debouncedKeyword.trim()
                  ? `Nothing matched "${debouncedKeyword.trim()}". Try a shorter keyword.`
                  : "Try typing 'UPI', 'EMI', or 'APOLLO' to preview matching transactions and total ₹ impact."}
              </p>
            </div>
          )}
        </article>
      </section>

      <section className="ps-panel">
        <div className="ps-panel-header">
          <h3>Active Rules ({rules.length})</h3>
        </div>
        <div className="ps-table-wrap">
          <table className="ps-table">
            <thead>
              <tr>
                <th>Rule Condition</th>
                <th>Matches</th>
                <th>Priority</th>
                <th>Status</th>
                <th style={{ textAlign: 'right' }}>Actions</th>
              </tr>
            </thead>
            <tbody>
              {rules.map((r) => {
                const count = ruleMatchCount(r.keyword);
                return (
                  <tr key={r.id}>
                    <td>
                      <span className="ps-row-title">Contains &ldquo;{r.keyword}&rdquo;</span>{' '}
                      <span className="ps-row-meta">&rarr; {r.target_category}</span>
                    </td>
                    <td className="ps-row-meta">{count} match{count === 1 ? '' : 'es'}</td>
                    <td className="ps-row-meta">P{r.priority}</td>
                    <td className="ps-row-meta">{r.enabled ? 'Enabled' : 'Disabled'}</td>
                    <td>
                      {native && (
                        <div className="ps-table-actions">
                          <button
                            type="button"
                            className="ps-btn-link"
                            style={{ textDecoration: 'none' }}
                            onClick={() => {
                              setEditingId(r.id);
                              setKeyword(r.keyword);
                              setCategory(r.target_category);
                              setPriority(String(r.priority));
                            }}
                          >
                            Edit
                          </button>
                          <button
                            type="button"
                            className="ps-btn-link"
                            style={{ color: 'var(--ps-ink-muted)', textDecoration: 'none' }}
                            onClick={async () => {
                              onRulesChanged(
                                await saveRule({
                                  id: r.id,
                                  priority: r.priority,
                                  enabled: !r.enabled,
                                  keyword: r.keyword,
                                  target_category: r.target_category,
                                })
                              );
                            }}
                          >
                            {r.enabled ? 'Disable' : 'Enable'}
                          </button>
                        </div>
                      )}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      </section>
    </>
  );
}
