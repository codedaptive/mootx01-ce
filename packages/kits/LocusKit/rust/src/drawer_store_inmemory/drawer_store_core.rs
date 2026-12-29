//! `DrawerStoreCore`: the storage-agnostic verb-logic core.
use super::*;

// ---------------------------------------------------------------------------
// The core struct
// ---------------------------------------------------------------------------

/// Storage-agnostic verb-logic core over `Arc<dyn Storage>`.
///
/// Implements the full LocusKit `DrawerStore` trait: drawer CRUD, bitmap
/// mutation paths, tunnel / kg-fact / diary CRUD, recall-trace, audit
/// reads, and summary projections. All verb logic lives once here; backend
/// identity lives at the construction boundary — callers use the typed
/// newtypes (`InMemoryDrawerStore`, `SqliteDrawerStore`) rather than
/// constructing this core directly.
///
/// This struct fronts both `InMemoryStorage` (ephemeral estates, test
/// fixtures) and `SqliteStorage` (durable WAL-mode estates), via the
/// respective newtype constructors. The trait surface is the contract;
/// the backend is invisible to verb logic.
///
/// `pub(crate)` constructor: external crates must go through a newtype
/// so that the backend is always named at the construction site.
pub struct DrawerStoreCore {
    pub(super) storage: Arc<dyn Storage>,
    pub(super) source_mutation_observer: Mutex<Option<Arc<dyn crate::source_mutation::SourceMutationObserver>>>,
    pub(super) fact_derivation_acceptance_source: Mutex<Option<Arc<dyn crate::fact_derivation_acceptance_source::FactDerivationAcceptanceSource>>>,
    /// The HLC clock this store stamps audit events with: the estate clock
    /// ([`crate::estate_clock`]), the one generator per estate that the
    /// inbound seam and the upgrade backfills stamp the same audit log (and
    /// the seam its `erasure_ledger`) from. `new(.., None)` uses the estate's
    /// clock (node id from the estate uuid text) and seeds it with `now`;
    /// `Some(gen)` (GLK's one estate-wide maker, or a test) is installed into
    /// it: the clock takes the injected node and advances to at least its
    /// state, never backward, and every holder of the clock stamps from the
    /// result. An
    /// estate with no stored uuid has an unshared clock of its own. Every
    /// audit stamp the store draws itself comes from it (reanchor's node rows
    /// are stamped by their own `NodeStore` clock); an event a caller appends
    /// carries the caller's stamp (callers draw it with `draw_audit_stamp`).
    /// A write draws its stamps before it appends, so a refused write draws
    /// one that is never appended; a re-grade or an expunge sibling walk
    /// draws one per event it reaches; `draw_audit_stamp` draws one per call.
    pub(super) hlc: crate::estate_clock::EstateClock,
    /// Frozen write-gate vocabulary, validated once at open
    /// (freeze-at-instantiation).
    pub(super) vocabulary: substrate_lib::audit_gate::Vocabulary,
    /// Tunnel slots are frozen separately: their operational layout is not a drawer's.
    pub(super) tunnel_vocabulary: substrate_lib::audit_gate::Vocabulary,
    /// This estate's uuid, resolved from the manifest once at open and held
    /// for stamping audit events.
    pub(super) estate_uuid: Uuid,
}
