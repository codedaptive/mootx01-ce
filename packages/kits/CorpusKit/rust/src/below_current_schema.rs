mod below_current;
mod pre_split_component;

pub use below_current::BelowCurrentSchema;
use pre_split_component::pre_split_component;

use crate::error::CorpusKitResult;
use crate::open_current_schemas::FormerKitId;
use persistence_kit::SchemaDeclaration;

/// Why a store cannot be opened with `declarations`, or `None` when it can. Checked in order: a
/// kit recorded only under a former ID, a recorded profile with a component that has no row, and
/// a kit recorded below its declared version. `version` reads a kit's ledger row, 0 when absent.
pub fn below_current_schema(
    declarations: &[SchemaDeclaration],
    former_kit_ids: &[FormerKitId],
    version: &mut dyn FnMut(&str) -> CorpusKitResult<i32>,
) -> CorpusKitResult<Option<BelowCurrentSchema>> {
    for &(former, current) in former_kit_ids {
        let Some(declaration) = declarations.iter().find(|declaration| declaration.kit_id == current) else {
            continue;
        };
        let stored = version(former)?;
        if stored > 0 && version(current)? == 0 {
            return Ok(Some(BelowCurrentSchema {
                reason: format!("corpus schema {current} is recorded under its former id {former} at version {stored}"),
                stored: 0,
                required: declaration.version,
            }));
        }
    }
    if let Some(absent) = pre_split_component(declarations, version)? {
        return Ok(Some(absent));
    }
    for declaration in declarations {
        let stored = version(&declaration.kit_id)?;
        if stored > 0 && stored < declaration.version {
            return Ok(Some(BelowCurrentSchema {
                reason: format!(
                    "corpus schema {} is at version {stored}, current is {}",
                    declaration.kit_id, declaration.version
                ),
                stored,
                required: declaration.version,
            }));
        }
    }
    Ok(None)
}
