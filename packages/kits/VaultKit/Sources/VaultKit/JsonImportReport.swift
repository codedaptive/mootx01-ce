// MARK: - Report

/// Counts returned by a seed-file import run. Unlike `ImportReport` there
/// are no skip counters for bad records: a file either lands whole or errors
/// with zero writes. The only thing an import leaves alone is a record the
/// estate already holds exactly as the seed says (an earlier run of the same
/// seed that stopped part way), counted in the `…AlreadyPresent` fields.
public struct JsonImportReport: Sendable, Equatable {

    /// The seed file's `name`, carried into the receipt for traceability.
    public var seedName = ""

    /// Drawers captured by this call. `drawersWritten + drawersAlreadyPresent`
    /// is `records.count` on success.
    public var drawersWritten = 0

    /// Records skipped because the estate already holds a live row for the
    /// record's lineage that is the record exactly (see
    /// `JsonImportBridge.firstMismatch`): an earlier run of this seed wrote it.
    public var drawersAlreadyPresent = 0

    /// KG facts filed from the `facts` section by this call.
    public var factsWritten = 0

    /// Facts skipped because an active fact with the same subject, predicate
    /// and object is already anchored to the record's drawer.
    public var factsAlreadyPresent = 0

    /// Tunnels created from the `tunnels` section by this call.
    public var tunnelsCreated = 0

    /// Tunnels skipped because an active tunnel of the same kind (and label,
    /// when the seed gives one) already joins the two records' drawers.
    public var tunnelsAlreadyPresent = 0

    /// Drawers enqueued for semantic encoding by the phase-7 deferred
    /// sweep (`reindexMissingDeferred`), mirroring `ImportReport.enqueuedForEncode`.
    public var enqueuedForEncode = 0

    /// Records that carried an explicit subject in the seed file and whose
    /// stored subject is that subject: written via
    /// `setSubjectRepresentation(import-v1)` by this call, or already stored
    /// by an earlier run.
    public var subjectsProvided = 0

    /// Records without a subject in the seed file — each is an ordinary
    /// subject-debt candidate for the AI backfill lane.
    public var subjectsDebt = 0

    /// Lowercase-hex SHA-256 of the seed file's exact input bytes, carried
    /// into the audit receipt so any estate is traceable to the seed file
    /// that built it.
    public var seedSha256 = ""

    /// Seed `record.id` → the drawer id of its row: minted by this call's
    /// capture, or the id an earlier run minted for a record already present.
    ///
    /// Drawer ids cannot be derived client-side: a record's lineage is
    /// deterministic (FNV-1a-128 of the record id) but `captureBatch` mints
    /// the drawer id fresh at insert, and no recall surface addresses a
    /// drawer by lineage. Without this map a caller that needs to address
    /// what it just imported has to re-discover each drawer by searching for
    /// its own content — which cannot be made exact, because ranking decides
    /// what comes back. The pipeline already builds this map to resolve fact
    /// and tunnel endpoints; carrying it out costs nothing.
    public var drawerIDByRecordID: [String: String] = [:]

    public init() {}
}
