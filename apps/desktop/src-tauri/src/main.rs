//! Thin Tauri 2 desktop command router delegating strictly to `ps_engine::ipc::IpcService`.
//! Zero business logic, zero raw SQL, zero arbitrary filesystem paths, zero shell execution.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use ps_domain::Profile;
use ps_engine::ipc::{
    AddReminderRequest, AskRequest, CreateAccountRequest, EngineStatusDto, FamilyProfileDto,
    FileReviewDto, InitFirstRunRequest, InitFirstRunResponse, IpcError, IpcService,
    LockerItemDto, LockerStoreRequest, ManualCashEntryRequest, SaveRuleRequest, SnapshotResponse,
    UpdatePrefsRequest, UploadFilePayload,
};
use ps_calc::calendar::ReminderItem;
use ps_query::QueryAnswer;
use ps_rules::engine::{CategoryRule, RuleChangePreview, RuleTargetTxn};
use ps_storage::{AccountSummary, StoredTransaction};
use std::sync::Mutex;
use tauri::State;

struct AppState(Mutex<IpcService>);

fn lock_svc<'a>(state: &'a State<'_, AppState>) -> Result<std::sync::MutexGuard<'a, IpcService>, IpcError> {
    state.0.lock().map_err(|_| IpcError::new("INTERNAL_ERROR", "Engine lock poisoned"))
}

#[tauri::command]
fn engine_status(state: State<'_, AppState>) -> Result<EngineStatusDto, IpcError> {
    Ok(lock_svc(&state)?.status())
}

#[tauri::command]
fn engine_init_first_run(req: InitFirstRunRequest, state: State<'_, AppState>) -> Result<InitFirstRunResponse, IpcError> {
    lock_svc(&state)?.init_first_run(req)
}

#[tauri::command]
fn engine_unlock(pin: String, state: State<'_, AppState>) -> Result<EngineStatusDto, IpcError> {
    lock_svc(&state)?.unlock(&pin)
}

#[tauri::command]
fn engine_lock(state: State<'_, AppState>) -> Result<(), IpcError> {
    lock_svc(&state)?.lock();
    Ok(())
}

#[tauri::command]
fn profile_list(state: State<'_, AppState>) -> Result<Vec<Profile>, IpcError> {
    lock_svc(&state)?.list_profiles()
}

#[tauri::command]
fn profile_update_prefs(req: UpdatePrefsRequest, state: State<'_, AppState>) -> Result<(Profile, String), IpcError> {
    lock_svc(&state)?.update_preferences(req)
}

#[tauri::command(rename_all = "snake_case")]
fn profile_undo_prefs(profile_id: String, undo_group_id: String, state: State<'_, AppState>) -> Result<Profile, IpcError> {
    lock_svc(&state)?.undo_preferences(&profile_id, &undo_group_id)
}

#[tauri::command]
fn account_create(req: CreateAccountRequest, state: State<'_, AppState>) -> Result<String, IpcError> {
    lock_svc(&state)?.create_account(req)
}

#[tauri::command(rename_all = "snake_case")]
fn account_list(profile_id: String, state: State<'_, AppState>) -> Result<Vec<AccountSummary>, IpcError> {
    lock_svc(&state)?.list_accounts(&profile_id)
}

#[tauri::command(rename_all = "snake_case")]
fn transaction_list(profile_id: String, state: State<'_, AppState>) -> Result<Vec<StoredTransaction>, IpcError> {
    lock_svc(&state)?.list_transactions(&profile_id)
}

#[tauri::command(rename_all = "snake_case")]
fn reminder_list(profile_id: String, state: State<'_, AppState>) -> Result<Vec<ReminderItem>, IpcError> {
    lock_svc(&state)?.list_reminders(&profile_id)
}

#[tauri::command]
fn ingest_files(files: Vec<UploadFilePayload>, state: State<'_, AppState>) -> Result<Vec<FileReviewDto>, IpcError> {
    lock_svc(&state)?.ingest_files(files)
}

