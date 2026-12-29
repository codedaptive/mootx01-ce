// standalone_declaration.rs: `standalone_declaration`, the standalone profile declaration.

use super::{profile_version, standalone_component_declarations};
use persistence_kit::SchemaDeclaration;

/// The standalone profile declaration. It records the profile version, the sum of its component
/// versions, and declares no tables: `standalone_component_declarations` owns those. Passage
/// ranges are a kit of their own (`CorpusPassagesStore`) and do not count towards the version.
pub fn standalone_declaration() -> SchemaDeclaration {
    let version = profile_version(&standalone_component_declarations());
    SchemaDeclaration::new("CorpusKitStandalone", version, vec![])
}
