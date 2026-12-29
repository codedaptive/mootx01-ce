import Foundation
import PersistenceKit

/// Upper-layer derived state may join a canonical drawer write without making
/// LocusKit depend on its producer. An installed observer makes one session
/// per source transaction. The session sees every changed drawer row of that
/// transaction through `observe`, in write order, then `finish` once after the
/// transaction body returns and before it commits, so the expensive derived
/// work runs once per transaction rather than once per row. When the body
/// throws, `finish` is not called and the session is dropped with the rolled
/// back transaction. The session is made inside the transaction closure (a
/// fresh one per attempt), `observe` calls are serialized by the writer,
/// `finish` runs at most once, and a source transaction opened inside another
/// one's body gets its own session.
///
/// The row store handed to both calls is the CURRENT transaction's own rows
/// (not the observing wrapper); sessions must use it directly and must never
/// re-enter an Estate or Storage.
public protocol DrawerSourceMutationObserver: Sendable {
    /// A fresh session for one source transaction.
    func makeSession() -> any DrawerSourceMutationSession
}