#[tauri::command]
fn reminder_add(req: AddReminderRequest, state: State<'_, AppState>) -> Result<ReminderItem, IpcError> {
    lock_svc(&state)?.add_reminder(req)
}

#[tauri::command(rename_all = "snake_case")]
fn reminder_toggle_done(reminder_id: String, state: State<'_, AppState>) -> Result<ReminderItem, IpcError> {
    lock_svc(&state)?.toggle_reminder_done(&reminder_id)
}

#[tauri::command(rename_all = "snake_case")]
fn snapshot_get(profile_id: String, lang: String, period_label: String, state: State<'_, AppState>) -> Result<SnapshotResponse, IpcError> {
    lock_svc(&state)?.get_snapshot(&profile_id, &lang, &period_label)
}

#[tauri::command(rename_all = "snake_case")]
fn report_export_pdf(profile_id: String, lang: String, period_label: String, state: State<'_, AppState>) -> Result<Vec<u8>, IpcError> {
    lock_svc(&state)?.export_summary_pdf(&profile_id, &lang, &period_label)
}

#[tauri::command]
fn query_ask(req: AskRequest, state: State<'_, AppState>) -> Result<QueryAnswer, IpcError> {
    lock_svc(&state)?.ask_question(req)
}

#[tauri::command]
fn rules_list(state: State<'_, AppState>) -> Result<Vec<CategoryRule>, IpcError> {
    lock_svc(&state)?.list_rules()
}

#[tauri::command]
fn rules_save(req: SaveRuleRequest, state: State<'_, AppState>) -> Result<Vec<CategoryRule>, IpcError> {
    lock_svc(&state)?.save_rule(req)
}

#[tauri::command]
fn rules_undo(state: State<'_, AppState>) -> Result<Vec<CategoryRule>, IpcError> {
    lock_svc(&state)?.undo_rules()
}

#[tauri::command]
fn rules_restore_builtins(state: State<'_, AppState>) -> Result<Vec<CategoryRule>, IpcError> {
    lock_svc(&state)?.restore_builtin_rules()
}

#[tauri::command]
fn rules_preview(txns: Vec<RuleTargetTxn>, state: State<'_, AppState>) -> Result<Vec<RuleChangePreview>, IpcError> {
    lock_svc(&state)?.preview_rule(txns)
}

#[tauri::command]
fn manual_cash_entry(req: ManualCashEntryRequest, state: State<'_, AppState>) -> Result<StoredTransaction, IpcError> {
    lock_svc(&state)?.record_manual_cash_entry(req)
}

#[tauri::command(rename_all = "snake_case")]
fn locker_list(profile_id: String, query: String, state: State<'_, AppState>) -> Result<Vec<LockerItemDto>, IpcError> {
    lock_svc(&state)?.list_locker_items(&profile_id, &query)
}

#[tauri::command]
fn locker_store(req: LockerStoreRequest, state: State<'_, AppState>) -> Result<LockerItemDto, IpcError> {
    lock_svc(&state)?.store_locker_item(req)
}

#[tauri::command(rename_all = "snake_case")]
fn locker_delete(profile_id: String, doc_id: String, state: State<'_, AppState>) -> Result<(), IpcError> {
    lock_svc(&state)?.delete_locker_item(&profile_id, &doc_id)
}

#[tauri::command(rename_all = "snake_case")]
fn locker_search(profile_id: String, query: String, state: State<'_, AppState>) -> Result<Vec<String>, IpcError> {
    lock_svc(&state)?.search_locker(&profile_id, &query)
}

#[tauri::command]
fn family_list_profiles(state: State<'_, AppState>) -> Result<Vec<FamilyProfileDto>, IpcError> {
    lock_svc(&state)?.list_family_profiles()
}

