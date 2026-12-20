import { useRef, useState, type DragEvent } from 'react';
import { type FileReviewDto, ingestFiles, isNativeDesktop, scanImageOcr } from './api';
import { type LangCode } from './i18n';

interface SelectedFileItem {
  id: string;
  file: File;
  passwordInput: string;
  result?: FileReviewDto;
}

export function UploadReview({
  lang,
  onClose,
  onImported,
}: {
  lang: LangCode;
  onClose: () => void;
  onImported?: (summaryMessage: string) => void;
}) {
  const [files, setFiles] = useState<SelectedFileItem[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [lastSummary, setLastSummary] = useState<string | null>(null);
  const [lastWarnings, setLastWarnings] = useState<string[]>([]);
  const [ocrText, setOcrText] = useState<string | null>(null);
  const ocrInputRef = useRef<HTMLInputElement | null>(null);
  const inputRef = useRef<HTMLInputElement | null>(null);
  const native = isNativeDesktop();

  const addFiles = (list: FileList | null) => {
    if (!list) return;
    setError(null);
    setLastSummary(null);
    const incoming: SelectedFileItem[] = Array.from(list).map((f) => ({
      id: `${f.name}-${f.size}-${Math.random().toString(36).slice(2, 8)}`,
      file: f,
      passwordInput: '',
    }));
    setFiles((prev) => [...prev, ...incoming]);
    // Reset input so re-selecting the same file always fires onChange.
    if (inputRef.current) {
      inputRef.current.value = '';
    }
  };

  const onDrop = (e: DragEvent<HTMLDivElement>) => {
    e.preventDefault();
    addFiles(e.dataTransfer.files);
  };

  const removeFile = (id: string) => {
    setFiles((prev) => prev.filter((f) => f.id !== id));
  };

  const updatePassword = (id: string, passwordInput: string) => {
    setFiles((prev) => prev.map((f) => (f.id === id ? { ...f, passwordInput } : f)));
  };

  const runImport = async () => {
    if (files.length === 0) return;
    setError(null);
    setLastSummary(null);
    setLastWarnings([]);
    if (!native) {
      setError(
        lang === 'hi'
          ? 'स्टैंडअलोन ब्राउज़र प्रीव्यू में असली SQLCipher डेटाबेस और Rust पार्सर जुड़ा नहीं है। आयात करने के लिए Tauri डेस्कटॉप ऐप चलाएँ।'
          : 'Native Rust parser and encrypted SQLCipher database are not attached in browser preview. Launch the Tauri desktop app to import and save documents.'
      );
      return;
    }
    setBusy(true);
    try {
      const payloads = await Promise.all(
        files.map(async (item) => {
          const buf = new Uint8Array(await item.file.arrayBuffer());
          return {
            filename: item.file.name,
            bytes: Array.from(buf),
            password: item.passwordInput.trim() ? item.passwordInput : null,
          };
        })
      );
      const results = await ingestFiles(payloads);

      let importedCount = 0;
      let duplicateCount = 0;
      let totalTxnsSaved = 0;
      const warningsCollected: string[] = [];
      const remaining: SelectedFileItem[] = [];

      files.forEach((item, idx) => {
        const res = results[idx];
        if (!res) {
          remaining.push(item);
          return;
        }
        if (res.status === 'imported') {
          importedCount += 1;
          totalTxnsSaved += res.saved_txn_count;
          res.warnings.forEach((w) => warningsCollected.push(`${res.filename}: ${w}`));
        } else if (res.status === 'duplicate') {
          duplicateCount += 1;
        } else {
          // Keep only files that still need user action (password or error).
          remaining.push({ ...item, result: res });
        }
      });

      setFiles(remaining);
      setLastWarnings(warningsCollected);

      const parts: string[] = [];
      if (importedCount > 0) {
        parts.push(
          lang === 'hi'
            ? `${importedCount} फ़ाइल सुरक्षित सहेजी गई (${totalTxnsSaved} लेन-देन)`
            : `Saved ${importedCount} file${importedCount === 1 ? '' : 's'} safely (${totalTxnsSaved} transaction${totalTxnsSaved === 1 ? '' : 's'})`
        );
      }
      if (duplicateCount > 0) {
        parts.push(
          lang === 'hi'
            ? `${duplicateCount} पहले से मौजूद फ़ाइल छोड़ दी गई`
            : `Skipped ${duplicateCount} duplicate file${duplicateCount === 1 ? '' : 's'} so nothing is counted twice`
        );
      }
      if (remaining.length > 0) {
        parts.push(
          lang === 'hi'
            ? `${remaining.length} फ़ाइल पर आपकी जाँच बाकी है`
            : `${remaining.length} file${remaining.length === 1 ? '' : 's'} still need your attention below`
        );
      }
      const summary = parts.join(' · ') || 'No changes made.';
      setLastSummary(summary);
      if (importedCount > 0 || duplicateCount > 0) {
        onImported?.(summary);
      }
    } catch (err) {
      const msg = (err as { message?: string })?.message ?? String(err);
      setError(msg);
    } finally {
      setBusy(false);
    }
  };

  return (
    <section className="ps-panel" aria-label="Add and review documents">
      <div className="ps-panel-header">
        <h2>{lang === 'hi' ? 'दस्तावेज़ जोड़ें और आयात करें' : 'Add & Import Documents'}</h2>
        <button type="button" className="ps-btn-secondary" onClick={onClose}>
          {lang === 'hi' ? 'बंद करें' : 'Close'}
        </button>
      </div>

      {!native && (
        <div className="ps-notice" role="status">
          {lang === 'hi'
            ? 'केवल प्रीव्यू मोड: असली SQLCipher डेटाबेस से जोड़ने के लिए Tauri डेस्कटॉप ऐप चलाएँ।'
            : 'Preview mode only: native SQLCipher IPC is not attached in a plain browser.'}
        </div>
      )}

      {lastSummary && (
        <div className="ps-notice ps-notice-bar" role="status" aria-live="polite">
          <span>{lastSummary}</span>
          {files.length === 0 && (
            <button type="button" className="ps-btn-primary" onClick={onClose}>
              {lang === 'hi' ? 'हो गया' : 'Done'}
            </button>
          )}
        </div>
      )}

      {lastWarnings.length > 0 && (
        <div className="ps-panel-subtle" role="status">
          {lastWarnings.map((w, i) => (
            <p key={i} className="ps-warning-text">
              {w}
            </p>
          ))}
        </div>
      )}

      <div className="ps-dropzone" onDragOver={(e) => e.preventDefault()} onDrop={onDrop}>
        <p className="ps-dropzone-title">
          {lang === 'hi'
            ? 'यहाँ CSV, XLS, XLSX या PDF फ़ाइलें खींचकर छोड़ें'
            : 'Drag and drop CSV, XLS, XLSX, or PDF files here'}
        </p>
        <label className="ps-btn-primary">
          {lang === 'hi' ? 'फ़ाइलें चुनें' : 'Choose Files'}
          <input
            ref={inputRef}
            type="file"
            multiple
            accept=".csv,.xls,.xlsx,.pdf"
            className="ps-file-input"
            onChange={(e) => addFiles(e.target.files)}
          />
        </label>
      </div>

      {error && (
        <div className="ps-error" role="alert">
          {error}
        </div>
      )}

      {native && (
        <div className="ps-panel-subtle" style={{ display: 'flex', flexDirection: 'column', gap: '0.6rem' }}>
          <div className="ps-panel-header">
            <span className="ps-row-title">Scanned Receipt / Image OCR (Offline Tesseract)</span>
            <div>
              <input
                ref={ocrInputRef}
                type="file"
                accept=".png,.jpg,.jpeg,.tif,.tiff,.bmp,image/png,image/jpeg"
                className="ps-file-input"
                onChange={async (e) => {
                  const img = e.target.files?.[0];
                  e.target.value = '';
                  if (!img) return;
                  setBusy(true);
                  setError(null);
                  setOcrText(null);
                  try {
                    const bytes = Array.from(new Uint8Array(await img.arrayBuffer()));
                    const text = await scanImageOcr(img.name, bytes);
                    setOcrText(text || '(No readable text detected in image)');
                  } catch (err) {
                    setError((err as { message?: string })?.message ?? String(err));
                  } finally {
                    setBusy(false);
                  }
                }}
              />
              <button type="button" className="ps-btn-secondary" disabled={busy} onClick={() => ocrInputRef.current?.click()}>
                Scan Image (OCR)
              </button>
            </div>
          </div>
          {ocrText && (
            <pre style={{ margin: 0, whiteSpace: 'pre-wrap', fontSize: '0.82rem', maxHeight: 180, overflowY: 'auto', color: 'var(--ps-ink)' }}>
              {ocrText}
            </pre>
          )}
        </div>
      )}

      {files.length > 0 && (
        <>
          <div className="ps-notice ps-notice-bar" role="status" aria-live="polite">
            <span>
              {files.length} {lang === 'hi' ? 'फ़ाइलें चुनी गईं' : 'files ready'}
            </span>
            <div className="ps-choice-group">
              <button
                type="button"
                className="ps-btn-secondary"
                disabled={busy}
                onClick={() => setFiles([])}
              >
                {lang === 'hi' ? 'सब हटाएँ' : 'Clear All'}
              </button>
              <button type="button" className="ps-btn-primary" disabled={busy} onClick={runImport}>
                {busy
                  ? lang === 'hi'
                    ? 'प्रोसेस हो रहा है...'
                    : 'Extracting & Saving...'
                  : lang === 'hi'
                    ? 'निकालें और सुरक्षित सहेजें'
                    : 'Extract & Save'}
              </button>
            </div>
          </div>

          {files.map((item) => (
            <div key={item.id} className="ps-panel-subtle">
              <div className="ps-panel-header">
                <strong>{item.file.name}</strong>
                <div className="ps-choice-group">
                  <span className="ps-meta-label">
                    {(item.file.size / 1024).toFixed(1)} KB
                    {item.result ? ` · ${item.result.status}` : ' · queued'}
                  </span>
                  <button
                    type="button"
                    className="ps-btn-secondary"
                    disabled={busy}
                    onClick={() => removeFile(item.id)}
                  >
                    {lang === 'hi' ? 'हटाएँ' : 'Remove'}
                  </button>
                </div>
              </div>

              {item.result?.error_message && (
                <p className="ps-error">{item.result.error_message}</p>
              )}

              {(!item.result || item.result.status === 'needs_password') && (
                <div className="ps-empty-cta">
                  <label htmlFor={`pw-${item.id}`} className="ps-label">
                    {lang === 'hi'
                      ? 'PDF पासवर्ड (यदि लागू हो)'
                      : 'PDF password (if protected)'}
                  </label>
                  <input
                    id={`pw-${item.id}`}
                    type="password"
                    className="ps-input"
                    value={item.passwordInput}
                    onChange={(e) => updatePassword(item.id, e.target.value)}
                  />
                </div>
              )}
            </div>
          ))}
        </>
      )}
    </section>
  );
}
