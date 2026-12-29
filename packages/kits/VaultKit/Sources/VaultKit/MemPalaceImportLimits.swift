// ## Trust posture: the palace root is UNTRUSTED input
//
// A palace root is a directory handed to the importer from outside the
// estate. "The user chose it" covers a palace they were given, not only
// one they built — so its size and shape are an attacker-influenced
// input, not a fact this code may assume. Every importer read is therefore
// bounded by `MemPalaceImportLimits` and accounted against one
// `MemPalaceImportBudget` for the whole import: a maximum `tunnels.json`
// size checked BEFORE the file is opened, a maximum row count, a maximum
// total of materialized bytes, and a SQLite progress guard that abandons
// a query which burns virtual-machine steps without returning rows.
//
// The palace is opened read-only and never written, so the importer
// cannot mutate it and does not write outside the estate. Availability
// was the exposure these bounds close: before them the importer would
// read an oversized `tunnels.json`, every SQLite row, and every `NoteIR`
// into memory with no ceiling of any kind.
//
// One residual is worth knowing rather than assuming away: the adapter's
// queries run against an attacker-authored schema, so a palace that
// defines `embeddings` / `collections` / `entities` / `triples` as VIEWS
// executes its own SQL inside the importer's SQLite connection. Read-only blocks writes
// and no filesystem-reach function is enabled, which leaves SQLite's own
// parser surface plus availability — and the step budget bounds the
// availability half. `PRAGMA trusted_schema=OFF` would close the rest;
// it is deliberately NOT set on that connection (SQLiteReadOnly) because it changes how SQLite treats a
// foreign file and a real palace has never needed it. Do not upgrade
// this comment to "no confidentiality or integrity risk" without it.
//
// Every limit below fails, in `MemPalaceImportBudget`, with an error naming the limit AND the observed
// value, because an import that dies on an unexplained cap is worse than
// one that is slow.

/// The ceilings one MemPalace import may not cross.
///
/// Every value is a named constant with a documented default, and every
/// default is sized against a REAL palace (`~/.mempalace`) rather than
/// invented: 50,381 embeddings across 506,204 `embedding_metadata` rows,
/// 40,700,592 bytes of metadata values, ~8,850,000 SQLite virtual-machine
/// steps for the whole palace, and a 3,149-byte `tunnels.json`. Each constant
/// below states its headroom over that measurement. Defaults that reject a
/// real palace would be a broken feature rather than a control, so the
/// headroom is deliberate.
///
/// Every port carries identical values; divergent caps would let an import
/// succeed in one port and fail in the other.
public struct MemPalaceImportLimits: Sendable, Equatable {

    /// Maximum size of `tunnels.json`, checked BEFORE the file is read.
    ///
    /// Default 64 MiB against a measured 3,149 bytes — a 21,311x factor
    /// that looks extreme only because MemPalace writes one record per
    /// explicit cross-wing link, so the file is tiny in every real
    /// palace. 64 MiB still admits roughly 130,000 tunnel records at
    /// ~500 bytes each. The cap exists to reject a multi-gigabyte file
    /// before it is opened, not to be tight.
    public var maxTunnelsJSONBytes: Int

    /// Maximum SQLite rows read across the WHOLE import (both chroma
    /// collections plus both knowledge-graph tables), not per query.
    ///
    /// Default 20,000,000 against a measured 506,204 rows for the whole
    /// palace — a 39.5x factor. A palace would need roughly 2,000,000
    /// embeddings to reach it.
    public var maxImportRows: Int

    /// Maximum bytes of SQLite column text materialized across the whole
    /// import.
    ///
    /// Default 1 GiB against a measured 40,700,592 bytes — a 26.4x
    /// factor. This is the cap that actually bounds memory: the row
    /// count alone does not, because one row may carry an arbitrarily
    /// large text or blob value.
    public var maxMaterializedBytes: Int

    /// Maximum SQLite virtual-machine steps before a query is abandoned.
    ///
    /// Default 1,000,000,000 against a measured ~8,850,000 for the whole
    /// palace — a 113x factor, roughly 30-60 seconds of work at the
    /// measured throughput. This catches what the row and byte caps
    /// cannot: a corrupt or hostile database whose query plan degenerates
    /// (a missing index turning the metadata join into a nested loop) and
    /// burns instructions WITHOUT returning rows, so neither the row
    /// counter nor the byte counter ever advances.
    public var maxSQLiteVMSteps: Int

    /// SQLite virtual-machine steps between progress-handler callbacks.
    ///
    /// Default 1,000,000, which at the full step budget fires the handler
    /// about a thousand times — frequent enough to abandon a pathological
    /// query promptly, rare enough that the callback itself costs
    /// nothing measurable.
    public var sqliteProgressGrain: Int32

    /// Construct a limit set. The defaults are the measured-and-justified
    /// values documented on each property.
    public init(
        maxTunnelsJSONBytes: Int = 67_108_864,
        maxImportRows: Int = 20_000_000,
        maxMaterializedBytes: Int = 1_073_741_824,
        maxSQLiteVMSteps: Int = 1_000_000_000,
        sqliteProgressGrain: Int32 = 1_000_000
    ) {
        self.maxTunnelsJSONBytes = maxTunnelsJSONBytes
        self.maxImportRows = maxImportRows
        self.maxMaterializedBytes = maxMaterializedBytes
        self.maxSQLiteVMSteps = maxSQLiteVMSteps
        self.sqliteProgressGrain = sqliteProgressGrain
    }

    /// The shipping defaults.
    public static let `default` = MemPalaceImportLimits()
}
