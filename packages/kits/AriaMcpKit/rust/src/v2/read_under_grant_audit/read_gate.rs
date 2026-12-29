use std::collections::BTreeMap;

use uuid::Uuid;

/// One read's audit outcomes across the several lookups the read makes, so
/// no drawer is audited twice in one read and a drawer whose audit failed in
/// one lookup stays out of every later one. Ids are compared by `id_key`, so
/// either port's spelling of a drawer id is the same drawer.
pub struct ReadGate {
    pub(super) estate: Uuid,
    pub(super) grant: Option<Uuid>,
    pub(super) live: bool,
    /// Each id decided so far, by `id_key`: `true` when it may be served.
    pub(super) decided: BTreeMap<String, bool>,
}
