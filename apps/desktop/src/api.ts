// Strongly-typed Tauri 2 IPC client mirroring `crates/ps-engine/src/ipc.rs` 1:1.
// Zero mock financial data, zero duplicate calculations in TypeScript.

export interface IpcError {
  code: string;
  message: string;
}

export interface DesktopProfile {
  id: string;
  display_name: string;
  preferred_lang: 'en' | 'hi' | 'mr' | 'gu';
  view_mode: 'simple' | 'detailed';
  text_size: 'normal' | 'large' | 'extra_large';
  created_at: string;
}

export interface DesktopStatus {
  initialized: boolean;
  unlocked: boolean;
  session_expired: boolean;
  active_profile: DesktopProfile | null;
  ipc_available: boolean;
}

export interface AccountSummary {
  id: string;
  profile_id: string;
  institution: string;
  display_name: string;
  last4: string;
  account_type: string;
  latest_value_paise: number | null;
  record_kind: string;
}

export interface StoredTransactionDto {
  id: string;
  profile_id: string;
  account_id: string;
  txn_date: string;
  description: string;
  amount_paise: number;
  running_balance_paise: number | null;
  category: string | null;
  reference_no: string | null;
  record_kind: string;
  is_transfer_excluded: boolean;
}

export interface ReminderDto {
  id: string;
  reminder_type: string;
  title: string;
  due_date: string;
  amount_paise: number | null;
  recurrence: string | null;
  source_label: string;
  status: 'open' | 'done' | 'dismissed';
}

export interface KpiValueDto {
  key: string;
  label: string;
  amount_paise: number | null;
  count: number | null;
  secondary_paise: number | null;
  as_of_date: string | null;
  formula: string;
  coverage_note: string;
}

export interface PredefinedKpisDto {
  net_worth: KpiValueDto;
  money_in_bank: KpiValueDto;
  fds_running_and_maturing_90d: KpiValueDto;
  fd_interest_vs_expected: KpiValueDto;
  investments_value_and_gain: KpiValueDto;
  income_vs_spending: KpiValueDto;
  spending_by_category: Record<string, number>;
  medical_spending: number;
  interest_income_and_tds: KpiValueDto;
  owed_loans_and_cards: KpiValueDto;
  due_next_30_days: KpiValueDto;
  data_up_to_date: KpiValueDto;
  items_to_look_at: KpiValueDto;
}

export interface StorySentenceDto {
  text: string;
  amount_paise: number | null;
  source_ref: string;
}

export interface MonthlyMoneyStoryDto {
  period_label: string;
  sentences: StorySentenceDto[];
  coverage_note: string;
}

export interface SnapshotResponseDto {
  kpis: PredefinedKpisDto;
  money_story: MonthlyMoneyStoryDto;
  upcoming_reminders: ReminderDto[];
  suggested_questions: string[];
}

export interface FileReviewDto {
  filename: string;
  sha256_hex: string;
  status: string;
  doc_kind: string | null;
  detected_institution: string | null;
  detected_account_type: string | null;
  record_count: number;
  saved_txn_count: number;
  saved_account_id: string | null;
  warnings: string[];
  error_message: string | null;
}

export interface QueryAnswerDto {
  status: string;
  lang: string;
  direct_answer: string;
  data_period: string;
  as_of_date: string;
  understood: string;
  breakdown: [string, number][];
  source_refs: string[];
  coverage_note: string;
  read_aloud_text: string;
}

type TauriInvoke = <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;

function getTauriInvoke(): TauriInvoke | null {
  const w = window as unknown as { __TAURI__?: { core?: { invoke?: TauriInvoke } } };
  return w.__TAURI__?.core?.invoke ?? null;
}

export function isNativeDesktop(): boolean {
  return getTauriInvoke() !== null;
}

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const invoke = getTauriInvoke();
  if (!invoke) {
    throw {
      code: 'IPC_UNAVAILABLE',
      message:
        'Native desktop IPC is not attached in standalone browser preview. Run the Tauri desktop app to access your encrypted SQLCipher database.',
    } satisfies IpcError;
  }
  return invoke<T>(cmd, args);
}

