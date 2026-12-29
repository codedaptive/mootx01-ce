// split_components.rs: the frozen copies of every component's version, tables and indices at the profile split.
//! The components as they are at the split, where each one starts to record its own ledger row.
//! The legacy profile ladders and the component bootstrap read these copies, never the live
//! declarations: a component's version bump must not move the legacy ladder or the version the
//! bootstrap records. The component's own ladder runs every hop after the split. The copies
//! carry no migrations, because nothing climbs to them.

mod basis;
mod counts;
mod documents;
#[cfg(feature = "standalone-passages")]
mod index_configuration;
mod index_state;
mod inverted_index;
#[cfg(feature = "standalone-passages")]
mod passages;
mod provider_configuration;
mod provider_coverage;
mod sync_engine_state;

pub use basis::split_basis_meta_table;
pub use index_state::split_shared_rows_retained_index;
#[cfg(feature = "standalone-passages")]
pub use passages::split_passages_component;

use persistence_kit::SchemaDeclaration;

/// The attached profile's components at the split, in open order.
pub fn split_attached_components() -> Vec<SchemaDeclaration> {
    vec![
        index_state::index_state(),
        provider_coverage::provider_coverage(),
        provider_configuration::provider_configuration(),
        inverted_index::inverted_index(),
        basis::basis(),
        counts::counts(),
    ]
}

/// The standalone profile's components at the split, in open order. A `standalone-passages`
/// build ends the list with the index configuration; the passage ranges are the optional kit
/// `split_passages_component`, outside this list.
pub fn split_standalone_components() -> Vec<SchemaDeclaration> {
    let mut components = vec![sync_engine_state::sync_engine_state(), documents::documents()];
    components.extend(split_attached_components());
    #[cfg(feature = "standalone-passages")]
    components.push(index_configuration::index_configuration());
    components
}

/// The frozen copy with `kit_id`, or `None` for a component the split does not have.
pub fn split_component(kit_id: &str) -> Option<SchemaDeclaration> {
    #[cfg(feature = "standalone-passages")]
    let optional = [split_passages_component()];
    #[cfg(not(feature = "standalone-passages"))]
    let optional: [SchemaDeclaration; 0] = [];
    // The standalone list holds every attached component.
    split_standalone_components()
        .into_iter()
        .chain(optional)
        .find(|component| component.kit_id == kit_id)
}
