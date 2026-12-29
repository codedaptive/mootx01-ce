// attached_declaration.rs: `attached_declaration`, the attached profile declaration.

use super::{attached_component_declarations, profile_version};
use persistence_kit::SchemaDeclaration;

/// The attached profile declaration. It records the profile version, the sum of its component
/// versions, and declares no tables: `attached_component_declarations` owns those.
pub fn attached_declaration() -> SchemaDeclaration {
    let version = profile_version(&attached_component_declarations());
    SchemaDeclaration::new("CorpusKitAttached", version, vec![])
}
