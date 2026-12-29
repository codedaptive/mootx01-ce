// Fixed wall-clock anchor in milliseconds: the `now` the in-memory opens take
// (store, layout and recall wiring). The store writes it as the manifest
// created_at and last_modified and seeds its audit clock with it. It is also
// the default-wing seed's fallback when the system clock reads before 1970. The
// SQLite and PostgreSQL opens pass the caller's now instead.
pub(super) const INIT_NOW: i64 = 1_700_000_000_000;
