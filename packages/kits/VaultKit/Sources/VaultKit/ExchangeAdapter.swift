import Foundation

// Programmatic-tool adapter for the external memory-tool JSON export (the MOOT
// exchange format v1), in both directions: `toIR`/`decode` read it into the
// canonical `NoteIR`, and `fromIR`/`encode` write `NoteIR` back out as the
// tool's export document. This adapter is the single owner of the export codec.
// Mass import is adapter → `VaultBridge.importVault`, and mass export is
// `VaultBridge.export` → adapter, which applies the privacy-tier rules and writes
// the audit receipt BEFORE the adapter sees the notes.
//
// Adapters are pure transforms (`tool format ⇄ NoteIR`): no process
// spawning, no network I/O. `toIR`/`fromIR` touch the filesystem only to
// read/write the export file the caller points at; `decode(_:)` and
// `encode(_:)` are the pure byte-level transforms ARIA_MCP uses when the
// export rides the wire instead of disk.

/// Decodes the external memory-tool JSON export into `[NoteIR]`, and
/// encodes `[NoteIR]` back into the same export shape.
///
/// Export shape (minimal documented form, extended-field keys optional):
///
/// ```json
/// {
///   "name": String,
///   "entries": [
///     {
///       "id": String,                       // → stableSourceKey
///       "content": String,                  // → body (one markdown block)
///       "tags": [String]?,                  // → tags ([] when absent)
///       "facts": [FactIR]?,                 // → facts ([] when absent)
///       "pathComponents": [String]?,        // → pathComponents ([] when absent)
///       "scope": {String: String}?,         // → scope ([:] when absent)
///       "kind": String?                     // → kind ("note" when absent)
///     }
///   ]
/// }
/// ```
///
/// `id` and `content` are required per entry; `name` is required at the
/// top level. The extended full-fidelity fields are populated when the export
/// carries them and land their documented defaults when it does not, so both
/// legacy flat exports and full-fidelity exports decode through the same path.
///
/// Both sides ship: `toIR`/`decode` read, and `fromIR`/`encode` write
/// (programmatic export under data-movement privacy tiers). Write-side output
/// is canonical and deterministic; see `encode(_:)` for the canonical-form
/// contract and the list of `NoteIR` fields the export format cannot carry.
public struct ExchangeAdapter: VaultAdapter {

    public init() {}
}
