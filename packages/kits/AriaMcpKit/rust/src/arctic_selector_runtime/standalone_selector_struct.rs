//! `StandaloneSelector`: what `standalone_selector` builds.
use super::ManagedSelector;
use fact_extraction_kit::FactTemplateLibrary;

/// What `standalone_selector` builds: the managed selector, its template
/// library and the library digest the recipe names.
pub(super) struct StandaloneSelector {
    pub(super) selector: ManagedSelector,
    pub(super) library: FactTemplateLibrary,
    pub(super) digest: String,
}
