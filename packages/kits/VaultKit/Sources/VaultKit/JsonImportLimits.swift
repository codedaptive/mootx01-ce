// MARK: - Limits

/// Ceilings enforced on an untrusted seed file — the `MemPalaceImportLimits`
/// pattern applied to the JSON lane. ONE budget covers the whole import:
/// the byte ceiling is charged from the filesystem size BEFORE the file is
/// read into memory, and the row ceiling is the total across records, facts,
/// and tunnels (not a fresh allowance per section).
public struct JsonImportLimits: Sendable, Equatable {

    /// Maximum seed-file size in bytes. Checked against the on-disk size
    /// before the file is opened, so an oversized file is never read.
    /// Default 512 MiB: comfortably above the largest benchmark seed
    /// (~100 MB) while still refusing a runaway or hostile file.
    public var maxSeedFileBytes: Int

    /// Maximum total element count (records + facts + tunnels). Default
    /// 2,000,000 — an order of magnitude above the largest benchmark seed,
    /// same "totals for the import" intent as `MemPalaceImportLimits.maxRows`.
    public var maxRows: Int

    public init(
        maxSeedFileBytes: Int = 512 * 1024 * 1024,
        maxRows: Int = 2_000_000
    ) {
        self.maxSeedFileBytes = maxSeedFileBytes
        self.maxRows = maxRows
    }

    /// The shipping ceilings.
    public static let `default` = JsonImportLimits()
}
