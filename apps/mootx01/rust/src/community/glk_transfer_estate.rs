//! `GlkTransferEstate`: the transfer estate over the estate the serve has
//! already opened, through GeniusLocusKit's coordinator and VaultKit's import
//! and export bridges.
//!
//! No test file of its own: it needs a real opened estate, which is an
//! integration test.

use std::collections::HashSet;
use std::path::Path;
use std::sync::{Arc, MutexGuard};

use genius_locus_kit::{EncodeSpeed, EstateCoordinator};
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use locus_kit::provenance::Sensitivity;
use uuid::Uuid;
use vault_kit::json_import_bridge::JsonImportBridge;
use vault_kit::{DrawerMapping, ExchangeAdapter, VaultBridge, VaultExportScope};

use super::served_estate::ServedEstate;
use super::transfer::{CommunityTransferEstate, ExportFailure};

const POISONED: &str = "the estate coordinator's lock is poisoned";

/// The recall limit of a full scan, as `DrawerMapping::export` sets it:
/// `EstateCoordinator::recall` caps a frame with no limit at 50 rows.
const FULL_SCAN: usize = 10_000_000;

/// A poisoned coordinator lock is returned as an error, never a panic. Recalls
/// run at the `now_ms` the caller passes (epoch milliseconds).
pub struct GlkTransferEstate {
    served: ServedEstate,
}

impl GlkTransferEstate {
    pub fn new(served: ServedEstate) -> Self {
        Self { served }
    }

    fn coordinator(&self) -> Result<MutexGuard<'_, EstateCoordinator>, String> {
        self.served.coordinator.lock().map_err(|_| POISONED.to_string())
    }

    /// A structured full-scan recall at `now_ms` that writes no trace rows.
    fn recall(
        &self,
        coordinator: &EstateCoordinator,
        filter_chain: Vec<Filter>,
        now_ms: i64,
    ) -> Result<Vec<Drawer>, String> {
        let frame = RecallFrame {
            filter_chain,
            hydration_level: HydrationLevel::Structured,
            limit: Some(FULL_SCAN),
            ordering: Ordering::ByEventTimeDesc,
            as_of: None,
            trace_limit: None,
        };
        coordinator.recall(&self.served.handle, frame, now_ms).map_err(|error| error.to_string())
    }
}

impl CommunityTransferEstate for GlkTransferEstate {
    fn occupied_lineage_ids(&self, now_ms: i64) -> Result<HashSet<Uuid>, String> {
        let coordinator = self.coordinator()?;
        let believed = self.recall(
            &coordinator,
            vec![
                Filter::CurrentlyBelieve,
                Filter::Any(vec![Filter::Trustworthy, Filter::RequiresConfirmation]),
                Filter::SensitivityAtMost(AdjectiveSensitivity::Secret),
            ],
            now_ms,
        )?;
        let withdrawn = self.recall(&coordinator, vec![Filter::UsedToBelieve], now_ms)?;
        let erased =
            coordinator.tombstoned_lineage_ids(&self.served.handle).map_err(|error| error.to_string())?;
        Ok(believed.iter().chain(&withdrawn).map(|drawer| drawer.lineage_id).chain(erased).collect())
    }

    fn scope_sensitivities(&self, scope: VaultExportScope, now_ms: i64) -> Result<Vec<Sensitivity>, String> {
        let coordinator = self.coordinator()?;
        let mut filter_chain = scope.filter_chain();
        filter_chain.push(Filter::SensitivityAtMost(AdjectiveSensitivity::Secret));
        Ok(self.recall(&coordinator, filter_chain, now_ms)?.iter().map(Drawer::sensitivity).collect())
    }

    /// No default wing and no progress callback, at foreground encode speed;
    /// Swift's progress callback does nothing either.
    fn import_seed(&self, path: &Path, now_ms: i64) -> Result<(usize, usize), String> {
        if self.served.coordinator.is_poisoned() {
            return Err(POISONED.to_string());
        }
        let report = JsonImportBridge::new(Arc::clone(&self.served.coordinator))
            .import_seed(path, &self.served.handle, None, now_ms, None, EncodeSpeed::Foreground)
            .map_err(|error| format!("{error:?}"))?;
        Ok((report.drawers_written, report.drawers_already_present))
    }

    /// MOOT JSON through `ExchangeAdapter`; VaultKit's export partition is
    /// what leaves secret out, and private unless the scope includes it. Its
    /// `ExportTargetExists` is `ExportFailure::TargetExists`.
    fn export(&self, file: &Path, scope: VaultExportScope, now_ms: i64) -> Result<(usize, usize, usize), ExportFailure> {
        if self.served.coordinator.is_poisoned() {
            return Err(ExportFailure::Estate);
        }
        let report = VaultBridge::new(Arc::clone(&self.served.coordinator), Box::new(ExchangeAdapter::new()), DrawerMapping::default())
            .export(&self.served.handle, file, now_ms, scope, None)
            .map_err(ExportFailure::from)?;
        Ok((report.notes_exported, report.excluded_secret_tier, report.excluded_private_tier))
    }
}
