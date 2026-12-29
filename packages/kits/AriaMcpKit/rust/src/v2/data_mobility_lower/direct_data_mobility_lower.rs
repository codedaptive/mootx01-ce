//! `DirectDataMobilityLower`: the direct selected-estate lower adapter.

use locus_kit::adjectives::AdjectiveSensitivity;
use uuid::Uuid;

use crate::estate_registry::EstateRegistry;

/// Direct selected-estate adapter for the lower operations that already expose
/// typed Rust receipts. The selected surface retains admission and revalidation;
/// this type only uses the estate admitted for the current request.
pub struct DirectDataMobilityLower<'a> {
    pub(super) registry: &'a EstateRegistry,
    pub(super) maximum_sensitivity: AdjectiveSensitivity,
    /// The live grant's id; only with one does a reclassify read audit the
    /// restricted and secret drawers it takes.
    pub(super) grant: Option<Uuid>,
}
