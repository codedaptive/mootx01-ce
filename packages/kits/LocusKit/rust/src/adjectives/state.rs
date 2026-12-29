/// State axis — where the row sits in the AI's epistemic timeline.
/// Lives in bits 0–5 of `Drawer.adjective_bitmap` (6 bits, 64 values;
/// 10 used at scale-gapped raws, 54 reserved). Per cookbook §2.3 / §2.8.
///
/// The 10 cases partition into three mathematical clusters per cookbook
/// §2.3, with boundaries at raws 0 / 16 / 32 so the cluster predicate
/// is a single shift-mask `(state >> 4) & 0x3`:
///
/// - Cluster A (active / becoming):       `Active`, `Pending`, `Contested`, `Accepted`
/// - Cluster B (superseded / historical): `Superseded`, `Decayed`, `Withdrawn`, `Expired`
/// - Cluster C (terminal):                `Rejected`, `Tombstoned`
///
/// `Accepted` is in Cluster A. It is audit-grade becoming-true belief, not an
/// endpoint: it can still be contested, superseded, withdrawn or decayed
/// (cookbook §9.3), but it is never tombstoned directly (S-3) or rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum State {
    // Cluster A — active / becoming.
    Active = 0,
    Pending = 1,
    Contested = 2,
    Accepted = 3,
    // Cluster B — superseded / historical (boundary at 16).
    Superseded = 16,
    Decayed = 17,
    Withdrawn = 18,
    Expired = 19,
    // Cluster C — terminal (boundary at 32).
    Rejected = 32,
    // Only the expunge writes tombstoned. The inbound sync seam reads a drawer
    // row sent in this state as a peer's erase and refuses it for a drawer
    // that was ever accepted (LOCUSKIT_SPEC § S-3), so a new writer of this
    // state is guarded there too.
    Tombstoned = 33,
    // Raw values 4–15, 20–31, 34–63 are reserved per cookbook §2.3
    // for per-cluster growth.
}
