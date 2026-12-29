// profile_version.rs: `profile_version`, a profile's version as the sum of its components' versions.

use persistence_kit::SchemaDeclaration;

pub(super) fn profile_version(components: &[SchemaDeclaration]) -> i32 {
    components.iter().map(|c| c.version).sum()
}
