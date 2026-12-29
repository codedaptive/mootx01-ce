// MemPalaceImportBudget — the running totals one MemPalace import is charged against.

/// The running totals for one import, charged as rows and bytes arrive.
///
/// A reference type on purpose: ONE budget is threaded through every read
/// of a single palace — both chroma collections, `tunnels.json`, and both
/// knowledge-graph tables — so `maxImportRows` and `maxMaterializedBytes`
/// are real totals for the import rather than a per-query allowance that
/// would silently multiply by the number of stores.
public final class MemPalaceImportBudget {

    /// The ceilings this budget enforces.
    public let limits: MemPalaceImportLimits

    /// Rows charged so far, across every store.
    public private(set) var rowsRead = 0

    /// Column-text bytes charged so far, across every store.
    public private(set) var bytesMaterialized = 0

    /// Progress-handler callbacks observed so far. Multiplied by the
    /// grain this is the virtual-machine step count; it is a class
    /// property rather than a local so the C progress callback (which
    /// receives only an opaque pointer) can reach it.
    var progressTicks = 0

    /// Set when the progress handler interrupted a query, so the caller
    /// can report the step limit by name instead of SQLite's generic
    /// "interrupted" diagnostic.
    var interruptedByStepLimit = false

    /// Start a fresh budget. Defaults to the shipping limits.
    public init(limits: MemPalaceImportLimits = .default) {
        self.limits = limits
    }

    /// Charge one row and its column bytes, or throw naming the limit
    /// that was crossed and the value observed when it was crossed.
    func chargeRow(byteCount: Int) throws {
        rowsRead += 1
        if rowsRead > limits.maxImportRows {
            throw VaultKitError.adapterError(
                "MemPalace import limit exceeded: read \(rowsRead) SQLite rows, over the "
                + "maxImportRows limit of \(limits.maxImportRows). The palace is larger than "
                + "this importer will materialize; raise MemPalaceImportLimits.maxImportRows "
                + "to import it.")
        }
        bytesMaterialized += byteCount
        if bytesMaterialized > limits.maxMaterializedBytes {
            throw VaultKitError.adapterError(
                "MemPalace import limit exceeded: materialized \(bytesMaterialized) bytes of "
                + "SQLite column text, over the maxMaterializedBytes limit of "
                + "\(limits.maxMaterializedBytes). Raise "
                + "MemPalaceImportLimits.maxMaterializedBytes to import this palace.")
        }
    }

    /// Charge a whole file read against `maxTunnelsJSONBytes`. Called
    /// with the size from the filesystem BEFORE the file is opened, so an
    /// oversized file is never read into memory at all.
    func chargeTunnelsFile(byteCount: Int, path: String) throws {
        if byteCount > limits.maxTunnelsJSONBytes {
            throw VaultKitError.adapterError(
                "MemPalace import limit exceeded: tunnels.json at \(path) is \(byteCount) "
                + "bytes, over the maxTunnelsJSONBytes limit of "
                + "\(limits.maxTunnelsJSONBytes). The file was not read. Raise "
                + "MemPalaceImportLimits.maxTunnelsJSONBytes to import this palace.")
        }
        bytesMaterialized += byteCount
        if bytesMaterialized > limits.maxMaterializedBytes {
            throw VaultKitError.adapterError(
                "MemPalace import limit exceeded: materialized \(bytesMaterialized) bytes "
                + "after reading tunnels.json at \(path), over the maxMaterializedBytes "
                + "limit of \(limits.maxMaterializedBytes).")
        }
    }

    /// The error for a query the progress handler interrupted, naming the
    /// step limit rather than surfacing SQLite's generic diagnostic.
    func stepLimitError() -> VaultKitError {
        VaultKitError.adapterError(
            "MemPalace import limit exceeded: a SQLite query ran past the maxSQLiteVMSteps "
            + "limit of \(limits.maxSQLiteVMSteps) virtual-machine steps and was "
            + "interrupted. The palace's database is degenerate or hostile — a query plan "
            + "that burns steps without returning rows. Raise "
            + "MemPalaceImportLimits.maxSQLiteVMSteps only if the palace is known good.")
    }
}
