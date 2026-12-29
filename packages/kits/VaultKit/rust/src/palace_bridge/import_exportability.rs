use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity};

use crate::drawer_mapping::DrawerMapping;

/// Exportability adjective for imported palace content. Palace/markdown sources
/// are already-public material, so the policy default is `Public` (a `Private`
/// default would wrongly wall off content that was never protected). A
/// frontmatter `exportability:` label overrides. Clamped to `Private` when
/// sensitivity is `Secret`: the capture gate rejects a secret+public row
/// (substrate invariant I-22, SUBSTRATE_MATHEMATICS §13).
pub(super) fn import_exportability(
    label: Option<&str>,
    sensitivity: AdjectiveSensitivity,
) -> AdjectiveExportability {
    if sensitivity == AdjectiveSensitivity::Secret {
        return AdjectiveExportability::Private;
    }
    label
        .and_then(DrawerMapping::exportability_from_label)
        .unwrap_or(AdjectiveExportability::Public)
}
