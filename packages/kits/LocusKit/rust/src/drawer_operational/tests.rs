use crate::drawer::Drawer;

mod adjective_bit_accessor_tests;
mod capture_channel_tests;
mod cluster_predicate_tests;
mod content_kind_tests;
mod exportability_accessor_tests;
mod feature_flag_tests;
mod feature_region_accessor_tests;
mod has_feature_flag_tests;
mod operational_bit_accessor_tests;
mod state_accessor_tests;
mod trust_accessor_tests;
mod vague_tier_tests;

pub(super) fn sample() -> Drawer {
    Drawer::new("d1", "hello", "test-parent", "alice", 1_700_000_000, "test-v1")
}
