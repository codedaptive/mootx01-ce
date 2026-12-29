// codechi:test zut
use super::*;

/// The default seed is the documented CLI default, 0xCAFEBABE_DEADBEEF.
#[test]
fn default_seed_is_the_documented_cli_default() {
    assert_eq!(DEFAULT_SEED, 0xCAFEBABE_DEADBEEF);
}
