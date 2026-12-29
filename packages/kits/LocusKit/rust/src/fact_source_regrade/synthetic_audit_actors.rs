/// The actors of GeniusLocusKit's observability events: sensitivity reads under
/// a grant (written on the drawer's own row key) and grant entries (written on
/// the grant's id). Their bitmaps carry a payload, not the row's state, so
/// [`source_access_at`](super::source_access_at) skips an event whose actor is one of these **and** whose
/// verb is one of [`SYNTHETIC_AUDIT_VERBS`](super::SYNTHETIC_AUDIT_VERBS): an owner or agent may carry one of
/// these names, but only these writers use these verbs. A skipped event can only
/// make the walk fall back to the source today; it never makes readable a value
/// the chain does not check against the row. The writers are GeniusLocusKit's
/// sensitivity-read and grant entries (Rust `write_synthetic_audit_event`).
pub const SYNTHETIC_AUDIT_ACTORS: [&str; 2] = ["sensitivity-audit", "grant-audit"];
