/// How the tunnel entered the substrate — user assertion, agent
/// derivation, import path, sync replication, or schema migration.
/// Per spec § 5.6. Contiguous encoding; 5 used, 3 reserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum TunnelOriginClass {
    UserExplicit = 0,
    Derived = 1,
    Imported = 2,
    FederatedSync = 3,
    Migration = 4,
}
