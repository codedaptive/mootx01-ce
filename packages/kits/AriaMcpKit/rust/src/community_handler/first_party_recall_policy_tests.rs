// codechi:test rit
use super::{FirstPartyRecallExportability, FirstPartyRecallPolicy};
use locus_kit::adjectives::AdjectiveSensitivity;

#[test]
fn recall_policy_merge_caps_restricted_session_and_lets_owner_take_grant() {
    use AdjectiveSensitivity::{Elevated, Normal, Restricted, Secret};
    use FirstPartyRecallExportability::{Any, ExportableOnly};
    let owner = FirstPartyRecallPolicy::NO_GRANT;
    let restricted = FirstPartyRecallPolicy::new(Elevated, ExportableOnly);
    for (granted, capped) in [(Normal, Normal), (Elevated, Elevated), (Restricted, Elevated), (Secret, Elevated)] {
        let authority = FirstPartyRecallPolicy::new(granted, Any);
        assert_eq!(owner.restricted_by(&authority), FirstPartyRecallPolicy::new(granted, Any));
        assert_eq!(restricted.restricted_by(&authority), FirstPartyRecallPolicy::new(capped, ExportableOnly));
    }
    assert_eq!(owner.restricted_by(&FirstPartyRecallPolicy::new(Restricted, ExportableOnly)), FirstPartyRecallPolicy::new(Restricted, ExportableOnly));
    assert_eq!(owner.restricted_by(&FirstPartyRecallPolicy::new(Elevated, ExportableOnly)), FirstPartyRecallPolicy::new(Elevated, ExportableOnly));
}