#[tauri::command(rename_all = "snake_case")]
fn family_add_profile(display_name: String, preferred_lang: String, state: State<'_, AppState>) -> Result<FamilyProfileDto, IpcError> {
    lock_svc(&state)?.add_family_profile(&display_name, &preferred_lang)
}

#[tauri::command(rename_all = "snake_case")]
fn engine_change_pin(current_pin: String, new_pin: String, state: State<'_, AppState>) -> Result<(), IpcError> {
    lock_svc(&state)?.change_pin(&current_pin, &new_pin)
}

#[tauri::command]
fn settings_get_auto_lock(state: State<'_, AppState>) -> Result<String, IpcError> {
    lock_svc(&state)?.get_auto_lock()
}

#[tauri::command]
fn settings_set_auto_lock(minutes: String, state: State<'_, AppState>) -> Result<String, IpcError> {
    lock_svc(&state)?.set_auto_lock(&minutes)
}

#[tauri::command]
fn backup_export(state: State<'_, AppState>) -> Result<Vec<u8>, IpcError> {
    lock_svc(&state)?.export_encrypted_backup()
}

#[tauri::command]
fn backup_restore(bytes: Vec<u8>, state: State<'_, AppState>) -> Result<(), IpcError> {
    lock_svc(&state)?.restore_encrypted_backup(&bytes)
}

#[tauri::command]
fn tts_speak(text: String, lang: String, state: State<'_, AppState>) -> Result<(), IpcError> {
    lock_svc(&state)?.tts_speak(&text, &lang)
}

#[tauri::command]
fn ocr_scan_image(filename: String, bytes: Vec<u8>, state: State<'_, AppState>) -> Result<String, IpcError> {
    lock_svc(&state)?.ocr_scan_bytes(&filename, &bytes)
}

#[tauri::command]
fn settings_get_last_backup(state: State<'_, AppState>) -> Result<Option<String>, IpcError> {
    lock_svc(&state)?.get_last_backup_at()
}

#[tauri::command(rename_all = "snake_case")]
fn transaction_update_category(
    profile_id: String,
    txn_id: String,
    category: String,
    state: State<'_, AppState>,
) -> Result<(), IpcError> {
    lock_svc(&state)?.update_transaction_category(&profile_id, &txn_id, &category)
}

#[tauri::command(rename_all = "snake_case")]
fn rules_apply_existing(profile_id: String, state: State<'_, AppState>) -> Result<usize, IpcError> {
    lock_svc(&state)?.apply_rules_existing(&profile_id)
}

fn main() {
    let data_dir = dirs_path();
    let svc = IpcService::open(&data_dir).expect("failed to initialize local Paisa Saathi data directory");

    tauri::Builder::default()
        .manage(AppState(Mutex::new(svc)))
        .invoke_handler(tauri::generate_handler![
            engine_status,
            engine_init_first_run,
            engine_unlock,
            engine_lock,
            engine_change_pin,
            settings_get_auto_lock,
            settings_set_auto_lock,
            backup_export,
            backup_restore,
            tts_speak,
            ocr_scan_image,
            settings_get_last_backup,
            transaction_update_category,
            rules_apply_existing,
            profile_list,
            profile_update_prefs,
            profile_undo_prefs,
            account_create,
            account_list,
            transaction_list,
            ingest_files,
            reminder_list,
            reminder_add,
            reminder_toggle_done,
            snapshot_get,
            report_export_pdf,
            query_ask,
            rules_list,
            rules_save,
            rules_undo,
            rules_restore_builtins,
            rules_preview,
            manual_cash_entry,
            locker_list,
            locker_store,
            locker_delete,
            locker_search,
            family_list_profiles,
            family_add_profile
        ])
        .run(tauri::generate_context!())
        .expect("error while running Paisa Saathi desktop application");
}

fn dirs_path() -> std::path::PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        std::path::PathBuf::from(home).join(".paisa-saathi")
    } else {
        std::path::PathBuf::from("paisa-saathi-data")
    }
}
