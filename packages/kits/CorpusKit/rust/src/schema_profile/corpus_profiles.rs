// corpus_profiles.rs: `corpus_profiles`, each operating profile with its components.

use super::{
    attached_component_declarations, attached_declaration, standalone_component_declarations,
    standalone_declaration,
};
use persistence_kit::SchemaDeclaration;

/// Each operating profile's declaration with its component declarations, attached first.
pub fn corpus_profiles() -> [(SchemaDeclaration, Vec<SchemaDeclaration>); 2] {
    [
        (attached_declaration(), attached_component_declarations()),
        (standalone_declaration(), standalone_component_declarations()),
    ]
}
