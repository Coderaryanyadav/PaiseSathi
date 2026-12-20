import { useMemo, useRef, useState, type DragEvent } from 'react';
import { deleteLockerItem, type LockerItemDto, storeLockerItem } from '../api';

const LOCKER_FILTERS = [

  { key: 'all', label: 'All' },
  { key: 'fd_certificate', label: 'FD & Bank' },
  { key: 'insurance_policy', label: 'Insurance & Medical' },
  { key: 'other', label: 'ID & Tax' },
];

export function LockerPanel({
  native,
  profileId,
  items,
  onSearch,
  onNotice,
}: {
  native: boolean;
  profileId: string | null;
  items: LockerItemDto[];
  onSearch: (query: string) => Promise<void>;
  onNotice: (msg: string | null) => void;
}) {
  const [showForm, setShowForm] = useState(false);
  const [isDragging, setIsDragging] = useState(false);
  const [query, setQuery] = useState('');
  const [filterType, setFilterType] = useState('all');
  const [title, setTitle] = useState('');
  const [docType, setDocType] = useState('fd_certificate');
  const [institution, setInstitution] = useState('');
  const [docDate, setDocDate] = useState(new Date().toISOString().slice(0, 10));
  const [keywords, setKeywords] = useState('');
  const [file, setFile] = useState<File | null>(null);
  const fileRef = useRef<HTMLInputElement | null>(null);

  const visibleItems = useMemo(() => {
    const q = query.trim().toLowerCase();
    return items.filter((i) => {
      if (filterType !== 'all' && i.doc_type !== filterType) return false;
      if (!q) return true;
      return (
        i.title.toLowerCase().includes(q) ||
        (i.institution ?? '').toLowerCase().includes(q) ||
        i.doc_type.toLowerCase().includes(q) ||
        (i.document_date ?? '').toLowerCase().includes(q)
      );
    });
  }, [items, filterType, query]);

  const fmtSize = (bytes: number) =>
    bytes >= 1024 * 1024 ? `${(bytes / (1024 * 1024)).toFixed(2)} MB` : `${(bytes / 1024).toFixed(1)} KB`;

  const onDrop = (e: DragEvent<HTMLDivElement>) => {
    e.preventDefault();
    setIsDragging(false);
    const dropped = e.dataTransfer.files?.[0];
    if (dropped) {
      setFile(dropped);
      if (!title.trim()) setTitle(dropped.name.replace(/\.[^/.]+$/, ''));
    }
  };

  const handleStore = async () => {
    if (!native || !profileId) {
      onNotice('Native SQLCipher IPC is not attached in standalone browser preview.');
      return;
    }
    if (!title.trim() || !file) {
      onNotice('Enter a document title and choose a file.');
      return;
    }
    try {
      const bytes = Array.from(new Uint8Array(await file.arrayBuffer()));
      await storeLockerItem({
        profile_id: profileId,
        title: title.trim(),
        doc_type: docType,
        institution: institution.trim(),
        document_date: docDate.trim(),
        keywords: keywords.trim(),
        bytes,
      });
      setTitle('');
      setInstitution('');
      setKeywords('');
      setFile(null);
      setShowForm(false);
      if (fileRef.current) fileRef.current.value = '';
      onNotice('Document encrypted (AES-256-GCM) and saved to your Financial Locker.');
      await onSearch(query);
    } catch (err) {
      onNotice((err as { message?: string })?.message ?? String(err));
    }
  };

  return (
    <>
      <section className="ps-page-header">
        <div>
          <h2>Personal Financial Locker</h2>
          <p>Store FD certificates, insurance policies, loan papers, and ID records privately on this device.</p>
        </div>
        <div className="ps-page-actions">
          <span className="ps-badge">AES-256-GCM · SQLCipher</span>
          {native && (
            <button type="button" className="ps-btn-primary" onClick={() => setShowForm(true)}>
              + Add Document
            </button>
          )}
        </div>
      </section>

      <div className="ps-tx-toolbar" style={{ borderBottom: 'none', paddingBottom: 0 }}>
        <div className="ps-search-wrap" style={{ maxWidth: 520, flex: 1 }}>
          <svg className="ps-icon ps-search-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true">
            <circle cx="11" cy="11" r="7" />
            <path d="m20 20-3.5-3.5" />
          </svg>
          <input
            className="ps-input ps-input-search"
            style={{ paddingRight: query ? '2.5rem' : undefined }}
            aria-label="Search locker documents"
            value={query}
            onChange={(e) => {
              const v = e.target.value;
              setQuery(v);
              void onSearch(v);
            }}
            placeholder="Filter saved documents by title, bank, or date..."
          />
          {query && (
            <button
              type="button"
              aria-label="Clear search"
              onClick={() => { setQuery(''); void onSearch(''); }}
              style={{
                position: 'absolute', right: '0.65rem', border: 'none', background: 'transparent',
                cursor: 'pointer', color: 'var(--ps-ink-muted)', fontSize: '1.1rem', padding: '0.25rem',
              }}
            >
              ×
            </button>
          )}
        </div>
        <div className="ps-choice-group">
          {LOCKER_FILTERS.map((f) => (
            <button key={f.key} type="button" className="ps-chip-btn" aria-pressed={filterType === f.key} onClick={() => setFilterType(f.key)}>
              {f.label}{f.key === 'all' ? ` (${items.length})` : ''}
            </button>
          ))}
        </div>
      </div>

      {visibleItems.length === 0 ? (
        <section className="ps-panel ps-empty-centered">
          <div className="ps-empty-icon" aria-hidden="true">
            <svg width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
              <rect x="4" y="11" width="16" height="10" rx="2" />
              <path d="M8 11V7a4 4 0 0 1 8 0v4" />
            </svg>
          </div>
          <h3 style={{ margin: 0 }}>
            {items.length === 0 ? 'Your encrypted vault is empty' : 'No documents match your search'}
          </h3>
          <p className="ps-row-meta" style={{ maxWidth: 420 }}>
            {items.length === 0
              ? 'Keep FD receipts, insurance policies, loan papers, and ID records locked safely on this device.'
              : 'Try a different keyword or switch back to All categories.'}
          </p>
          {native && items.length === 0 && (
            <button type="button" className="ps-btn-primary" style={{ marginTop: '0.35rem' }} onClick={() => setShowForm(true)}>
              + Add First Document
            </button>
          )}
        </section>
      ) : (
        <section className="ps-two-col">
          {visibleItems.map((item) => (
            <article key={item.id} className="ps-panel" style={{ justifyContent: 'space-between' }}>
              <div>
                <div className="ps-panel-header" style={{ alignItems: 'flex-start' }}>
                  <div className="ps-row-title" style={{ fontSize: '1.05rem' }}>{item.title}</div>
                  <span className="ps-badge">{item.doc_type.replace('_', ' ')}</span>
                </div>
                <p className="ps-row-meta" style={{ marginTop: '0.4rem' }}>
                  {item.institution || '—'} · Saved {item.document_date || '—'} · Encrypted locally
                </p>
              </div>
              {native && profileId && (
                <div style={{ borderTop: '1px solid var(--ps-outline)', paddingTop: '0.75rem', display: 'flex', justifyContent: 'flex-end' }}>
                  <button
                    type="button"
                    className="ps-btn-secondary"
                    onClick={async () => {
                      try {
                        await deleteLockerItem(profileId, item.id);
                        onNotice('Document securely overwritten and deleted from Locker.');
                        await onSearch(query);
                      } catch (err) {
                        onNotice((err as { message?: string })?.message ?? String(err));
                      }
                    }}
                  >
                    Secure Delete
                  </button>
                </div>
              )}
            </article>
          ))}
        </section>
      )}

      {native && showForm && (
        <div className="ps-modal-backdrop" role="dialog" aria-modal="true" aria-label="Add Encrypted Document">
          <div className="ps-modal-card ps-modal-wide">
            <div className="ps-panel-header">
              <h3>Add Encrypted Document</h3>
              <button type="button" className="ps-btn-secondary" onClick={() => setShowForm(false)}>
                Close
              </button>
            </div>
            <div
              className={isDragging ? 'ps-dropzone ps-dropzone-active' : 'ps-dropzone'}
              onDragOver={(e) => { e.preventDefault(); setIsDragging(true); }}
              onDragLeave={() => setIsDragging(false)}
              onDrop={onDrop}
              onClick={() => fileRef.current?.click()}
            >
              <p className="ps-dropzone-title">
                {file
                  ? `${file.name} · ${fmtSize(file.size)}`
                  : 'Drag and drop a file here, or click to browse'}
              </p>
              <p className="ps-row-meta" style={{ margin: '0 0 0.85rem' }}>
                {file ? 'Ready to encrypt with AES-256-GCM' : 'Accepted formats: PDF, JPG, PNG'}
              </p>
              <input
                ref={fileRef}
                type="file"
                accept=".pdf,.jpg,.jpeg,.png,application/pdf,image/jpeg,image/png"
                className="ps-file-input"
                onChange={(e) => {
                  const picked = e.target.files?.[0] ?? null;
                  setFile(picked);
                  if (picked && !title.trim()) setTitle(picked.name.replace(/\.[^/.]+$/, ''));
                }}
              />
              <span className="ps-btn-secondary">{file ? 'Change File' : 'Browse Files'}</span>
            </div>
            <div className="ps-field-grid-2">
              <div>
                <label htmlFor="ps-lk-title" className="ps-label">Document title</label>
                <input id="ps-lk-title" className="ps-input" value={title} onChange={(e) => setTitle(e.target.value)} placeholder="e.g., SBI Senior FD Certificate" />
              </div>
              <div>
                <label htmlFor="ps-lk-type" className="ps-label">Document type</label>
                <select id="ps-lk-type" className="ps-input" value={docType} onChange={(e) => setDocType(e.target.value)}>
                  <option value="fd_certificate">FD Certificate</option>
                  <option value="insurance_policy">Insurance Policy</option>
                  <option value="loan_paper">Loan Paper</option>
                  <option value="statement_original">Original Statement</option>
                  <option value="other">Other</option>
                </select>
              </div>
              <div>
                <label htmlFor="ps-lk-inst" className="ps-label">Institution</label>
                <input id="ps-lk-inst" className="ps-input" value={institution} onChange={(e) => setInstitution(e.target.value)} placeholder="e.g., SBI" />
              </div>
              <div>
                <label htmlFor="ps-lk-date" className="ps-label">Document date</label>
                <input id="ps-lk-date" className="ps-input" type="date" value={docDate} onChange={(e) => setDocDate(e.target.value)} />
              </div>
            </div>
            <div>
              <label htmlFor="ps-lk-kw" className="ps-label">Keywords (optional)</label>
              <input id="ps-lk-kw" className="ps-input" value={keywords} onChange={(e) => setKeywords(e.target.value)} placeholder="e.g., renewal nominee 2026" />
            </div>
            <div style={{ display: 'flex', justifyContent: 'flex-end', gap: '0.6rem' }}>
              <button type="button" className="ps-btn-secondary" onClick={() => setShowForm(false)}>
                Cancel
              </button>
              <button type="button" className="ps-btn-primary" onClick={() => void handleStore()}>
                Encrypt &amp; Store
              </button>
            </div>
          </div>
        </div>
      )}
    </>
  );
}

