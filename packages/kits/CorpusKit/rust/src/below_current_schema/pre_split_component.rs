// pre_split_component.rs: `pre_split_component`, the refusal of a store whose profile row stands without its component rows.

use super::BelowCurrentSchema;
use crate::error::CorpusKitResult;
use crate::schema_profile::corpus_profiles::corpus_profiles;
use persistence_kit::SchemaDeclaration;

/// The first of `declarations` that is a component of a recorded profile and has no ledger row.
/// The profile row says the component's tables are there, so creating them would conflict;
/// `mootx01 upgrade` records the component. A declaration that is no profile's component is
/// never reported.
pub(super) fn pre_split_component(
    declarations: &[SchemaDeclaration],
    version: &mut dyn FnMut(&str) -> CorpusKitResult<i32>,
) -> CorpusKitResult<Option<BelowCurrentSchema>> {
    for (profile, components) in corpus_profiles() {
        if version(&profile.kit_id)? == 0 {
            continue;
        }
        for declaration in declarations {
            let is_component = components.iter().any(|c| c.kit_id == declaration.kit_id);
            if is_component && version(&declaration.kit_id)? == 0 {
                return Ok(Some(BelowCurrentSchema {
                    reason: format!(
                        "corpus schema {} is absent from a pre-split {} store",
                        declaration.kit_id, profile.kit_id
                    ),
                    stored: 0,
                    required: declaration.version,
                }));
            }
        }
    }
    Ok(None)
}