/** Exact float-free INR string -> integer paise parser. Rejects invalid formats or >2 decimal places. */
export function parseRupeesToPaise(input: string): number | null {
  const cleaned = input.trim().replace(/[₹,\s]/g, '');
  if (!cleaned) return null;
  if (!/^-?\d+(\.\d{1,2})?$/.test(cleaned)) return null;
  const negative = cleaned.startsWith('-');
  const unsigned = negative ? cleaned.slice(1) : cleaned;
  const [rupeeStr, paiseStr = ''] = unsigned.split('.');
  const paisePadded = paiseStr.padEnd(2, '0');
  const total = Number(rupeeStr) * 100 + Number(paisePadded);
  if (!Number.isSafeInteger(total)) return null;
  return negative ? -total : total;
}

/** Display helper only — formats integer paise received from Rust as INR string without floats. */
export function formatPaiseInr(paise: number | null | undefined): string {
  if (paise === null || paise === undefined) return '—';
  const negative = paise < 0;
  const abs = Math.abs(Math.trunc(paise));
  const rupees = Math.floor(abs / 100);
  const rem = abs % 100;
  const formattedRupees = new Intl.NumberFormat('en-IN').format(rupees);
  const sign = negative ? '-' : '';
  return rem === 0
    ? `${sign}₹${formattedRupees}`
    : `${sign}₹${formattedRupees}.${String(rem).padStart(2, '0')}`;
}

export async function getEngineStatus(): Promise<DesktopStatus> {
  if (!isNativeDesktop()) {
    return {
      initialized: false,
      unlocked: false,
      session_expired: false,
      active_profile: null,
      ipc_available: false,
    };
  }
  const s = await call<Omit<DesktopStatus, 'ipc_available'>>('engine_status');
  return { ...s, ipc_available: true };
}

export const initFirstRun = (pin: string, owner_name: string, preferred_lang: string) =>
  call<{ profile: DesktopProfile; one_time_recovery_key: string }>('engine_init_first_run', {
    req: { pin, owner_name, preferred_lang },
  });

export async function unlockEngine(pin: string): Promise<{ ok: boolean; error?: string }> {
  try {
    await call<DesktopStatus>('engine_unlock', { pin });
    return { ok: true };
  } catch (err) {
    const e = err as Partial<IpcError>;
    return { ok: false, error: e?.message ?? String(err) };
  }
}

export const lockEngine = async (): Promise<void> => {
  if (isNativeDesktop()) {
    await call<void>('engine_lock');
  }
};

export const listProfiles = () => call<DesktopProfile[]>('profile_list');

export const updatePreferences = (
  profile_id: string,
  preferred_lang: string,
  view_mode: 'simple' | 'detailed',
  text_size: 'normal' | 'large' | 'extra_large'
) =>
  call<[DesktopProfile, string]>('profile_update_prefs', {
    req: { profile_id, preferred_lang, view_mode, text_size },
  });

export const undoPreferences = (profile_id: string, undo_group_id: string) =>
  call<DesktopProfile>('profile_undo_prefs', { profile_id, undo_group_id });

export const listAccounts = (profile_id: string) =>
  call<AccountSummary[]>('account_list', { profile_id });

export const createAccount = (req: {
  profile_id: string;
  institution: string;
  display_name: string;
  last4: string;
  account_type: string;
  latest_value_paise: number | null;
  record_kind: string;
}) => call<string>('account_create', { req });

export const listTransactions = (profile_id: string) =>
  call<StoredTransactionDto[]>('transaction_list', { profile_id });

export const ingestFiles = (
  files: { filename: string; bytes: number[]; password?: string | null }[]
) => call<FileReviewDto[]>('ingest_files', { files });

export const listReminders = (profile_id: string) =>
  call<ReminderDto[]>('reminder_list', { profile_id });

export const addReminder = (req: {
  title: string;
  due_date: string;
  amount_paise: number | null;
  recurrence: string | null;
}) => call<ReminderDto>('reminder_add', { req });

