import Foundation

public enum VaultKitError: Error, Equatable, Sendable, CustomStringConvertible {

    /// A `CorpusDocument` payload declared a `formatVersion` this build
    /// does not understand. Decoding is strict by design: an unknown
    /// version fails loudly with the offending value rather than
    /// best-effort parsing a shape this code has never seen.
    case unsupportedFormatVersion(Int)

    /// A vault adapter rejected the vault or a note within it (missing
    /// store, malformed file, unsupported direction).
    case adapterError(String)

    /// The JSON seed file handed to `JsonImportBridge.importSeed` failed to
    /// decode or validate: malformed JSON, a wrong `format_version`, a record
    /// missing `event_time`, an unknown key, and every other rule
    /// `JsonSeedFile.parse` enforces. The message names the first offending
    /// element. This is the CALLER's file to fix, so ARIA answers it as an
    /// `invalid_argument` refusal carrying the message. `adapterError` keeps
    /// the other import failures — a path that does not resolve, the on-disk
    /// byte ceiling, a lineage collision against the estate — which stay an
    /// availability refusal so paths and estate contents cannot be oracled.
    case seedFileInvalid(String)

    /// The exchange export's target path already has an entry of any kind: a
    /// file, a directory, or a symbolic link (live or broken, never followed).
    /// The export never replaces one: nothing was written or replaced. The
    /// payload is the target path.
    case exportTargetExists(String)

    /// Export aborted because the estate's corpus appears bricked: recall
    /// returned 0 drawers but raw storage contains at least one drawer row.
    /// The most common cause is a poison timestamp in a drawer row that the
    /// scan-resilience path skips but the COUNT(*) still sees. An empty
    /// export would be silent data loss, so it fails loud for repair first.
    ///
    /// - Parameters:
    ///   - drawerCount: raw row count from `COUNT(*)` on the drawers table
    ///   - reason: human-readable explanation of why the export was aborted
    case exportBrickedEstate(drawerCount: Int, reason: String)
}
