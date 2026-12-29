// codechi:test zut
use super::cache_state_name::cache_state_name;

#[test]
fn cache_state_name_maps_only_known_states() {
    let names = vec!["cache_k".to_string(), "cache_v".to_string()];
    for (output, expected) in [
        ("present_cache_k", "cache_k"),
        ("present_cache_v", "cache_v"),
        ("present_other", "present_other"),
        ("logits", "logits"),
        ("cache_k", "cache_k"),
        ("present_", "present_"),
    ] {
        assert_eq!(cache_state_name(output, &names), expected, "{output}");
    }
}
