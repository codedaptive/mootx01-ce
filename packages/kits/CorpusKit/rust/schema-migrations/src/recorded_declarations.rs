use crate::former_kit_ids::former_kit_ids;
use corpus_kit::schema_upgrade_seam::{corpus_profiles, corpus_upgrade_declarations, ledger_version};
use corpus_kit::{attached_declaration, CorpusKitResult};
use persistence_kit::{SchemaDeclaration, Storage};

const RETIRED_BUNDLE_LAYOUT_VERSION: i32 = 4;

/// The declarations the store needs an upgrade for: a kit recorded below its declared version, a
/// kit recorded only under a former ID, and a component of a recorded profile that has no row of
/// its own.
pub(crate) fn recorded_declarations(storage: &dyn Storage) -> CorpusKitResult<Vec<SchemaDeclaration>> {
    let attached = ledger_version(storage, &attached_declaration().kit_id)? > 0;
    let components = recorded_components(storage)?;
    let mut recorded = Vec::new();
    for declaration in corpus_upgrade_declarations() {
        let version = ledger_version(storage, &declaration.kit_id)?;
        if declaration.kit_id == "CorpusKit" && (attached || version == RETIRED_BUNDLE_LAYOUT_VERSION) {
            continue;
        }
        let owed = if version == 0 {
            components.contains(&declaration.kit_id) || has_former_row(storage, &declaration.kit_id)?
        } else {
            version < declaration.version
        };
        if owed {
            recorded.push(declaration);
        }
    }
    Ok(recorded)
}

fn recorded_components(storage: &dyn Storage) -> CorpusKitResult<Vec<String>> {
    let mut recorded = Vec::new();
    for (profile, components) in corpus_profiles() {
        if ledger_version(storage, &profile.kit_id)? > 0 {
            recorded.extend(components.into_iter().map(|component| component.kit_id));
        }
    }
    Ok(recorded)
}

fn has_former_row(storage: &dyn Storage, kit_id: &str) -> CorpusKitResult<bool> {
    for former in former_kit_ids(kit_id) {
        if ledger_version(storage, former)? > 0 {
            return Ok(true);
        }
    }
    Ok(false)
}
