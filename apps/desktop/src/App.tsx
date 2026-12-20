import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  type AccountSummary,
  addReminder,
  askQuestion,
  type CategoryRuleDto,
  changePin,
  createAccount,
  type DesktopProfile,
  exportEncryptedBackup,
  exportReportPdf,
  type FamilyProfileDto,
  formatPaiseInr,
  getAutoLockMinutes,
  getEngineStatus,
  getLastBackupAt,
  getSnapshot,
  initFirstRun,
  isNativeDesktop,
  listAccounts,
  listFamilyProfiles,
  listLockerItems,
  listReminders,
  listRules,
  listTransactions,
  type LockerItemDto,
  lockEngine,
  parseRupeesToPaise,
  type QueryAnswerDto,
  recordManualCashEntry,
  type ReminderDto,
  restoreEncryptedBackup,
  setAutoLockMinutesIpc,
  type SnapshotResponseDto,
  speakOffline,
  type StoredTransactionDto,
  toggleReminderDone,
  undoPreferences,
  unlockEngine,
  updatePreferences,
  updateTransactionCategory,
} from './api';
import { CategoryBarChart, InteractiveCalendar, MonthlyTrendChart } from './ChartsAndCalendar';
import { FamilyPanel, LockerPanel, RulesPanel } from './ExtraPanels';
import { LANGUAGE_OPTIONS, type LangCode, t } from './i18n';
import { UploadReview } from './UploadReview';

type NavSection = 'home' | 'my_money' | 'calendar' | 'reports' | 'family' | 'locker' | 'rules' | 'settings';
type ViewMode = 'simple' | 'detailed';
type TextSize = 'normal' | 'large' | 'extra_large';
type ReportRange = 'month' | 'quarter' | 'year' | 'all';

const PERIOD_LABEL = new Date().toLocaleDateString('en-IN', { month: 'long', year: 'numeric' });
const TODAY_LABEL = new Date().toLocaleDateString('en-IN', { day: '2-digit', month: 'short', year: 'numeric' });

const moneyClass = (paise: number | null | undefined) => {
  if (paise === null || paise === undefined || paise === 0) return '';
  return paise > 0 ? 'ps-money-in' : 'ps-money-out';
};

const fmtSigned = (paise: number | null | undefined) => {
  if (paise === null || paise === undefined) return 'No balance';
  if (paise > 0) return `+${formatPaiseInr(paise)}`;
  return formatPaiseInr(paise);
};

// Local inline SVG icons (zero remote CDNs)
const Icon = ({ d, lg = false }: { d: string; lg?: boolean }) => (
  <svg className={lg ? 'ps-icon ps-icon-lg' : 'ps-icon'} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
    <path d={d} />
  </svg>
);

const NAV_ITEMS: { key: NavSection; fallback: string; icon: string }[] = [
  { key: 'home', fallback: 'Home', icon: 'M3 10.5L12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-7H9v7H4a1 1 0 0 1-1-1z' },
  { key: 'my_money', fallback: 'My Money', icon: 'M3 7h18v12H3zM3 11h18M7 15h4' },
  { key: 'calendar', fallback: 'Calendar', icon: 'M3 6h18v15H3zM8 3v4M16 3v4M3 10h18' },
  { key: 'reports', fallback: 'Reports', icon: 'M4 19h16M7 16V9M12 16V5M17 16v-4' },
  { key: 'family', fallback: 'Family', icon: 'M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2M9 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8M22 21v-2a4 4 0 0 0-3-3.87' },
  { key: 'locker', fallback: 'Locker', icon: 'M5 11h14v10H5zM8 11V7a4 4 0 0 1 8 0v4' },
  { key: 'rules', fallback: 'Rules', icon: 'M4 6h16M4 12h10M4 18h16M18 10v4' },
  { key: 'settings', fallback: 'Settings', icon: 'M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33' },
];