export const toggleReminderDone = (reminder_id: string) =>
  call<ReminderDto>('reminder_toggle_done', { reminder_id });

export const getSnapshot = (profile_id: string, lang: string, period_label: string) =>
  call<SnapshotResponseDto>('snapshot_get', { profile_id, lang, period_label });

export const exportReportPdf = (profile_id: string, lang: string, period_label: string) =>
  call<number[]>('report_export_pdf', { profile_id, lang, period_label });

export const askQuestion = (profile_id: string, question: string, period_label: string) =>
  call<QueryAnswerDto>('query_ask', { req: { profile_id, question, period_label } });

export interface CategoryRuleDto {
  id: string;
  priority: number;
  enabled: boolean;
  keyword: string;
  target_category: string;
  is_builtin: boolean;
}

export interface RuleChangePreviewDto {
  txn_id: string;
  before_category: string;
  after_category: string;
}

export interface LockerItemDto {
  id: string;
  title: string;
  doc_type: string;
  institution: string;
  document_date: string;
  keywords: string;
}

export interface FamilyProfileDto {
  id: string;
  display_name: string;
  preferred_lang: string;
  is_active_session: boolean;
  created_at: string;
}

export const listRules = () => call<CategoryRuleDto[]>('rules_list');

export const saveRule = (req: {
  id: string | null;
  priority: number;
  enabled: boolean;
  keyword: string;
  target_category: string;
}) => call<CategoryRuleDto[]>('rules_save', { req });

export const undoRules = () => call<CategoryRuleDto[]>('rules_undo');

export const restoreBuiltinRules = () => call<CategoryRuleDto[]>('rules_restore_builtins');

export const previewRules = (
  txns: {
    id: string;
    account_id: string;
    description: string;
    amount_paise: number;
    current_category: string;
  }[]
) => call<RuleChangePreviewDto[]>('rules_preview', { txns });

export const recordManualCashEntry = (req: {
  profile_id: string;
  account_id: string | null;
  txn_date: string;
  description: string;
  amount_paise: number;
  category: string;
}) => call<StoredTransactionDto>('manual_cash_entry', { req });

export const listLockerItems = (profile_id: string, query: string) =>
  call<LockerItemDto[]>('locker_list', { profile_id, query });

export const storeLockerItem = (req: {
  profile_id: string;
  title: string;
  doc_type: string;
  institution: string;
  document_date: string;
  keywords: string;
  bytes: number[];
}) => call<LockerItemDto>('locker_store', { req });

export const deleteLockerItem = (profile_id: string, doc_id: string) =>
  call<void>('locker_delete', { profile_id, doc_id });

export const searchLocker = (profile_id: string, query: string) =>
  call<string[]>('locker_search', { profile_id, query });

export const listFamilyProfiles = () => call<FamilyProfileDto[]>('family_list_profiles');

export const addFamilyProfile = (display_name: string, preferred_lang: string) =>
  call<FamilyProfileDto>('family_add_profile', { display_name, preferred_lang });

export const changePin = (current_pin: string, new_pin: string) =>
  call<void>('engine_change_pin', { current_pin, new_pin });

export const getAutoLockMinutes = () =>
  call<string>('settings_get_auto_lock');

export const setAutoLockMinutesIpc = (minutes: string) =>
  call<string>('settings_set_auto_lock', { minutes });

export const exportEncryptedBackup = () =>
  call<number[]>('backup_export');

export const restoreEncryptedBackup = (bytes: number[]) =>
  call<void>('backup_restore', { bytes });

export const speakOffline = (text: string, lang: string) =>
  call<void>('tts_speak', { text, lang });

export const scanImageOcr = (filename: string, bytes: number[]) =>
  call<string>('ocr_scan_image', { filename, bytes });

export const getLastBackupAt = () =>
  call<string | null>('settings_get_last_backup');

export const updateTransactionCategory = (profile_id: string, txn_id: string, category: string) =>
  call<void>('transaction_update_category', { profile_id, txn_id, category });

export const applyRulesExisting = (profile_id: string) =>
  call<number>('rules_apply_existing', { profile_id });
