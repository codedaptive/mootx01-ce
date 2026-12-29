// codechi:test zut
use super::*;

// ------------------------------------------------------------------
// Retired names are filtered (mirrors Swift retiredToolNames)
// ------------------------------------------------------------------

#[test]
fn authorized_names_owned_filters_retired_and_keeps_ordinary() {
    // authorized_names_owned is the filter called by grant, grant_tiered,
    // and migrate_tiers. Both halves are asserted so the test cannot pass
    // by returning an empty list.
    let retired = "moot_file_packet".to_string();
    let ordinary = "moot_memory_get".to_string();
    let result = authorized_names_owned(vec![retired.clone(), ordinary.clone()]);
    assert!(
        !result.contains(&retired),
        "retired name {retired} must be filtered by authorized_names_owned"
    );
    assert!(
        result.contains(&ordinary),
        "ordinary name {ordinary} must be kept by authorized_names_owned"
    );
}
