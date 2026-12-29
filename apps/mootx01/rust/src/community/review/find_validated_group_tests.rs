// codechi:test rit
use super::find_validated_group;
use crate::community::review::persisted_session::PersistedSession;
use crate::test_support::community::review::drawer;
use crate::review::DrawerInput;
use locus_kit::adjectives::AdjectiveSensitivity::Normal;

#[test]
fn validates_group_and_choice_against_the_stored_fractional_session() {
    let old = "00000000-0000-4000-8000-000000000001";
    let new = "00000000-0000-4000-8000-000000000002";
    let group = "ef0641c8-b79b-53d2-89b9-04747ac1339d";
    let choice = "cc337199-1285-5b13-b775-2f92896c189d";
    let drawers = vec![drawer(old, 0, "same", "old", Normal, false), drawer(new, 1000, "same", "new", Normal, false)];
    let inputs = vec![
        DrawerInput { id:old.into(), subject:Some("same".into()), content:"old".into(), filed_at:"1970-01-01T00:00:00.000Z".into(), tombstoned_at:None, added_by:Some("person".into()) },
        DrawerInput { id:new.into(), subject:Some("same".into()), content:"new".into(), filed_at:"1970-01-01T00:00:01.000Z".into(), tombstoned_at:None, added_by:Some("person".into()) },
    ];
    let mut session = PersistedSession { applied_action_ids:vec![], completed_at:None, completion_state:"inProgress".into(), completion_summary:None, generated_at:"2026-08-23T09:00:00.000Z".into(), kind:"morning".into(), resolved_group_ids:vec![], reversed_action_ids:vec![], source_estate_state:"unused".into() };
    assert_eq!(find_validated_group(group, choice, &drawers, &inputs, &session).unwrap().older_row_ids, vec![old]);
    assert!(find_validated_group("wrong", choice, &drawers, &inputs, &session).is_none());
    assert!(find_validated_group(group, "wrong", &drawers, &inputs, &session).is_none());
    session.generated_at = "2026-08-23T09:00:00Z".into();
    assert!(find_validated_group(group, choice, &drawers, &inputs, &session).is_none());
}
