import Foundation

public enum LocusKitError: Error, Sendable, Equatable {

    /// SQLite could not open or create the database at the
    /// configured URL. The associated message is the
    /// human-readable string produced by `sqlite3_errmsg`,
    /// surfaced verbatim so logs preserve the underlying
    /// diagnostic.
    case databaseUnavailable(String)

    /// No drawer exists for the supplied identifier.
    case drawerNotFound(id: String)

    /// No tunnel exists for the supplied identifier.
    case tunnelNotFound(id: String)

    /// No diary entry exists for the supplied identifier.
    case diaryEntryNotFound(id: String)

    /// No recall trace item exists for the supplied identifier.
    /// Thrown by `DrawerStore.markRecallTraceUsed` when the target row
    /// is absent — callers can treat this as a stale reward signal.
    case recallTraceItemNotFound(id: String)

    /// A SQLite call returned a non-OK result code. The
    /// associated string is the message produced by
    /// `sqlite3_errmsg` so callers can log the underlying
    /// diagnostic without losing detail.
    case sqliteError(String)

    /// Schema version on disk is newer than this build expects. Nothing in
    /// LocusKit throws this case.
    case schemaTooNew(found: Int, expected: Int)
    case migrationRequired(stored: Int, required: Int)

    /// Drawer, tunnel, or diary content failed validation.
    /// The associated message names the rule that was violated
    /// (for example, "wing must not be empty"). The message is
    /// the contract — tests assert on it.
    case invalidContent(String)

    /// A supersession whose predecessor flip the state gate refuses
    /// (capture cascade or fold-in), a `revive` the guard refuses, a
    /// forbidden bitmap combination refused by the standalone
    /// `ForbiddenCombinationValidator` (I-3), an expunge of a drawer that
    /// was ever accepted (S-3), or an illegal transition refused by
    /// `DrawerStateValidator.validate` (§ 6.2). The associated values
    /// name the rule that was violated so callers can log precisely.
    /// A direct `mutate` / `mutateState` the state gate refuses is
    /// `invalidContent("state mutation rejected by gate: …")`, not this.
    ///
    /// `from` and `to` are the `State` raw values (Int) rather than
    /// the enum cases so the error is `Equatable` without requiring
    /// `State` to be in `LocusKitError`'s dependency set. Callers that
    /// need the typed cases convert via `State(rawValue:)`.
    case disciplineViolation(from: Int, to: Int, reason: String)

    /// A stored TEXT value in a required column could not be parsed
    /// to its declared type (UUID or ISO 8601 timestamp). Matches
    /// `PersistenceKit.StorageError.corruptStoredValue`. Thrown instead of
    /// silently substituting a default (random UUID, epoch-0 date) so callers
    /// know their stored data is corrupt and cannot be trusted.
    ///
    /// - `table`: the LocusKit table name (e.g. "drawers").
    /// - `column`: the column whose stored text was unparseable.
    /// - `storedText`: the raw string that failed to parse,
    ///   reproduced verbatim for log diagnosis.
    case corruptStoredValue(table: String, column: String, storedText: String)

    /// A verb call targets a feature that this build of LocusKit does not
    /// implement. The associated message names the
    /// feature so callers can distinguish clearly between "not found"
    /// (data missing) and "not supported" (code missing). Thrown
    /// instead of silently producing a sentinel or stub result: an unsupported
    /// feature must fail loudly when the producing data does not exist.
    case notSupported(String)

    /// A dataset handle exists for `datasetId` but its belief state is
    /// in cluster B (withdrawn, superseded, decayed, or expired) — the
    /// dataset is no longer actively believed. The backing table is NOT
    /// dropped by the withdrawal; it persists until the handle is erased
    /// via `GeniusLocusKit.expunge`. Thrown by
    /// `Estate.resolveActiveDatasetHandle(datasetId:)`.
    case withdrawnDatasetHandle(datasetId: UUID)

    /// The tunnel's lifecycle has moved beyond `.proposed` since the caller's
    /// last read — a stale model-review write was rejected. The user's lifecycle
    /// decision (accept or withdraw via `respondToTunnel`) prevails.
    /// Thrown by `DrawerStore.stampTunnelReview` when the tunnel is no longer
    /// `.proposed` at write time. Callers (e.g. `endorseTunnel`,
    /// `objectToTunnel`) should treat this as a no-op: the vote arrived after
    /// the user settled the question.
    case tunnelNoLongerProposed(id: String)

    /// The estate's own HLC generator cannot draw another stamp: its
    /// physical time and logical counter are both at their maximum
    /// (`HLCError.counterExhausted`). The write that needed the stamp is
    /// refused before anything is written. Thrown by
    /// `HLCGenerator.stamp(now:)` and every store write that draws through it.
    case hlcCounterExhausted
}
