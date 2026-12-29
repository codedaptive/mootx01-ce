// codechi:test zut
use super::*;

/// `platform_arch` names the compile target in the spelling SCHEMA.md's
/// `platform.arch` requires.
#[test]
fn platform_arch_names_the_compile_target_in_schema_spelling() {
    #[cfg(target_arch = "aarch64")]
    assert_eq!(platform_arch(), "aarch64");
    #[cfg(target_arch = "x86_64")]
    assert_eq!(platform_arch(), "x86_64");
}
