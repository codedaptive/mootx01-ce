// RowKeyDerivation.swift
//
// Deterministic, content-derived `RowKey` minting for single-column TEXT
// primary keys (LocusKit TEXT-PK federation HLC ordering). Composite primary
// keys derive theirs in `RowKeyDerivation+Composite.swift`, single `.int`
// primary keys in `RowKeyDerivation+Integer.swift`.
//
// Why this exists: `InMemoryStorage.resolveOrAllocateKey` and
// `SQLiteBackend.extractRowKey` each resolve a row's internal `RowKey` (a
// `UUID`, `RowKey.swift`) from the row's declared primary-key column. When
// that column is `.uuid`-typed the value itself is the key, identical across
// every spoke that writes the same logical row. When it is `.text`-typed
// (LocusKit's `drawers.id` / `kg_facts.id`, `LocusKitSchema+DrawersTable.swift:19`,
// `LocusKitSchema+KGFactsTable.swift:15`), a fresh random `UUID()` on each resolution gives two storage
// instances (two federation spokes) two unrelated `RowKey`s for the same
// logical row. ConvergenceKit's fieldLevelLWW/lastWriterWinsByHLC gates key
// their HLC bookkeeping (`_ck_sync_meta`/`_ck_sync_meta_cols`, `_fed_sync_meta*`)
// by this `RowKey`, so a mismatched key compares against a side-table entry
// unrelated to the edit being applied, and ordering degrades to pull-order
// instead of HLC-order (an older edit arriving later can clobber a newer one).
// Value-level dedup is unaffected: upsert's `conflictColumns` match on the PK
// value, not the `RowKey`. The problem is ordering only, never duplication.
//
// Derivation: the `RowKey` is derived from the PK's TEXT content, so every spoke
// resolves the same `RowKey` for the same PK value. The string is parsed as a
// UUID when possible (LocusKit's ids are UUID strings in current code paths);
// otherwise a stable UUID is derived from SHA-256 of the string. The non-UUID
// path also covers LocusKit's deterministic-id capability (`Drawer.id` /
// `KGFact.id` doc comments, `Drawer.swift:32-36`, `KGFact.swift:59-65`).
//
// SIBLING TO KEEP IN LOCKSTEP: this is a deliberate duplication (not a
// shared-package promotion, to avoid a new PersistenceKit→SubstrateKernel
// package dependency edge) of `Estate.deterministicUUID(from:)`
// (`LocusKit/Estate+MerkleRollupHelpers.swift:29`) and its Rust twin
// `deterministic_uuid` (`LocusKit/rust/src/merkle_rollup/deterministic_uuid.rs`), which
// in turn is byte-for-byte the same SHA-256 primitive as
// `SubstrateKernel.SHA256` (`SubstrateKernel/Sources/SubstrateKernel/
// SHA256.swift`) / `substrate_kernel::sha256::hash`
// (`SubstrateKernel/rust/src/sha256.rs`). Any change to the derivation
// algorithm (parse rule, hash function, version/variant bit placement) must
// be applied identically to ALL FOUR copies (this file with
// RowKeyDerivation+SHA256.swift, its Rust twin in
// `persistence_kit`, Estate+MerkleRollupHelpers.swift, merkle_rollup/deterministic_uuid.rs) or cross-spoke
// rowKey agreement breaks silently. The cross-port conformance gate is
// `RowKeyDerivationConformanceTests.swift::sharedVectorWidgetAlpha` /
// `sharedVectorSupersedesSlug` (PersistenceKitTests) and
// `row_key_derivation/tests.rs::shared_vector_*` (Rust) — both assert
// the same hardcoded vectors independently. `RowKeyDerivationAgreementTests`
// (LocusKit test target) gates that this function returns the same value
// the SQLite backend assigns as the RowKey of a matching row.
//
// SCOPE: `deterministicRowKey(from:)` covers single-column TEXT primary keys
// only, and is called ONLY as the `.text` fallback branch in each resolver
// cell. `.uuid`-typed PKs resolve to their value. A composite (multi-column)
// PK whose first column is not a UUID resolves through
// `compositeRowKey(primaryKey:values:)` (`RowKeyDerivation+Composite.swift`).
// A single-column PK declared `.int` resolves an integer value through
// `integerRowKey(_:)` (`RowKeyDerivation+Integer.swift`).

