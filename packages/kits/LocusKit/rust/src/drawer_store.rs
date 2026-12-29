//! Drawer-store contract. The trait every LocusKit storage backend
//! conforms to.
//!
//! ## Why this is a trait, not a struct
//!
//! The contract and the concrete implementation are kept apart. The trait is
//! the surface consumers (`Estate`, the bitmap evaluator) program against, and
//! one concrete newtype per backend lives next to it. Three newtypes ship over
//! [`DrawerStoreCore`](crate::drawer_store_inmemory::DrawerStoreCore)
//! (the storage-agnostic verb-logic core):
//! - [`crate::drawer_store_inmemory`] — `InMemoryDrawerStore` over
//!   `InMemoryStorage` (test fixture, no persistence across process runs)
//! - [`crate::drawer_store_sqlite`] — `SqliteDrawerStore` over
//!   `SqliteStorage` (WAL-mode SQLite, durable across restarts)
//! - [`crate::drawer_store_postgres`] — `PostgresDrawerStore` over the
//!   PostgreSQL backend
//!
//! ## Trait surface
//!
//! Most read-path defaults return `LocusKitError::DatabaseUnavailable` so
//! any backend that forgets to implement a method fails loud rather than
//! silently returning zero rows or `None`: an abstract trait default that
//! returns empty-success hides a missing implementation.
//!
//! Write-path defaults fail loud for the same reason. Metadata-aware capture
//! defaults support unnamed requests through the ordinary writers and explicitly
//! refuse named predecessors with `InvalidContent` before any write.
//!
//! **Required methods — no default at all (compile-time enforcement):**
//! `all_drawers` and `room_level_fingerprints` carry NO default. A backend that
//! forgets a corpus-scan / container-fingerprint read must fail to COMPILE
//! rather than fail loud at runtime. The three production stores implement both.
//!
//! **Exceptions — three no-op/delegation defaults that are deliberately
//! non-fail-loud:**
//! - `all_drawers_bounded` — derives from `all_drawers()`; not silently empty.
//! - `all_drawers_bounded_projected` — derives from `all_drawers_bounded()`;
//!   not silently empty.
//! - `taxonomy` — delegates to `list_wings()`; inherits fail-loud via delegation.
//!
//! **Exceptions — storage-layer optional capabilities (no data to return is
//! semantically correct for non-implementing stores):**
//! - `or_in_container_fingerprint` — write/maintenance hook; no-op is correct
//!   for backends without a container aggregate table (spec § 11.5).
//! - `rebuild_container_fingerprints` — same; no-op for backends without
//!   container aggregate.
//! - `get_container_fingerprint` — returns `Ok(None)` because an absent
//!   aggregate MUST NOT prune, which is the sound safe-side behaviour for
//!   backends that do not maintain the aggregate (spec § 11.5).
//!
//! **Test fakes** (`estate/tests/support.rs::FakeStore`) override the methods they
//! exercise (`read_manifest`, `set_meta`, `drawer_ids`) PLUS the two
//! now-required reads (`all_drawers`, `room_level_fingerprints`) with trivial
//! empty-returns, because those two carry no default. For other methods not
//! called by their tests, they must explicitly override with the appropriate
//! empty-return if the test requires it. Relying on the trait default is not
//! allowed for them.
//!
//! ## Sync story
//!
//! Methods are synchronous and return `Result<T, LocusKitError>` directly,
//! because the persistence-kit storage trait is synchronous
//! (`persistence-kit/src/storage.rs`). When persistence-kit grows an async
//! surface, this trait moves with it.

// The DrawerStore trait is one item of ~2736 lines and stays whole in this file under the small-files conversion's no-logic-change rule; tests/integration/store_impls_define_trait_defaults.rs reads this file's trait text by path.

use crate::diary_entry::DiaryEntry;
use crate::drawer::Drawer;
// Substrate primitives (SimHash, OR-reduce, Fingerprint256, HLC) live in substrate-types,
// substrate-kernel and substrate-ml. Do not reimplement them in this file.
use crate::adjectives::State;
use crate::association::Association;
use crate::container_fingerprint_store::RoomLevelEntry;
use crate::error::LocusKitError;
use crate::estate_types::RowID;
use crate::kg_fact::KGFact;
use crate::fact_derivation_binding::{FactDerivationAcceptanceWriter, FactDerivationPublicationContext};
use crate::learned_reference::LearnedReference;
use crate::manifest::ManifestValues;
use crate::proposal::Proposal;
use crate::recall_trace_item::RecallTraceItem;
use crate::source_catalog_entry::SourceCatalogEntry;
use crate::summaries::{RoomSummary, WingSummary};
use crate::tunnel::Tunnel;
use persistence_kit::storage::Storage;
use std::collections::BTreeMap;
use std::sync::Arc;
use substrate_lib::row_state::RowVerb;
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;

mod atomic_conflict_proposal_request;
mod atomic_conflict_proposal_outcome;
mod filed_conflict_proposal_outcome;
mod atomic_conflict_proposal_batch_outcome;
mod conflict_proposal_digests;
mod subject_length_contract;
mod subject_refused_marker;
mod subject_length;
mod subject_pipeline_ai_v1;
mod encode_complete_verb;
mod encode_worker_actor;
mod subject_pipeline_minillm_v1;
mod subject_pipeline_import_v1;
mod ever_accepted_expunge_refusal;
mod fact_refresh_gate_refusal;
mod expunge_outcome;
mod lineage_occupancy;
mod capture_request;
mod capture_request_new;
mod arc_dyn_drawer_store;

pub use self::atomic_conflict_proposal_request::AtomicConflictProposalRequest;
pub use self::atomic_conflict_proposal_outcome::AtomicConflictProposalOutcome;
pub use self::filed_conflict_proposal_outcome::FiledConflictProposalOutcome;
pub use self::atomic_conflict_proposal_batch_outcome::AtomicConflictProposalBatchOutcome;
pub use self::conflict_proposal_digests::conflict_proposal_digests;
pub use self::subject_length_contract::SUBJECT_LENGTH_CONTRACT;
pub use self::subject_refused_marker::subject_refused_marker;
pub use self::subject_length::subject_length;
pub use self::subject_pipeline_ai_v1::SUBJECT_PIPELINE_AI_V1;
pub use self::encode_complete_verb::ENCODE_COMPLETE_VERB;
pub use self::encode_worker_actor::ENCODE_WORKER_ACTOR;
pub use self::subject_pipeline_minillm_v1::SUBJECT_PIPELINE_MINILLM_V1;
pub use self::subject_pipeline_import_v1::SUBJECT_PIPELINE_IMPORT_V1;
pub use self::ever_accepted_expunge_refusal::EVER_ACCEPTED_EXPUNGE_REFUSAL;
pub use self::fact_refresh_gate_refusal::FACT_REFRESH_GATE_REFUSAL;
pub use self::expunge_outcome::ExpungeOutcome;
pub use self::lineage_occupancy::LineageOccupancy;
pub use self::capture_request::CaptureRequest;

#[allow(clippy::too_many_arguments)]
/// Contract every LocusKit storage backend conforms to.
///
/// `Send + Sync` lets an `Arc<dyn DrawerStore>` cross thread
/// boundaries inside the `Estate` handle, which is the shape future
/// async wrappers and FFI consumers need.
///
/// Most methods below have a default impl so minimal fakes (the `FakeStore`
/// in `estate/tests/support.rs`, future net-new test stubs) compile without overriding
/// what they do not exercise. The exceptions are the manifest contract
/// (`read_manifest` / `set_meta`) and the two compile-enforced reads
/// (`all_drawers`, `room_level_fingerprints`) which have NO default — every
/// store, including minimal fakes, must implement them. Production backends —
/// `InMemoryDrawerStore` and `SqliteDrawerStore`, both wrapping `DrawerStoreCore`
/// — override every method.
pub trait DrawerStore: Send + Sync {
    fn set_source_mutation_observer(&self, _observer: Option<Arc<dyn crate::source_mutation::SourceMutationObserver>>) -> bool { false }
    fn has_source_mutation_observer(&self) -> bool { false }

    /// Installs or clears an acceptance source, returning whether one is installed.
    /// A store that does not override this installs nothing and reads the GLK tables.
    /// Each read operation snapshots its source once for its probe and filter.
    fn install_fact_derivation_acceptance_source(&self, _source: Option<Arc<dyn crate::fact_derivation_acceptance_source::FactDerivationAcceptanceSource>>) -> bool { false }

    /// Returns the source to snapshot once per read operation for its probe and
    /// filter. A store that does not override this installs nothing and reads
    /// the GLK tables directly.
    fn fact_derivation_acceptance_source(&self) -> Option<Arc<dyn crate::fact_derivation_acceptance_source::FactDerivationAcceptanceSource>> { None }
    // -----------------------------------------------------------------
    // Storage access
    // -----------------------------------------------------------------

    /// The underlying storage backing this store. Used by Estate to
    /// construct a NodeStore over the same storage. Returns `None` by
    /// default; concrete production stores override.
    fn storage(&self) -> Option<Arc<dyn Storage>> {
        None
    }

