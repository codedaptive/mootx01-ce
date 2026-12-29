//! `selector_kind`: which selector a package manifest's `architecture` names.
use super::{refused, SelectorKind};
use model_runtime_kit::RuntimeFailure;
use std::path::Path;

/// The selector kind the package manifest's `architecture` names. A v1
/// GLiClass package is refused with `GLICLASS_V1_REFUSAL` on stderr, a v1
/// finder package with `FINDERS_V1_REFUSAL`; any other
/// architecture, or an unreadable manifest, is `UnsupportedPackage`.
pub(super) fn selector_kind(directory: &Path) -> Result<SelectorKind, RuntimeFailure> {
    use fact_extraction_kit_providers::selector_package::{
        FINDERS_V1_ARCHITECTURE, FINDERS_V1_REFUSAL, GLICLASS_V1_ARCHITECTURE, GLICLASS_V1_REFUSAL,
    };
    match fact_extraction_kit_providers::selector_package::selector_package_architecture(directory)
        .map_err(|_| RuntimeFailure::UnsupportedPackage)?
        .as_str()
    {
        "arctic-cls-multihead-v1" => Ok(SelectorKind::Arctic),
        fact_extraction_kit_providers::fact_finders::FACT_FINDERS_ARCHITECTURE => Ok(SelectorKind::Finders),
        GLICLASS_V1_ARCHITECTURE => Err(refused("selector package", GLICLASS_V1_REFUSAL)),
        FINDERS_V1_ARCHITECTURE => Err(refused("selector package", FINDERS_V1_REFUSAL)),
        _ => Err(RuntimeFailure::UnsupportedPackage),
    }
}
