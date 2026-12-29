// codechi:test zut
#[test]
fn transfer_tools_gated() {
    let names: Vec<_> = crate::test_support::community::dispatch().tool_specs().into_iter().map(|spec| spec.name).collect();
    assert!(names.iter().all(|name| !name.starts_with("moot_community_transfer_")));
}
