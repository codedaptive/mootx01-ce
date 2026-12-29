//! `EstateRegistry`, the registry type; named `registry.rs`, not `estate_registry.rs`, so the
//! folder module does not repeat its own name (clippy `module_inception`).

use std::collections::HashMap;
use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use uuid::Uuid;

use super::{EstateStorageBackend, OpenEstate};

/// The estate registry the dispatcher uses to resolve `estateID` arguments.
/// One default estate; zero or more additional estates keyed by UUID.
///
/// The default estate is in-memory, SQLite-backed, or PostgreSQL-backed
/// depending on the `RuntimeEstate` the host resolved from the estate catalog
/// (`ServerConfig::for_estate`). Wire surface is identical for all three
/// backends.
#[derive(Clone)]
pub struct EstateRegistry {
    /// The default estate — targeted when a tool call omits `estateID`.
    pub default: OpenEstate,
    /// The backend the default estate runs on; a fact of the open, never
    /// read from the environment.
    pub backend: EstateStorageBackend,
    /// All registered estates including the default, keyed by UUID.
    pub(crate) extras: HashMap<Uuid, OpenEstate>,
    /// The shared coordinator (same Arc as in every OpenEstate — single
    /// coordinator for all estates so the federated lenses can cross-address).
    pub coord: Arc<std::sync::Mutex<EstateCoordinator>>,
    /// The host identity written into rows filed by this server (memories,
    /// tunnels, facts). Set to "mootx01" by all constructors; the
    /// production entry point (`runtime::run`) overrides it with the banner
    /// so the shared dispatcher stamps the correct provenance for whichever
    /// binary is hosting it. It names the host only: the public lane's
    /// mutations run as a caller of this name, and no value of it, "user"
    /// included, makes a caller the user (`V2CallerBinding::User`).
    pub server_identity: String,
}
