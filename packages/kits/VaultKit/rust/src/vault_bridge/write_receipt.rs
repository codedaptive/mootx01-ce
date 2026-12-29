//! `VaultBridge::write_receipt`: file one audit receipt into the estate diary.

use super::VaultBridge;
use crate::error::{locus_kit_failure, VaultKitError};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::{
    diary_entry::DiaryEntry,
    diary_operational::{DiaryActorClass, DiaryEventClass, DiarySeverity},
};
use uuid::Uuid;

impl VaultBridge {
    pub(super) fn write_receipt(
        &self,
        coordinator: &EstateCoordinator,
        entry_text: &str,
        handle: &EstateHandle,
        now: i64,
    ) -> Result<(), VaultKitError> {
        // Spec § 5.6 diary operational bitmap: Migration event (bits 0–3 —
        // "data migrated in or out of estate"), Info severity (bits 4–6),
        // MigrationTool actor (bits 7–9). Standalone batch membership and no
        // follow-up flag (both zero).
        let bitmap = DiaryEventClass::Migration.raw_value()
            | (DiarySeverity::Info.raw_value() << 4)
            | (DiaryActorClass::MigrationTool.raw_value() << 7);
        let mut entry = DiaryEntry::new(
            Uuid::new_v4().to_string(),
            Self::RECEIPT_AGENT_NAME.to_string(),
            entry_text.to_string(),
            "vault-receipt".to_string(),
            "wing_vaultkit".to_string(),
            "receipts".to_string(),
            now,
            // Receipts carry no embedding; the storage layer requires a
            // non-empty model id (same convention as the dreaming daemon).
            "no-embedding".to_string(),
        );
        entry.operational_bitmap = bitmap;
        let estate = coordinator
            .estate_for(handle)
            .map_err(|e| VaultKitError::VerbError(format!("{e}")))?;
        estate
            .add_diary_entry(&entry)
            .map_err(|e| locus_kit_failure("addDiaryEntry", e))
    }
}
