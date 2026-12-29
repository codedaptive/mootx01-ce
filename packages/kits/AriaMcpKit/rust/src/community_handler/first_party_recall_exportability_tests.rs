// codechi:test rit
use locus_kit::adjectives::AdjectiveSensitivity;
use super::{FirstPartyRecallExportability, FirstPartyRecallPolicy};

#[test]
fn exportable_only_authority_restricts_unfiltered_recall() {
    let owner = FirstPartyRecallPolicy::NO_GRANT;
    let authority = FirstPartyRecallPolicy::new(AdjectiveSensitivity::Elevated, FirstPartyRecallExportability::ExportableOnly);
    let narrowed = owner.restricted_by(&authority);
    assert_eq!(narrowed.exportability, FirstPartyRecallExportability::ExportableOnly);
    assert_eq!(narrowed.maximum_sensitivity, AdjectiveSensitivity::Elevated);
}
