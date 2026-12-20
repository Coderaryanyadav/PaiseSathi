//! Audit trail query and undo orchestration service.

use ps_domain::{Profile, ProfileId, UndoGroupId};
use ps_storage::{AuditEvent, EncryptedStore, StorageError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuditError {
    #[error(transparent)]
    Storage(#[from] StorageError),
}

pub fn list_events(store: &EncryptedStore, profile_id: &ProfileId) -> Result<Vec<AuditEvent>, AuditError> {
    store.list_audit_events(profile_id).map_err(Into::into)
}

pub fn undo_profile_preferences(
    store: &mut EncryptedStore,
    profile_id: &ProfileId,
    undo_group: &UndoGroupId,
) -> Result<Profile, AuditError> {
    store.undo_profile_preferences(profile_id, undo_group).map_err(Into::into)
}