export function App() {
  const native = isNativeDesktop();

  const [initialized, setInitialized] = useState<boolean | null>(native ? null : false);
  const [isLocked, setIsLocked] = useState<boolean>(native);
  const [profile, setProfile] = useState<DesktopProfile | null>(null);

  const [lang, setLang] = useState<LangCode>('en');
  const [viewMode, setViewMode] = useState<ViewMode>('simple');
  const [textSize, setTextSize] = useState<TextSize>('large');
  const [highContrast, setHighContrast] = useState<boolean>(() => {
    try { return window.localStorage.getItem('ps_contrast') === 'high'; } catch { return false; }
  });
  const [autoLockMinutes, setAutoLockMinutes] = useState<'5' | '15' | '30' | 'never'>(() => {
    try {
      const saved = window.localStorage.getItem('ps_auto_lock_minutes');
      return saved === '5' || saved === '15' || saved === '30' || saved === 'never' ? saved : '15';
    } catch {
      return '15';
    }
  });
  const [lastUndoGroup, setLastUndoGroup] = useState<string | null>(null);

  const [section, setSection] = useState<NavSection>('home');
  const [showUpload, setShowUpload] = useState(false);
  const [showAddAcctModal, setShowAddAcctModal] = useState(false);
  const [showCashModal, setShowCashModal] = useState(false);
  const [showPinModal, setShowPinModal] = useState(false);
  const [curPin, setCurPin] = useState('');
  const [newPin, setNewPin] = useState('');
  const [confirmPin, setConfirmPin] = useState('');
  const restoreInputRef = useRef<HTMLInputElement | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  // Setup & unlock
  const [ownerName, setOwnerName] = useState('');
  const [pinInput, setPinInput] = useState('');
  const [recoveryKeyShown, setRecoveryKeyShown] = useState<string | null>(null);

  // Hydrated SQLCipher data
  const [snapshot, setSnapshot] = useState<SnapshotResponseDto | null>(null);
  const [accounts, setAccounts] = useState<AccountSummary[]>([]);
  const [txns, setTxns] = useState<StoredTransactionDto[]>([]);
  const [reminders, setReminders] = useState<ReminderDto[]>([]);
  const [familyProfiles, setFamilyProfiles] = useState<FamilyProfileDto[]>([]);
  const [lockerItems, setLockerItems] = useState<LockerItemDto[]>([]);
  const [rules, setRules] = useState<CategoryRuleDto[]>([]);

  // Ask
  const [question, setQuestion] = useState('');
  const [answer, setAnswer] = useState<QueryAnswerDto | null>(null);

  // My Money filters & pagination
  const [txSearch, setTxSearch] = useState('');
  const [txAcctFilter, setTxAcctFilter] = useState('all');
  const [txCatFilter, setTxCatFilter] = useState('all');
  const [txDirFilter, setTxDirFilter] = useState<'all' | 'in' | 'out'>('all');
  const [ledgerLimit, setLedgerLimit] = useState(60);
  const [lastBackupAt, setLastBackupAt] = useState<string | null>(null);

  // Reports filter
  const [reportRange, setReportRange] = useState<ReportRange>('all');

  // Modals: Add Account & Quick Cash
  const [acctInst, setAcctInst] = useState('');
  const [acctName, setAcctName] = useState('');
  const [acctLast4, setAcctLast4] = useState('');
  const [acctType, setAcctType] = useState('savings');
  const [acctBal, setAcctBal] = useState('');
  const [cashDesc, setCashDesc] = useState('');
  const [cashDate, setCashDate] = useState(new Date().toISOString().slice(0, 10));
  const [cashAmount, setCashAmount] = useState('');
  const [cashKind, setCashKind] = useState<'expense' | 'income'>('expense');
  const [cashCat, setCashCat] = useState('household');

  // Calendar form
  // Add reminder helper (state lives inside InteractiveCalendar)

  useEffect(() => {
    document.documentElement.setAttribute('data-text-size', textSize);
    document.documentElement.setAttribute('lang', lang);
    document.documentElement.setAttribute('data-contrast', highContrast ? 'high' : 'standard');
    try { window.localStorage.setItem('ps_contrast', highContrast ? 'high' : 'standard'); } catch { /* ignore */ }
  }, [textSize, lang, highContrast]);

  useEffect(() => {
    try { window.localStorage.setItem('ps_auto_lock_minutes', autoLockMinutes); } catch { /* ignore */ }
    if (!native || isLocked || autoLockMinutes === 'never') return;
    const ms = Number(autoLockMinutes) * 60_000;
    let timer = window.setTimeout(() => {
      void lockEngine().finally(() => setIsLocked(true));
    }, ms);
    const reset = () => {
      window.clearTimeout(timer);
      timer = window.setTimeout(() => {
        void lockEngine().finally(() => setIsLocked(true));
      }, ms);
    };
    window.addEventListener('pointerdown', reset, { passive: true });
    window.addEventListener('keydown', reset, { passive: true });
    return () => {
      window.clearTimeout(timer);
      window.removeEventListener('pointerdown', reset);
      window.removeEventListener('keydown', reset);
    };
  }, [autoLockMinutes, native, isLocked]);

  const hydrateFromDb = useCallback(async (p: DesktopProfile) => {
    const pLang: LangCode =
      p.preferred_lang === 'hi' || p.preferred_lang === 'mr' || p.preferred_lang === 'gu'
        ? p.preferred_lang
        : 'en';
    setProfile(p);
    setLang(pLang);
    setViewMode(p.view_mode);
    setTextSize(p.text_size);
    const [snap, accts, tlist, rlist, fam, lk, rls, autoLock, lastBk] = await Promise.all([
      getSnapshot(p.id, pLang, PERIOD_LABEL),
      listAccounts(p.id),
      listTransactions(p.id),
      listReminders(p.id),
      listFamilyProfiles(),
      listLockerItems(p.id, ''),
      listRules(),
      getAutoLockMinutes().catch(() => '15'),
      getLastBackupAt().catch(() => null),
    ]);
    setSnapshot(snap);
    setAccounts(accts);
    setTxns(tlist);
    setReminders(rlist);
    setFamilyProfiles(fam);
    setLockerItems(lk);
    setRules(rls);
    setLastBackupAt(lastBk);
    if (autoLock === '5' || autoLock === '15' || autoLock === '30' || autoLock === 'never') {
      setAutoLockMinutes(autoLock);
    }
  }, []);

  useEffect(() => {
    if (!native) return;
    getEngineStatus()
      .then((status) => {
        setInitialized(status.initialized);
        setIsLocked(!status.unlocked);
        if (status.unlocked && status.active_profile) void hydrateFromDb(status.active_profile);
      })
      .catch((err) => setNotice((err as { message?: string })?.message ?? String(err)));
  }, [native, hydrateFromDb]);

  const refreshData = useCallback(async () => {
    if (native && profile && !isLocked) await hydrateFromDb(profile);
  }, [native, profile, isLocked, hydrateFromDb]);

  const txCategories = useMemo(() => {
    const set = new Set<string>();
    for (const t of txns) {
      set.add((t.category && t.category.trim().toLowerCase()) || 'other');
    }
    return Array.from(set).sort();
  }, [txns]);

  const filteredTxns = useMemo(() => {
    const q = txSearch.trim().toLowerCase();
    return txns.filter((t) => {
      const cat = (t.category && t.category.trim().toLowerCase()) || 'other';
      if (txAcctFilter !== 'all' && t.account_id !== txAcctFilter) return false;
      if (txCatFilter !== 'all' && cat !== txCatFilter) return false;
      if (txDirFilter === 'in' && t.amount_paise < 0) return false;
      if (txDirFilter === 'out' && t.amount_paise >= 0) return false;
      if (q && !t.description.toLowerCase().includes(q) && !cat.includes(q)) return false;
      return true;
    });
  }, [txns, txSearch, txAcctFilter, txCatFilter, txDirFilter]);

  const reportTxns = useMemo(() => {
    if (reportRange === 'all') return txns;
    const now = new Date();
    const cutoff = new Date(now);
    if (reportRange === 'month') cutoff.setDate(now.getDate() - 30);
    else if (reportRange === 'quarter') cutoff.setDate(now.getDate() - 90);
    else cutoff.setFullYear(now.getFullYear() - 1);
    const iso = cutoff.toISOString().slice(0, 10);
    return txns.filter((t) => t.txn_date >= iso);
  }, [txns, reportRange]);

  const reportTotals = useMemo(() => {
    let inP = 0;
    let outP = 0;
    for (const t of reportTxns) {
      if (t.is_transfer_excluded) continue;
      if (t.amount_paise >= 0) inP += t.amount_paise;
      else outP += Math.abs(t.amount_paise);
    }
    return { inP, outP, netP: inP - outP };
  }, [reportTxns]);

  const handleSavePrefs = async (nextLang: LangCode, nextView: ViewMode, nextSize: TextSize) => {
    setLang(nextLang);
    setViewMode(nextView);
    setTextSize(nextSize);
    if (!native || !profile) return;
    try {
      const [updated, undoGroup] = await updatePreferences(profile.id, nextLang, nextView, nextSize);
      setProfile(updated);
      setLastUndoGroup(undoGroup);
      setNotice('Settings saved to SQLCipher.');
    } catch (err) {
      setNotice((err as { message?: string })?.message ?? String(err));
    }
  };

  const handleUndoPrefs = async () => {
    if (!native || !profile || !lastUndoGroup) return;
    try {
      const reverted = await undoPreferences(profile.id, lastUndoGroup);
      setProfile(reverted);
      setLang(
        reverted.preferred_lang === 'hi' || reverted.preferred_lang === 'mr' || reverted.preferred_lang === 'gu'
          ? reverted.preferred_lang
          : 'en'
      );
      setViewMode(reverted.view_mode);
      setTextSize(reverted.text_size);
      setLastUndoGroup(null);
      setNotice('Previous settings restored from audit history.');
    } catch (err) {
      setNotice((err as { message?: string })?.message ?? String(err));
    }
  };

  const handleAsk = async (q: string) => {
    const trimmed = q.trim();
    if (!trimmed) return;
    if (!native || !profile) {
      setNotice('Native SQLCipher IPC is not attached in standalone browser preview.');
      return;
    }
    try {
      setAnswer(await askQuestion(profile.id, trimmed, PERIOD_LABEL));
      setNotice(null);
    } catch (err) {
      setNotice((err as { message?: string })?.message ?? String(err));
    }
  };

  const handleCreateReminder = async (req: {
    title: string;
    due_date: string;
    amount_paise: number | null;
    recurrence: string | null;
  }) => {
    try {
      await addReminder(req);
      setNotice('Reminder saved to SQLCipher.');
      await refreshData();
    } catch (err) {
      setNotice((err as { message?: string })?.message ?? String(err));
    }
  };

  const handleToggleReminder = async (id: string) => {
    try {
      await toggleReminderDone(id);
      await refreshData();
    } catch (err) {
      setNotice((err as { message?: string })?.message ?? String(err));
    }
  };

  // First-Run Setup
  if (native && initialized === false) {
    return (
      <div className="ps-lock-screen">
        <div className="ps-lock-strip">{t(lang, 'privacy_badge')} · Encrypted locally · Offline</div>
        <main className="ps-lock-body">
          <section className="ps-lock-card">
            <div className="ps-lock-emblem"><Icon d="M5 11h14v10H5zM8 11V7a4 4 0 0 1 8 0v4" lg /></div>
            <h1 className="ps-lock-title">{t(lang, 'app_name')} — Setup</h1>
            <p>Create your local encrypted SQLCipher vault. No cloud or internet is used.</p>
            <form onSubmit={async (e) => {
              e.preventDefault();
              try {
                const res = await initFirstRun(pinInput, ownerName.trim(), lang);
                setRecoveryKeyShown(res.one_time_recovery_key);
                setInitialized(true);
                setIsLocked(false);
                setPinInput('');
                await hydrateFromDb(res.profile);
              } catch (err) {
                setNotice((err as { message?: string })?.message ?? String(err));
              }
            }}>
              <label htmlFor="ps-owner-name" className="ps-label">Your name</label>
              <input id="ps-owner-name" className="ps-input" required value={ownerName} onChange={(e) => setOwnerName(e.target.value)} />
              <label htmlFor="ps-setup-pin" className="ps-label" style={{ marginTop: '0.85rem' }}>Create PIN (minimum 4 digits)</label>
              <input id="ps-setup-pin" className="ps-input" type="password" inputMode="numeric" minLength={4} required autoComplete="off" value={pinInput} onChange={(e) => setPinInput(e.target.value)} />
              {notice && <div className="ps-error" role="alert">{notice}</div>}
              <button type="submit" className="ps-btn-primary ps-full-width">Create Encrypted Vault</button>
            </form>
          </section>
        </main>
      </div>
    );
  }

  // PIN Lock
  if (isLocked) {
    return (
      <div className="ps-lock-screen">
        <div className="ps-lock-strip">{t(lang, 'privacy_badge')} · Encrypted locally · Offline</div>
        <main className="ps-lock-body">
          <section className="ps-lock-card">
            <div className="ps-lock-emblem"><Icon d="M5 11h14v10H5zM8 11V7a4 4 0 0 1 8 0v4" lg /></div>
            <h1 className="ps-lock-title">{t(lang, 'lock_title')}</h1>
            <p>{t(lang, 'lock_prompt')}</p>
            <form onSubmit={async (e) => {
              e.preventDefault();
              if (!native) {
                setNotice('Browser preview has no native SQLCipher database attached.');
                return;
              }
              const res = await unlockEngine(pinInput);
              if (res.ok) {
                const st = await getEngineStatus();
                setIsLocked(false);
                setPinInput('');
                setNotice(null);
                if (st.active_profile) await hydrateFromDb(st.active_profile);
              } else {
                setNotice(res.error ?? 'Invalid PIN.');
              }
            }}>
              <label htmlFor="ps-pin-input" className="ps-label">PIN</label>
              <input id="ps-pin-input" className="ps-input" type="password" inputMode="numeric" autoComplete="off" value={pinInput} onChange={(e) => setPinInput(e.target.value)} />
              {notice && <div className="ps-error" role="alert">{notice}</div>}
              <button type="submit" className="ps-btn-primary ps-full-width">{t(lang, 'action_unlock')}</button>
            </form>
          </section>
        </main>
      </div>
    );
  }

  const moneyIn = snapshot?.kpis.income_vs_spending.amount_paise ?? 0;
  const moneyOut = snapshot?.kpis.income_vs_spending.secondary_paise ?? 0;
  const netSaved = moneyIn - moneyOut;
  const totalFlow = Math.max(moneyIn + moneyOut, 1);
  const inBarPct = Math.round((moneyIn / totalFlow) * 100);

  return (
    <div className="ps-app-layout">
      <a className="ps-skip-link" href="#ps-main-content">Skip to main content</a>

      {/* Native macOS Left Sidebar (220px) */}
      <aside className="ps-sidebar" aria-label="Primary navigation">
        <div className="ps-sidebar-brand">
          <h1>{t(lang, 'app_name')}</h1>
          <div className="ps-profile-chip">
            <Icon d="M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4 20c1.5-4 5-6 8-6s6.5 2 8 6" />
            <span>{profile?.display_name ?? 'Preview Mode'}</span>
          </div>
        </div>

        <nav className="ps-sidebar-nav">
          {NAV_ITEMS.map((item) => {
            const label =
              item.key === 'home' ? t(lang, 'nav_home')
              : item.key === 'my_money' ? t(lang, 'nav_my_money')
              : item.key === 'calendar' ? t(lang, 'nav_calendar')
              : item.key === 'reports' ? t(lang, 'nav_reports')
              : item.key === 'settings' ? t(lang, 'nav_settings')
              : item.fallback;
            return (
              <button
                key={item.key}
                type="button"
                className="ps-side-btn"
                aria-current={section === item.key ? 'page' : undefined}
                onClick={() => { setSection(item.key); setNotice(null); }}
              >
                <Icon d={item.icon} />
                <span>{label}</span>
              </button>
            );
          })}
        </nav>

        <div className="ps-sidebar-footer">
          <button
            type="button"
            className="ps-btn-primary ps-sidebar-action"
            onClick={() => { setNotice(null); setShowUpload(true); }}
          >
            <Icon d="M12 16V4M7 9l5-5 5 5M4 20h16" />
            <span>{t(lang, 'action_add_documents')}</span>
          </button>
          <div className="ps-status-pill" role="status">
            <Icon d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" />
            <span>
              {native ? 'Encrypted locally · SQLCipher' : 'Preview Mode (no DB)'}
            </span>
          </div>
          <button
            type="button"
            className="ps-side-btn"
            style={{ minHeight: 38, fontSize: '0.84rem' }}
            onClick={async () => { await lockEngine(); setNotice(null); setIsLocked(true); }}
          >
            <Icon d="M5 11h14v10H5zM8 11V7a4 4 0 0 1 8 0v4" />
            <span>{t(lang, 'action_lock')}</span>
          </button>
        </div>
      </aside>

      {/* Main Content Canvas (left-aligned, generous desktop width, no empty top bar) */}
      <div className="ps-content-col">
      <main id="ps-main-content" className="ps-main">
        {recoveryKeyShown && (
          <div className="ps-notice ps-notice-bar" role="alert">
            <span><strong>Save your one-time recovery key offline:</strong> <code>{recoveryKeyShown}</code></span>
            <button type="button" className="ps-btn-secondary" onClick={() => setRecoveryKeyShown(null)}>I saved it</button>
          </div>
        )}

        {showUpload && (
          <UploadReview
            lang={lang}
            onClose={() => setShowUpload(false)}
            onImported={(msg) => { setNotice(msg); void refreshData(); }}
          />
        )}

        {notice && (
          <div className="ps-notice ps-notice-bar" role="status" aria-live="polite">
            <span>{notice}</span>
            <button type="button" className="ps-btn-secondary" onClick={() => setNotice(null)}>Dismiss</button>
          </div>
        )}

        {/* HOME */}
        {section === 'home' && (
          <>
            <section className="ps-page-header">
              <div>
                <h2>{t(lang, 'empty_home_title')}</h2>
                <p>Calm, clear totals from your saved statements — nothing estimated or hidden.</p>
              </div>
              <span className="ps-as-of">As of {TODAY_LABEL}</span>
            </section>

            {snapshot && accounts.length > 0 ? (
              <section className="ps-balance-strip" aria-label="Money summary">
                <div className="ps-balance-cell">
                  <div>
                    <div className="ps-eyebrow">Net Worth (Assets − Debt)</div>
                    <p className={`ps-hero-figure ${moneyClass(snapshot.kpis.net_worth.amount_paise)}`}>
                      {formatPaiseInr(snapshot.kpis.net_worth.amount_paise)}
                    </p>
                  </div>
                  <div className="ps-kpi-foot">
                    <span className="ps-kpi-source">{snapshot.kpis.net_worth.coverage_note}</span>
                    <span className="ps-kpi-meta">As of {TODAY_LABEL}</span>
                  </div>
                </div>

                <div className="ps-balance-cell">
                  <div>
                    <div className="ps-eyebrow">Money in Bank</div>
                    <p className={`ps-hero-figure ${moneyClass(snapshot.kpis.money_in_bank.amount_paise)}`}>
                      {formatPaiseInr(snapshot.kpis.money_in_bank.amount_paise)}
                    </p>
                  </div>
                  <div className="ps-kpi-foot">
                    <span className="ps-kpi-source">{accounts.length} linked account{accounts.length === 1 ? '' : 's'}</span>
                    <span className="ps-kpi-meta">From imported bank statements</span>
                  </div>
                </div>

                <div className="ps-balance-cell">
                  <div>
                    <div className="ps-kpi-label-row">
                      <span className="ps-eyebrow">Income vs Spending</span>
                      <span className="ps-quiet-meta">
                        <span className={netSaved >= 0 ? 'ps-active-dot' : undefined} aria-hidden="true" />
                        {netSaved >= 0 ? 'Net Saved' : 'Shortfall'}
                      </span>
                    </div>
                    <p className={`ps-hero-figure ${moneyClass(netSaved)}`}>{fmtSigned(netSaved)}</p>
                  </div>
                  <div className="ps-kpi-foot">
                    <div className="ps-kpi-row">
                      <span className="ps-kpi-meta">Money In</span>
                      <span className="ps-money-in" style={{ fontWeight: 650 }}>+{formatPaiseInr(moneyIn)}</span>
                    </div>
                    <div className="ps-kpi-row">
                      <span className="ps-kpi-meta">Money Out</span>
                      <span className="ps-money-out" style={{ fontWeight: 650 }}>-{formatPaiseInr(moneyOut)}</span>
                    </div>
                    <div className="ps-progress-track" aria-hidden="true">
                      <div className="ps-progress-fill" style={{ width: `${inBarPct}%` }} />
                    </div>
                  </div>
                </div>
              </section>
            ) : (
              <section className="ps-panel">
                <p>{t(lang, 'empty_home_subtitle')}</p>
                <div>
                  <button type="button" className="ps-btn-primary" onClick={() => setShowUpload(true)}>
                    {t(lang, 'action_add_documents')}
                  </button>
                </div>
              </section>
            )}

            <section className="ps-stack-sm" aria-labelledby="ask-heading">
              <label htmlFor="ps-ask-input" id="ask-heading" className="ps-sr-only">
                Ask Paisa Saathi
              </label>
              <form onSubmit={(e) => { e.preventDefault(); void handleAsk(question); }}>
                <div className="ps-cmd-wrap">
                  <svg className="ps-icon ps-search-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true">
                    <circle cx="11" cy="11" r="7" />
                    <path d="m20 20-3.5-3.5" />
                  </svg>
                  <input
                    id="ps-ask-input"
                    type="search"
                    className="ps-cmd-input"
                    value={question}
                    onChange={(e) => setQuestion(e.target.value)}
                    placeholder="Ask Paisa Saathi — e.g., How much money do I have in the bank?"
                  />
                  <button type="submit" className="ps-cmd-submit" aria-label="Ask Paisa Saathi">
                    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
                      <path d="M5 12h14M13 6l6 6-6 6" />
                    </svg>
                  </button>
                </div>
              </form>

              {snapshot && snapshot.suggested_questions.length > 0 && (
                <div className="ps-choice-group">
                  {snapshot.suggested_questions.slice(0, 4).map((sq) => (
                    <button key={sq} type="button" className="ps-chip-ghost" onClick={() => { setQuestion(sq); void handleAsk(sq); }}>
                      {sq}
                    </button>
                  ))}
                </div>
              )}

              {answer && (
                <div className="ps-answer-box" role="status">
                  <div>
                    <div className="ps-answer-head">Answer</div>
                    <p className="ps-answer-text">{answer.direct_answer}</p>
                    <p className="ps-answer-meta">{answer.data_period} · As of {answer.as_of_date} · {answer.coverage_note}</p>
                  </div>
                  <div className="ps-choice-group">
                    <button
                      type="button"
                      className="ps-btn-secondary"
                      onClick={async () => {
                        try {
                          await speakOffline(answer.direct_answer, lang);
                        } catch (err) {
                          setNotice((err as { message?: string })?.message ?? String(err));
                        }
                      }}
                    >
                      Read Aloud
                    </button>
                    <button type="button" className="ps-btn-secondary" onClick={() => { setAnswer(null); setQuestion(''); }}>Clear</button>
                  </div>
                </div>
              )}
            </section>

            <section className="ps-two-col-stretch">
              <article className="ps-panel">
                <div className="ps-panel-header">
                  <h3>Upcoming Payments</h3>
                  <button type="button" className="ps-btn-link" style={{ textDecoration: 'none' }} onClick={() => setSection('calendar')}>
                    + Add Reminder
                  </button>
                </div>
                {reminders.length === 0 ? (
                  <p className="ps-meta-label">No upcoming payments scheduled yet.</p>
                ) : (
                  <ul className="ps-list">
                    {reminders.slice(0, 3).map((r) => (
                      <li key={r.id} className="ps-list-row">
                        <div className="ps-list-row-left">
                          <input type="checkbox" className="ps-checkbox" checked={r.status === 'done'} aria-label={`Mark ${r.title} done`} onChange={() => void handleToggleReminder(r.id)} />
                          <div>
                            <div className="ps-row-title">{r.title}</div>
                            <div className="ps-row-meta">Due {r.due_date}{r.recurrence ? ` · ${r.recurrence}` : ''}</div>
                          </div>
                        </div>
                        <span className="ps-row-amount">{formatPaiseInr(r.amount_paise)}</span>
                      </li>
                    ))}
                  </ul>
                )}
              </article>

              <article className="ps-panel">
                <div className="ps-panel-header">
                  <h3>This Month&apos;s Summary</h3>
                  <span className="ps-as-of">{PERIOD_LABEL}</span>
                </div>
                {snapshot && snapshot.money_story.sentences.length > 0 ? (
                  <div>
                    {snapshot.money_story.sentences.slice(0, 3).map((s, idx) => (
                      <p key={idx} style={{ margin: '0 0 0.5rem', color: 'var(--ps-ink)', fontSize: '0.94rem' }}>
                        {s.text}
                      </p>
                    ))}
                    {snapshot.money_story.sentences.some((s) => /largest spending category was other/i.test(s.text)) && (
                      <p style={{ margin: '0 0 0.5rem' }}>
                        <button type="button" className="ps-btn-link" onClick={() => setSection('rules')}>
                          Categorise with Rules &rarr;
                        </button>
                      </p>
                    )}
                    <p className="ps-row-meta">{snapshot.money_story.coverage_note}</p>
                  </div>
                ) : (
                  <p className="ps-meta-label">{t(lang, 'empty_reports_subtitle')}</p>
                )}
              </article>
            </section>
          </>
        )}

        {/* MY MONEY (2-Column Accounts + Filterable Transactions + Modal Forms) */}
        {section === 'my_money' && (
          <>
            <section className="ps-page-header">
              <div>
                <h2>{t(lang, 'nav_my_money')}</h2>
                <p>View your accounts and filter every recorded statement or cash entry.</p>
              </div>
              {native && profile && (
                <div className="ps-page-actions">
                  <button type="button" className="ps-btn-secondary" onClick={() => setShowAddAcctModal(true)}>+ Add Account</button>
                  <button type="button" className="ps-btn-primary" onClick={() => setShowCashModal(true)}>+ Quick Cash Entry</button>
                </div>
              )}
            </section>

            <section className="ps-split-money">
              <article className="ps-panel ps-sticky-col">
                <div className="ps-eyebrow">Accounts ({accounts.length})</div>
                {accounts.length === 0 ? (
                  <p className="ps-meta-label">{t(lang, 'empty_money_subtitle')}</p>
                ) : (
                  <ul className="ps-list">
                    {accounts.map((a) => {
                      const isSelected = txAcctFilter === a.id;
                      return (
                        <li
                          key={a.id}
                          className="ps-list-row ps-list-row-hover"
                          style={isSelected ? { background: 'var(--ps-privacy-bg)', borderRadius: 6 } : undefined}
                        >
                          <button
                            type="button"
                            className="ps-cal-item-btn"
                            onClick={() => {
                              setTxAcctFilter(isSelected ? 'all' : a.id);
                              setLedgerLimit(60);
                            }}
                            title={isSelected ? 'Click to show all accounts' : `Filter ledger to ${a.display_name}`}
                          >
                            <div className="ps-row-title" style={isSelected ? { color: 'var(--ps-primary)' } : undefined}>
                              {a.display_name}{a.last4 && a.last4 !== '0000' ? ` · ${a.last4}` : ''}
                            </div>
                            <div className="ps-row-meta">
                              {a.institution} · {a.account_type.replace('_', ' ')}
                            </div>
                          </button>
                          <span className={`ps-row-amount ${moneyClass(a.latest_value_paise)}`}>
                            {formatPaiseInr(a.latest_value_paise ?? 0)}
                          </span>
                        </li>
                      );
                    })}
                  </ul>
                )}
              </article>

              <article className="ps-panel">
                <div className="ps-panel-header">
                  <div className="ps-eyebrow">Ledger · {filteredTxns.length} of {txns.length} Transactions</div>
                </div>
                <div className="ps-tx-toolbar">
                  <input
                    className="ps-input ps-tx-search"
                    placeholder="Search narration or category..."
                    value={txSearch}
                    onChange={(e) => setTxSearch(e.target.value)}
                  />
                  <div className="ps-segmented" role="group" aria-label="Filter direction">
                    {(['all', 'in', 'out'] as const).map((dir) => (
                      <button
                        key={dir}
                        type="button"
                        className="ps-segmented-btn"
                        aria-pressed={txDirFilter === dir}
                        onClick={() => setTxDirFilter(dir)}
                      >
                        {dir === 'all' ? 'All' : dir === 'in' ? 'In' : 'Out'}
                      </button>
                    ))}
                  </div>
                  <select className="ps-input" style={{ width: 'auto', minWidth: 135 }} aria-label="Filter by account" value={txAcctFilter} onChange={(e) => setTxAcctFilter(e.target.value)}>
                    <option value="all">All Accounts</option>
                    {accounts.map((a) => (
                      <option key={a.id} value={a.id}>{a.display_name}</option>
                    ))}
                  </select>
                  <select className="ps-input" style={{ width: 'auto', minWidth: 135 }} aria-label="Filter by category" value={txCatFilter} onChange={(e) => setTxCatFilter(e.target.value)}>
                    <option value="all">All Categories</option>
                    {txCategories.map((c) => (
                      <option key={c} value={c}>{c.charAt(0).toUpperCase() + c.slice(1)}</option>
                    ))}
                  </select>
                </div>
                {filteredTxns.length === 0 ? (
                  <p className="ps-meta-label">No matching transactions found.</p>
                ) : (
                  <div className="ps-ledger-wrap">
                    <table className="ps-ledger-table">
                      <thead>
                        <tr>
                          <th>Date</th>
                          <th>Description</th>
                          <th>Category</th>
                          <th>Account</th>
                          <th className="ps-num">Amount</th>
                        </tr>
                      </thead>
                      <tbody>
                        {filteredTxns.slice(0, ledgerLimit).map((tx) => {
                          const acct = accounts.find((a) => a.id === tx.account_id);
                          const currentCat = (tx.category && tx.category.trim().toLowerCase()) || 'other';
                          const catOptions = Array.from(new Set([
                            currentCat,
                            'medical',
                            'grocery',
                            'utility',
                            'emi',
                            'rent',
                            'income',
                            'travel',
                            'household',
                            'other',
                          ]));
                          return (
                            <tr key={tx.id}>
                              <td className="ps-ledger-date">{tx.txn_date}</td>
                              <td className="ps-ledger-desc">
                                {tx.description}
                                {tx.record_kind === 'entered_by_you' && (
                                  <span className="ps-row-meta" style={{ marginLeft: '0.45rem' }}>· manual</span>
                                )}
                              </td>
                              <td>
                                {native && profile ? (
                                  <select
                                    aria-label={`Category for ${tx.description}`}
                                    className="ps-cat-tag"
                                    style={{ border: '1px solid #dcdad2', cursor: 'pointer', background: '#ffffff' }}
                                    value={currentCat}
                                    onChange={async (e) => {
                                      const nextCat = e.target.value;
                                      try {
                                        await updateTransactionCategory(profile.id, tx.id, nextCat);
                                        setTxns((prev) =>
                                          prev.map((row) => (row.id === tx.id ? { ...row, category: nextCat } : row))
                                        );
                                        setNotice(`Updated category to "${nextCat}".`);
                                      } catch (err) {
                                        setNotice((err as { message?: string })?.message ?? String(err));
                                      }
                                    }}
                                  >
                                    {catOptions.map((c) => (
                                      <option key={c} value={c}>
                                        {c.charAt(0).toUpperCase() + c.slice(1)}
                                      </option>
                                    ))}
                                  </select>
                                ) : (
                                  <span className="ps-cat-tag">{currentCat}</span>
                                )}
                              </td>
                              <td className="ps-ledger-acct">{acct?.display_name ?? 'Cash'}</td>
                              <td className={`ps-num ${moneyClass(tx.amount_paise)}`} style={{ fontWeight: 650 }}>
                                {fmtSigned(tx.amount_paise)}
                              </td>
                            </tr>
                          );
                        })}
                      </tbody>
                    </table>
                    {filteredTxns.length > ledgerLimit && (
                      <div className="ps-choice-group" style={{ justifyContent: 'center', paddingTop: '0.9rem' }}>
                        <button
                          type="button"
                          className="ps-btn-secondary ps-cal-action-btn"
                          onClick={() => setLedgerLimit((n) => n + 60)}
                        >
                          Show 60 more ({filteredTxns.length - ledgerLimit} remaining)
                        </button>
                        <button
                          type="button"
                          className="ps-btn-link"
                          style={{ textDecoration: 'none' }}
                          onClick={() => setLedgerLimit(filteredTxns.length)}
                        >
                          Show all {filteredTxns.length}
                        </button>
                      </div>
                    )}
                  </div>
                )}
              </article>
            </section>
          </>
        )}

        {/* CALENDAR */}
        {section === 'calendar' && (
          <>
            <section className="ps-page-header">
              <div>
                <h2>{t(lang, 'nav_calendar')}</h2>
                <p>Click any date to inspect or schedule bills, EMIs, SIPs, and recurring reminders.</p>
              </div>
              <span className="ps-as-of">
                {reminders.filter((r) => r.status !== 'done').length} unpaid · {reminders.length} total
              </span>
            </section>

            <InteractiveCalendar
              native={native}
              reminders={reminders}
              onAddReminder={handleCreateReminder}
              onToggleReminder={handleToggleReminder}
              onNotice={setNotice}
            />
          </>
        )}

        {/* REPORTS (Period Dropdown + Pure-SVG Charts + Compact Summary + PDF Export) */}
        {section === 'reports' && (
          <>
            <section className="ps-page-header">
              <div>
                <h2>{t(lang, 'nav_reports')}</h2>
                <p>Visual spending breakdown, monthly trends, and offline PDF export.</p>
              </div>
              <div className="ps-page-actions">
                <select
                  className="ps-input"
                  aria-label="Report period"
                  style={{ width: 'auto', minWidth: 165 }}
                  value={reportRange}
                  onChange={(e) => setReportRange(e.target.value as ReportRange)}
                >
                  <option value="month">Month</option>
                  <option value="quarter">Quarter</option>
                  <option value="year">Year</option>
                  <option value="all">All Time</option>
                </select>
                {native && profile && (
                  <button
                    type="button"
                    className="ps-btn-primary"
                    onClick={async () => {
                      try {
                        const bytes = await exportReportPdf(profile.id, lang, PERIOD_LABEL);
                        const blob = new Blob([new Uint8Array(bytes)], { type: 'application/pdf' });
                        const url = URL.createObjectURL(blob);
                        const a = document.createElement('a');
                        a.href = url;
                        a.download = `paisa-saathi-summary-${new Date().toISOString().slice(0, 10)}.pdf`;
                        a.click();
                        URL.revokeObjectURL(url);
                        setNotice('Offline PDF summary report exported cleanly.');
                      } catch (err) {
                        setNotice((err as { message?: string })?.message ?? String(err));
                      }
                    }}
                  >
                    Export PDF Report
                  </button>
                )}
              </div>
            </section>

            <section className="ps-kpi-grid">
              <article className="ps-kpi-card">
                <span className="ps-kpi-label">Money In</span>
                <p className="ps-kpi-value ps-money-in">+{formatPaiseInr(reportTotals.inP)}</p>
              </article>
              <article className="ps-kpi-card">
                <span className="ps-kpi-label">Money Out</span>
                <p className="ps-kpi-value ps-money-out">-{formatPaiseInr(reportTotals.outP)}</p>
              </article>
              <article className="ps-kpi-card">
                <span className="ps-kpi-label">Net Savings</span>
                <p className={`ps-kpi-value ${moneyClass(reportTotals.netP)}`}>{fmtSigned(reportTotals.netP)}</p>
              </article>
            </section>

            <section className="ps-two-col-stretch">
              <article className="ps-panel">
                <div className="ps-panel-header">
                  <h3>Spending by Category</h3>
                  <span className="ps-meta-label">
                    {reportRange === 'month' ? 'Last 30 days' : reportRange === 'quarter' ? 'Last 90 days' : reportRange === 'year' ? 'Last 12 months' : 'All records'}
                  </span>
                </div>
                <CategoryBarChart txns={reportTxns} />
              </article>
              <article className="ps-panel">
                <div className="ps-panel-header">
                  <h3>Income vs Spending Trend</h3>
                  <span className="ps-meta-label">Recent months</span>
                </div>
                <MonthlyTrendChart txns={txns} maxMonths={reportRange === 'year' || reportRange === 'all' ? 12 : 6} />
              </article>
            </section>

            <section className="ps-panel" style={{ padding: '1.2rem 1.45rem', gap: '0.55rem' }}>
              <div className="ps-panel-header">
                <h3 style={{ fontSize: '1.05rem' }}>
                  {reportRange === 'month'
                    ? 'Monthly Summary'
                    : reportRange === 'quarter'
                      ? 'Quarterly Summary'
                      : reportRange === 'year'
                        ? 'Yearly Summary'
                        : 'All-Time Summary'}
                </h3>
                {snapshot && snapshot.money_story.coverage_note && (
                  <span className="ps-badge">{snapshot.money_story.coverage_note}</span>
                )}
              </div>
              {reportTxns.length > 0 ? (
                <div style={{ display: 'flex', flexDirection: 'column', gap: '0.35rem', fontSize: '0.92rem', color: 'var(--ps-ink)' }}>
                  <p style={{ margin: 0, color: 'var(--ps-ink)' }}>
                    {reportRange === 'month'
                      ? `Over the last 30 days, you received ${formatPaiseInr(reportTotals.inP)} and spent ${formatPaiseInr(reportTotals.outP)} (own transfers excluded).`
                      : reportRange === 'quarter'
                        ? `Over the last 90 days, you received ${formatPaiseInr(reportTotals.inP)} and spent ${formatPaiseInr(reportTotals.outP)} (own transfers excluded).`
                        : reportRange === 'year'
                          ? `Over the last 12 months, you received ${formatPaiseInr(reportTotals.inP)} and spent ${formatPaiseInr(reportTotals.outP)} (own transfers excluded).`
                          : `Across all saved statements, you received ${formatPaiseInr(reportTotals.inP)} and spent ${formatPaiseInr(reportTotals.outP)} (own transfers excluded).`}
                  </p>
                  <p style={{ margin: 0, color: 'var(--ps-ink)' }}>
                    {reportTotals.netP >= 0
                      ? `Net saved for this period: +${formatPaiseInr(reportTotals.netP)}.`
                      : `Net shortfall for this period: -${formatPaiseInr(Math.abs(reportTotals.netP))}.`}
                  </p>
                </div>
              ) : (
                <p className="ps-meta-label" style={{ margin: 0 }}>{t(lang, 'empty_reports_subtitle')}</p>
              )}
            </section>
          </>
        )}

        {section === 'family' && <FamilyPanel native={native} profiles={familyProfiles} activeAccountCount={accounts.length} onRefresh={refreshData} onNotice={setNotice} />}
        {section === 'locker' && (
          <LockerPanel
            native={native}
            profileId={profile?.id ?? null}
            items={lockerItems}
            onSearch={async (q) => { if (native && profile) setLockerItems(await listLockerItems(profile.id, q)); }}
            onNotice={setNotice}
          />
        )}
        {section === 'rules' && (
          <RulesPanel
            native={native}
            profileId={profile?.id ?? null}
            rules={rules}
            txns={txns}
            onRulesChanged={setRules}
            onAppliedExisting={refreshData}
            onNotice={setNotice}
          />
        )}

        {/* SETTINGS (Native macOS Single-Column Grouped List) */}
        {section === 'settings' && (
          <div className="ps-settings-shell">
            <section className="ps-page-header">
              <div>
                <h2>{t(lang, 'nav_settings')}</h2>
                <p>Adjust appearance, language, and offline vault security.</p>
              </div>
              {lastUndoGroup && (
                <button type="button" className="ps-btn-secondary" style={{ background: 'var(--ps-notice-bg)', color: 'var(--ps-notice-ink)' }} onClick={() => void handleUndoPrefs()}>
                  Undo Last Change
                </button>
              )}
            </section>

            <section className="ps-settings-split-row">
              <div className="ps-settings-side">
                <h3>Appearance</h3>
                <p>Control reading size, display density, and visual contrast.</p>
              </div>
              <div className="ps-settings-list">
                <div className="ps-settings-row">
                  <div>
                    <div className="ps-settings-title">{t(lang, 'settings_text_size')}</div>
                    <div className="ps-settings-desc">Adjust reading size across every screen.</div>
                  </div>
                  <div className="ps-segmented" role="group" aria-label="Text size">
                    {(['normal', 'large', 'extra_large'] as TextSize[]).map((size) => (
                      <button
                        key={size}
                        type="button"
                        className="ps-segmented-btn"
                        aria-pressed={textSize === size}
                        onClick={() => void handleSavePrefs(lang, viewMode, size)}
                      >
                        {size === 'normal' ? 'Normal' : size === 'large' ? 'Large' : 'XL'}
                      </button>
                    ))}
                  </div>
                </div>

                <div className="ps-settings-row">
                  <div>
                    <div className="ps-settings-title">{t(lang, 'settings_view_mode')}</div>
                    <div className="ps-settings-desc">Simple View hides technical account codes.</div>
                  </div>
                  <div className="ps-segmented" role="group" aria-label="View mode">
                    <button type="button" className="ps-segmented-btn" aria-pressed={viewMode === 'simple'} onClick={() => void handleSavePrefs(lang, 'simple', textSize)}>
                      Simple
                    </button>
                    <button type="button" className="ps-segmented-btn" aria-pressed={viewMode === 'detailed'} onClick={() => void handleSavePrefs(lang, 'detailed', textSize)}>
                      Detailed
                    </button>
                  </div>
                </div>

                <div className="ps-settings-row">
                  <div>
                    <div className="ps-settings-title">Contrast</div>
                    <div className="ps-settings-desc">High Contrast uses stronger black/white focus rings.</div>
                  </div>
                  <div className="ps-segmented" role="group" aria-label="Contrast">
                    <button type="button" className="ps-segmented-btn" aria-pressed={!highContrast} onClick={() => setHighContrast(false)}>
                      Standard
                    </button>
                    <button type="button" className="ps-segmented-btn" aria-pressed={highContrast} onClick={() => setHighContrast(true)}>
                      High Contrast
                    </button>
                  </div>
                </div>
              </div>
            </section>

            <section className="ps-settings-split-row">
              <div className="ps-settings-side">
                <h3>Language &amp; Region</h3>
                <p>Switch between bundled offline language packs anytime.</p>
              </div>
              <div className="ps-settings-list">
                <div className="ps-settings-row">
                  <div>
                    <div className="ps-settings-title">{t(lang, 'settings_language')}</div>
                    <div className="ps-settings-desc">Bundled offline language pack — zero internet required.</div>
                  </div>
                  <select
                    className="ps-input ps-select-auto"
                    aria-label="Language"
                    style={{ height: 38, minHeight: 38, fontSize: '0.88rem' }}
                    value={lang}
                    onChange={(e) => void handleSavePrefs(e.target.value as LangCode, viewMode, textSize)}
                  >
                    {LANGUAGE_OPTIONS.map((opt) => (
                      <option key={opt.code} value={opt.code}>{opt.label}</option>
                    ))}
                  </select>
                </div>
              </div>
            </section>

            <section className="ps-settings-split-row">
              <div className="ps-settings-side">
                <h3>Vault Security</h3>
                <p>SQLCipher AES-256 encryption, Argon2id key derivation, and inactivity lock.</p>
              </div>
              <div className="ps-settings-list">
                <div className="ps-settings-row">
                  <div>
                    <div className="ps-settings-title">Auto-Lock Timer</div>
                    <div className="ps-settings-desc">Automatically lock vault after inactivity.</div>
                  </div>
                  <select
                    id="ps-auto-lock"
                    className="ps-input ps-select-auto"
                    style={{ height: 38, minHeight: 38, fontSize: '0.88rem' }}
                    value={autoLockMinutes}
                    onChange={async (e) => {
                      const val = e.target.value as '5' | '15' | '30' | 'never';
                      setAutoLockMinutes(val);
                      if (native) {
                        try {
                          await setAutoLockMinutesIpc(val);
                          setNotice(
                            val === 'never'
                              ? 'Auto-lock disabled in SQLCipher. Use Lock App in the sidebar when stepping away.'
                              : `Auto-lock timer saved in SQLCipher (${val} minutes).`
                          );
                        } catch (err) {
                          setNotice((err as { message?: string })?.message ?? String(err));
                        }
                      }
                    }}
                  >
                    <option value="5">5 min</option>
                    <option value="15">15 min</option>
                    <option value="30">30 min</option>
                    <option value="never">Never</option>
                  </select>
                </div>

                <div className="ps-settings-row">
                  <div>
                    <div className="ps-settings-title">Master Password</div>
                    <div className="ps-settings-desc">SQLCipher AES-256 · Argon2id (64 MiB)</div>
                  </div>
                  <button
                    type="button"
                    className="ps-btn-secondary ps-cal-action-btn"
                    onClick={() => { setCurPin(''); setNewPin(''); setConfirmPin(''); setShowPinModal(true); }}
                  >
                    Change Password
                  </button>
                </div>

                <div className="ps-settings-row">
                  <div>
                    <div className="ps-settings-title">Vault Location</div>
                    <div className="ps-settings-desc">~/.paisa-saathi/paisa_saathi.db</div>
                  </div>
                  <button
                    type="button"
                    className="ps-btn-secondary ps-cal-action-btn"
                    onClick={async () => { await lockEngine(); setIsLocked(true); }}
                  >
                    Lock Now
                  </button>
                </div>
              </div>
            </section>

            <section className="ps-settings-split-row">
              <div className="ps-settings-side">
                <h3>Local Backup</h3>
                <p>Export or restore SHA-256 verified encrypted backups on your own drive.</p>
              </div>
              <div className="ps-settings-list">
                <div className="ps-settings-row">
                  <div>
                    <div className="ps-settings-title">Encrypted Backup</div>
                    <div className="ps-settings-desc">
                      Backups remain encrypted locally — zero cloud uploads. Last backup:{' '}
                      <strong>
                        {lastBackupAt
                          ? new Date(lastBackupAt).toLocaleDateString('en-IN', { day: 'numeric', month: 'short', year: 'numeric' })
                          : 'Never'}
                      </strong>
                    </div>
                  </div>
                  <div className="ps-choice-group">
                    <button
                      type="button"
                      className="ps-btn-secondary ps-cal-action-btn"
                      onClick={async () => {
                        try {
                          const bytes = await exportEncryptedBackup();
                          const blob = new Blob([new Uint8Array(bytes)], { type: 'application/octet-stream' });
                          const url = URL.createObjectURL(blob);
                          const a = document.createElement('a');
                          a.href = url;
                          a.download = `paisa-saathi-backup-${new Date().toISOString().slice(0, 10)}.psbackup`;
                          a.click();
                          URL.revokeObjectURL(url);
                          setLastBackupAt(new Date().toISOString());
                          setNotice('Encrypted local backup (.psbackup) exported cleanly with SHA-256 checksum.');
                        } catch (err) {
                          setNotice((err as { message?: string })?.message ?? String(err));
                        }
                      }}
                    >
                      Export Backup
                    </button>
                    <input
                      ref={restoreInputRef}
                      type="file"
                      accept=".psbackup,.json"
                      className="ps-file-input"
                      onChange={async (e) => {
                        const file = e.target.files?.[0];
                        e.target.value = '';
                        if (!file) return;
                        try {
                          const bytes = Array.from(new Uint8Array(await file.arrayBuffer()));
                          await restoreEncryptedBackup(bytes);
                          setIsLocked(true);
                          setNotice('Encrypted backup verified & restored. Unlock using the backup PIN.');
                        } catch (err) {
                          setNotice((err as { message?: string })?.message ?? String(err));
                        }
                      }}
                    />
                    <button
                      type="button"
                      className="ps-btn-secondary ps-cal-action-btn"
                      onClick={() => restoreInputRef.current?.click()}
                    >
                      Restore
                    </button>
                  </div>
                </div>
              </div>
            </section>
          </div>
        )}
      </main>
      </div>

      {/* Modal: Add Account Manually */}
      {showAddAcctModal && profile && (
        <div className="ps-modal-backdrop" role="dialog" aria-modal="true" aria-label="Add Account Manually">
          <div className="ps-modal-card">
            <div className="ps-panel-header">
              <h3>Add Account Manually</h3>
              <button type="button" className="ps-btn-secondary" onClick={() => setShowAddAcctModal(false)}>Close</button>
            </div>
            <input className="ps-input" placeholder="Bank / Institution" value={acctInst} onChange={(e) => setAcctInst(e.target.value)} />
            <input className="ps-input" placeholder="Account Name" value={acctName} onChange={(e) => setAcctName(e.target.value)} />
            <input className="ps-input" placeholder="Last 4 digits" maxLength={4} value={acctLast4} onChange={(e) => setAcctLast4(e.target.value)} />
            <select className="ps-input" value={acctType} onChange={(e) => setAcctType(e.target.value)}>
              <option value="savings">Savings</option>
              <option value="fd">Fixed Deposit</option>
              <option value="mutual_fund">Mutual Fund</option>
              <option value="loan">Loan</option>
              <option value="credit_card">Credit Card</option>
              <option value="other">Other</option>
            </select>
            <input className="ps-input" placeholder="Latest balance (₹)" value={acctBal} onChange={(e) => setAcctBal(e.target.value)} />
            <button
              type="button"
              className="ps-btn-primary"
              onClick={async () => {
                const bal = acctBal.trim() ? parseRupeesToPaise(acctBal) : null;
                if (acctBal.trim() && bal === null) { setNotice('Enter a valid balance in rupees.'); return; }
                try {
                  await createAccount({
                    profile_id: profile.id,
                    institution: acctInst.trim(),
                    display_name: acctName.trim(),
                    last4: acctLast4.trim() || '0000',
                    account_type: acctType,
                    latest_value_paise: bal,
                    record_kind: 'entered_by_you',
                  });
                  setAcctInst(''); setAcctName(''); setAcctLast4(''); setAcctBal('');
                  setShowAddAcctModal(false);
                  setNotice('Account saved to SQLCipher (tagged: entered by you).');
                  await refreshData();
                } catch (err) {
                  setNotice((err as { message?: string })?.message ?? String(err));
                }
              }}
            >
              Save Account
            </button>
          </div>
        </div>
      )}

      {/* Modal: Quick Cash Entry */}
      {showCashModal && profile && (
        <div className="ps-modal-backdrop" role="dialog" aria-modal="true" aria-label="Quick Cash Entry">
          <div className="ps-modal-card">
            <div className="ps-panel-header">
              <h3>Quick Cash Entry (entered by you)</h3>
              <button type="button" className="ps-btn-secondary" onClick={() => setShowCashModal(false)}>Close</button>
            </div>
            <input className="ps-input" placeholder="What was this for?" value={cashDesc} onChange={(e) => setCashDesc(e.target.value)} />
            <input className="ps-input" type="date" value={cashDate} onChange={(e) => setCashDate(e.target.value)} />
            <input className="ps-input" placeholder="Amount (₹)" value={cashAmount} onChange={(e) => setCashAmount(e.target.value)} />
            <select className="ps-input" value={cashKind} onChange={(e) => setCashKind(e.target.value as 'expense' | 'income')}>
              <option value="expense">Money Out (Expense)</option>
              <option value="income">Money In (Income)</option>
            </select>
            <input className="ps-input" placeholder="Category (e.g., medical, household)" value={cashCat} onChange={(e) => setCashCat(e.target.value)} />
            <button
              type="button"
              className="ps-btn-primary"
              onClick={async () => {
                const rawPaise = parseRupeesToPaise(cashAmount);
                if (rawPaise === null || rawPaise === 0) { setNotice('Enter a valid non-zero rupee amount.'); return; }
                const signed = cashKind === 'expense' ? -Math.abs(rawPaise) : Math.abs(rawPaise);
                try {
                  await recordManualCashEntry({
                    profile_id: profile.id,
                    account_id: null,
                    txn_date: cashDate,
                    description: cashDesc.trim(),
                    amount_paise: signed,
                    category: cashCat.trim() || 'household',
                  });
                  setCashDesc(''); setCashAmount('');
                  setShowCashModal(false);
                  setNotice('Cash entry saved to SQLCipher (tagged: entered by you).');
                  await refreshData();
                } catch (err) {
                  setNotice((err as { message?: string })?.message ?? String(err));
                }
              }}
            >
              Save Cash Entry
            </button>
          </div>
        </div>
      )}

      {/* Modal: Change Master Password / PIN */}
      {showPinModal && (
        <div className="ps-modal-backdrop" role="dialog" aria-modal="true" aria-label="Change Master Password">
          <div className="ps-modal-card">
            <div className="ps-panel-header">
              <h3>Change Master Password / PIN</h3>
              <button type="button" className="ps-btn-secondary" onClick={() => setShowPinModal(false)}>Close</button>
            </div>
            <p className="ps-row-meta">
              Re-wraps your encryption key locally using Argon2id (64 MiB). Your encrypted financial data stays intact.
            </p>
            <input type="password" className="ps-input" placeholder="Current PIN" value={curPin} onChange={(e) => setCurPin(e.target.value)} />
            <input type="password" className="ps-input" placeholder="New PIN (at least 4 characters)" value={newPin} onChange={(e) => setNewPin(e.target.value)} />
            <input type="password" className="ps-input" placeholder="Confirm New PIN" value={confirmPin} onChange={(e) => setConfirmPin(e.target.value)} />
            <button
              type="button"
              className="ps-btn-primary"
              onClick={async () => {
                if (newPin.trim().length < 4) { setNotice('New PIN must be at least 4 characters.'); return; }
                if (newPin !== confirmPin) { setNotice('New PIN and confirmation do not match.'); return; }
                try {
                  await changePin(curPin, newPin);
                  setCurPin(''); setNewPin(''); setConfirmPin('');
                  setShowPinModal(false);
                  setNotice('Master PIN updated cleanly. Use your new PIN the next time you unlock.');
                } catch (err) {
                  setNotice((err as { message?: string })?.message ?? String(err));
                }
              }}
            >
              Update PIN
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