import Foundation
import MootProductIdentity
import OSLog

private let rowKeyDerivationLogger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "PersistenceKit.RowKeyDerivation")

/// Deterministic, content-derived `RowKey` minting for single-column TEXT
/// primary keys, for composite primary keys through
/// `compositeRowKey(primaryKey:values:)`, and for single `.int` primary keys
/// through `integerRowKey(_:)`. See file header for the rationale.
public enum RowKeyDerivation {

    /// The accepted UUID text (LOCUSKIT_SPEC B-7c): exactly 36 bytes,
    /// hyphenated, either letter case; nil for any other text. The one parser
    /// for a UUID read from text that becomes a row key, a lineage, or a
    /// merkle node id.
    ///
    /// The length check comes first because `UUID(uuidString:)` also accepts
    /// the hyphenated form followed by NUL and anything after it (Foundation
    /// reads up to the NUL). The Rust port's parser applies the same length
    /// check, so both ports accept exactly the same text.
    public static func uuid(fromText text: String) -> UUID? {
        text.utf8.count == 36 ? UUID(uuidString: text) : nil
    }

    /// Derive a deterministic `RowKey` (`UUID`) from a single-column TEXT
    /// primary-key value.
    ///
    /// **Contract** (four invariants that callers may rely on):
    ///
    /// 1. The returned value IS the `RowKey` the storage layer assigns to a
    ///    single-column TEXT-primary-key row carrying `stringId`, in every
    ///    backend (SQLite, InMemory, PostgreSQL). A caller that must reference
    ///    such a row from an audit event uses this function to obtain that
    ///    row's `rowId` without going through the storage layer. A composite
    ///    key's row uses `compositeRowKey(primaryKey:values:)` instead.
    ///
    /// 2. When `stringId` is UUID text (`uuid(fromText:)`: exactly 36 bytes,
    ///    hyphenated, either letter case), the function returns that UUID
    ///    unchanged — the caller does not need to pre-parse.
    ///
    /// 3. When `stringId` is not UUID text (including a hyphenated UUID
    ///    followed by NUL and a tail, which `UUID(uuidString:)` alone would
    ///    accept), the function derives a stable
    ///    UUID from SHA-256 of the string bytes (first 16 bytes, version nibble
    ///    set to 0x50, variant bits set to 0x80). The same input always
    ///    produces the same output across languages, machines, and time.
    ///
    /// 4. `stringId` must not be empty (fail-loud precondition). An empty
    ///    single-column TEXT PK value is a data-quality violation — every
    ///    caller writing a row MUST supply the PK value being written.
    ///    `assertionFailure` crashes DEBUG/test builds immediately; the
    ///    `OSLog` fault ensures RELEASE builds are never silent. The
    ///    random-`UUID()` fallback below executes ONLY for this already-
    ///    degenerate input — it is not the ordinary path and does not
    ///    reintroduce the ordering defect for any well-formed PK value.
    public static func deterministicRowKey(from stringId: String) -> RowKey {
        guard !stringId.isEmpty else {
            assertionFailure("RowKeyDerivation.deterministicRowKey: PK value must not be empty")
            rowKeyDerivationLogger.fault("deterministicRowKey called with an empty single-column TEXT PK value — this indicates a caller bug, not a legitimate absent-PK case")
            return UUID()
        }
        if let uuid = uuid(fromText: stringId) {
            return uuid
        }
        return rowKey(fromDigest: SHA256.hash(Array(stringId.utf8)))
    }
}
