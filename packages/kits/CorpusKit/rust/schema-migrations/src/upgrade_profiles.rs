use crate::bootstrap_component_ledger::bootstrap_component_ledger;
use crate::component_tables_exist::component_tables_exist;
use crate::legacy_profiles::{legacy_attached_profile, legacy_standalone_profile};
use crate::migrate_admitted::migrate_admitted;
use crate::migrate_basis_meta::migrate_basis_meta;
use crate::split_components::split_component;
use crate::CorpusSchemaUpgradeError;
use corpus_kit::schema_upgrade_seam::{corpus_profiles, ledger_version};
use corpus_kit::CorpusKitResult;
use persistence_kit::{SchemaDeclaration, Storage};
use persistence_kit_schema_migrations::SchemaUpgradeAdmission;
use std::sync::Arc;

/// Give every component of each recorded profile its own ledger row: the legacy ladder first
/// brings the profile's tables to the split layout, then each component without a row is
/// recorded, then the profile takes its declared version. A component whose split tables all
/// exist is stamped at its split version and its own ladder runs any later hop, one with none is
/// created, and one with only some refuses the upgrade before any component row of its profile
/// is written. Three stores are left alone: one with no profile row, one whose profile and
/// components are all recorded (only the ledger is read), and one with a profile above the
/// legacy ladder's end, because a build that ladder does not describe wrote it, so nothing here
/// may vouch for its tables.
pub(crate) fn upgrade_profiles(
    storage: &Arc<dyn Storage>,
    admission: &SchemaUpgradeAdmission,
) -> Result<(), CorpusSchemaUpgradeError> {
    for (profile, components) in corpus_profiles() {
        let stored = ledger_version(storage.as_ref(), &profile.kit_id)?;
        if stored <= 0 {
            continue;
        }
        let absent = absent_from_ledger(storage.as_ref(), components)?;
        if absent.is_empty() && stored >= profile.version {
            continue;
        }
        let (legacy, optional) = legacy_profile(storage, &profile.kit_id)?;
        if stored > legacy.version {
            continue;
        }
        let step = format!("corpus migrate {}", profile.kit_id);
        if stored < legacy.version {
            migrate_basis_meta(storage.as_ref(), &legacy, admission, &step)?;
        }
        // Every component is checked before the first row is written, so a refusal leaves the
        // ledger as it was: a ladder that ran has created every split table, so only a store
        // already at its end can be refused here.
        // The optional kits come first: once every component has a row the store reads as split,
        // so an upgrade that stopped before an optional kit would never return to it.
        let mut checked = Vec::new();
        for kit in absent_from_ledger(storage.as_ref(), optional)?.into_iter().chain(absent) {
            // The legacy ladder ends at the split, so the store is compared with and recorded at
            // the frozen copy. A component the split does not have is taken as it is declared.
            let frozen = split_component(&kit.kit_id).unwrap_or_else(|| kit.clone());
            let tables_exist = component_tables_exist(storage.as_ref(), &frozen)?;
            checked.push((kit, frozen, tables_exist));
        }
        for (kit, frozen, tables_exist) in &checked {
            let step = format!("corpus migrate {}", kit.kit_id);
            if *tables_exist {
                bootstrap_component_ledger(storage.as_ref(), frozen, admission, &step)?;
            }
            migrate_admitted(storage.as_ref(), kit, admission, &step)?;
        }
        migrate_admitted(storage.as_ref(), &profile, admission, &step)?;
    }
    Ok(())
}

/// The declarations of `kits` with no ledger row.
fn absent_from_ledger(
    storage: &dyn Storage,
    kits: Vec<SchemaDeclaration>,
) -> CorpusKitResult<Vec<SchemaDeclaration>> {
    let mut absent = Vec::new();
    for kit in kits {
        if ledger_version(storage, &kit.kit_id)? == 0 {
            absent.push(kit);
        }
    }
    Ok(absent)
}

/// The profile's legacy declaration, and the kits outside the profile whose tables it carries.
#[cfg_attr(not(feature = "standalone-passages"), allow(unused_variables))]
fn legacy_profile(
    storage: &Arc<dyn Storage>,
    kit_id: &str,
) -> CorpusKitResult<(SchemaDeclaration, Vec<SchemaDeclaration>)> {
    if kit_id == "CorpusKitAttached" {
        return Ok((legacy_attached_profile(), vec![]));
    }
    #[cfg(feature = "standalone-passages")]
    if crate::passages_are_bound::passages_are_bound(storage)? {
        let passages = corpus_kit::CorpusPassagesStore::schema_declaration();
        return Ok((legacy_standalone_profile(true), vec![passages]));
    }
    Ok((legacy_standalone_profile(false), vec![]))
}