    /// Revalidate and file proposals in request order in one serializable transaction
    /// (LOCUSKIT_SPEC § 5). The first stale request rolls the batch back; storage,
    /// decode and observer faults remain errors. Empty renewal or replay identities and
    /// validated timestamps outside years 0001-9999 are `InvalidContent`. Non-empty
    /// batches validate `now` before the transaction; drawer timestamps are validated
    /// once both rows are found and decoded. Creations use actor `aria-v2-contradiction`
    /// and the batch's epoch-millisecond `now`, including observer finish; replays do
    /// not restamp. Implementing stores return an empty filed result without a
    /// transaction for empty input; this default refuses all input.
    fn atomic_file_conflict_proposals(
        &self,
        _requests: &[AtomicConflictProposalRequest],
        _now: i64,
    ) -> Result<AtomicConflictProposalBatchOutcome, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "atomic conflict proposal filing is unavailable for this drawer store".to_owned(),
        ))
    }

    /// Atomically revalidate and file one proposal as a one-element batch.
    fn atomic_file_conflict_proposal(
        &self,
        request: &AtomicConflictProposalRequest,
        now: i64,
    ) -> Result<AtomicConflictProposalOutcome, LocusKitError> {
        match self.atomic_file_conflict_proposals(std::slice::from_ref(request), now)? {
            AtomicConflictProposalBatchOutcome::Stale { .. } => Ok(AtomicConflictProposalOutcome::Stale),
            AtomicConflictProposalBatchOutcome::Filed(mut filed) => Ok(match filed.remove(0) {
                FiledConflictProposalOutcome::Created { tunnel_id, lifecycle } => {
                    AtomicConflictProposalOutcome::Created { tunnel_id, lifecycle }
                }
                FiledConflictProposalOutcome::Existing { tunnel_id, lifecycle } => {
                    AtomicConflictProposalOutcome::Existing { tunnel_id, lifecycle }
                }
                FiledConflictProposalOutcome::Settled => AtomicConflictProposalOutcome::Settled,
            }),
        }
    }

    // -----------------------------------------------------------------
    // Node-name resolution
    // -----------------------------------------------------------------

    /// Resolve `parent_node_id` values to `(wing_name, room_name)` pairs
    /// by querying the nodes table. Used by the bitmap evaluator and
    /// estate verbs to resolve display names; the Drawer struct carries no
    /// wing or room.
    ///
    /// The default returns an empty map; concrete stores that hold a
    /// node tree override this.
    fn resolve_node_names(
        &self,
        _parent_node_ids: &[String],
    ) -> Result<BTreeMap<String, (String, String)>, LocusKitError> {
        Ok(BTreeMap::new())
    }

    // -----------------------------------------------------------------
    // Manifest
    // -----------------------------------------------------------------

    /// Read the full manifest as a typed snapshot. Synthesised from
    /// the `manifest` key-value table. Returns
    /// `LocusKitError::Storage` or `SqliteError` for
    /// substrate-level faults.
    fn read_manifest(&self) -> Result<ManifestValues, LocusKitError>;

    /// Write a single manifest row. Implementations must be idempotent
    /// on equal `(key, value)` pairs and atomic per call.
    fn set_meta(&self, key: &str, value: &str) -> Result<(), LocusKitError>;

    /// Enumerate a namespaced metadata family through the owning substrate.
    fn metadata(&self, prefix: &str) -> Result<std::collections::BTreeMap<String, String>, LocusKitError> {
        let storage = self.storage().ok_or_else(|| LocusKitError::DatabaseUnavailable("metadata listing needs storage".into()))?;
        let rows = storage.row_store().query("manifest", None, &[], None, None)
            .map_err(LocusKitError::Storage)?;
        Ok(rows.into_iter().filter_map(|row| {
            match (row.get("key"), row.get("value")) {
                (Some(persistence_kit::TypedValue::Text(key)), Some(persistence_kit::TypedValue::Text(value)))
                    if key.starts_with(prefix) => Some((key.clone(), value.clone())),
                _ => None,
            }
        }).collect())
    }

    /// Read a single manifest value. Returns `None` on miss.
    ///
    /// ## Default impl — fail-loud, never silently missing
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently appearing to have no manifest keys.
    fn get_meta(&self, _key: &str) -> Result<Option<String>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "get_meta not implemented for this DrawerStore impl".to_string(),
        ))
    }

    // -----------------------------------------------------------------
    // Drawer CRUD
    // -----------------------------------------------------------------

    /// Insert a drawer, selecting one implicit live predecessor by lineage
    /// and state < 3 (active, pending or contested), ordered by filedAt DESC,
    /// id DESC and limited to one row on every backend; accepted is skipped.
    /// Capture genesis, directional supersedes tunnel, and predecessor
    /// flip/audit share ONE source transaction. Active and contested heads
    /// supersede; pending refuses through the state gate without a source
    /// write. With no live predecessor this is a plain gated capture.
    ///
    /// ## Add-coverage guarantee (spec § 11.5 Option B)
    ///
    /// The sanctioned add paths are this method, `add_drawer_with_metadata`
    /// (single), `insert_capture_batch` and `insert_capture_batch_with_metadata`
    /// (batch). Every storage-backed implementation of them MUST fold the
    /// container-fingerprint OR update inside itself before returning `Ok`,
    /// so successful completion guarantees the per-container OR aggregate
    /// includes the added drawers (spec § 11.5). The
    /// metadata-aware defaults delegate unnamed requests to `add_drawer` /
    /// `insert_capture_batch` and so inherit their coverage. Native stores
    /// fold coverage after the source transaction commits; a coverage error is
    /// then returned without rolling the source writes back. The clear-side
    /// (withdraw / bit-off) is intentionally a no-op — stale set bits are
    /// harmless over-approximations (see `ContainerFingerprintStore` header).
    fn add_drawer(&self, _drawer: &Drawer, _now: i64) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "add_drawer not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Write a capture batch in ONE source transaction, in input order,
    /// after the same non-empty field checks as `add_drawer`. For each
    /// drawer, inside the transaction: read its live predecessor (state < 3:
    /// active, pending or contested) through transaction-owned rows, including
    /// earlier writes of the same batch, ordered by filedAt DESC, id DESC and
    /// limited to one row; accepted is skipped. With none, capture through the
    /// gate; with one, capture the successor, file the
    /// supersedes tunnel and flip the predecessor through the state gate.
    /// Active and contested supersede; pending refuses with no source writes
    /// from the batch retained. Every capture's
    /// HLC tick is seeded from the drawer's `filed_at`; ticks are drawn in
    /// input order (capture, then flip, per drawer). One failing drawer rolls
    /// the whole batch back on every backend. After the commit the container
    /// fingerprint OR aggregate is updated for every drawer (spec § 11.5), so
    /// coverage is structurally guaranteed as for `add_drawer`. Default:
    /// fail-loud.
    fn insert_capture_batch(&self, _drawers: &[Drawer], _now: i64) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "insert_capture_batch not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Capture one prepared drawer, retaining predecessor and lineage intent.
    /// Native stores commit successor, one genesis audit, and exactly one
    /// supersedes tunnel and flip/audit per flipped row in one source transaction,
    /// then maintain coverage. Named active, contested and accepted predecessors
    /// supersede first, then every active or contested sibling by filedAt DESC,
    /// id DESC; accepted siblings stay. Pending siblings refuse before writes
    /// with `DisciplineViolation` (pending raw to superseded raw), naming the
    /// first pending id in that order and asking to confirm or reject it first.
    /// A refused named predecessor flip also returns `DisciplineViolation`;
    /// a missing predecessor returns `DrawerNotFound`, and a lineage mismatch
    /// returns `InvalidContent`. The returned drawer has the persisted lineage.
    ///
    /// The default explicitly refuses any named predecessor with
    /// `InvalidContent` before writing. Unnamed requests apply explicit lineage
    /// intent to a clone and delegate to `add_drawer`, preserving that method's
    /// contract for external stores that do not support named capture.
    fn add_drawer_with_metadata(
        &self,
        request: &CaptureRequest,
        now: i64,
    ) -> Result<Drawer, LocusKitError> {
        if request.prior_id.is_some() {
            return Err(LocusKitError::InvalidContent(
                "named predecessor capture is not supported by this DrawerStore impl".to_string(),
            ));
        }
        let mut drawer = request.drawer.clone();
        if let Some(lineage) = request.lineage_id {
            drawer.lineage_id = lineage;
        }
        self.add_drawer(&drawer, now)?;
        Ok(drawer)
    }

    /// Capture prepared requests in input order in one source transaction.
    /// Named resolution applies the same ordered sibling cascade and pending
    /// refusal as `add_drawer_with_metadata`, seeing earlier batch writes. A
    /// later refusal rolls back every source row, tunnel and audit of the batch.
    /// Returned drawers carry the lineages actually persisted. Coverage runs
    /// after commit.
    ///
    /// The default checks the entire batch for named metadata before any write
    /// and refuses it with `InvalidContent` if found. Otherwise it applies
    /// explicit lineage intent to cloned drawers and delegates once to
    /// `insert_capture_batch`; it never silently drops a named predecessor.
    fn insert_capture_batch_with_metadata(
        &self,
        requests: &[CaptureRequest],
        now: i64,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        if requests.iter().any(|request| request.prior_id.is_some()) {
            return Err(LocusKitError::InvalidContent(
                "named predecessor capture is not supported by this DrawerStore impl".to_string(),
            ));
        }
        let drawers: Vec<_> = requests.iter().map(|request| {
            let mut drawer = request.drawer.clone();
            if let Some(lineage) = request.lineage_id {
                drawer.lineage_id = lineage;
            }
            drawer
        }).collect();
        self.insert_capture_batch(&drawers, now)?;
        Ok(drawers)
    }

    /// Fetch a drawer by id. Returns `None` on miss.
    ///
    /// ## Default impl — fail-loud, never silently missing
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently appearing to have no drawers.
    fn get_drawer(&self, _id: &str) -> Result<Option<Drawer>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "get_drawer not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Batch by-id load through the shared spellings, in unspecified order,
    /// omitting ids with no row. Storage-backed stores return each physical
    /// stored id once, potentially including several copies of one UUID.
    /// Tombstoned rows are returned unfiltered, as `get_drawer` returns them.
    ///
    /// The default resolves each distinct caller text through `get_drawer`, so
    /// different caller spellings can return the same stored row. Every
    /// storage-backed store overrides it with one indexed `IN` query per
    /// chunk of expanded spellings: the derived-signal cohorts and corpus encode read
    /// thousands of drawers at once, and one query per id there would
    /// dominate the drain's cost.
    fn get_drawers(&self, ids: &[&str]) -> Result<Vec<Drawer>, LocusKitError> {
        let mut seen = std::collections::HashSet::with_capacity(ids.len());
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            if seen.insert(*id) {
                if let Some(drawer) = self.get_drawer(id)? {
                    out.push(drawer);
                }
            }
        }
        Ok(out)
    }

    /// Batch by-id load at a chosen hydration level: each matching physical
    /// stored id once, ordered by the first caller id whose spellings include
    /// it, then by that spelling's priority. Missing ids are omitted.
    /// At `Structured` and `BitmapOnly` the read projects the structured
    /// columns (every drawer column except `content`), so the body is never
    /// read from storage and returned drawers carry `content == ""`. `Full`
    /// reads every column with `get_drawer`'s decoder, but may return multiple
    /// physical UUID spellings where a single read chooses one copy. One indexed
    /// `IN` query per chunk of 900 expanded spellings, below SQLite's conservative
    /// 999 bound-parameter ceiling. Tombstoned rows are returned unfiltered,
    /// as `get_drawer` returns them; callers apply their own liveness guard.
    /// An empty `ids` reads nothing.
    ///
    /// ## Default impl — fail-loud, never silently empty
    fn get_drawers_at(
        &self,
        _ids: &[String],
        _hydration_level: crate::filter::HydrationLevel,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "get_drawers_at not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Which of `lineage_ids` the estate already carries, found by indexed
    /// lookup of just those lineages — never a scan of the estate.
    ///
    /// A lineage is occupied when ANY `drawers` row carries it: live,
    /// withdrawn, erased (`tombstonedAt` set) or an absorbed constituent, at
    /// every trust and sensitivity level, whatever its bitmaps say. Reusing
    /// any existing lineage would put two records under one identity, so no
    /// row state exempts it.
    ///
    /// Cost is O(rows carrying the asked lineages): `lineageID` is indexed,
    /// the ids go in `IN (...)` lists of at most `IN_LIST_CHUNK_SIZE` bound
    /// values per statement, and only the `lineageID` column leaves storage
    /// — no content, no bitmaps, no hydration, no row limit that could
    /// truncate the answer.
    ///
    /// ## Default impl — fail-loud, never silently unoccupied
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently reporting every lineage free, which would let a
    /// JSON import write a record under a lineage the estate already holds.
    fn occupied_lineage_ids(
        &self,
        _lineage_ids: &[uuid::Uuid],
    ) -> Result<LineageOccupancy, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "occupied_lineage_ids not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Every drawer row, fully hydrated, that carries one of `lineage_ids`:
    /// live, withdrawn, erased or absorbed rows alike, so a caller sees the
    /// state of each row and decides for itself. The resumable JSON import
    /// reads the rows of lineages `occupied_lineage_ids` reported, to tell a
    /// record already imported unchanged from one that diverged.
    ///
    /// Cost is O(rows carrying the asked lineages), by the same indexed
    /// `IN (...)` chunks as `occupied_lineage_ids`; unlike it, the rows are
    /// hydrated (content included), so callers ask for the lineages
    /// `occupied_lineage_ids` found, in bounded slices, never for the whole
    /// estate. Rows come back in unspecified order; a lineage can carry more
    /// than one row (a superseded chain). Rows that fail to decode are
    /// skipped.
    ///
    /// ## Default impl — fail-loud
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently reporting no rows, which would let a resumed
    /// import treat present records as absent and write them again.
    fn drawers_carrying_lineages(
        &self,
        _lineage_ids: &[uuid::Uuid],
    ) -> Result<Vec<Drawer>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "drawers_carrying_lineages not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Find a living successor sharing `lineage_id`, excluding `excluding_id`.
    ///
    /// A "living successor" is any row in the same content lineage that
    /// currently occupies a Cluster-A state — active, pending, contested,
    /// or accepted (the declared Cluster-A raws 0-3, cookbook §2.3). This is
    /// the lineage head: the row that superseded the
    /// excluded predecessor (or a later link in the chain).
    ///
    /// The revive guard (`Estate::mutate_at` with `Revive`) consults this to
    /// decide whether reviving a superseded row would create two active
    /// rows claiming the same lineage position — a domain contradiction
    /// (cookbook §6.2). The predicate is the Cluster-A set, wider than the
    /// `< 3` of implicit cascade selection
    /// (`DrawerStoreCore::find_active_predecessor_in`): a living successor
    /// includes the audit-grade `accepted` state, which implicit
    /// predecessor selection skips (among captures, only a named `prior_id`
    /// capture supersedes an accepted row).
    ///
    /// Selects one row by filedAt DESC, id DESC, the same total order as
    /// implicit capture, over this wider state set.
    /// `lineage_id` is the lineage UUID in string form (as stored in the
    /// `lineageID` column).
    ///
    /// ## Default impl — fail-loud, never silently missing
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently appearing to have no living successors in any
    /// lineage (which would incorrectly allow duplicate-active-row creation).
    fn living_successor_in_lineage(
        &self,
        _lineage_id: &str,
        _excluding_id: &str,
    ) -> Result<Option<String>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "living_successor_in_lineage not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All non-tombstoned drawers in a wing, in the room read's order:
    /// `event_time`, `content`, then `id` compared case-insensitively.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently appearing to have no drawers in any wing.
    fn drawers_in_wing(&self, _wing: &str) -> Result<Vec<Drawer>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "drawers_in_wing not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All non-tombstoned drawers in a wing/room pair, in the room read's
    /// order: `event_time`, `content`, then `id` compared case-insensitively.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently appearing to have no drawers in any room.
    fn drawers_in_wing_room(&self, _wing: &str, _room: &str) -> Result<Vec<Drawer>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "drawers_in_wing_room not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All non-tombstoned drawers for one source file, ordered by
    /// `chunk_index` ascending then `event_time` ascending.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently appearing to have no drawers for any source file.
    fn drawers_by_source(&self, _source_file: &str) -> Result<Vec<Drawer>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "drawers_by_source not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Full-corpus scan ordered by `(eventTime, content, id)` ascending,
    /// including tombstoned rows. The bitmap evaluator excludes tombstones at
    /// its own tier (§ 7.9.4); callers needing a pre-filtered set use
    /// `drawers_in_wing` / `drawers_in_wing_room` instead.
    ///
    /// ## Required, no default — compile-time enforcement
    ///
    /// An empty-`Ok` default would return zero rows on every recall scan, and
    /// a backend that forgot the method would fail silently. This is therefore
    /// a required trait method with no default: a backend that forgets a
    /// corpus-scan method fails to COMPILE rather than at runtime. All three
    /// production backends implement it.
    fn all_drawers(&self) -> Result<Vec<Drawer>, LocusKitError>;

    /// Bounded full-corpus scan ordered by `(eventTime, content, id)`
    /// ascending.
    ///
    /// Equivalent to `all_drawers()` with a row cap applied at the storage
    /// layer. `limit` of `None` is unbounded (same as `all_drawers`).
    ///
    /// This is the recall locus-lane scan path: the GLK `RecallDirector`
    /// drains at most `RECALL_CANDIDATE_CAP` (256) rows — capping the scan
    /// here yields the same drained set as the uncapped path while doing O(cap)
    /// I/O instead of O(estate).
    ///
    /// ## No-blob note
    ///
    /// This method always loads full rows (content included). The recall path
    /// calls [`all_drawers_bounded_projected_desc`](Self::all_drawers_bounded_projected_desc)
    /// for the no-blob (`.structured`) scan.
    ///
    /// ## Default impl — derive from `all_drawers`, never silently empty
    ///
    /// The default truncates [`all_drawers`](Self::all_drawers) to `limit`
    /// rather than returning an empty vector, so any backend that can scan its
    /// corpus answers a bounded scan correctly without an explicit override.
    /// Backends that want the storage-layer `LIMIT` optimisation override this
    /// directly (SQLite, InMemory, Postgres all do).
    fn all_drawers_bounded(&self, limit: Option<usize>) -> Result<Vec<Drawer>, LocusKitError> {
        let all = self.all_drawers()?;
        Ok(match limit {
            Some(n) => all.into_iter().take(n).collect(),
            None => all,
        })
    }

    /// Bounded page of active (non-tombstoned) drawers ordered by `id`
    /// ascending, optionally starting strictly after `after_id`. `id` is
    /// the declared TEXT primary key, present and indexed on every
    /// backend (SQLite, PostgreSQL, InMemory).
    ///
    /// Built for GeniusLocusKit's reindex-missing sweep: a caller
    /// walks the whole `drawers` table exactly once, in bounded pages,
    /// advancing `after_id` forward each call, instead of reloading the
    /// full table (via `all_drawers`) on every pass of a backfill loop —
    /// see `GeniusLocusKit::EstateCoordinator::sweep_reindex_missing`.
    ///
    /// Ordered by `id` (not `filed_at`) because callers of this method
    /// have no ordering requirement beyond "visit every row exactly
    /// once" — a simple `id > after_id` cursor is sufficient and does not
    /// need the `(eventTime, content, id)` compound key `all_drawers_bounded` uses
    /// for its recall-facing recency ordering.
    ///
    /// ## Default impl — derive from `all_drawers`, never silently empty
    ///
    /// The default loads the full corpus via [`all_drawers`](Self::all_drawers),
    /// filters out tombstoned rows and anything at or before `after_id`,
    /// sorts by `id`, and truncates to `limit` — correct for any backend
    /// but O(estate) per call. SQLite, Postgres, and InMemory override
    /// with a storage-tier `id > ? AND tombstonedAt IS NULL ORDER BY id
    /// LIMIT ?` query for O(limit) I/O.
    fn active_drawers_after(
        &self,
        after_id: Option<&str>,
        limit: usize,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        let mut all: Vec<Drawer> = self
            .all_drawers()?
            .into_iter()
            .filter(|d| d.tombstoned_at.is_none())
            .filter(|d| match after_id {
                Some(cursor) => d.id.as_str() > cursor,
                None => true,
            })
            .collect();
        all.sort_by(|a, b| a.id.cmp(&b.id));
        all.truncate(limit);
        Ok(all)
    }

    /// Active non-dataset IDs in `(filed_at, content, id)` order, id compared
    /// with ASCII case folded and then by bytes, capped at storage when the
    /// backend overrides this method. The default preserves
    /// correctness for test stores; production stores forward to the projected
    /// storage query in `DrawerStoreCore`.
    fn active_corpus_content_ids_limited(
        &self,
        limit: usize,
    ) -> Result<Vec<RowID>, LocusKitError> {
        let mut rows: Vec<Drawer> = self
            .all_drawers()?
            .into_iter()
            .filter(|d| d.tombstoned_at.is_none())
            .filter(|d| !d.content.is_empty())
            .filter(|d| d.content_kind() != crate::drawer_operational::ContentKind::Dataset)
            .filter(|d| {
                d.embedding_model_id
                    != crate::dataset_handle::DATASET_HANDLE_EMBEDDING_MODEL_ID
            })
            .collect();
        // filed_at, then content by bytes, then id with ASCII case folded and
        // then by bytes: the shipping stores' order and the unbounded intake
        // list's order.
        rows.sort_by(|a, b| {
            a.filed_at.cmp(&b.filed_at)
                .then(a.content.cmp(&b.content))
                .then_with(|| crate::drawer_store_inmemory::room_read_id_cmp(&a.id, &b.id))
        });
        Ok(rows.into_iter().take(limit).map(|d| d.id).collect())
    }

    /// Bounded full-corpus scan ordered by `(eventTime, content, id)`
    /// ascending, projected to the structured (no-blob) column set — the
    /// `content` column is omitted so decoded drawers carry `content == ""`.
    ///
    /// This is the `.structured` recall projection: when the filter chain has
    /// no content-tier predicate, the recall path scans no-blob, so a
    /// `.structured` caller receives `content == ""`. The evaluator may read
    /// tied bodies separately as ordering keys without changing those rows. The
    /// `.full` recall path uses [`all_drawers_bounded_desc`](Self::all_drawers_bounded_desc)
    /// (content loaded), and a content-predicate chain also uses the blob path
    /// so the substring match can run.
    ///
    /// The default delegates to [`all_drawers_bounded`](Self::all_drawers_bounded)
    /// then clears the content field — correct for any backend; the SQLite,
    /// InMemory, and Postgres backends override with a true projected `SELECT`
    /// that never reads the blob column.
    fn all_drawers_bounded_projected(
        &self,
        limit: Option<usize>,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        let mut rows = self.all_drawers_bounded(limit)?;
        for d in &mut rows {
            d.content = String::new();
        }
        Ok(rows)
    }

    // -----------------------------------------------------------------
    // DESC-ordered bounded scan variants.
    //
    // The recall non-pruning path uses a bounded scan with RECALL_CANDIDATE_CAP
    // (256) rows. When ordered ASC, an estate with >256 drawers permanently
    // excludes the newest content from recall — the 256 oldest drawers fill the
    // candidate window and everything after drawer #256 in event-time order is
    // unreachable. These DESC variants ensure the cap retains the NEWEST
    // candidates.
    //
    // Default impls derive from the ASC counterparts (correct for all backends).
    // SQLite, Postgres, and InMemory override with an efficient storage query,
    // ORDER BY eventTime DESC, content DESC, id DESC, so the DESC scan does
    // O(cap) I/O, not O(estate)+reverse.
    // The Arc blanket forwards both methods so Arc<dyn DrawerStore> estates
    // (GLK's composited estate) work correctly.
    // -----------------------------------------------------------------

    /// Bounded full-corpus scan ordered by `(eventTime, content, id)`
    /// DESCENDING (newest first).
    ///
    /// Recall non-pruning path; ensures the bounded candidate window retains
    /// the most-recent drawers rather than the oldest 256.
    ///
    /// Default derives from [`all_drawers`](Self::all_drawers) by loading the
    /// full ASC result and reversing; backends override with a true DESC
    /// storage query for O(cap) I/O.
    fn all_drawers_bounded_desc(&self, limit: Option<usize>) -> Result<Vec<Drawer>, LocusKitError> {
        // Load the full (unbounded) set and reverse to get DESC order.
        // `all_drawers()` uses (eventTime ASC, content ASC, id ASC) compound
        // ordering (id is the declared TEXT primary key, portable to
        // PostgreSQL where rowid is undefined), so `.reverse()` yields
        // exactly (eventTime DESC, content DESC, id DESC) — the deterministic
        // total order that is the byte-for-byte reverse of the ASC result for
        // any fixed dataset. This is correct but O(estate) — the DrawerStoreCore
        // backend overrides with an efficient SQL ORDER BY DESC, LIMIT query for
        // O(cap) I/O.
        let mut all = self.all_drawers()?;
        all.reverse();
        Ok(match limit {
            Some(n) => all.into_iter().take(n).collect(),
            None => all,
        })
    }

    /// Bounded no-blob full-corpus scan ordered by `(eventTime, content, id)`
    /// DESCENDING.
    ///
    /// Projected variant: same as [`all_drawers_bounded_desc`] but
    /// clears content. Default derives from `all_drawers_bounded_desc`;
    /// backends override for efficiency.
    fn all_drawers_bounded_projected_desc(
        &self,
        limit: Option<usize>,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        let mut rows = self.all_drawers_bounded_desc(limit)?;
        for d in &mut rows {
            d.content = String::new();
        }
        Ok(rows)
    }

    /// Batch-insert a slice of recall-trace rows in a single operation.
    ///
    /// All rows are written inside a single transaction, which is O(1)
    /// overhead amortised over the candidate count, rather than one INSERT
    /// per filtered drawer (O(N) inserts).
    ///
    /// Silently succeeds on an empty slice. On storage error, returns the
    /// first `LocusKitError` encountered; partial inserts are rolled back.
    /// `now` is the caller's instant for the source transaction's derived rows.
    fn insert_recall_traces(&self, _items: &[RecallTraceItem], _now: i64) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "insert_recall_traces not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All drawer row identifiers, in no guaranteed order (the shipping
    /// stores query without an ORDER BY).
    ///
    /// Used by tests and future verbs that need a complete ID set. The
    /// concrete stores override this to return every drawer's id.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently appearing to have no drawer IDs. The `FakeStore`
    /// in `estate/tests/support.rs` explicitly overrides this to return `Ok(Vec::new())`
    /// because its tests operate on an empty store — the override makes the
    /// intent visible rather than relying on a silent default.
    fn drawer_ids(&self) -> Result<Vec<RowID>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "drawer_ids not implemented for this DrawerStore impl".to_string(),
        ))
    }

    // -----------------------------------------------------------------
    // Bitmap mutation paths
    // -----------------------------------------------------------------

    /// Mutate a drawer's provenance bitmap and append one sealed
    /// `AuditEvent` to the audit log in the same logical operation.
    /// The prior value is read first so the event's before/after
    /// snapshot reflects the actual transition.
    fn mutate_provenance(
        &self,
        _drawer_id: &str,
        _new_provenance: i64,
        _changed_by: &str,
        _reason: Option<&str>,
        _now: i64,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "mutate_provenance not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Mutate a drawer's adjective bitmap and append one sealed
    /// `AuditEvent` to the audit log. Rejects the forbidden
    /// secret+exportable combination (I-22) in the gate's basis
    /// validation before the projection commits. A write that changes any
    /// access field (sensitivity, exportability or trust, bits 6-23) is a
    /// source re-grade: in the same transaction it re-derives those fields on the
    /// drawer's active, pending and contested facts, one audit event per fact written
    /// (`crate::fact_source_regrade`, LOCUSKIT_SPEC § FACT_SOURCE_REGRADE).
    fn mutate_adjective(
        &self,
        _drawer_id: &str,
        _new_adjective: i64,
        _changed_by: &str,
        _reason: Option<&str>,
        _now: i64,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "mutate_adjective not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Mutate a drawer's operational bitmap and append one sealed
    /// `AuditEvent` to the audit log. The vault-class bit 30 is grow-only: a
    /// held bit 30 is kept even when `new_operational` lacks it, and the write
    /// sets bit 30 when the stored row matches the vault-import rule (so moving
    /// the capture channel cannot take it out of the rule; LOCUSKIT_SPEC
    /// § operationalBitmap bit 30). The ever-accepted bit 31 is sticky the
    /// same way: a held bit 31 is written back even when `new_operational`
    /// lacks it (§ operationalBitmap bit 31).
    fn mutate_operational(
        &self,
        _drawer_id: &str,
        _new_operational: i64,
        _changed_by: &str,
        _reason: Option<&str>,
        _now: i64,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "mutate_operational not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Mutate a drawer's state (bits 0–5 of adjective_bitmap),
    /// validating the transition against the spec § 6.2 legal-graph
    /// before any write. A gate refusal returns
    /// `LocusKitError::InvalidContent("state mutation rejected by gate: …")`
    /// and leaves the row and audit table unchanged. Upper adjective axes
    /// are preserved.
    fn mutate_state(
        &self,
        _drawer_id: &str,
        _new_state: State,
        _via: RowVerb,
        _changed_by: &str,
        _reason: Option<&str>,
        _now: i64,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "mutate_state not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Return the ids of every drawer sharing the same lineage chain as
    /// the drawer identified by `drawer_id`.
    ///
    /// The lineage chain is all rows whose `lineageID` column matches the
    /// target drawer's `lineageID`. No state filter — active, superseded,
    /// and tombstoned rows are all included. The target drawer's own id
    /// is included in the result.
    ///
    /// Returns an empty vec when `drawer_id` does not exist.
    fn lineage_chain(&self, _drawer_id: &str) -> Result<Vec<String>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "lineage_chain not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Expunge a drawer and the lineage siblings that were never accepted and
    /// whose tombstone transition the gate admits: tombstone the state,
    /// synchronously zero the content blob, and stamp `tombstonedAt` — all in
    /// one transaction. Cookbook §10.5 storage-layer postconditions.
    /// Aggregates untouched per §9.5.1. The cross-kit RAG vector delete is
    /// GLK's orchestration responsibility.
    ///
    /// The caller's unlock is `sensitivity_ceiling` (LOCUSKIT_SPEC § B-8c).
    /// The target's stored tier is read inside the transaction,
    /// read up (`AdjectiveSensitivity::from_raw_upward`: an off-tier raw counts
    /// as the next tier above it, so 40 is secret). A target above the unlock
    /// is skipped: nothing is written, its lineage is not walked, and the
    /// outcome reports `skipped_above_unlock == 1` with no error. The check
    /// runs before S-3. When `exportable_only` is true (the caller's
    /// exportable-only posture, part of its unlock), the target's
    /// exportability is read from the same row after the tier check: a target
    /// that is not public is skipped the same way and reported as
    /// `skipped_not_exportable == 1`.
    ///
    /// LOCUSKIT_SPEC § S-3 protects the row: a target
    /// within the unlock that was ever accepted (accepted now, operational bit
    /// 31, or an accepted state in its audit trail) returns
    /// `LocusKitError::DisciplineViolation` with reason
    /// `EVER_ACCEPTED_EXPUNGE_REFUSAL` and nothing is written. Leaving accepted
    /// does not open the tombstone; no caller can waive it.
    ///
    /// The lineage chain is read inside the expunge's transaction, so a
    /// sibling filed before it commits is walked (LOCUSKIT_SPEC § 5 B-8b). An
    /// already tombstoned sibling is re-zeroed without the checks below. Any
    /// other sibling is filtered by four checks in order. First, the unlock:
    /// a sibling whose tier, read up, exceeds `sensitivity_ceiling` is skipped
    /// without reaching the audit gate and counted in
    /// `ExpungeOutcome::skipped_above_unlock`, never named; under
    /// `exportable_only`, a sibling within the tier that is not public is
    /// skipped the same way and counted in
    /// `ExpungeOutcome::skipped_not_exportable`, never named. Second, a sibling
    /// whose id is not a hyphenated UUID has no audit row key and is refused
    /// (LOCUSKIT_SPEC § 5 B-8b); the target is still tombstoned. Third, a sibling
    /// that was ever accepted is refused (S-3, as for the target). Fourth, the
    /// audit gate: a sibling it refuses (only a corrupt row, a forbidden
    /// combination) is refused the same way. A skipped or refused sibling is
    /// left byte-identical: no content write, no state write, no audit append,
    /// no erasure-ledger record. Refused ids are carried in the returned
    /// `ExpungeOutcome::refused_sibling_ids` so the caller can detect a
    /// partial expunge; the walk continues over the remaining members. The
    /// target and every scrubbed sibling are carried in
    /// `ExpungeOutcome::scrubbed_ids`.
    ///
    /// When `seal_audit` is `true` (the default for direct LocusKit callers),
    /// the gate-produced audit event is appended to the audit log inside this
    /// call, keeping the atomic single-call contract.
    ///
    /// When `seal_audit` is `false` (used by the GLK orchestration path), the
    /// audit event is produced and carried in the outcome but NOT appended.
    /// The caller is responsible for calling `seal_expunge_audit` after the
    /// cross-kit vector delete succeeds, or `seal_expunge_orphan_audit` if it
    /// fails — satisfying the §B-2a ordering invariant without producing a
    /// false-success audit. A skipped target produces no event.
    fn expunge_gated(
        &self,
        _drawer_id: &str,
        _changed_by: &str,
        _reason: Option<&str>,
        _now: i64,
        _seal_audit: bool,
        _sensitivity_ceiling: crate::adjectives::AdjectiveSensitivity,
        _exportable_only: bool,
    ) -> Result<ExpungeOutcome, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "expunge_gated not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Set or clear bit 26 (`IS_ANOMALOUS`) on one drawer's `operational_bitmap`.
    ///
    /// A DERIVED SIGNAL write: no audit event, no supersession cascade, no
    /// lifecycle or lineage field touched, and no content digest or revision
    /// bump. The anomaly flag is computed by GeniusLocusKit's room-cohesion
    /// sweep (`anomaly_flag_sweep`), not asserted by a user or belief-state
    /// change. Implemented as a read-modify-write: read the current bitmap,
    /// set or clear bit 26, write if changed. Returns 0 when the drawer is
    /// not found; 1 on success; 0 if the bit was already in the requested
    /// state (idempotent skip-write).
    ///
    /// - `drawer_id`: target drawer identifier.
    /// - `anomalous`: `true` sets bit 26; `false` clears it.
    /// - `now`: the caller's instant for the source transaction's derived rows.
    fn set_anomalous_flag(
        &self,
        _drawer_id: &str,
        _anomalous: bool,
        _now: i64,
    ) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "set_anomalous_flag not implemented for this DrawerStore impl".to_string(),
        ))
    }

    // ── Content-derived columns and the span index bit (Encoder Rerank Program) ──

    /// Write (or clear, with `None`) one drawer's SSC facts (Encoder Rerank
    /// Program §6): the grammar-v1 inner text without the `(*[` `]*)`
    /// delimiters, pairs comma-separated. A direct column write like the
    /// subject line: no audit event, no supersession cascade, no lifecycle
    /// or lineage field touched, no content digest bump. The enrichment
    /// stage calls this after the drawer write; every content write NULLs
    /// the column again. Returns the count of rows updated (0 = drawer not
    /// found; 1 = success). `now` is the caller's instant for the source
    /// transaction's derived rows.
    fn set_ssc_facts(&self, _drawer_id: &str, _facts: Option<&str>, _now: i64) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "set_ssc_facts not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Overwrite a dataset handle drawer's `content` in place, clearing its
    /// content-derived bits and columns in the same UPDATE, inside one
    /// serializable source transaction at the caller's instant `now`. No audit
    /// event, no supersession cascade. Rust twin of Swift's internal
    /// `DrawerStore.updateDatasetContent`. Returns the count of rows updated
    /// (0 = drawer not found).
    fn update_dataset_content(&self, _drawer_id: &str, _content: &str, _now: i64) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "update_dataset_content not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Set bit 27 (`SPAN_INDEXED`) on one drawer after its span rows were
    /// written under the active encoder model. A DERIVED SIGNAL write (the
    /// duty owns it): no audit event, no cascade, no digest bump.
    /// Read-modify-write like `set_anomalous_flag`. Returns 0 when the
    /// drawer is not found or the bit is already set; 1 on a write. `now` is
    /// the caller's instant for the source transaction's derived rows.
    fn set_span_indexed_at(&self, _drawer_id: &str, _now: i64) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "set_span_indexed_at not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// The span-encode duty's work items: active drawers with non-empty
    /// content whose bit 27 is clear, ordered by id, at most `limit`,
    /// resuming after `after_drawer_id` when paging. Bit 27 is cleared by
    /// every content write and by encoder activation, so this predicate is
    /// the whole re-encode policy.
    fn span_index_debt_batch(
        &self,
        _limit: usize,
        _after_drawer_id: Option<&str>,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "span_index_debt_batch not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Count of active, non-empty drawers whose bit 27 is clear — the
    /// span-encode drain's `pending`.
    fn count_span_index_debt(&self) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_span_index_debt not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Set or clear kg-fact bit 14 (`FACT_VECTORS_INDEXED_FLAG`) on one
    /// fact row: set after the fact's two span vectors were written under
    /// the active encoder model, cleared after they were deleted. A DERIVED
    /// SIGNAL write, the same class as drawer bit 27 (`set_span_indexed_at`):
    /// no audit event, no cascade. Returns 0 when the fact is not found or
    /// the bit already had the requested value; 1 on a write.
    fn set_fact_vectors_indexed(&self, _fact_id: &str, _indexed: bool) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "set_fact_vectors_indexed not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// The span-encode duty's fact work items: ACTIVE kg-facts (RowState
    /// Cluster A) whose bit 14 is clear, ordered by id ascending, at most
    /// `limit`, resuming after `after_fact_id` when paging.
    fn fact_vector_debt_batch(
        &self,
        _limit: usize,
        _after_fact_id: Option<&str>,
    ) -> Result<Vec<KGFact>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "fact_vector_debt_batch not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Count of active kg-facts whose bit 14 is clear: the `facts.vectors`
    /// drain lane's `pending`.
    fn count_fact_vector_debt(&self) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_fact_vector_debt not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Ids of RETIRED kg-facts (every state outside Cluster A) whose bit 14 is
    /// still set: facts whose span vectors must still be deleted. Ordered by
    /// id ascending, at most `limit`, resuming after `after_fact_id` when
    /// paging.
    fn retired_fact_vector_holders(
        &self,
        _limit: usize,
        _after_fact_id: Option<&str>,
    ) -> Result<Vec<String>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "retired_fact_vector_holders not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Count of retired kg-facts still holding span vectors (bit 14 set).
    fn count_retired_fact_vector_holders(&self) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_retired_fact_vector_holders not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Mark one drawer settled for the active distilled-fact recipe. `now` is
    /// the caller's instant for the source transaction's derived rows.
    fn set_facts_extracted_at(&self, _drawer_id: &str, _now: i64) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "set_facts_extracted_at not implemented for this DrawerStore impl".to_string()))
    }

    /// Compare-and-set settlement: writes bit 28 only if the drawer remains
    /// live and its content equals the inference snapshot. `now` is the
    /// caller's instant for the source transaction's derived rows.
    fn set_facts_extracted_if_content_matches(
        &self, _drawer_id: &str, _expected_content: &str, _now: i64
    ) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "set_facts_extracted_if_content_matches not implemented for this DrawerStore impl".to_string()))
    }

    /// Atomically publish a fully processed source generation and its completion
    /// bit. None refuses a changed source/recipe; zero is an idempotent replay.
    /// A fact whose id is already stored for the same claim refreshes an active
    /// machine row in place and leaves a withdrawn one alone (LOCUSKIT_SPEC
    /// § FACT_EXTRACTION, Identity refresh); the count is new rows only.
    fn publish_extracted_facts(&self, _source_id: &str, _expected_content: &str,
        _recipe_id: &str, _facts: &[KGFact], _now: i64) -> Result<Option<usize>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable("atomic fact publication unavailable".into()))
    }

    /// Protocol publication retains the existing source/recipe transaction seam.
    /// The callback must execute on that same transaction's row store.
    fn publish_extracted_facts_with_derivation(&self, source_id: &str, expected_content: &str,
        recipe_id: &str, facts: &[KGFact], now: i64,
        _context: &FactDerivationPublicationContext,
        _accept_derivation: &mut FactDerivationAcceptanceWriter<'_>
    ) -> Result<Option<usize>, LocusKitError> {
        // Delegates to publish_extracted_facts; this path writes no accepted pointer or binding.
        self.publish_extracted_facts(source_id, expected_content, recipe_id, facts, now)
    }

    /// `facts` with each one's id replaced by the id of the stored machine fact
    /// it matches, for a re-extraction of `source_id` (LOCUSKIT_SPEC
    /// § FACT_EXTRACTION, Identity refresh). Call it on the facts as they will
    /// be staged and before anything keyed by their ids is built or digested.
    fn inherit_stored_fact_identities(&self, _source_id: &str, _work_key_digest: &str, _facts: &[KGFact])
        -> Result<Vec<KGFact>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable("fact identity inheritance unavailable".into()))
    }

    /// Applies an accepted transferred fact result to the rows this device
    /// already holds (CONVERGENCEKIT_SPEC I-14): inside one serializable
    /// transaction `accept_derivation` re-checks and commits the result, and on
    /// `Publish` every artifact fact whose marker or binding names another result
    /// is refreshed in place and rebound; a withdrawn row is left as it is.
    /// `RetainExisting` writes nothing and returns 0; `Refuse` rolls back.
    /// None when the source row is gone.
    fn refresh_transferred_facts(&self, _source_id: &str, _facts: &[KGFact], _now: i64,
        _context: &FactDerivationPublicationContext,
        _accept_derivation: &mut FactDerivationAcceptanceWriter<'_>) -> Result<Option<usize>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable("transferred fact refresh unavailable".into()))
    }

    /// Non-empty fact-extraction sources (live; active cluster or superseded,
    /// `Drawer::is_fact_extraction_source`) whose bit 28 is clear.
    fn fact_extraction_debt_batch(
        &self, _limit: usize, _after_drawer_id: Option<&str>
    ) -> Result<Vec<Drawer>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "fact_extraction_debt_batch not implemented for this DrawerStore impl".to_string()))
    }

    fn count_fact_extraction_debt(&self) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_fact_extraction_debt not implemented for this DrawerStore impl".to_string()))
    }

    /// Settle one source as REJECTED by the active recipe: bits 28 and 29
    /// together, only while the drawer is a fact-extraction source, its content
    /// equals the inference snapshot, and `recipe_id` is active. `None` refuses
    /// a changed source/recipe; `Some(0)` is already settled. `now` is the
    /// caller's instant for the source transaction's derived rows.
    fn mark_fact_extraction_rejected(&self, _source_id: &str, _expected_content: &str,
        _recipe_id: &str, _now: i64) -> Result<Option<usize>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "mark_fact_extraction_rejected not implemented for this DrawerStore impl".to_string()))
    }

    /// Settle one source for the active recipe from a result this device
    /// accepted from a peer: sets bit 28 alone, only while the drawer is a
    /// live extraction source, its content still equals `expected_content`,
    /// and `recipe_id` is the active recipe, all in one serializable
    /// transaction (the guard `mark_fact_extraction_rejected` uses, so a recipe
    /// activation landing first leaves the source owed). Returns `None` when
    /// the source or recipe changed, `Some(0)` when already settled,
    /// `Some(1)` when written. `now` is the caller's instant for the source
    /// transaction's derived rows.
    fn mark_fact_extraction_settled(&self, _source_id: &str, _expected_content: &str,
        _recipe_id: &str, _now: i64) -> Result<Option<usize>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "mark_fact_extraction_settled not implemented for this DrawerStore impl".to_string()))
    }

    /// Fact-extraction sources the active recipe rejected (bit 29 set).
    fn count_fact_extraction_rejected(&self) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_fact_extraction_rejected not implemented for this DrawerStore impl".to_string()))
    }

    // (SUBJECT_LENGTH_CONTRACT is re-exported at module level above the trait.)

    /// Write the subject line of one drawer — all three subject columns
    /// in ONE atomic UPDATE (the three columns are NULL together or populated
    /// together) PLUS a sealed `"setSubject"` custody audit event, committed
    /// together in one transaction: the column write and the audit append
    /// succeed or fail together. `changed_by` is the audit actor; `reason` is
    /// the caller's note (None when none was supplied — the audit row is still
    /// sealed). Enforces the SUBJECT_LENGTH_CONTRACT at the storage boundary.
    /// `generated_at` is epoch millis (deterministic clock — passed in, never
    /// read here).
    ///
    /// Returns the count of rows updated (0 = drawer not found, in which
    /// case no audit event is sealed; 1 = success).
    fn set_subject_representation(
        &self,
        _drawer_id: &str,
        _subject: &str,
        _pipeline_version: &str,
        _generated_at: i64,
        _changed_by: &str,
        _reason: Option<&str>,
    ) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "set_subject_representation not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Append an encode-completion audit marker: one informational event per
    /// encode drain unit, anchored on the unit's first drawer, carrying
    /// `session=<id> rows=<n>` in the reason column. Absent row = silent no-op.
    fn append_encode_complete_marker(
        &self,
        _drawer_id: &str,
        _row_count: usize,
        _unit_session_id: &str,
        _completed_at: i64,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "append_encode_complete_marker not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Append a reindex-completion marker: estate-anchored, verb
    /// `reindexComplete`, the CYCLE tier-3 boundary.
    fn append_reindex_complete_marker(
        &self,
        _row_count: usize,
        _unit_session_id: &str,
        _completed_at: i64,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "append_reindex_complete_marker not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Append a dream-cycle bracket marker: estate-anchored informational
    /// event, verb `dreamStart`/`dreamEnd`, reason `session=<id>`.
    fn append_dream_cycle_marker(
        &self,
        _verb: &str,
        _unit_session_id: &str,
        _marked_at: i64,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "append_dream_cycle_marker not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Producer-contract regeneration count for live, non-empty-content drawers:
    /// subject absent, NULL pipeline provenance, or a version different from
    /// the requested producer. A NULL version differs from every producer.
    /// Distinct from the NULL-subject-only presence-debt count.
    fn count_missing_subject(&self, _pipeline_version: &str) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_missing_subject not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Presence debt, NULL-only: live rows with non-empty content and NO
    /// subject at all — the subject-backfill drain lane's `pending`. Distinct
    /// from `count_missing_subject`, which adds producer-version mismatches
    /// (regeneration debt).
    fn count_subject_debt(&self) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_subject_debt not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// The subject-backfill sweep enumerator: up to `limit`
    /// subject-debt rows (same predicate as `count_subject_debt`) in
    /// deterministic (eventTime ASC, id ASC) order, fully hydrated so the
    /// producer can read `content`. Settled work is skipped structurally: a
    /// row whose subject was written does not match the predicate.
    fn subject_debt_batch(&self, _limit: usize) -> Result<Vec<Drawer>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "subject_debt_batch not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Tier-aware debt count: NULL rows plus rows produced under any of `pipelines`
    /// (the tiers BELOW the requesting producer on the trust ladder).
    fn count_subject_debt_including(&self, _pipelines: &[String]) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_subject_debt_including not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Tier-aware sweep enumerator. A producer's own tier is never in its list, so
    /// settled-skip still holds.
    fn subject_debt_batch_including(
        &self,
        _limit: usize,
        _pipelines: &[String],
    ) -> Result<Vec<Drawer>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "subject_debt_batch_including not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Debt count for one producer: `count_subject_debt_including` minus the rows that
    /// producer refused (`subject_refused_marker`).
    fn count_subject_debt_for_producer(
        &self,
        _pipelines: &[String],
        _refused_by: Option<&str>,
    ) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_subject_debt_for_producer not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Sweep enumerator for one producer: the tier-aware batch minus the rows that
    /// producer refused.
    fn subject_debt_batch_for_producer(
        &self,
        _limit: usize,
        _pipelines: &[String],
        _refused_by: Option<&str>,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "subject_debt_batch_for_producer not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Rows `pipeline_version` refused (NULL subject, refusal marker).
    fn count_subject_refused(&self, _pipeline_version: &str) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_subject_refused not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Record a producer's refusal on one drawer: subject stays NULL,
    /// `subject_pipeline_version` = `subject_refused_marker(pipeline)`,
    /// `subject_at` = now, one sealed custody event (verb
    /// `subjectRefused`). Returns rows updated (0 = drawer not found).
    fn mark_subject_refused(
        &self,
        _drawer_id: &str,
        _pipeline_version: &str,
        _reason: &str,
        _generated_at: i64,
        _changed_by: &str,
    ) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "mark_subject_refused not implemented for this DrawerStore impl".to_string(),
        ))
    }

    // ── Vague tier methods (SPEC_CONSOLIDATION_VAGUE_RECALL §3.2, §4.4, §5.1) ──

    /// Atomically consolidate N constituents into a pre-built vague drawer.
    ///
    /// Executes steps 2–4 of spec §3.2 in one serializable source transaction:
    ///   2. Capture the vague drawer.
    ///   3. Create stamped `_consolidated_from` tunnels (vague → each constituent).
    ///   4. Set `represented_by_vague` (bit 21) on each constituent.
    ///
    /// The vault-class floor reads each constituent's bitmap and actor inside
    /// that transaction; any refusal rolls back every source write. Container
    /// coverage and capture telemetry follow the commit. A coverage failure is
    /// returned without rolling back the committed source writes.
    ///
    /// Pre-conditions (enforced by the implementation):
    ///   - `vague_drawer.is_vague()` is true (bit 20 set).
    ///   - `constituent_ids.len() >= 3` (D5 min cluster size).
    ///   - `vague_drawer.is_vault_class()` when any constituent is vault-sourced
    ///     (bit 30 or the vault-import rule, `Drawer::is_vault_sourced`);
    ///     the implementation refuses (`InvalidContent`) a vague drawer that
    ///     lacks it (LOCUSKIT_SPEC § operationalBitmap bit 30, derived drawers).
    ///   - `vague_drawer.lineage_id` holds no living drawer (declared states
    ///     0–3); refused (`InvalidContent`) inside the transaction before
    ///     constituent reads or any write. Historical-only lineages capture
    ///     with no predecessor; only fold-in supersedes (R-258).
    ///
    /// # Implementation coverage
    ///
    /// Implemented by: `DrawerStoreCore` (and all three newtypes — InMemory,
    /// SQLite, Postgres — which delegate to their inner core).
    /// `Arc<dyn DrawerStore>` also forwards. Test-only stubs (FakeStore) keep
    /// the `DatabaseUnavailable` default intentionally — the default remains so
    /// minimal stubs do not need to implement consolidation.
    fn consolidate_transactionally(
        &self,
        _vague_drawer: &crate::drawer::Drawer,
        _constituent_ids: &[&str],
        _added_by: &str,
        _now: i64,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "consolidate_transactionally not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Return a bounded slice of candidate drawers eligible for consolidation.
    ///
    /// Returns active, non-vague, non-absorbed drawers. The caller applies
    /// the recall-clock aging gate (D3) and Hamming-NN cluster detection (§3.1).
    fn drawers_eligible_for_consolidation(
        &self,
        _older_than: i64,
        _limit: usize,
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "drawers_eligible_for_consolidation not implemented for this DrawerStore impl"
                .to_string(),
        ))
    }

    /// Return the IDs of all constituent drawers for a vague item.
    ///
    /// Reads active `_consolidated_from` tunnels where
    /// `source_drawer_id == vague_drawer_id`. Used by the two-hop `vague_recall`
    /// verb (hop-2 constituent hydration) and by `expunge_gated` cascade.
    fn constituent_ids_for_vague_item(
        &self,
        _vague_drawer_id: &str,
    ) -> Result<Vec<String>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "constituent_ids_for_vague_item not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// §5.1 fold-in reconsolidation with the named `prior_vague_id`: capture v2
    /// in the prior's lineage, supersede that prior, write stamped
    /// `_consolidated_from` tunnels to the FULL enlarged constituent set and OR
    /// `represented_by_vague` (bit 21, idempotent) on every constituent, all in
    /// one serializable source transaction. The prior must be active, contested
    /// or accepted; pending and every other state refuse and roll back all writes.
    ///
    /// The vault-class floor reads the prior's and every constituent's bitmap
    /// and actor inside that transaction. It refuses (`InvalidContent`) a v2
    /// without bit 30 when any input is vault-sourced (bit 30 or the vault-import
    /// rule; LOCUSKIT_SPEC § operationalBitmap bit 30, derived drawers).
    ///
    /// R-222: the prior's audit verb is `supersede`, its reason is
    /// `fold-in reconsolidation, vague lineage <UUID>` (uppercase hyphenated),
    /// and its actor is `added_by`. Every audit tick, including v2's genesis,
    /// uses `now`; the genesis actor remains v2's `added_by`. Ordinary capture
    /// cascades retain their own audit metadata. Container coverage and capture
    /// telemetry follow commit; a coverage failure does not undo source writes.
    fn fold_in_transactionally(
        &self,
        _vague_v2: &crate::drawer::Drawer,
        _prior_vague_id: &str,
        _enlarged_constituent_ids: &[&str],
        _added_by: &str,
        _now: i64,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "fold_in_transactionally not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Append an expunge audit event produced earlier to the audit log.
    ///
    /// Called by the GLK orchestration path after step 2 (cross-kit vector
    /// delete) succeeds. Completes the deferred seal initiated by calling
    /// `expunge_gated` with `seal_audit: false`. This satisfies the §B-2a
    /// ordering invariant: the success audit seals only after the full expunge
    /// (storage + cross-kit delete) has completed.
    fn seal_expunge_audit(
        &self,
        _event: &substrate_lib::verbs::AuditEvent,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "seal_expunge_audit not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Append an `"expungeOrphan"` audit event to the audit log when the
    /// cross-kit vector delete (step 2) failed after the storage half
    /// (step 1) already committed.
    ///
    /// The orphan event records the substrate-level fact of the partial
    /// expunge honestly: the row is tombstoned and content is zeroed, but
    /// the vector embedding was NOT removed from GLK's cross-kit stores. The
    /// verb string `"expungeOrphan"` is preserved in the substrate audit trail
    /// (for forensic inspection) and maps to `UnifiedAuditVerb::Expunge` in
    /// the unified log (via `verb_from_str`), so downstream consumers see a
    /// completed expunge at the ARIA level.
    fn seal_expunge_orphan_audit(
        &self,
        _drawer_id: &str,
        _success_event: &substrate_lib::verbs::AuditEvent,
        _changed_by: &str,
        _now: i64,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "seal_expunge_orphan_audit not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Reanchor a drawer: update its placement columns (`room` and/or lattice
    /// anchor columns) and emit one sealed audit event for the move — all in
    /// one logical operation. Routes through `audit_gate::admit` with
    /// `verb = Mutate` (a self-loop on each Cluster-A state: active, pending,
    /// contested and accepted; other states are refused). There is no
    /// `RowVerb::Reanchor` case. The anchor delta is expressed via differing
    /// `prior_lattice_anchor` and `after_lattice_anchor`. The three bitmaps
    /// are read from the current row and passed unchanged.
    ///
    /// At least one of `to_room` / `to_lattice` must be `Some`.
    fn reanchor_gated(
        &self,
        _drawer_id: &str,
        _to_room: Option<&str>,
        _to_wing: Option<&str>,
        _to_lattice: Option<crate::estate_types::LatticeAnchor>,
        _changed_by: &str,
        _reason: Option<&str>,
        _now: i64,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "reanchor_gated not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// P10 explicit filing apply: validate the current row and selected result
    /// in the same transaction as the audited anchor update. Backends must fail
    /// closed if this guarded operation is unavailable.
    fn reanchor_lattice_if(
        &self, _drawer_id: &str, _to_lattice: crate::estate_types::LatticeAnchor,
        _changed_by: &str, _reason: &str, _now: i64,
        _validation: &dyn Fn(&persistence_kit::StorageRow, &dyn persistence_kit::RowStore) -> Result<bool, persistence_kit::StorageError>,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable("guarded lattice apply unavailable".into()))
    }

    // -----------------------------------------------------------------
    // Tunnel CRUD
    // -----------------------------------------------------------------

    /// Insert a tunnel.
    fn add_tunnel(&self, _tunnel: &Tunnel) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "add_tunnel not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Insert a tunnel and its capture event in one serializable source transaction
    /// (LOCUSKIT_SPEC I-8). Returns the endpoint-stamped tunnel after commit.
    /// Existing ids, empty ids/actors and unsupported bitmap values are InvalidContent.
    fn add_tunnel_audited(
        &self, _tunnel: &Tunnel, _changed_by: &str, _now: i64,
    ) -> Result<Tunnel, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "add_tunnel_audited not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Draw one stamp from the estate's drawer-store generator for an
    /// audit-log append made by a caller outside LocusKit. The draw is a
    /// send: it advances the generator, so successive draws, and draws
    /// interleaved with the store's own write stamps, are strictly ordered.
    /// SUBSTRATETYPES_SPEC I-28 and S-167 item 1 require every stamp in the
    /// estate audit log to come from this one generator; S-167 item 3 names
    /// any other generator feeding the log a defect its owner fixes (S-637).
    ///
    /// The default refuses with `DatabaseUnavailable`; it never mints a
    /// second generator or an `HLC(now, 0, 0)`. LocusKit's stores return
    /// `LocusKitError::HlcCounterExhausted` when the generator's counter is
    /// exhausted, and `DatabaseUnavailable` when its lock is poisoned.
    fn draw_audit_stamp(&self, _now_millis: i64) -> Result<HLC, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "draw_audit_stamp not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Fetch a tunnel by id. Returns `None` on miss.
    ///
    /// ## Default impl — fail-loud, never silently missing
    fn get_tunnel(&self, _id: &str) -> Result<Option<Tunnel>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "get_tunnel not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All non-tombstoned tunnels from a source wing, ordered by
    /// `filed_at` ascending.
    ///
    /// ## Default impl — fail-loud, never silently empty
    fn tunnels_from_wing(&self, _wing: &str) -> Result<Vec<Tunnel>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "tunnels_from_wing not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All non-tombstoned tunnels from a source wing/room pair.
    ///
    /// ## Default impl — fail-loud, never silently empty
    fn tunnels_from_wing_room(
        &self,
        _wing: &str,
        _room: &str,
    ) -> Result<Vec<Tunnel>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "tunnels_from_wing_room not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All non-tombstoned tunnels to a target wing.
    ///
    /// ## Default impl — fail-loud, never silently empty
    fn tunnels_to_wing(&self, _wing: &str) -> Result<Vec<Tunnel>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "tunnels_to_wing not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All non-tombstoned tunnels across all wings, ordered by `filed_at`
    /// ascending. The dreaming daemon reads this to build the tunnel-key
    /// set for duplicate suppression — candidates whose drawer pair already
    /// has a Tunnel are dropped before scoring.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// All three production backends override this with a real scan.
    /// A silent-empty default would cause the dreaming daemon to score
    /// every drawer pair as a candidate (no known tunnels), producing
    /// duplicate tunnel proposals.
    fn all_tunnels(&self) -> Result<Vec<Tunnel>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "all_tunnels not implemented for this DrawerStore impl".to_string(),
        ))
    }

    // -----------------------------------------------------------------
    // Tunnel retirement
    // -----------------------------------------------------------------

    /// All confirmed-active, non-retired tunnels estate-wide, ordered by `filed_at`.
    ///
    /// Returns only tunnels where `lifecycle() == TunnelLifecycle::Active`
    /// (bits 3–5 = 0) AND `is_retired() == false` (bit 13 clear). Full history
    /// (all lifecycle states, including retired tunnels) remains reachable via
    /// `all_tunnels()`.
    ///
    /// Proposed, withdrawn and superseded tunnels are excluded so that MCP
    /// disclosure paths and the OMEGA dreaming pipeline see only confirmed edges:
    /// OMEGA must not retire a proposed tunnel that has not been confirmed, and MCP
    /// clients must not see unconfirmed edges as live.
    ///
    /// Default impl fetches `all_tunnels()` and filters in-memory: the bitmap
    /// filter is not expressible in the StoragePredicate DSL. Backends may
    /// override if a SQL-level filter is preferred.
    fn all_active_tunnels(&self) -> Result<Vec<Tunnel>, LocusKitError> {
        Ok(self
            .all_tunnels()?
            .into_iter()
            .filter(|t| !t.is_retired() && t.lifecycle() == crate::tunnel_operational::TunnelLifecycle::Active)
            .collect())
    }

    /// Active tunnels (the `all_active_tunnels` rules) whose `source_drawer_id`
    /// is any of `source_ids`, in `filed_at` order, in one read. The unionBest
    /// graph lane reads its anchors' edges through this instead of loading
    /// every tunnel in the estate per recall.
    ///
    /// ## Default impl — fail-loud, never silently empty
    fn active_tunnels_from_sources(&self, _source_ids: &[String]) -> Result<Vec<Tunnel>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "active_tunnels_from_sources not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Active tunnels of any kind in `kinds` with a drawer endpoint in
    /// `drawer_ids` on the side `direction` names, in one batched read.
    ///
    /// Active means not tombstoned, lifecycle `Active` (bits 3–5 of
    /// `operational_bitmap` zero) and not retired (bit 13 clear); all three
    /// are store predicates, never an in-memory filter. The kind term leads
    /// the predicate so the compound `(kind_id, sourceDrawerId)` /
    /// `(kind_id, targetDrawerId)` indexes serve it. A tunnel matching on
    /// both ends (`Both`) appears once. Drawer ids compare
    /// case-insensitively (spec B-11b): each id is asked in both UUID
    /// spellings, and the tunnels keep their stored endpoint spelling.
    /// Order: `filed_at` ascending, then tunnel id ascending. Empty `kinds`
    /// or `drawer_ids` reads nothing.
    ///
    /// ## Default impl — fail-loud, never silently empty
    fn active_tunnels_touching(
        &self,
        _kinds: &[crate::tunnel_operational::TunnelKind],
        _drawer_ids: &[String],
        _direction: crate::tunnel::TunnelReadDirection,
    ) -> Result<Vec<Tunnel>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "active_tunnels_touching not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Flip bit 13 of `operational_bitmap` to retire a tunnel.
    ///
    /// Fetches the current tunnel, sets `IS_RETIRED_BIT`, and persists the updated
    /// bitmap. Returns `TunnelNotFound` if no non-tombstoned tunnel with `tunnel_id`
    /// exists.
    ///
    /// Audit: the caller (NeuronKit via the GLK seam) is responsible for writing a
    /// diary entry that records the retirement decision and OMEGA cycle context.
    /// This method performs only the bitmap update (B-1 compliant: NeuronKit reaches
    /// this through the GLK seam, never directly).
    ///
    /// Reversible: call `unretire_tunnel` to clear bit 13 when subsequent co-recall
    /// reinforces the endpoints again.
    fn retire_tunnel(
        &self,
        _tunnel_id: &str,
        _changed_by: &str,
        _now: i64,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "retire_tunnel not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Clear bit 13 of `operational_bitmap` to un-retire a tunnel.
    ///
    /// Reverses a prior `retire_tunnel`. The tunnel re-enters active reads
    /// (`all_active_tunnels`) and the dreaming suppression set once persisted.
    /// Returns `TunnelNotFound` if no non-tombstoned tunnel with `tunnel_id` exists.
    fn unretire_tunnel(
        &self,
        _tunnel_id: &str,
        _changed_by: &str,
        _now: i64,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "unretire_tunnel not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Clear retirement bit 13 and append one mutate event atomically, preserving
    /// every other stored field (LOCUSKIT_SPEC I-8). Missing/tombstoned rows are
    /// TunnelNotFound; an already-clear row is returned without a write or event.
    /// The actor and audit/observer clock come from `changed_by` and `now`.
    fn unretire_tunnel_audited(
        &self, _tunnel_id: &str, _changed_by: &str, _now: i64,
    ) -> Result<Tunnel, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "unretire_tunnel_audited not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Review a `Proposed` tunnel: accept moves lifecycle (bits 3–5 of
    /// `operational_bitmap`) to `Active`; reject moves it to `Withdrawn`.
    ///
    /// Only tunnels currently in `Proposed` lifecycle are reviewable —
    /// reviewing a settled tunnel returns `InvalidContent`. Like
    /// `retire_tunnel`, this performs only the bitmap update; the caller
    /// records who reviewed and why.
    fn respond_to_tunnel(
        &self,
        _tunnel_id: &str,
        _accept: bool,
        _changed_by: &str,
        _reason: Option<&str>,
        _now: i64,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "respond_to_tunnel not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Restamp `adjective_bitmap` on a tunnel (bits 6–11 carry the sensitivity
    /// tier per cookbook §2.3) through the tunnel stamp-and-check: the
    /// result keeps a tier at or above both the endpoint drawers' tiers and the
    /// tunnel's own stored tier (read up), so a repair never lowers a tunnel's
    /// tier; an unfileable bitmap, or one the floor makes secret with public
    /// (I-22), is refused with `InvalidContent` before any write. Used by the
    /// consolidation repair prologue (§D.6 #4) to restamp pre-existing
    /// `_consolidated_from` and `supersedes` tunnels that predate sensitivity
    /// inheritance. No audit event — this is a correction write, not a lifecycle
    /// transition.
    ///
    /// Returns `TunnelNotFound` if no tunnel with `tunnel_id` exists.
    fn stamp_tunnel_adjective_bitmap(
        &self,
        _tunnel_id: &str,
        _adj_bitmap: i64,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "stamp_tunnel_adjective_bitmap not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Persist a review-ladder state change: `operational_bitmap` (the
    /// endorsed/contested/lifecycle bits) and the `ext` review ledger, in
    /// one update. Write primitive behind the GLK endorsement verbs. Returns
    /// `TunnelNotFound` when the tunnel does not exist, or
    /// `TunnelNoLongerProposed` when the tunnel's lifecycle has moved beyond
    /// `Proposed` at write time (optimistic-concurrency guard).
    fn stamp_tunnel_review(
        &self,
        _tunnel_id: &str,
        _operational_bitmap: i64,
        _ext: Option<&str>,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "stamp_tunnel_review not implemented for this DrawerStore impl".to_string(),
        ))
    }

    // -----------------------------------------------------------------
    // Outline helpers (node-tree integrity, NT-L5)
    // -----------------------------------------------------------------

    /// Children of a parent drawer in the outline graph, sorted by
    /// `order_key` ascending. Returns only active (non-tombstoned)
    /// `Parent` tunnels where `target_drawer_id == parent_drawer_id`.
    fn outline_children(&self, _parent_drawer_id: &str) -> Result<Vec<Tunnel>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "outline_children not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Walk parent edges from `drawer_id` to the outline root.
    /// Returns the ancestor chain ordered root-first (deepest
    /// ancestor at index 0, `drawer_id` is NOT included).
    fn outline_ancestors(&self, _drawer_id: &str) -> Result<Vec<String>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "outline_ancestors not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Move a child drawer under a new parent in the outline graph.
    /// Tombstones the existing `Parent` tunnel from `child_id` (if
    /// any) and creates a new one pointing at `new_parent_id` with
    /// the given `order_key`. Pass `None` for `new_parent_id` to
    /// make the child an outline root.
    #[allow(clippy::too_many_arguments)]
    fn reparent_drawer(
        &self,
        _child_id: &str,
        _new_parent_id: Option<&str>,
        _order_key: f64,
        _wing: &str,
        _room: &str,
        _added_by: &str,
        _now: i64,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "reparent_drawer not implemented for this DrawerStore impl".to_string(),
        ))
    }

    // -----------------------------------------------------------------
    // KGFact CRUD
    // -----------------------------------------------------------------

    /// Insert a kg-fact. Refused with `LocusKitError::InvalidContent`, naming
    /// the field and never the value, when its `adjective_bitmap` holds a
    /// sensitivity off the four tiers, an undeclared trust raw, or secret with
    /// public exportability (`fact_source_regrade::unfileable_access`).
    fn add_kg_fact(&self, _fact: &KGFact) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "add_kg_fact not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Retire a kg-fact by transitioning its adjective_bitmap state to
    /// `State::Withdrawn` (raw 18) and writing a sealed audit row.
    /// Routes through `audit_gate::admit` (verb `retract`; the gate admits it
    /// from active, pending, contested or accepted to withdrawn and refuses it
    /// from any other state). `changed_by` names the actor; `reason`
    /// is optional human-readable context. The row is preserved for
    /// audit purposes; `g_state_cluster` rises to 18 (RowState Cluster B)
    /// which excludes the fact from the active-recall filter
    /// (`g_state_cluster` is outside the declared Cluster-A raws 0-3).
    fn withdraw_kg_fact(
        &self,
        _id: &str,
        _changed_by: &str,
        _reason: Option<&str>,
        _now: i64,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "withdraw_kg_fact not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Accept a provisional kg-fact (contract 2.0.0 C17): clear
    /// `is_provisional` (operational bit 15) and write one sealed audit row,
    /// verb `mutate`, actor `changed_by`, reason `"accepted"`. A fact that is
    /// absent or not provisional (`"kgFact is not provisional: <id>"`) is
    /// `InvalidContent`, and so is a gate refusal: `mutate` is a self-loop on
    /// each Cluster-A state (active, pending, contested, accepted), so a
    /// withdrawn fact, or one in any other Cluster-B or Cluster-C state, is
    /// refused.
    ///
    /// ## Default impl — fail-loud, never silently accepted
    fn accept_kg_fact(&self, _id: &str, _changed_by: &str, _now: i64) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "accept_kg_fact not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Fetch a kg-fact by id. Returns `None` on miss.
    ///
    /// ## Default impl — fail-loud, never silently missing
    fn get_kg_fact(&self, _id: &str) -> Result<Option<KGFact>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "get_kg_fact not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All facts from a source drawer whose state is currently believed
    /// (the declared Cluster-A raws 0-3; excludes every retired state, declared
    /// or undeclared), ordered by `filed_at` ascending.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently appearing to have no facts for any drawer.
    fn kg_facts_for_drawer(&self, _source_drawer_id: &str) -> Result<Vec<KGFact>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "kg_facts_for_drawer not implemented for this DrawerStore impl".to_string(),
        ))
    }

    // -----------------------------------------------------------------
    // Proposal CRUD
    // -----------------------------------------------------------------

    /// Insert a proposal. The lattice anchor is required per cookbook
    /// §2.7 (I-16): an empty `udc_code` is rejected with
    /// `LocusKitError::InvalidContent` before the insert. `target_row_id`
    /// is NOT validated non-empty — a brand-new-object proposal has no
    /// existing target row.
    fn add_proposal(&self, _proposal: &Proposal) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "add_proposal not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Fetch a proposal by id. Returns `None` on miss.
    ///
    /// ## Default impl — fail-loud, never silently missing
    fn get_proposal(&self, _id: &str) -> Result<Option<Proposal>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "get_proposal not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All proposals targeting a given row, ordered by `filed_at`
    /// ascending. Resolves through the `idx_proposals_target` index.
    ///
    /// ## Default impl — fail-loud, never silently empty
    fn proposals_for_target(&self, _target_row_id: &str) -> Result<Vec<Proposal>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "proposals_for_target not implemented for this DrawerStore impl".to_string(),
        ))
    }

    // -----------------------------------------------------------------
    // Association CRUD
    // -----------------------------------------------------------------

    /// Insert an association. The edge endpoints and `added_by` are
    /// required (mirroring `add_tunnel`), and the lattice anchor is
    /// required per cookbook §2.7 (I-16): an empty `udc_code` is rejected
    /// with `LocusKitError::InvalidContent` before the insert.
    fn add_association(&self, _association: &Association) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "add_association not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Whether a non-tombstoned association connects these drawer identities
    /// in either direction. Endpoints use the shared UUID spelling lookup;
    /// non-UUID ids remain byte-exact. Missing storage is `DatabaseUnavailable`.
    fn has_association_between_drawers(&self, a: &str, b: &str) -> Result<bool, LocusKitError> {
        use crate::id_binding::text_id_eq;
        use persistence_kit::{Column, StoragePredicate};
        let storage = self.storage().ok_or_else(|| LocusKitError::DatabaseUnavailable(
            "association lookup needs storage".into(),
        ))?;
        let pair = StoragePredicate::Or(vec![
            StoragePredicate::And(vec![
                text_id_eq(Column::new("associations", "sourceDrawerId"), a),
                text_id_eq(Column::new("associations", "targetDrawerId"), b),
            ]),
            StoragePredicate::And(vec![
                text_id_eq(Column::new("associations", "sourceDrawerId"), b),
                text_id_eq(Column::new("associations", "targetDrawerId"), a),
            ]),
        ]);
        Ok(!storage.row_store().query("associations", Some(&StoragePredicate::And(vec![
            pair, StoragePredicate::IsNull(Column::new("associations", "tombstonedAt")),
        ])), &[], Some(1), None)
            .map_err(LocusKitError::Storage)?.is_empty())
    }

    /// Fetch an association by id. Returns `None` on miss.
    ///
    /// ## Default impl — fail-loud, never silently missing
    fn get_association(&self, _id: &str) -> Result<Option<Association>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "get_association not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All non-tombstoned associations from a source wing/room pair,
    /// ordered by `filed_at` ascending. Resolves through
    /// `idx_associations_source`.
    ///
    /// ## Default impl — fail-loud, never silently empty
    fn associations_from(
        &self,
        _wing: &str,
        _room: &str,
    ) -> Result<Vec<Association>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "associations_from not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All non-tombstoned associations to a target wing/room pair, ordered
    /// by `filed_at` ascending. Resolves through `idx_associations_target`.
    ///
    /// ## Default impl — fail-loud, never silently empty
    fn associations_to(&self, _wing: &str, _room: &str) -> Result<Vec<Association>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "associations_to not implemented for this DrawerStore impl".to_string(),
        ))
    }

    // -----------------------------------------------------------------
    // LearnedReference CRUD
    // -----------------------------------------------------------------

    /// Insert a learned reference. `handle` and `added_by` are required, and
    /// the lattice anchor is required per cookbook §2.7 (I-16): an empty
    /// `udc_code` is rejected with `LocusKitError::InvalidContent` before the
    /// insert.
    fn add_learned_reference(&self, _reference: &LearnedReference) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "add_learned_reference not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Fetch a learned reference by id. Returns `None` on miss.
    ///
    /// ## Default impl — fail-loud, never silently missing
    fn get_learned_reference(&self, _id: &str) -> Result<Option<LearnedReference>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "get_learned_reference not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All non-tombstoned references learned from a source catalog entry,
    /// ordered by `filed_at` ascending. Resolves through
    /// `idx_learned_references_source`.
    ///
    /// ## Default impl — fail-loud, never silently empty
    fn learned_references_from_source(
        &self,
        _source_catalog_id: &str,
    ) -> Result<Vec<LearnedReference>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "learned_references_from_source not implemented for this DrawerStore impl".to_string(),
        ))
    }

    // -----------------------------------------------------------------
    // Source catalog CRUD
    // -----------------------------------------------------------------

    /// Insert a source catalog entry. `handle` and `added_by` are required,
    /// and the lattice anchor is required per cookbook §2.7 (I-16): an empty
    /// `udc_code` is rejected with `LocusKitError::InvalidContent` before the
    /// insert. The genuine anchor recorded here is what the `learn` verb
    /// copies onto each `LearnedReference`.
    fn add_source_catalog_entry(
        &self,
        _entry: &SourceCatalogEntry,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "add_source_catalog_entry not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Fetch a source catalog entry by id. Returns `None` on miss.
    ///
    /// ## Default impl — fail-loud, never silently missing
    fn get_source_catalog_entry(
        &self,
        _id: &str,
    ) -> Result<Option<SourceCatalogEntry>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "get_source_catalog_entry not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Fetch the source catalog entry whose `handle` matches, if any.
    /// Resolves through `idx_source_catalog_handle` — the learn verb's
    /// source-resolution probe.
    ///
    /// ## Default impl — fail-loud, never silently missing
    fn source_catalog_entry_for_handle(
        &self,
        _handle: &str,
    ) -> Result<Option<SourceCatalogEntry>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "source_catalog_entry_for_handle not implemented for this DrawerStore impl".to_string(),
        ))
    }

    // -----------------------------------------------------------------
    // Diary CRUD
    // -----------------------------------------------------------------

    /// Insert a diary entry.
    fn add_diary_entry(&self, _entry: &DiaryEntry) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "add_diary_entry not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Fetch a diary entry by id. Returns `None` on miss.
    ///
    /// ## Default impl — fail-loud, never silently missing
    fn get_diary_entry(&self, _id: &str) -> Result<Option<DiaryEntry>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "get_diary_entry not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Most-recent N non-tombstoned entries for an agent, newest first.
    ///
    /// ## Default impl — fail-loud, never silently empty
    fn read_diary(
        &self,
        _agent_name: &str,
        _last_n: usize,
    ) -> Result<Vec<DiaryEntry>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "read_diary not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Most-recent N non-tombstoned entries for an agent in a wing.
    ///
    /// ## Default impl — fail-loud, never silently empty
    fn read_diary_in_wing(
        &self,
        _agent_name: &str,
        _wing: &str,
        _last_n: usize,
    ) -> Result<Vec<DiaryEntry>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "read_diary_in_wing not implemented for this DrawerStore impl".to_string(),
        ))
    }

    // -----------------------------------------------------------------
    // Recall trace CRUD
    // -----------------------------------------------------------------

    /// Insert a recall-trace row.
    fn insert_recall_trace(&self, _item: &RecallTraceItem) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "insert_recall_trace not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Fetch a recall-trace row by id. Returns `None` on miss.
    ///
    /// ## Default impl — fail-loud, never silently missing
    fn get_recall_trace(&self, _id: &str) -> Result<Option<RecallTraceItem>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "get_recall_trace not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All trace rows whose `recalled_at` is at or after `since`,
    /// ordered ascending (oldest first). `since` is an ISO8601 string
    /// matching the schema's TEXT timestamp; the in-memory store
    /// compares strings lexicographically, which is correct for the
    /// canonical ISO8601 format the schema enforces.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently appearing to have no recall trace history.
    fn recall_trace_since(&self, _since: &str) -> Result<Vec<RecallTraceItem>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "recall_trace_since not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Trace rows whose `recalled_at` falls in `[since, now]` (both
    /// bounds inclusive), ordered ascending. Both parameters are ISO8601
    /// strings. The dreaming daemon calls this in step 1 to build the
    /// reward map for one tick: rows outside `now` are excluded so future
    /// rows are never pulled into a past cycle.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently returning zero reward rows to the dreaming daemon.
    fn recent_recall_traces(
        &self,
        _since: &str,
        _now: &str,
    ) -> Result<Vec<RecallTraceItem>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "recent_recall_traces not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Mark a trace row's `used` flag (bit 0 of `operational_bitmap`).
    /// Idempotent on already-marked rows. Returns
    /// `LocusKitError::RecallTraceItemNotFound` when `id` is absent.
    fn mark_recall_trace_used(&self, _id: &str, _now: i64) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "mark_recall_trace_used not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Delete recall-trace rows whose `recalled_at` is strictly before
    /// `cutoff`. Returns the number of rows deleted.
    ///
    /// Called by the dreaming daemon's reward sweep (after step 1) so stale
    /// rows do not accumulate indefinitely. `cutoff` is an ISO8601 string
    /// matching the schema's TEXT `recalledAt` column; the comparison is
    /// `recalledAt < cutoff`, which is a lexicographic `<` on canonical UTC
    /// ISO8601 strings — equivalent to numeric less-than on the timestamps
    /// (the fleet date-storage rule guarantees UTC).
    ///
    /// The default returns an explicit error rather than a silent `Ok(0)`:
    /// a store that cannot prune must say so, not pretend it pruned. Backends
    /// that persist trace rows override this; minimal fakes that never write
    /// trace rows do not call it.
    ///
    /// - Parameter `cutoff`: rows with `recalledAt < cutoff` are deleted.
    /// - Returns: the number of rows deleted.
    fn prune_recall_traces(&self, _cutoff: &str) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "prune_recall_traces not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Bulk-mark recall-trace rows for a drawer `target` in the window
    /// `[since, now]` (both ISO8601 TEXT strings, inclusive bounds).
    ///
    /// Sets bit 0 (`flag_used`) on every row where `target == target` AND
    /// `recalledAt ∈ [since, now]` AND bit 0 is currently unset. Rows
    /// already marked are skipped — idempotent. Returns the number of rows
    /// whose bit was actually flipped. An unknown `target` returns `Ok(0)`.
    ///
    /// This is the production reward-wiring path: the ARIA boundary decides
    /// "drawer D was used" and calls this via GLK; the substrate flips
    /// whatever live trace rows exist for that drawer. The per-row
    /// `mark_recall_trace_used(id, now)` remains as the tested primitive;
    /// this method is the production path.
    fn mark_recall_traces_used(
        &self,
        _target: &str,
        _since: &str,
        _now: &str,
    ) -> Result<usize, LocusKitError> {
        // Default returns an explicit error: a backend that cannot mark
        // must say so rather than silently returning 0.
        Err(LocusKitError::DatabaseUnavailable(
            "mark_recall_traces_used not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Count all rows in the `recall_trace` table.
    ///
    /// Returns the total row count across all targets and windows, regardless
    /// of `used` status. An empty table returns `Ok(0)`. Used by estate-status
    /// reporting so trace-table growth is observable.
    ///
    /// ## Default impl — fail-loud, never silently zero
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently appearing to have zero trace rows, which would give
    /// false estate-status observability.
    fn count_recall_traces(&self) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_recall_traces not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Write one `recall_ratings` row per rating, keyed on `drawer_id`
    /// (insert when absent, replace when present).
    ///
    /// ## Default impl — fail-loud
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently dropping the tournament's ratings.
    fn upsert_recall_ratings(
        &self,
        _ratings: &[crate::recall_rating::RecallRating],
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "upsert_recall_ratings not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Read the `recall_ratings` rows for `ids`; ids without a row are
    /// absent from the result.
    ///
    /// ## Default impl — fail-loud
    fn recall_ratings(
        &self,
        _ids: &[&str],
    ) -> Result<Vec<crate::recall_rating::RecallRating>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "recall_ratings not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Count raw rows in the `drawers` table via SQL `COUNT(*)`, bypassing
    /// all row-decode logic. Corrupt rows (e.g. a poison timestamp) are still
    /// counted because `COUNT(*)` never reads column values. Used by the
    /// vault-export fail-loud path to distinguish "estate is genuinely empty"
    /// from "recall returned 0 because all rows are corrupt."
    ///
    /// An estate with no captured drawers returns `Ok(0)`.
    ///
    /// ## Default impl — fail-loud, never silently zero
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently reporting zero rows, which would mask a bricked
    /// corpus as an empty one and allow a silent 0-note vault export.
    fn count_drawer_rows(&self) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_drawer_rows not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// The drawer counts an estate status reports
    /// (`status_counts::DrawerStatusCounts`), three COUNT queries; no drawer
    /// row is read.
    ///
    /// ## Default impl — fail-loud, never silently zero
    fn count_status_drawers(&self) -> Result<crate::status_counts::DrawerStatusCounts, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_status_drawers not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// The kg-fact counts an estate status reports
    /// (`status_counts::KGFactStatusCounts`): the number `all_kg_facts()`
    /// would return.
    ///
    /// ## Default impl — fail-loud, never silently zero
    fn count_status_kg_facts(&self) -> Result<crate::status_counts::KGFactStatusCounts, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_status_kg_facts not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Count all rows in the `tunnels` table, tombstoned ones included, with
    /// one `COUNT(*)`; no row is decoded.
    ///
    /// ## Default impl — fail-loud, never silently zero
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently reporting zero tunnels.
    fn count_tunnel_rows(&self) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_tunnel_rows not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// The tunnel review-state counts (`status_counts::TunnelStateCounts`)
    /// over every tunnel row, tombstoned included; withdrawn is the decoded
    /// withdrawn (raw 3 and undeclared raws 4–7). One SQL `COUNT` each on
    /// SQLite and PostgreSQL; InMemory counts by select-then-len. No row is
    /// decoded.
    ///
    /// ## Default impl — fail-loud, never silently zero
    fn count_tunnel_states(&self) -> Result<crate::status_counts::TunnelStateCounts, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_tunnel_states not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Count all rows in the `kg_facts` table, retired ones included, with
    /// one `COUNT(*)`; no row is decoded. Used by the composite topology-change signature
    /// (`GeniusLocusKit.topologyChangeSignature`) so the autonomic governor
    /// detects standalone KG-fact writes that produce no audit event.
    ///
    /// ## Default impl — fail-loud, never silently zero
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently reporting zero facts, which would mask a
    /// fact-rich estate as unchanged to the governor.
    fn count_kg_fact_rows(&self) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_kg_fact_rows not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Count all rows in the `nodes` table, tombstoned ones included, using
    /// `COUNT(*)`, no row-decode. For the composite topology-change signature,
    /// so the autonomic governor can see node adds.
    ///
    /// ## Default impl — fail-loud, never silently zero
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently reporting zero nodes, which would mask a
    /// node-rich estate as unchanged to the governor.
    fn count_node_rows(&self) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_node_rows not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Count the `nodes` rows with lifecycle 1 (tombstoned) using `COUNT(*)`,
    /// no row-decode. For the composite topology-change signature, so the
    /// autonomic governor can see node tombstones, which leave the row count
    /// unchanged.
    ///
    /// ## Default impl — fail-loud, never silently zero
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently reporting zero tombstones, which would mask a
    /// tombstone as unchanged to the governor.
    fn count_tombstoned_node_rows(&self) -> Result<usize, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "count_tombstoned_node_rows not implemented for this DrawerStore impl".to_string(),
        ))
    }

    // -----------------------------------------------------------------
    // Audit reads
    // -----------------------------------------------------------------

    /// The row's sealed audit events (substrate form), in append order. The audit
    /// log is the source of truth for row history; the `bitmap_audit` table is
    /// retired. `row_id` is a UUID string per UUID row identity.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently appearing to have no audit history for any row
    /// (which would make the audit trail invisible rather than absent).
    fn audit_events_for_row(
        &self,
        _row_id: &str,
    ) -> Result<Vec<substrate_lib::verbs::AuditEvent>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "audit_events_for_row not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Estate-wide audit page in HLC order, strictly after `after` (None =
    /// from the beginning), capped at `limit`. The timing derivation's
    /// watermark-paging seam. Same fail-loud default rationale as
    /// `audit_events_for_row`.
    fn audit_events(
        &self,
        _after: Option<substrate_types::hlc::HLC>,
        _limit: usize,
    ) -> Result<Vec<substrate_lib::verbs::AuditEvent>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "audit_events not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Tombstoned drawers that have NO sealed "tombstone" or "expungeOrphan"
    /// audit event — the integrity-sweep input set.
    ///
    /// A row is in this set when:
    ///   - `tombstoned_at` is non-null (storage expunge step 1 completed), AND
    ///   - the audit log contains neither a `"tombstone"` event nor an
    ///     `"expungeOrphan"` event for that row (the audit step, step 3, never ran).
    ///
    /// This covers two crash-window scenarios:
    ///   1. The process crashed between step 1 (tombstone) and step 3 (audit seal).
    ///   2. Both step-2 and the orphan-seal write failed (double-failure),
    ///      leaving the row tombstoned with no audit record.
    ///
    /// The `run_expunge_integrity_sweep` maintenance function queries this set,
    /// re-attempts the cross-kit vector+corpus delete for each row, and seals
    /// the appropriate audit (expunge-complete on success, expungeOrphan if the
    /// re-attempt still fails). The query must be bounded — implementations
    /// MUST NOT issue a full-table scan per call when a JOIN-based or indexed
    /// query is possible.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently appearing to have zero orphans — which would make
    /// the integrity sweep a silent no-op on an un-overridden backend, masking
    /// genuine orphans rather than surfacing them.
    fn tombstoned_rows_without_expunge_audit(&self) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "tombstoned_rows_without_expunge_audit not implemented for this DrawerStore impl"
                .to_string(),
        ))
    }

    /// Append an `"expungeOrphan"` audit event synthesized from the drawer's
    /// current on-disk state. Used by `run_expunge_integrity_sweep` when the
    /// original step-1 gate event is unavailable (crash-window recovery).
    ///
    /// Unlike `seal_expunge_orphan_audit` (which derives the event from the
    /// in-memory gate event), this path reads the drawer's current bitmaps and
    /// lattice anchor directly from the store to reconstruct the event. The
    /// resulting event records the tombstoned state accurately; the "before"
    /// bitmaps are approximated as the current (post-tombstone) state because
    /// the pre-tombstone snapshot was lost in the crash. The approximation is
    /// acceptable for forensic completeness: the audit records the expunge
    /// happened, and the vector orphan state is recorded.
    ///
    /// ## Default impl — fail-loud
    fn seal_expunge_orphan_for_sweep(
        &self,
        _drawer_id: &str,
        _changed_by: &str,
        _now: i64,
    ) -> Result<(), LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "seal_expunge_orphan_for_sweep not implemented for this DrawerStore impl".to_string(),
        ))
    }

    // -----------------------------------------------------------------
    // Summary surface
    // -----------------------------------------------------------------

    /// Wing-level taxonomy: one `WingSummary` per wing over
    /// non-tombstoned drawers.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// A backend that does not override this returns `DatabaseUnavailable`
    /// rather than silently appearing to have no wings — which would cause
    /// navigation and taxonomy consumers to display an empty estate.
    fn list_wings(&self) -> Result<Vec<WingSummary>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "list_wings not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Room-level taxonomy. `wing = None` returns every wing's rooms;
    /// otherwise restricted to that wing.
    ///
    /// ## Default impl — fail-loud, never silently empty
    fn list_rooms(&self, _wing: Option<&str>) -> Result<Vec<RoomSummary>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "list_rooms not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Wing-level projection, named distinctly from `list_wings`
    /// because future revisions extend the response shape with diary
    /// counts. Today it returns the same value as `list_wings`.
    fn taxonomy(&self) -> Result<Vec<WingSummary>, LocusKitError> {
        self.list_wings()
    }

    // -----------------------------------------------------------------
    // Unfiltered full-corpus reads (recall surface)
    // -----------------------------------------------------------------

    /// All non-tombstoned proposals estate-wide, ordered by `filed_at`
    /// ascending. The MCP recall surface calls this to list every pending
    /// or resolved proposal without a target-row filter.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// All three production backends override this with a real scan.
    /// A silent-empty default would cause the MCP recall surface to
    /// return zero proposals.
    fn all_proposals(&self) -> Result<Vec<Proposal>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "all_proposals not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All non-tombstoned associations estate-wide, ordered by `filed_at`
    /// ascending. The MCP recall surface calls this when no source
    /// wing/room filter is needed.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// All three production backends override this with a real scan.
    fn all_associations(&self) -> Result<Vec<Association>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "all_associations not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All non-tombstoned learned references estate-wide, ordered by
    /// `filed_at` ascending. The MCP recall surface calls this when no
    /// source catalog filter is needed.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// All three production backends override this with a real scan.
    fn all_learned_references(&self) -> Result<Vec<LearnedReference>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "all_learned_references not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All kg-facts estate-wide whose state is currently believed (the
    /// declared Cluster-A raws 0-3; excludes every retired state, declared or
    /// undeclared), ordered by `filed_at` ascending. Mirrors `kg_facts_for_drawer`
    /// but without the source-drawer predicate.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// All three production backends override this with a real scan.
    /// A silent-empty default would cause recall to return zero KG facts
    /// from a populated estate.
    fn all_kg_facts(&self) -> Result<Vec<KGFact>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "all_kg_facts not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All kg-facts estate-wide regardless of lifecycle state — active AND
    /// retired — ordered by `filed_at` ascending.
    ///
    /// No state-cluster predicate is applied; every row ever filed is returned
    /// so callers can trace how structured knowledge evolved over time.  Each
    /// returned `KGFact` carries its `adjective_bitmap` intact; the lifecycle
    /// state is `adjective_bitmap & 0x3F`, the raw RowState — raws 0-3 are
    /// Cluster-A active, and every other raw, declared or undeclared, is
    /// retired (see `Adjectives::State`).
    ///
    /// Use `all_kg_facts()` when you need only the currently-active set.
    /// Use this method only when you need the full history, e.g. to power
    /// `moot_fact_timeline`.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// All three production backends (InMemory, SQLite, Postgres) override this
    /// with a real implementation. The default returns an explicit error so any
    /// future backend that forgets to implement this method fails loud instead of
    /// silently returning zero facts.
    fn all_kg_facts_including_retired(&self) -> Result<Vec<KGFact>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "all_kg_facts_including_retired not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// All non-tombstoned diary entries estate-wide, ordered by `filed_at`
    /// ascending. The MCP recall surface calls this when no agent-name
    /// filter is needed.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// All three production backends override this with a real scan.
    fn all_diary_entries(&self) -> Result<Vec<DiaryEntry>, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable(
            "all_diary_entries not implemented for this DrawerStore impl".to_string(),
        ))
    }

    // -----------------------------------------------------------------
    // Temporal reads
    // -----------------------------------------------------------------

    /// Returns the `Fingerprint256` of every non-tombstoned drawer whose
    /// effective capture time (`event_time`, ING-01 two-clock backfill)
    /// falls in `[start_epoch, end_epoch]` (both inclusive, epoch seconds),
    /// in ascending row-id order.
    ///
    /// Feeds the MomentSummary OR-fold (substrate math §15.1 predicate π₁
    /// — capture-time window membership).
    ///
    /// - `start_epoch`: window lower bound (inclusive), epoch seconds.
    /// - `end_epoch`: window upper bound (inclusive), epoch seconds.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// All three production backends override this with a real indexed scan.
    /// A silent-empty default would cause MomentSummary to fold zero
    /// fingerprints and produce a silent zero-bit result instead of a real
    /// OR-fold.
    fn fingerprints_captured_in(
        &self,
        start_epoch: i64,
        end_epoch: i64,
    ) -> Result<Vec<Fingerprint256>, LocusKitError> {
        let _ = (start_epoch, end_epoch);
        Err(LocusKitError::DatabaseUnavailable(
            "fingerprints_captured_in not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Returns one bool per time bucket (oldest first): whether any
    /// non-tombstoned drawer captured in that bucket has the given
    /// fingerprint bit set.
    ///
    /// Feeds the FFT rhythm spectrum (substrate math §15.5). The default
    /// returns `DatabaseUnavailable`; backends override.
    ///
    /// Bucket layout (oldest first, index `i` ∈ `[0, bucket_count)`):
    ///   `lower_i = ending_at − (bucket_count − i) × bucket_seconds`
    ///   `upper_i = ending_at − (bucket_count − i − 1) × bucket_seconds`
    /// Interval `[lower_i, upper_i)` — lower inclusive, upper exclusive —
    /// so a capture on a shared boundary belongs to the later (larger-time)
    /// bucket. The final bucket uses `[lower, ending_at]` (inclusive).
    ///
    /// Bit layout: block0 covers bits 0–63, block1 covers 64–127,
    /// block2 covers 128–191, block3 covers 192–255.
    ///
    /// - `bit`: fingerprint bit index in `[0, 255]`.
    /// - `bucket_seconds`: width of each bucket in seconds; must be ≥ 1.
    /// - `bucket_count`: number of buckets; returns `[]` when 0.
    /// - `ending_at`: upper bound of the newest bucket (caller-supplied
    ///   deterministic clock — never read system time inside the kit).
    /// - Returns `Err(LocusKitError::InvalidContent)` when `bit > 255`
    ///   or `bucket_seconds < 1`.
    ///
    /// ## Default impl — fail-loud, never silently empty
    ///
    /// All three production backends override this with a real time-bucketed
    /// scan. A silent-empty default would cause FFT rhythm-spectrum callers
    /// to receive an all-false series instead of a real signal.
    fn fingerprint_bit_series(
        &self,
        bit: usize,
        bucket_seconds: i64,
        bucket_count: usize,
        ending_at: i64,
    ) -> Result<Vec<bool>, LocusKitError> {
        let _ = (bit, bucket_seconds, bucket_count, ending_at);
        Err(LocusKitError::DatabaseUnavailable(
            "fingerprint_bit_series not implemented for this DrawerStore impl".to_string(),
        ))
    }

    /// Every room-level container fingerprint (room non-empty) with its
    /// bitwise-OR aggregate over the container's active drawers.
    ///
    /// The room/wing OR aggregates the recall pruner already maintains
    /// (`ContainerFingerprintStore`, spec § 11.5). The maintenance
    /// daemon's fingerprint-drift signal reads these as the live
    /// fingerprint per scope; the kit owns the store, so this is the
    /// kit-level accessor GLK forwards to rather than reaching around to
    /// the store's storage directly (B-1).
    ///
    /// ## Required, no default — compile-time enforcement
    ///
    /// All three production backends implement this with a real scan of the
    /// `container_fingerprints` table. A silent-empty default would cause the
    /// maintenance daemon's fingerprint-drift signal to silently see zero
    /// containers and skip drift detection entirely. A backend that forgets
    /// this read must fail to COMPILE rather than at runtime (LOCUSKIT_SPEC §
    /// 8, Cross-version shape contract (I-11)) — so this is a required trait
    /// method with no default.
    fn room_level_fingerprints(&self) -> Result<Vec<RoomLevelEntry>, LocusKitError>;

    /// OR one drawer's three bitmap fields into its room-level and
    /// wing-level container-fingerprint rows (spec § 11.5).
    ///
    /// ## Add-coverage guarantee (§11.5 Option B)
    ///
    /// Per-add coverage is structurally guaranteed: `add_drawer` folds
    /// the fingerprint update INSIDE itself. This method serves rebuild and
    /// backfill paths (`rebuild_container_fingerprints`) and callers that need to
    /// OR a fingerprint in independently of an `add_drawer` call (e.g. migration
    /// tooling, backfill sweeps). Callers that want per-drawer coverage MUST use
    /// `add_drawer`: calling `add_drawer` then `or_in_container_fingerprint`
    /// separately would double-OR, which is harmless (OR is idempotent) but wasteful.
    ///
    /// The kit owns the `ContainerFingerprintStore`, so the maintenance write
    /// goes through this kit-level hook rather than the verb surface
    /// reaching around to the store's storage directly (B-1).
    ///
    /// `now` is the deterministic epoch-seconds clock threaded from the
    /// verb boundary.
    ///
    /// Default is a no-op — backends without a container aggregate (the
    /// trait-default test fakes) carry no fingerprint table to maintain.
    /// The storage-backed core overrides to OR into `container_fingerprints`.
    fn or_in_container_fingerprint(
        &self,
        wing: &str,
        room: &str,
        adjective: i64,
        operational: i64,
        provenance: i64,
        now: i64,
    ) -> Result<(), LocusKitError> {
        let _ = (wing, room, adjective, operational, provenance, now);
        Ok(())
    }

    /// AND an operational bitmap into the `operationalAND` column for the
    /// room and wing fingerprint rows, leaving the three OR columns unchanged.
    ///
    /// Use this after a bit-CLEAR event on a LIVE (non-tombstoned) drawer to
    /// prevent the distillation sweep from falsely skipping the container.
    /// Lowering the AND is always safe (under-approximation → safe direction).
    ///
    /// Default is a no-op for backends without a container aggregate. The
    /// storage-backed core overrides to AND into the room and wing rows.
    fn and_in_container_fingerprint(
        &self,
        wing: &str,
        room: &str,
        operational: i64,
        now: i64,
    ) -> Result<(), LocusKitError> {
        let _ = (wing, room, operational, now);
        Ok(())
    }

    /// Rebuild the entire container-fingerprint aggregate from the active
    /// drawer set so it covers every active container (spec § 11.5
    /// soundness: the aggregate must cover every active row or pruning is
    /// unsound). Called once at estate open.
    ///
    /// `now` is the deterministic epoch-seconds clock.
    ///
    /// Default is a no-op for backends without a container aggregate. The
    /// storage-backed core overrides to recompute every room and wing row.
    fn rebuild_container_fingerprints(&self, now: i64) -> Result<(), LocusKitError> {
        let _ = now;
        Ok(())
    }

    /// Look up one container fingerprint by (wing, room). The wing-level
    /// rollup row uses `room == ""` (`ContainerFingerprintStore::WING_ROLLUP_ROOM`).
    ///
    /// Returns `Ok(None)` when no row exists for that container — an absent
    /// aggregate is not an empty one; the recall path treats a missing rollup
    /// as surviving (sound: an absent aggregate must not prune, spec § 11.5).
    ///
    /// Used by `recall`'s fingerprint-pruning path to check the wing-level
    /// rollup before scanning individual rooms. The kit owns the store, so this
    /// goes through the trait surface rather than the verb surface reaching
    /// around directly (B-1).
    ///
    /// Default returns `Ok(None)` — backends without a container aggregate
    /// treat every container as surviving, which is sound (no false prunes).
    fn get_container_fingerprint(
        &self,
        wing: &str,
        room: &str,
    ) -> Result<Option<crate::container_fingerprint_store::ContainerFingerprint>, LocusKitError>
    {
        let _ = (wing, room);
        Ok(None)
    }
}
