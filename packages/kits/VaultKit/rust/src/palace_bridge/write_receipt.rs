use genius_locus_kit::handle::EstateHandle;
use locus_kit::diary_entry::DiaryEntry;
use locus_kit::diary_operational::{DiaryActorClass, DiaryEventClass, DiarySeverity};
use uuid::Uuid;

use super::PalaceBridge;
use crate::error::{locus_kit_failure, VaultKitError};
use genius_locus_kit::coordinator::EstateCoordinator;

const RECEIPT_AGENT_NAME: &str = "vaultkit";

impl PalaceBridge {

    pub(super) fn write_receipt(
        &self,
        coordinator: &EstateCoordinator,
        entry_text: &str,
        handle: &EstateHandle,
        now: i64,
    ) -> Result<(), VaultKitError> {
        let bitmap = DiaryEventClass::Migration.raw_value()
            | (DiarySeverity::Info.raw_value() << 4)
            | (DiaryActorClass::MigrationTool.raw_value() << 7);
        let mut entry = DiaryEntry::new(
            Uuid::new_v4().to_string(),
            RECEIPT_AGENT_NAME.to_string(),
            entry_text.to_string(),
            "vault-receipt".to_string(),
            "wing_vaultkit".to_string(),
            "receipts".to_string(),
            now,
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
