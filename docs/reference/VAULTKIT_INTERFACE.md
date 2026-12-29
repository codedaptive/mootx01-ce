---
title: VaultKit Interface
version: 13.0.1
status: active
spec_type: kit
authors: MOOTx01 maintainers
date: 2026-12-28
description: "Public interface contract for VaultKit: bidirectional bridge between a MOOTx01 estate and human-readable Markdown vaults, programmatic exchange formats, MemPalace, and JSON seed files, plus the outbound MemPalace pump and the Swift resident vault sync, with the Swift/Rust concordance."
relates_to:
  - docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#62-note-identity-and-import-semantics
  - docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#61-ownership-and-trust-posture
  - docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#63-export-scope-and-drift
  - docs/reference/GENIUSLOCUSKIT_INTERFACE.md
  - docs/reference/LOCUSKIT_INTERFACE.md
---

# VaultKit Interface

VaultKit bridges a MOOTx01 estate to a human-readable Markdown vault in both
directions. The substrate stays authoritative; the vault is a projection
(export) or an external source (import). Obsidian is the first adapter,
behind a modular `VaultAdapter` seam.

## Layer

VaultKit sits **above** GeniusLocusKit. It consumes the GLK verb surface
and LocusKit value types through their public products only. It modifies
no substrate primitive, schema, bitmap, or enum. Two named exceptions reach
below GLK (VAULTKIT_SPEC § 3, I-1): `VaultClassMarker.backfill` takes a
PersistenceKit `Storage` for the upgrade backfill, and the MemPalace
readers open the palace's foreign SQLite files read-only.

## Public types

### `NoteIR` (+ `Block`, `WikiLink`, `SourceRef`, `OccurredAt`, `FactIR`)

The language-neutral intermediate representation. All `Codable`, flat,
no Swift-only boundary types: so a future non-Swift producer emits the
same IR with a mechanical port. `Block.kind` is an open string vocabulary.

```swift
public struct NoteIR: Codable, Sendable, Equatable {
    public var stableSourceKey: String
    public var body: [Block]
    public var frontmatter: [String: String]
    public var links: [WikiLink]
    public var tags: [String]
    public var originalPath: String
    public var originDate: OccurredAt?
    public var source: SourceRef?
    /// Stable substrate lineage UUID from the `moot_id` frontmatter key.
    /// When present, used as the lineageID on re-import instead of FNV(stableSourceKey),
    /// making the note's identity rename-safe. Set on export by DrawerMapping.noteIR;
    /// parsed on import by ObsidianAdapter. Carries drawer.lineageID (the STABLE UUID,
    /// not drawer.id which supersession re-mints).
    public var mootID: UUID?
    /// Full-fidelity fields (the data-movement contract Decision 1). All defaulted;
    /// JSON serialized before the extension decodes with these defaults.
    public var facts: [FactIR]            // default []
    public var pathComponents: [String]   // default [] — full hierarchy, ancestor → leaf; authoritative over originalPath (the joined back-compat view)
    public var scope: [String: String]    // default [:] — tool-defined namespace ids (per-user / per-agent / per-session); empty for Obsidian
    public var kind: String               // default "note" — open vocabulary; well-known: "note", "fact", "journal"
    public var flattenedBody: String { get }
}
```

### `FactIR`

One subject / predicate / object assertion riding a note: a KG fact in
the substrate, a graph relation in programmatic external memory tools.
Mapping facts to substrate nouns is adapter/bridge territory;
the IR guarantees no fact is lost in transit.

```swift
public struct FactIR: Codable, Sendable, Equatable {
    public var subject: String
    public var predicate: String
    public var object: String
    public var validFrom: String?    // ISO8601, consistent with OccurredAt; nil = valid since unknown/always
    public var validTo: String?      // ISO8601; nil = still valid / no recorded end
    public var confidence: Double?   // producer-reported, [0, 1]; nil = unscored
}
```

### `CorpusDocument` + `VaultKitError` (Swift)

THE versioned canonical interchange JSON per the data-movement contract Decision 1: the
serialized form of a corpus; the JSON is the payload, never a per-tool
mapping DSL.

```swift
public enum VaultKitError: Error, Equatable, Sendable, CustomStringConvertible {
    case unsupportedFormatVersion(Int)                          // Rust: UnsupportedFormatVersion(i64)
    case adapterError(String)                                   // Rust: AdapterError(String)
    case seedFileInvalid(String)                                // Rust: SeedFileInvalid(String)
    case exportBrickedEstate(drawerCount: Int, reason: String)  // Rust: ExportBrickedEstate { drawer_count: usize, reason: String }
    case exportTargetExists(String)                             // Rust: ExportTargetExists(String)
}
extension VaultKitError: LocalizedError { public var errorDescription: String? }  // returns description
// exportTargetExists: the exchange export's target path already has an entry; the
// payload is the path (Rust: its display string). Rust Display is
// "VaultKit export target already exists: {path}".
// Swift VaultKitError conforms to CustomStringConvertible and LocalizedError:
// `description` and `errorDescription` are the Rust Display text for the five shared
// cases (`rust/src/error/vault_kit_error_display.rs`), so `\(error)`,
// `String(describing:)` and `localizedDescription` print it. The text is pinned for
// both ports by
// `packages/kits/VaultKit/Tests/VaultKitTests/Fixtures/vault_kit_error_text_vectors.json`.
// Equatable is synthesized.
// Rust only: Io(std::io::Error), I5Violation(String), VerbError(String),
// StorageFailure { verb: String, class: persistence_kit::StorageErrorClass, reason: String },
// Serialization(String), SqliteInitializeRefused(persistence_kit::StorageError).
// StorageFailure carries the verb that failed, the estate storage's error class and the
// reason text. Display: "VaultKit storage failure: verb '<verb>' failed (<class>): <reason>".
// VerbError stays for failures with no class.
// SqliteInitializeRefused carries a PersistenceKit SQLite initialisation refusal
// unchanged: rc is kept, Display is the StorageError's Display verbatim, and
// source() is the StorageError. Triggers and recovery: VAULTKIT_SPEC.md § 6.

public struct CorpusDocument: Codable, Sendable, Equatable {
    public static let currentFormatVersion = 1
    public var formatVersion: Int
    public var name: String
    public var notes: [NoteIR]
    public init(name: String, notes: [NoteIR])      // stamps currentFormatVersion
    public func canonicalJSON() throws -> Data       // deterministic canonical encode
    public static func decode(_ data: Data) throws -> CorpusDocument  // strict versioned decode
}
```

**formatVersion policy.** Decode is strict: `formatVersion` is read FIRST
and any value other than `currentFormatVersion` throws
`VaultKitError.unsupportedFormatVersion(n)` before any note is parsed,
never silent best-effort decoding of an unknown shape. Bumping the
version requires a deliberate, versioned interface and conformance update; the
shapes are frozen within a format version. Decoding a
pre-extension `NoteIR` JSON (no `facts`/`pathComponents`/`scope`/`kind`
keys) succeeds with the documented defaults.

**Canonical form (cross-language byte-equality contract).** Object keys
sorted ascending; compact output; forward slashes unescaped; optional
fields omit their key when nil; the four full-fidelity fields always
serialize, even when empty; `mootID` serializes as the uppercase
hyphenated UUID string. Swift: `JSONEncoder` with
`[.sortedKeys, .withoutEscapingSlashes]`. Rust: serialize through
`serde_json::Value` (BTree-backed map → sorted keys). A shared golden
corpus-document fixture is exercised byte-for-byte by both test suites.

### `VaultExportScope`

Controls which drawers are included in an export. Mirrors LocusKit `Filter` chains.
Default is `.exportable` (CAND-032): only drawers explicitly marked exportable, so a
disk export never writes non-exportable or private rows. `.believed` is an explicit opt-in
that fixes the old confirmed-drop bug present when the filter was hard-coded to `.unconfirmed`.

**Privacy-tier semantics (the data-movement contract Decision 2).** Sensitivity is NOT part
of any scope's `filterChain`: the bulk channel enforces the tier rules by
partition so drawer exclusions are counted, never silent; a KG fact dropped by the tier rules is not counted. Secret tier never rides
bulk export under any scope. Private tier (`.restricted`) is excluded by
default; only the explicit `.believedIncludingPrivate` opt-in includes it
(`includesPrivateTier == true`). Normal tier (`.normal` + `.elevated`)
exports freely. `DrawerMapping.export` appends `.sensitivityAtMost(.secret)`
to the chain so the recall evaluator's implicit `.normal` ceiling is
suppressed and every tier is visible for the partition. The owner-key
ceremony that will gate selecting `.believedIncludingPrivate` is
access-surface work; the scope is its enforcement hook.

```swift
public enum VaultExportScope: String, Sendable, CaseIterable {
    case believed    // [.currentlyBelieve, .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly]),
                     //  .any([.trustworthy, .requiresConfirmation])]
    case believedIncludingPrivate = "believed-including-private"
                     // believed's chain; private tier admitted by the partition
    case exportable  // [.exportable, .currentlyBelieve, .any([.userConfirmed, .unconfirmed, .automatedConfirmedOnly])] — DEFAULT (CAND-032)
    case confirmed   // [.userConfirmed, .currentlyBelieve]
    case unconfirmed // [.unconfirmed, .currentlyBelieve] — the old hard-coded behavior
    public var includesPrivateTier: Bool { get }  // true only for .believedIncludingPrivate
    public var filterChain: [Filter] { get }
}
```

### `VaultProgress`

Progress callback for vault import/export operations: fired every 100 items and at the
final item with `(processed, total)`. Passed as an optional trailing parameter on the
`VaultBridge` methods and on `VaultAdapter.fromIR(_:to:progress:)`.

```swift
public typealias VaultProgress = @Sendable (Int, Int) -> Void
```

```rust
// Rust
pub type VaultProgress<'a> = dyn Fn(usize, usize) + Send + Sync + 'a;
```

### `VaultAdapter` (protocol)

```swift
public protocol VaultAdapter: Sendable {
    func toIR(vaultURL: URL) throws -> [NoteIR]
    /// Read restricted to selected vault-relative paths. Default extension
    /// reads everything and filters; adapters that can narrow the read itself
    /// override it so an unselected note is never read or parsed. `nil` reads
    /// the whole vault.
    func toIR(vaultURL: URL, includingPaths: Set<String>?) throws -> [NoteIR]
    func fromIR(_ notes: [NoteIR], to vaultURL: URL) throws
    /// Write with optional per-item progress. Default extension delegates to
    /// `fromIR(_:to:)` and ignores the closure; adapters that support real
    /// per-item callbacks provide their own implementation.
    func fromIR(_ notes: [NoteIR], to vaultURL: URL, progress: VaultProgress?) throws
}
```

### `ObsidianAdapter: VaultAdapter`

Markdown/YAML/wikilink/tag ⇄ `NoteIR`. One `.md` file → one `NoteIR`.
Round-trip safe: `toIR(fromIR(x)) == x` for Obsidian-representable fields.

**OKF v0.1 superset (default mode).** In default mode (`pureObsidianLinks = false`
/ `pure_obsidian_links: false`) the adapter emits output that is a valid OKF v0.1
document AND readable by Obsidian:

- **`type:` frontmatter key** (OKF's only required field): derived deterministically
  from `NoteIR.kind`, `"note"→"Note"`, `"fact"→"Fact"`, `"journal"→"Journal"`,
  else the kind with its first character uppercased. An existing `type:` frontmatter
  key from the producer is preserved.
- **Standard-md relationship links**: `[alias](relpath.md)` instead of `[[wikilinks]]`.
  The target name is resolved from a `name → stableSourceKey` map built from the
  full `notes` slice passed to `fromIR`; the vault-relative path is computed
  relative to the emitting note's folder. Unresolvable targets fall back to
  `[target](slug.md)`: never a dangling `[[ ]]`.
- **Frontmatter `tags:` array**: `tags: [a, b, c]` emitted in addition to any
  inline `#tag` tokens already in the body, OKF consumers read the frontmatter
  form; Obsidian reads both.
- **`index.md` per folder**: a minimal OKF progressive-disclosure index listing
  child notes as standard-md links. `toIR` / `to_ir` **skips** any `.md` file
  whose name, with every trailing `.md` removed, is `index` or `log`
  (`index.md`, `log.md`, and also `index.md.md` and `log.md.md`), and any file or
  folder whose first Unicode scalar is `.`, so they never import as spurious
  notes. Both ports apply these name tests per Unicode scalar and over the
  name's bytes, so a combining or prepend mark changes nothing.

**Pure-Obsidian mode (`pureObsidianLinks = true` / `pure_obsidian_links: true`).**
Emits literal `[[Target]]` / `[[Target|Alias]]` wikilinks (legacy behaviour). The
`type:` and frontmatter `tags:` keys are still emitted in both modes: they are
harmless to Obsidian and required for OKF.

```swift
public struct ObsidianAdapter: VaultAdapter {
    public let pureObsidianLinks: Bool
    public init()                              // default: pureObsidianLinks = false
    public init(pureObsidianLinks: Bool)       // explicit control
    // internal OKF helpers
    static func okfType(from kind: String) -> String   // "note"→"Note" etc.
    static func parseAllLinks(in body: String) -> [WikiLink]   // wikilinks ∪ standard-md links
    static func parseStandardMDLinks(in body: String) -> [WikiLink]
    static func relativeMDPath(from sourceFolder: String, to targetPath: String) -> String
}
```

```rust
// Rust: vault_kit::obsidian_adapter
pub struct ObsidianAdapter {
    pub pure_obsidian_links: bool,
}
impl ObsidianAdapter {
    pub fn new() -> Self           // default: pure_obsidian_links = false
    pub fn with_options(pure_obsidian_links: bool) -> Self
}
// helpers
pub(crate) fn okf_type(kind: &str) -> String
pub(crate) fn parse_all_links(body: &str) -> Vec<WikiLink>
pub(crate) fn parse_standard_md_links(body: &str) -> Vec<WikiLink>
fn relative_md_path(source_folder: &str, target_path: &str) -> String
```

**Skip rule.** `toIR` / `to_ir` skips any `.md` file whose stem is `"index"` or
`"log"`. These are OKF navigation / diary files emitted by `fromIR` / `from_ir`
and must not round-trip as notes.

**Round-trip contract per mode.**
- Default OKF mode: link *targets* survive the round-trip (raw encoding may change
  wikilink → standard-md → back, but `WikiLink.target` is preserved).
- Pure-Obsidian mode: full `WikiLink` equality holds (body bytes are stable).
- Both modes: `type:`, frontmatter `tags:`, and all existing frontmatter keys survive.

### `ExchangeAdapter: VaultAdapter` + `ExchangeExport` (read + write)

The first programmatic-tool adapter (the data-movement contract Decision 1), both
directions. Decodes the external memory-tool JSON export
`{ name, entries: [{ id, content, tags?, facts?, pathComponents?, scope?, kind? }] }`
into `[NoteIR]` on the full-fidelity IR: `id` → `stableSourceKey`,
`content` → one `"markdown"` body block, `tags` → `tags`, extended
fields populated when present and defaulted when absent. Notes are
sorted by `stableSourceKey` (the `VaultAdapter` deterministic-order
contract). For this adapter the "vault" is the export FILE, not a
directory.

```swift
public struct ExchangeExport: Sendable, Equatable {
    public let name: String        // corpus-level metadata from the export
    public let notes: [NoteIR]
}

public struct ExchangeAdapter: VaultAdapter {
    public init()
    public func toIR(vaultURL: URL) throws -> [NoteIR]          // reads the export file
    public func decode(_ data: Data) throws -> ExchangeExport   // pure transform (wire path, read)
    public func fromIR(_ notes: [NoteIR], to vaultURL: URL) throws       // writes the export file
    public func encode(_ export: ExchangeExport) throws -> Data  // pure transform (wire path, write)
}
```

**Write side (the exit promise).** Per the data-movement contract Decision 4
gold item 7 ("programmatic export-my-data: exit promise real in both
forms"), the human-form exit is the Obsidian projection and the
programmatic form is this adapter's `fromIR`: a user can produce a
faithful, tier-respecting export document of their estate in the
external tool's own format, in both languages, with audit receipts.
`encode` is the canonical inverse of `decode`: `decode(encode(x)) == x`
for format-representable notes, and `encode(decode(bytes))` is
idempotent (byte-stable re-encode). Canonical form follows the
`CorpusDocument` conventions: entries sorted ascending by `id`, object
keys sorted, compact output, slashes unescaped, with one addition:
extended entry keys (`tags`/`facts`/`pathComponents`/`scope`/`kind`)
are omitted at their documented `NoteIR` defaults, so a legacy flat
note re-encodes in the legacy flat shape. A shared canonical-encode
fixture (the canonical encode of the golden fixture) is asserted
byte-for-byte by both suites.

The `VaultAdapter` protocol carries no corpus name, so `fromIR` derives
the document's `name` from the destination filename without its
extension (`…/my-estate.json` → `"my-estate"`); callers needing an
explicit name use `encode` with a `ExchangeExport`. Intermediate
directories are created as needed.

`fromIR` / `from_ir` create the export file exclusively and never replace
an entry. Any entry already at the destination (a file, a directory, or a
symbolic link, live or broken) is refused with
`exportTargetExists(path)` / `ExportTargetExists(path)` and left untouched;
a link is never followed. A link is refused by a no-follow check before
the stage is written and again right before publishing. Any other entry is
refused by the publish step itself (a hard link of the owner-only stage file
to the destination, which fails on an existing entry), so an entry that
appears after the check is refused too; no stage file is left behind. On
a filesystem without hard links the destination is created exclusively
(`O_EXCL`, Windows `CREATE_NEW`) and written in place, with the same
refusal. A caller exporting again to the same path removes or renames the
earlier file first.

Fields the export format cannot carry (never silently dropped: this is
the documented enumeration, mirrored in the `encode` doc comments):
`frontmatter`, `links`, `originDate`, `source`, `mootID`, and `body`
block structure (`content` is the flattened body; blocks collapse to one
`"markdown"` block on re-read, non-`"markdown"` kinds not preserved).
`originalPath` is derived, not lost: it re-materializes as
`pathComponents.joined(separator: "/")` on decode.

The adapter is a pure transform of exactly the notes handed in: tier
filtering and audit receipts happen upstream in `VaultBridge.export`
before the adapter sees notes, the write side never
re-implements tier logic.

### `MemPalaceChromaAdapter: VaultAdapter` (MemPalace direct import)

The direct MemPalace → MOOTx01 importer. Reads ALL THREE MemPalace
stores under one palace root (`~/.mempalace`) **read-only**
(`SQLITE_OPEN_READONLY`; the palace is never written) and maps every
field into `NoteIR`: full fidelity, nothing dropped; anything without
a native `NoteIR` home rides `frontmatter` verbatim (keys un-prefixed).

```swift
public struct MemPalaceChromaAdapter: VaultAdapter {
    public var drawersCollection: String   // default "mempalace_drawers"
    public var closetsCollection: String   // default "mempalace_closets"
    public var limits: MemPalaceImportLimits   // default .default
    public init(drawersCollection: String = "mempalace_drawers",
                closetsCollection: String = "mempalace_closets",
                limits: MemPalaceImportLimits = .default)
    /// vaultURL = the PALACE ROOT directory (e.g. ~/.mempalace)
    public func toIR(vaultURL: URL) throws -> [NoteIR]
    /// Always throws VaultKitError.adapterError — MemPalace is a source,
    /// never a destination (writes go through MemPalace itself).
    public func fromIR(_ notes: [NoteIR], to vaultURL: URL) throws
}
```

**Import bounds: the palace root is UNTRUSTED input.** A palace root is
a directory handed to the importer from outside the estate; "the user
chose it" covers a palace they were given, not only one they built. Its
size is therefore an attacker-influenced input. Every read is bounded and
accounted against ONE `MemPalaceImportBudget` per import, so the row and
byte ceilings are totals for the import rather than a fresh allowance per
store. `PalaceBridge` carries the same `limits` property and enforces the
same ceilings on the direct-import path.

```swift
public struct MemPalaceImportLimits: Sendable, Equatable {
    public var maxTunnelsJSONBytes: Int   // default 67_108_864 (64 MiB)
    public var maxImportRows: Int         // default 20_000_000
    public var maxMaterializedBytes: Int  // default 1_073_741_824 (1 GiB)
    public var maxSQLiteVMSteps: Int      // default 1_000_000_000
    public var sqliteProgressGrain: Int32 // default 1_000_000
    public init(maxTunnelsJSONBytes: Int = 67_108_864,
                maxImportRows: Int = 20_000_000,
                maxMaterializedBytes: Int = 1_073_741_824,
                maxSQLiteVMSteps: Int = 1_000_000_000,
                sqliteProgressGrain: Int32 = 1_000_000)
    public static let `default`: MemPalaceImportLimits
}

/// One import's running totals against its limits. Created once per
/// import and charged by every store read, so rows and bytes are totals.
public final class MemPalaceImportBudget {
    public let limits: MemPalaceImportLimits
    public private(set) var rowsRead: Int
    public private(set) var bytesMaterialized: Int
    public init(limits: MemPalaceImportLimits = .default)
    // internal: chargeRow(byteCount:), chargeTunnelsFile(byteCount:path:), stepLimitError()
}
```

```rust
// Rust: vault_kit::mem_palace_chroma_adapter
pub const MAX_TUNNELS_JSON_BYTES: usize = 67_108_864;
pub const MAX_IMPORT_ROWS: usize = 20_000_000;
pub const MAX_MATERIALIZED_BYTES: usize = 1_073_741_824;
pub const MAX_SQLITE_VM_STEPS: usize = 1_000_000_000;
pub const SQLITE_PROGRESS_GRAIN: usize = 1_000_000;
pub struct MemPalaceImportLimits {          // Default = the five constants above
    pub max_tunnels_json_bytes: usize,
    pub max_import_rows: usize,
    pub max_materialized_bytes: usize,
    pub max_sqlite_vm_steps: usize,
    pub sqlite_progress_grain: usize,
}
pub struct MemPalaceImportBudget { /* private fields */ }   // Default = new(MemPalaceImportLimits::default())
impl MemPalaceImportBudget {
    pub fn new(limits: MemPalaceImportLimits) -> Self
    pub fn limits(&self) -> MemPalaceImportLimits
    pub fn install_progress_guard(&self, conn: &mut Connection) -> Result<(), VaultKitError>
    pub fn vm_step_limit_exceeded(&self) -> bool
    pub fn charge_row(&mut self, byte_count: usize) -> Result<(), VaultKitError>
    pub fn charge_tunnels_file(&mut self, byte_count: usize, path: &Path) -> Result<(), VaultKitError>
    pub fn step_limit_error(&self) -> VaultKitError
    pub fn map_sql_error(&self, context: &str, e: rusqlite::Error) -> VaultKitError
}
pub struct MemPalaceChromaAdapter {         // Default / new(): the Swift defaults
    pub drawers_collection: String,
    pub closets_collection: String,
    pub limits: MemPalaceImportLimits,
}
```

The budget's charging methods are internal in Swift and public in Rust;
Swift exposes the running totals (`rowsRead`, `bytesMaterialized`), Rust
does not.

| Limit | Swift | Rust | Default | Measured on a real palace | Headroom |
|---|---|---|---|---|---|
| `tunnels.json` max bytes, checked BEFORE the file is opened | `maxTunnelsJSONBytes` | `MAX_TUNNELS_JSON_BYTES` | 64 MiB | 3,149 B | 21,311x |
| Max SQLite rows across the whole import | `maxImportRows` | `MAX_IMPORT_ROWS` | 20,000,000 | 506,204 | 39.5x |
| Max column-text bytes materialized | `maxMaterializedBytes` | `MAX_MATERIALIZED_BYTES` | 1 GiB | 40,700,592 B | 26.4x |
| SQLite virtual-machine step budget | `maxSQLiteVMSteps` | `MAX_SQLITE_VM_STEPS` | 1,000,000,000 | ~8,850,000 | 113x |
| Steps between progress callbacks | `sqliteProgressGrain` | `SQLITE_PROGRESS_GRAIN` | 1,000,000 | n/a | n/a |

The step budget is enforced by a SQLite progress handler
(`sqlite3_progress_handler` in Swift, `Connection::progress_handler` in
Rust) so a query whose plan degenerates (burning instructions WITHOUT
returning rows, where neither the row nor the byte counter advances) is
abandoned rather than run to completion.

Every breach surfaces as `VaultKitError.adapterError` /
`VaultKitError::AdapterError` naming **both the limit and the observed
value**; an import that dies on an unexplained cap is worse than one that
is slow. The `tunnels.json` size is taken from the filesystem before the
file is opened, so an oversized file is never read into memory. The
default VALUES are identical in both ports and asserted literally in both
test suites: divergent caps would mean an import that succeeds in one port
and fails in the other.

Palace layout read: `palace/chroma.sqlite3` (required: ChromaDB;
collections → METADATA segment → `embeddings` ⨝ `embedding_metadata`),
`tunnels.json` (optional; absent == empty, MemPalace `_load_tunnels`
semantics), `knowledge_graph.sqlite3` (optional; tables `entities`,
`triples`). Output sorted by `stableSourceKey` UTF-8 bytes.

**Field → NoteIR mapping (the complete contract; normative copy in the
Swift adapter header, implemented identically by the Rust port):**

| Store / field | NoteIR home |
|---|---|
| chroma `embedding_id` | `stableSourceKey` (raw, un-namespaced) |
| chroma `chroma:document` | `body` (single `"markdown"` block) |
| chroma `wing` / `hall` / `room` | `frontmatter` verbatim + `pathComponents` (in order, present components only); joined `"/"` → `originalPath` |
| chroma `filed_at` | `frontmatter["filed_at"]` verbatim + `originDate` (normalized, naive == UTC, fraction → milliseconds) |
| chroma `date` (diary) | `frontmatter["date"]` verbatim (+ `originDate` fallback) |
| chroma `source_file` | `frontmatter["source_file"]` + `source` (`SourceRef`, empty `contentHash`: MemPalace records no hash) |
| chroma `source_mtime` / `chunk_index` / `drawer_count` / `normalize_version` | `frontmatter[...]`: stringified BY SQLITE (`CAST(... AS TEXT)`), the cross-port float-determinism anchor |
| chroma `added_by` / `agent` / `topic` / `type` | `frontmatter[...]` verbatim |
| chroma `entities` (`"A;B;C"`) | `frontmatter["entities"]` verbatim + one `FactIR` per name: `(entity, "mentioned_in", embedding_id)` |
| chroma: any other metadata key | `frontmatter[key]` verbatim (unknown keys ride through) |
| chroma collection membership | `kind`: `"closet_summary"` (closets collection) / `"diary_entry"` (`type=diary_entry`) / `"drawer"` |
| tunnel `id` | `stableSourceKey` |
| tunnel `label` | `body` + `links[0].raw` (endpoint-rendered fallback when empty, I-5) |
| tunnel `target.wing/room` | `links[0].target = "<wing>/<room>"` + `frontmatter["target_wing"/"target_room"]` |
| tunnel `source.wing/room` | `pathComponents` + `frontmatter["source_wing"/"source_room"]` |
| tunnel `created_at` | `frontmatter["created_at"]` verbatim + `originDate`; `kind = "tunnel"` |
| KG entity `id` / `name` / `type` / `properties` / `created_at` | `stableSourceKey` / `body` (+`frontmatter["name"]`) / `frontmatter` verbatim / `originDate`; `kind = "kg_entity"`, placed `knowledge_graph/entities` |
| KG triple `subject`/`predicate`/`object`/`valid_from`/`valid_to`/`confidence` | `facts[0]` (`FactIR`; validity strings verbatim) + body `"s p o"`; `kind = "kg_triple"`, placed `knowledge_graph/triples` |
| KG triple `source_closet`/`source_file`/`source_drawer_id`/`adapter_name`/`extracted_at` | `frontmatter[...]` verbatim (non-NULL only); `source_file` also → `source`; `extracted_at` → `originDate` |

A KG entity or triple whose `id` is empty or NULL (NULL reads as the empty
string) yields a note with an empty `stableSourceKey`. `importNotes` /
`import_notes` refuses such a `kg_entity` / `kg_triple` note from any adapter
and counts it in `itemsSkipped` / `items_skipped`.

Timestamp normalization (`canonicalISO8601(fromMemPalace:)` /
`canonical_iso8601_from_mem_palace`) is a pure string transform of the
four MemPalace shapes (naive microseconds, `+00:00` offset, SQLite
`CURRENT_TIMESTAMP`, date-only) to LocusKit's canonical
`YYYY-MM-DDTHH:MM:SS.fffZ`; non-UTC offsets yield no `originDate` (the
verbatim string stays in frontmatter: nothing lost).

A shared fixture palace is asserted identically by both suites; a
guarded integration test in each suite reads the real `~/.mempalace`
when present.

### Palace exchange: outbound pump (`PalacePump` + the four-noun surface)

VaultKit is the canonical home for MemPalace exchange **with fidelity**, in
both directions (the Palace pump contract). The reverse
direction is `MemPalaceChromaAdapter` (above); the outbound direction is
`PalacePump` and its supporting types. The pump moves the WHOLE mootx01 data
model (drawers, tunnels, KG facts, diary entries) into a live MemPalace MCP
server, one item at a time, verified by read-back, paced, and resumable.

**The read seam.** VaultKit sits above GeniusLocusKit and does NOT read the
four nouns itself (that would invert the layering). The caller reads each noun
through GLK's public verbs and projects it to a `PalaceItem`: a noun
discriminator plus a native-field / envelope-field split. The caller injects
the `[PalaceItem]` stream into the pump; the pump owns the wire format.
`NoteIR` remains the drawer/Obsidian IR; `PalaceItem` is the generic
four-noun pump carrier.

**One versioned envelope.** Whatever a noun's MemPalace tool cannot carry
natively rides `PalacePayloadEnvelope` under a single fenced, versioned marker
`<!-- MOOT-ENVELOPE v1 … MOOT-ENVELOPE -->`. The body (drawer content, diary
entry, tunnel label) stays above the marker so MemPalace search still indexes
real prose; the unmappable fields are canonical JSON (sorted keys, no slash
escaping) so the Swift and Rust ports emit byte-identical envelopes. An empty
field map emits no envelope. `decode` refuses an unknown version rather than
silently dropping fields.

**Per-noun mapping (`PalacePumpMapping.call(for:)`).** Each noun maps to its
MemPalace write tool with the envelope folded into the tool's text-bearing arg:

| Noun | Tool | Native args | Envelope rides | Read-back verify |
|---|---|---|---|---|
| drawer | `mempalace_add_drawer` | wing, room, content, added_by | `content` (after body) | `get_drawer(drawer_id)`: id + body |
| tunnel | `mempalace_create_tunnel` | the four endpoints (+ drawer-id endpoints) | `label` (after human label) | `list_tunnels(wing)`: id present |
| KG fact | `mempalace_kg_add` | subject, predicate, object, valid_from | `source_closet` (unbounded) | `kg_query(entity)`: clean triple |
| diary | `mempalace_diary_write` | agent_name, entry, topic, wing | `entry` (after body) | `diary_read(agent_name)`: body |

The KG fact's envelope rides `source_closet` and **never** the `object` field:
MemPalace caps entity-name fields at 128 chars (`MAX_NAME_LENGTH`), so a large
envelope on the object is rejected: the original write-failure bug. The triple
stays clean and queryable.

**Drift gate (`PalaceDriftDetector`).** Before any write the pump diffs the live
`tools/list` against the expected manifest (the four write tools + the
`get_drawer`/`list_tunnels`/`kg_query`/`diary_read`/`list_drawers`/`search` read
tools), asserting name presence and required-arg facts. A renamed tool, a
removed required arg, or a new required arg the pump cannot supply halts the run
with a precise finding list: nothing is written.

**Response parsing (`PalaceResponseParsing`).** The assigned row id is parsed
per noun: `add_drawer`→`drawer_id`, `create_tunnel`→`id`, `kg_add`→`triple_id`,
`diary_write`→`entry_id`. The `already_exists` shape
carries the same key, so a duplicate still yields its id.

**Checkpoint / resume.** The Swift `PalacePump` checkpoints with QueueKit (each
item a job; resume from `new/`); the Rust port uses a dependency-free
maildir-style `CheckpointQueue` (it cannot enable serde_json's `preserve_order`
feature without breaking the kit-wide canonical-JSON byte-equality). The
caller keeps a human-inspectable flat-file `Checkpoint` for kill-resume
zero-duplicate semantics.

```swift
public enum PalaceNoun: String, Sendable, CaseIterable, Codable, Equatable {
    case drawer, tunnel, kgFact, diaryEntry
}
public struct PalaceItem: Sendable, Equatable {
    public let noun: PalaceNoun
    public let sourceID: String
    public let body: String
    public let nativeFields: [String: PalaceJSONValue]
    public let envelopeFields: [String: PalaceJSONValue]
}
public enum PalacePumpMapping {
    public static func call(for item: PalaceItem) throws -> PalaceCall
}
extension PalacePayloadEnvelope {
    public static func encodeFields(body: String, fields: [String: PalaceJSONValue]) throws -> String
    public static func decodeFields(content: String) throws -> DecodedFields
}
public enum PalacePumpError: Error, Sendable {
    case driftDetected([PalaceDriftFinding])
    case counterExhausted(HLCError)
}
public struct PalacePump: Sendable {
    /// `client` is connected by the caller; `queue` is the checkpoint
    /// (filesystem-backed for crash-resume); `delayPerItem` is the pacing
    /// pause between writes; `now` is the injected clock (drives the queue HLC).
    public init(client: MCPStdioClient,
                queue: QueueKit,
                delayPerItem: TimeInterval = 0,
                now: @escaping @Sendable () -> Date)
    /// The drift gate on its own: `tools/list` → parse → diff against the
    /// expected manifest; throws `.driftDetected(findings)` if the surface moved.
    public func checkDrift() async throws
    // Drawers-only NoteIR path
    public func enqueue(notes: [NoteIR]) async throws -> Int
    public func drain() async throws -> [PalacePumpItemResult]
    public func run(estate handle: EstateHandle, kit: GeniusLocusKit,
                    scope: VaultExportScope = .exportable, now: Date) async throws -> PalacePumpResult
    // Canonical four-noun path
    public func enqueueItems(_ items: [PalaceItem]) async throws -> Int
    public func drainItems() async throws -> [PalacePumpItemResult]
    public func runItems(_ items: [PalaceItem]) async throws -> PalacePumpResult
}
```

```rust
// Rust: vault_kit::palace_pump (synchronous; client and queue passed per call)
pub enum PalacePumpError { DriftDetected(Vec<PalaceDriftFinding>), Client(McpClientError),
                           Io(std::io::Error), Mapping(String) }
impl PalacePump {
    pub fn new(delay_per_item: std::time::Duration) -> Self
    pub fn check_drift(&self, client: &mut McpStdioClient) -> Result<(), PalacePumpError>
    pub fn enqueue(&self, queue: &mut CheckpointQueue, notes: &[NoteIR]) -> Result<usize, PalacePumpError>
    pub fn drain(&self, queue: &mut CheckpointQueue, client: &mut McpStdioClient)
        -> Result<Vec<PalacePumpItemResult>, PalacePumpError>
    pub fn run(&self, client: &mut McpStdioClient, queue: &mut CheckpointQueue,
               coordinator: &EstateCoordinator, handle: &EstateHandle,
               scope: VaultExportScope, now_millis: i64) -> Result<PalacePumpResult, PalacePumpError>
    pub fn enqueue_items(&self, queue: &mut CheckpointQueue, items: &[PalaceItem]) -> Result<usize, PalacePumpError>
    pub fn drain_items(&self, queue: &mut CheckpointQueue, client: &mut McpStdioClient)
        -> Result<Vec<PalacePumpItemResult>, PalacePumpError>
    pub fn run_items(&self, client: &mut McpStdioClient, queue: &mut CheckpointQueue,
                     items: &[PalaceItem]) -> Result<PalacePumpResult, PalacePumpError>
}
```

`run` and `runItems` / `run_items` call the drift gate first. The Swift
pump holds its client, queue and clock from `init`, and that clock stamps
the jobs it enqueues; `run` also takes the caller's `now: Date` for the
estate projection's recall frames, as its last parameter after `scope`
(Rust's `run` takes `now_millis` last too); the Rust pump holds
only the pacing delay and takes the client, queue and `now_millis` per
call. Swift's `PalacePumpError` has the drift case and
`counterExhausted(HLCError)` (an enqueue whose HLC stamp is refused; jobs
enqueued before it stay queued); other failures
propagate as thrown by the client, the queue or the mapping. Rust wraps
them in `Client`, `Io` and `Mapping`.

### `CorpusProjection`

Feeds GLK's `verifyMigration` and the in-product fidelity benchmark from
the adapter pipeline: `stableSourceKey` → `id`, `flattenedBody` →
`content`, `tags` → `tags`. The retired GLK flat import verb's
remaining consumers read `ExternalCorpus` built here (or inline from
wire args), never from a kit-side JSON decode.

```swift
public enum CorpusProjection {
    public static func externalCorpus(name: String, notes: [NoteIR]) -> ExternalCorpus
}
```

### `DrawerMapping`

`NoteIR` ⇄ `Drawer`/`Tunnel` over the GLK/LocusKit public API. Export
projects drawers + `.references` tunnels to notes. Import builds a
`CaptureFrame` per note (channel `.importedFile`, all five I-5 fields
non-empty, UDC comes from an explicit non-empty frontmatter `udc` (preserved as-is), else the `"000"` sentinel (`fallbackUDC`, Rust `fallback_udc`), which the GeniusLocusKit capture seam classifies through EideticLib (R-118), deterministic
`lineageID` from `stableSourceKey`, feature flag `.isVaultClass` (LocusKit
operational bit 30), the vault-class mark, on every frame: VAULTKIT_SPEC B-12) and
`.references`/`.imported` tunnels per wikilink.
`public static let defaultAddedBy = "vaultkit-import"` (Rust
`drawer_mapping::DEFAULT_ADDED_BY`) is the default actor the init stamps. Since
1.27.0 it is also the actor stored for a note whose frontmatter `addedBy` names
the JSON importer or the palace importer (`VaultImportRule.otherImporters` /
`OTHER_IMPORTERS`; internal `DrawerMapping.importedActor(_:fallback:)`, Rust
`imported_actor`), so a re-imported drawer matches the vault-import rule (ruling
R-V1 A). Any other frontmatter actor is kept; an absent one takes the mapping's
`addedBy`.

### `VaultClassMarker` (1.26.0)

```swift
public enum VaultClassMarker {
    /// Every drawer that matches LocusKit's vault-import rule (`VaultImportRule.matches`:
    /// operational capture channel `importedFile`, addedBy not the JSON or palace importer's
    /// fixed actor) gains the vault-class bit (operational bit 30) and no other bit; bit 18 is
    /// untouched. One transaction; returns the number of drawers changed, 0 on a second run.
    /// A store LocusKit's current open path refuses as needing migration throws
    /// `StorageError.frozenSchemaRequiresMigration` before any row is changed.
    public static func backfill(storage: any Storage) async throws -> Int
}
```

Rust: `vault_kit::vault_class_marker::backfill(storage: &dyn Storage) -> StorageResult<usize>`;
the same refusal is `StorageError::FrozenSchemaRequiresMigration`.
Run by `mootx01 upgrade` (INSTALLER_INTERFACE § Vault-class backfill).

Export filename rule (Decision B1): stableSourceKey = `"<room>/<slug>"` where slug is
the first Markdown heading, else the first non-empty line, sanitized to `[a-z0-9-]`
max 60 characters, with UUID-prefix fallback. Wing rides the `wing:` frontmatter key
(not the path). `moot_id` frontmatter key carries `drawer.lineageID` (the STABLE UUID).

Identity resolution on import (priority order):
1. `NoteIR.mootID` (set by `ObsidianAdapter.toIR` from `moot_id` frontmatter)
2. `frontmatter["moot_id"]` → parse as UUID
3. FNV-1a 128-bit hash of `stableSourceKey`

### `VaultBridge` (Interface)

**The estate import hold (Swift; VAULTKIT_SPEC I-19).** `importVault` (both forms), `importMemPalace`,
`importVaultReconciling`, `PalaceBridge.importPalace` and `JsonImportBridge.importSeed` take a per-estate import
hold for their write window, and a second for their receipt; the hold is shared by every bridge in the process. An import into an estate that another import holds waits its turn, in
arrival order. Each of these entries also throws `CancellationError` when its task is cancelled while it waits;
nothing is written then. Their signatures are unchanged.

```swift
public typealias VaultProgress = @Sendable (Int, Int) -> Void   // declared in VaultProgress.swift

public struct VaultBridge: Sendable {
    /// Receipts are filed under this diary agent name ("vaultkit").
    public static let receiptAgentName: String
    public init(kit: GeniusLocusKit,
                adapter: VaultAdapter = ObsidianAdapter(),
                mapping: DrawerMapping = DrawerMapping())
    /// `scope` defaults to `.exportable` (CAND-032). `now` is caller-supplied
    /// (determinism rule) and stamped on the audit receipt.
    @discardableResult
    public func export(estate handle: EstateHandle,
                       to vaultURL: URL,
                       scope: VaultExportScope = .exportable,
                       now: Date,
                       progress: VaultProgress? = nil) async throws -> ExportReport
    public func importVault(at vaultURL: URL,
                            into handle: EstateHandle,
                            now: Date,
                            progress: VaultProgress? = nil,
                            mode: EncodeSpeed = .foreground) async throws -> ImportReport
    /// Path-scoped import: identical to importVault but restricts the
    /// import to notes whose vault-relative path is in `includingPaths`.
    /// The selection is pushed into the adapter, so an unselected note is
    /// never read from disk and never parsed.
    public func importVault(at vaultURL: URL,
                            includingPaths candidatePaths: Set<String>,
                            into handle: EstateHandle,
                            now: Date,
                            progress: VaultProgress? = nil,
                            mode: EncodeSpeed = .foreground) async throws -> ImportReport
    /// Reconcile import: actions `candidatePaths` union the notes the estate
    /// does not hold. The manifest diff answers what CHANGED and structurally
    /// cannot answer what the estate LACKS, so the missing set is computed
    /// from `allPaths` against the estate snapshot the import needs anyway:
    /// a vault path is missing when no drawer answers to it under either the
    /// path's lineage (foreign notes) or the export path (round-tripped
    /// notes). Never a rescan. Returns the selected set alongside the report
    /// (the review gate's audit surface, VR-01 Finding B): the same code
    /// computes `reconcileSelection`, so apply can never import a note the
    /// dry-run would not have listed.
    public func importVaultReconciling(at vaultURL: URL,
                                       allPaths: Set<String>,
                                       candidatePaths: Set<String>,
                                       into handle: EstateHandle,
                                       now: Date,
                                       progress: VaultProgress? = nil,
                                       mode: EncodeSpeed = .foreground) async throws -> (report: ImportReport, selectedPaths: Set<String>)
    /// The full set a reconcile apply would import (`candidatePaths` ∪ the
    /// missing set), computed against one estate snapshot WITHOUT importing.
    /// The dry-run half of the review gate (VR-01 Finding B): shares its
    /// missing-set computation with importVaultReconciling so the surfaced
    /// set and the imported set cannot diverge.
    /// `now` is the instant the drawer-state recall runs at, supplied by
    /// the caller; no filter reads it, and no VaultKit function body reads
    /// the wall clock.
    public func reconcileSelection(allPaths: Set<String>,
                                   candidatePaths: Set<String>,
                                   into handle: EstateHandle,
                                   now: Date) async throws -> Set<String>
    /// Direct MemPalace import: all three palace stores read by
    /// MemPalaceChromaAdapter, then the same idempotent capture path
    /// as importVault (stable keys, tunnel dedup, audit receipt).
    public func importMemPalace(at palaceRoot: URL,
                                into handle: EstateHandle,
                                now: Date,
                                adapter: MemPalaceChromaAdapter = MemPalaceChromaAdapter(),
                                progress: VaultProgress? = nil,
                                mode: EncodeSpeed = .foreground) async throws -> ImportReport
}

public struct ExportReport: Sendable, Equatable {
    /// Notes written by this export. A resident export excludes a note its
    /// rejected-note hold withheld (VAULTKIT_SPEC § 6, S-33).
    public var notesExported: Int
    /// the data-movement contract Decision 2 tier-exclusion counts (drawers): reported, never silent. A KG fact dropped by the tier rules is not counted.
    public var excludedSecretTier: Int   // secret never rides bulk export
    public var excludedPrivateTier: Int  // restricted, absent the explicit opt-in scope
    public var scope: VaultExportScope
    /// Vault-relative paths this export wrote (`stableSourceKey + ".md"`:
    /// the exact `fromIR` write path). The export's certification receipt:
    /// the only notes whose disk content is known to agree with the estate's
    /// record at export time. The tool layer stamps its drift manifest from
    /// this list, never from a whole-disk enumeration (VR-01 Finding A).
    /// A note withheld by a resident rejected-note hold is not listed.
    public var notePaths: [String]
    public init(notesExported: Int = 0, excludedSecretTier: Int = 0, excludedPrivateTier: Int = 0,
                scope: VaultExportScope = .exportable, notePaths: [String] = [])
}

public struct ImportReport: Sendable, Equatable {
    public var drawersWritten, drawersUpdated, tunnelsCreated: Int
    public var itemsSkipped, fdcClassified, fdcUnclassified: Int
    /// Zero-loss accounting (invariant C-13): per-field count of
    /// imported notes whose NoteIR value the mapping does not yet
    /// persist. Currently empty for all fully-structured fixtures;
    /// retained in the public API for future additions.
    public var fieldsDropped: [String: Int]
    /// Re-imports whose lineage already has an ACTIVE drawer with
    /// byte-identical content: true idempotent no-op (FINDING-1a).
    /// No supersession, no UUID rotation. Separate from `itemsSkipped`.
    public var drawersSkippedUnchanged: Int
    /// Re-imports whose lineage was previously erased (withdrawn) in
    /// the estate. Tombstone respected; note NOT resurrected (FINDING-1b).
    public var drawersSkippedTombstoned: Int
    /// Refused updates on a vault, MemPalace-through-NoteIR or direct palace re-import: a belief-state transition the
    /// supersession cascade refused on the update path. The refusal is the
    /// typed case (Swift `VerbError.disciplineViolation`, Rust
    /// `VerbDispatchError::Verb(VerbError::DisciplineViolation)`), never a text
    /// match, and it rolls back (LocusKit 3.92.0), so the estate is unchanged.
    /// When the bulk `captureBatch` is refused with that case, the import
    /// re-runs the refused unit per item (S-38, S-49): VaultBridge re-runs the
    /// batch's notes, and PalaceBridge re-runs the window's frames one at a
    /// time as batches of one. Each refused update is counted here, and a
    /// refusal on a new lineage is a plain skip. The field keeps its name and
    /// no longer means a partial write. Never silent (zero-loss invariant
    /// C-13): surfaced so a refused update is visible.
    public var drawersSkippedPartialWrite: Int
    /// Drawers enqueued for semantic encoding after the import. The bulk
    /// `captureBatch` path skips per-item encode enqueue; after the batch
    /// `importNotes` calls `reindexMissing`, which enqueues every missing
    /// drawer in passes of at most `reindexMaxJobs` (10,000 by default), up
    /// to 1000 passes, in both ports; the count is the total across passes.
    /// 0 on idempotent re-imports, drawers already queued, or estates with
    /// no registered Corpus.
    /// Counts drawers only: the fact-vector pass that ends every import
    /// tail (spec B-6) is logged, not counted here.
    public var enqueuedForEncode: Int
    public init(/* every field, each defaulted to 0 / [:] */)
}
```

```rust
// Rust: vault_kit::vault_bridge (synchronous; now = epoch milliseconds)
impl VaultBridge {
    pub const RECEIPT_AGENT_NAME: &'static str = "vaultkit";
    pub fn new(coordinator: Arc<Mutex<EstateCoordinator>>, adapter: Box<dyn VaultAdapter>,
               mapping: DrawerMapping) -> Self
    pub fn export(&self, handle: &EstateHandle, vault_path: &Path, now: i64,
                  scope: VaultExportScope, progress: Option<&VaultProgress<'_>>)
        -> Result<ExportReport, VaultKitError>
    pub fn import_vault(&mut self, vault_path: &Path, handle: &EstateHandle, now: i64,
                        progress: Option<&VaultProgress<'_>>, mode: EncodeSpeed)
        -> Result<ImportReport, VaultKitError>
    pub fn import_vault_filtered(&mut self, vault_path: &Path, candidate_paths: &HashSet<String>,
                                 handle: &EstateHandle, now: i64,
                                 progress: Option<&VaultProgress<'_>>, mode: EncodeSpeed)
        -> Result<ImportReport, VaultKitError>
    pub fn import_vault_reconciling(&mut self, vault_path: &Path, all_paths: &HashSet<String>,
                                    candidate_paths: &HashSet<String>, handle: &EstateHandle, now: i64,
                                    progress: Option<&VaultProgress<'_>>, mode: EncodeSpeed)
        -> Result<(ImportReport, HashSet<String>), VaultKitError>
    pub fn reconcile_selection(&self, all_paths: &HashSet<String>, candidate_paths: &HashSet<String>,
                               handle: &EstateHandle, now: i64)
        -> Result<HashSet<String>, VaultKitError>
    pub fn import_mem_palace(&mut self, palace_root: &Path, handle: &EstateHandle, now: i64,
                             adapter: &MemPalaceChromaAdapter,
                             progress: Option<&VaultProgress<'_>>, mode: EncodeSpeed)
        -> Result<ImportReport, VaultKitError>
}
// ExportReport { notes_exported, excluded_secret_tier, excluded_private_tier: usize,
//                scope: VaultExportScope, note_paths: Vec<String> }
// ImportReport { drawers_written, drawers_updated, tunnels_created, items_skipped,
//                fdc_classified, fdc_unclassified: usize,
//                fields_dropped: BTreeMap<String, usize>,
//                drawers_skipped_unchanged, drawers_skipped_tombstoned,
//                drawers_skipped_partial_write, enqueued_for_encode: usize }
```

The Rust bridge has no defaults: the caller passes the adapter
(`Box<dyn VaultAdapter>`), the mapping, the scope, the encode mode and the
MemPalace adapter explicitly. `reconcile_selection` takes `now` because the
Rust drawer-state scan stamps it; Swift's does not.

### `PalaceBridge` (direct palace import)

```swift
public struct PalaceBridge: Sendable {
    /// The ceilings enforced on the untrusted palace root; same defaults as
    /// `MemPalaceChromaAdapter.limits`.
    public var limits: MemPalaceImportLimits
    public init(kit: GeniusLocusKit, limits: MemPalaceImportLimits = .default)
    /// Import a MemPalace at `palaceRoot` directly into `handle`, bypassing NoteIR.
    ///
    /// Reads all three palace stores:
    ///   1. palace/chroma.sqlite3 (collections `mempalace_drawers` + `mempalace_closets`)
    ///   2. tunnels.json (cross-wing connections)
    ///   3. knowledge_graph.sqlite3 (KG entities and triples)
    ///
    /// Applies four import guards: tombstone protection, content-idempotent dedup,
    /// sensitivity floor (never downgrades tier on re-import), and tunnel signature
    /// dedup (source wing, source room, target room, label, kind signature). Files a diary receipt under VaultBridge.receiptAgentName.
    /// Idempotent: re-importing the same palace with no changes writes zero drawers.
    /// A KG entity or triple whose id is empty or NULL is counted in `itemsSkipped`
    /// and nothing is written for it. A triple is a duplicate when its subject,
    /// predicate, object and palace key equal a stored fact's dedup anchor (its
    /// `foreignSourceKey`, else its `sourceDrawerID`); a triple with no palace key
    /// has the empty string as its key. A triple with no palace key also matches a
    /// stored fact with no foreign key whose `sourceDrawerID` is the triple's own id;
    /// a keyed triple never matches by id. Each signature is one length-prefixed
    /// string (each part: its UTF-8 byte length, a colon, the text).
    ///
    /// `now` is caller-supplied (determinism rule: never call Date() inside).
    @discardableResult
    public func importPalace(at palaceRoot: URL,
                             into handle: EstateHandle,
                             now: Date,
                             progress: VaultProgress? = nil,
                             mode: EncodeSpeed = .foreground) async throws -> ImportReport
}
```

```rust
// Rust: vault_kit::palace_bridge (synchronous)
impl PalaceBridge {
    pub fn new(coordinator: Arc<Mutex<EstateCoordinator>>) -> Self   // shipping limits
    pub fn with_limits(coordinator: Arc<Mutex<EstateCoordinator>>, limits: MemPalaceImportLimits) -> Self
    pub fn import_palace(&mut self, palace_root: &Path, handle: &EstateHandle, now: i64,
                         progress: Option<&VaultProgress<'_>>, mode: EncodeSpeed)
        -> Result<ImportReport, VaultKitError>
}
```

Both return the shared `ImportReport` (all fields above). After the import
writes, both queue encode jobs through GeniusLocusKit's enqueue-only entry for every
drawer the palace names that is live after the call: the drawers written, and the
drawers already present with unchanged content, mapped from lineage to drawer id
through the import's pre-write snapshot. Tombstoned and refused rows are not queued,
and GeniusLocusKit skips drawers already indexed or queued (VAULTKIT_SPEC § 5). Both
then file the receipt; the fact-vector pass runs in the background after the
reply (VAULTKIT_SPEC § 5, palace import tail). Swift `importPalace` starts it through
`reindexMissingDeferred(handle:now:among:)` before it returns. Rust `import_palace`
runs no fact pass, and AriaMcpKit's `moot_palace_import` starts `spawn_fact_vector_pass`
after it returns. A failed pass is logged and its facts stay owed; the receipt stands.
In Swift, a close during a palace triple's capture throws a bare
`GeniusLocusKitError.estateNotOpen` from that capture (GLK checks the open generation
after the insert); the drawers and the fact row are kept and no receipt is written. In
Rust a failed triple capture surfaces as `StorageFailure` when the estate's storage
failed (with its class), else as `VerbError`. With no vector store or span
encoder, facts stay owed. `limits` is a private field in Rust, set by the
constructor.

`mode` (`EncodeSpeed.foreground` default / `.background`) sets the
post-import encode SPEED (drain QoS) only. The WRITE strategy is not the
caller's: chroma rows are always written bulk through `captureBatch` in
`ImportPolicy.bulkWindow` / `BULK_WINDOW` = 2,000-row transaction windows
(VAULTKIT_SPEC B-10, I-17); `PalaceBridge` has no per-item streaming branch. KG
entities, triples and tunnels are imported per item.

Exposed as the `moot_palace_import` MCP tool (PAR-PB-1). Tool requires
`estateID` + `palace_path` (absolute path to the palace root directory).

### `JsonImportBridge` (JSON seed import)

The fourth import lane: one rigid, versioned JSON seed file (schema
`format_version` 1) of records, facts and tunnels. The seed format is
defined in the kit's *VaultKit JSON Seed-File Format* document. Three
rules set it apart from the other lanes: the WHOLE file is parsed and
validated before any estate work (any violation is zero writes and one
`VaultKitError.seedFileInvalid` naming the first offending element, with
messages pinned byte-identical across ports); `records` file order is
ingestion order (never sorted); and the import ends at encode enqueue.
Re-sending a seed resumes it (VAULTKIT_SPEC B-12, JSON seed import).
Records are written in `ImportPolicy.bulkWindow` windows (B-10).
A closed or closing estate fails `importSeed` with `GeniusLocusKitError.estateNotOpen`; when the
facts pass fails and closing out the deferred fact vectors also fails, the latter error is thrown.
In Rust the same refusals arrive as `VaultKitError::VerbError` carrying GLK's display text
(`estate <UUID> is not open in this kit`, prefixed `fact vectors: ` at the deferral calls);
the precedence is the same in both ports.

```swift
public struct JsonImportLimits: Sendable, Equatable {
    public var maxSeedFileBytes: Int   // default 512 * 1024 * 1024 (512 MiB), checked on the on-disk size before reading
    public var maxRows: Int            // default 2_000_000, records + facts + tunnels together
    public init(maxSeedFileBytes: Int = 512 * 1024 * 1024, maxRows: Int = 2_000_000)
    public static let `default`: JsonImportLimits
}
public struct JsonSeedRecord: Sendable, Equatable {
    public var id: String                         // file-unique; lineage = DrawerMapping.lineageID(forStableSourceKey: id)
    public var content: String                    // non-empty
    public var eventTime: Date                    // UTC ISO8601 with trailing "Z"
    public var wing: String?                      // nil → the import's default wing
    public var room: String                       // non-empty
    public var kind: ContentKind                  // default prose
    public var sensitivity: AdjectiveSensitivity  // default normal
    public var exportability: AdjectiveExportability  // default private
    public var subject: String?                   // non-empty, ≤ 120 chars, single line, trimmed
    public var captureDate: Date?                 // per-record ingest clock; nil → the batch `now`
}
public struct JsonSeedFact: Sendable, Equatable {
    public var subject: String
    public var predicate: String
    public var object: String
    public var recordID: String                   // resolves to a record id in the same file
}
public struct JsonSeedTunnel: Sendable, Equatable {
    public var from: String                       // record id
    public var to: String                         // record id
    public var kind: TunnelKind                   // the closed TunnelKind vocabulary
    public var label: String?                     // nil → "source -> target" fill-in at import
}
public struct JsonSeedFile: Sendable, Equatable {
    public static let supportedFormatVersion = 1
    public var formatVersion: Int
    public var name: String
    public var records: [JsonSeedRecord]          // FILE ORDER
    public var facts: [JsonSeedFact]
    public var tunnels: [JsonSeedTunnel]
    /// Parse + total validation. `now` anchors the capture_date future-skew gate.
    public static func parse(data: Data, limits: JsonImportLimits, now: Date) throws -> JsonSeedFile
}
public struct JsonImportReport: Sendable, Equatable {
    public var seedName: String
    public var drawersWritten: Int
    public var drawersAlreadyPresent: Int
    public var factsWritten: Int
    public var factsAlreadyPresent: Int
    public var tunnelsCreated: Int
    public var tunnelsAlreadyPresent: Int
    public var enqueuedForEncode: Int
    public var subjectsProvided: Int
    public var subjectsDebt: Int
    public var seedSha256: String                 // lowercase hex SHA-256 of the seed file's bytes
    public var drawerIDByRecordID: [String: String]
    public init()
}
public struct JsonImportBridge: Sendable {
    public var limits: JsonImportLimits
    public init(kit: GeniusLocusKit, limits: JsonImportLimits = .default)
    public func importSeed(at seedURL: URL,
                           into handle: EstateHandle,
                           defaultWing: String? = nil,
                           now: Date,
                           progress: VaultProgress? = nil,
                           mode: EncodeSpeed = .foreground) async throws -> JsonImportReport
    // internal: static addedBy (= LocusKit VaultImportRule.jsonImporterActor),
    // static seedLineageIDs(file:), occupiedLineageIDs(handle:among:),
    // struct PresentRecord, static firstMismatch(record:stored:names:defaultWing:),
    // presentRecords(file:handle:occupied:defaultWing:), static buildFrames(records:defaultWing:),
    // importSeed(at:into:defaultWing:now:progress:mode:windowSize:) (the test seam; the
    // public entry always passes ImportPolicy.bulkWindow)
}
```

```rust
// Rust: vault_kit::json_import_bridge (synchronous; times are epoch milliseconds)
pub struct JsonImportLimits { pub max_seed_file_bytes: usize, pub max_rows: usize }  // Default: 512 MiB, 2_000_000
pub struct JsonSeedRecord { pub id: String, pub content: String, pub event_time_ms: i64,
    pub wing: Option<String>, pub room: String, pub kind: ContentKind,
    pub sensitivity: AdjectiveSensitivity, pub exportability: AdjectiveExportability,
    pub subject: Option<String>, pub capture_date_ms: Option<i64> }
pub struct JsonSeedFact { pub subject: String, pub predicate: String, pub object: String, pub record_id: String }
pub struct JsonSeedTunnel { pub from: String, pub to: String, pub kind: TunnelKind, pub label: Option<String> }
pub struct JsonSeedFile { pub format_version: i64, pub name: String, pub records: Vec<JsonSeedRecord>,
    pub facts: Vec<JsonSeedFact>, pub tunnels: Vec<JsonSeedTunnel> }
pub const SUPPORTED_FORMAT_VERSION: i64 = 1;
impl JsonSeedFile {
    pub fn parse(data: &[u8], limits: &JsonImportLimits, now_ms: i64) -> Result<JsonSeedFile, VaultKitError>
}
pub struct JsonImportReport { pub seed_name: String, pub drawers_written: usize,
    pub drawers_already_present: usize, pub facts_written: usize, pub facts_already_present: usize,
    pub tunnels_created: usize, pub tunnels_already_present: usize, pub enqueued_for_encode: usize,
    pub seed_sha256: String, pub subjects_provided: i64, pub subjects_debt: i64,
    pub drawer_id_by_record_id: BTreeMap<String, String> }
pub struct PresentRecord { pub drawer_id: String, pub parent_node_id: String, pub subject_missing: bool }
impl JsonImportBridge {
    pub fn new(coordinator: Arc<Mutex<EstateCoordinator>>) -> Self   // default limits
    pub fn with_limits(coordinator: Arc<Mutex<EstateCoordinator>>, limits: JsonImportLimits) -> Self
    pub fn occupied_lineage_ids(&self, handle: &EstateHandle, lineage_ids: &[Uuid])
        -> Result<LineageOccupancy, VaultKitError>
    pub fn present_records(&self, file: &JsonSeedFile, handle: &EstateHandle,
                           occupied: &HashSet<Uuid>, default_wing: Option<&str>)
        -> Result<HashMap<String, PresentRecord>, VaultKitError>
    pub fn import_seed(&mut self, seed_path: &Path, handle: &EstateHandle,
                       default_wing: Option<&str>, now: i64,
                       progress: Option<&VaultProgress<'_>>, mode: EncodeSpeed)
        -> Result<JsonImportReport, VaultKitError>
    // pub(crate) import_seed_windowed(.., mode, window_size: usize): the test seam;
    // import_seed always passes import_policy::BULK_WINDOW
}
pub fn seed_lineage_ids(file: &JsonSeedFile) -> Vec<Uuid>
pub fn first_mismatch(record: &JsonSeedRecord, stored: &Drawer,
                      names: Option<&(String, String)>, default_wing: Option<&str>) -> Option<&'static str>
pub fn build_frames(records: &[JsonSeedRecord], default_wing: Option<&str>) -> Vec<CaptureFrame>
```

Port differences: the resume-check helpers (`seed_lineage_ids`,
`occupied_lineage_ids`, `PresentRecord`, `first_mismatch`,
`present_records`, `build_frames`) are public in Rust and internal in
Swift; `subjectsProvided` / `subjectsDebt` are `Int` in Swift and `i64` in
Rust; `JsonImportBridge`, `JsonImportReport` and `PresentRecord` are not
re-exported at the `vault_kit` crate root (the four schema types and
`JsonImportLimits` are). Errors: a decode or validation failure is
`seedFileInvalid` / `SeedFileInvalid`; an unresolved path, the on-disk
byte ceiling, an unreadable file or a lineage collision is `adapterError` /
`AdapterError` (VAULTKIT_SPEC § 6). Exposed as the `moot_json_import` MCP
tool.

### `ImportPolicy` (write-strategy policy)

```swift
enum ImportPolicy {                               // internal
    static let bulkWindow = 2_000                 // rows per captureBatch transaction window
    static let streamThreshold = 250_000          // VaultBridge's bulk-vs-stream gate
    static func useBulk(itemCount: Int) -> Bool   // itemCount <= streamThreshold
}
```

```rust
// Rust: vault_kit::import_policy (public)
pub const BULK_WINDOW: usize = 2_000;
pub const STREAM_THRESHOLD: usize = 250_000;
pub fn use_bulk(item_count: usize) -> bool
```

`VaultBridge` consults `useBulk` / `use_bulk`; `PalaceBridge` and
`JsonImportBridge` always write in `bulkWindow` / `BULK_WINDOW` windows
(VAULTKIT_SPEC I-17, B-10).

### Resident vault sync

Continuous vault ↔ estate sync for one vault and one estate. Behaviour,
the automated data gate, and the Known divergence (BUG K-244 to K-247) notes are in
VAULTKIT_SPEC § 6, Resident vault sync. Consumed by the AriaMcpKit
`AriaResident` daemon and the mootx01 community daemon's
`CommunityObsidianCoordinator`. Inbound notes pass a screen before import:
`VaultResidentService` rejects private, restricted and secret notes, notes
whose lineage already holds a restricted or secret row, notes with a present,
non-empty `sensitivity` or `exportability` label the mapping does not recognise
(K-261), and notes whose `sensitivity` or `exportability` key is not spelled
exactly but equals one of them when lowercased, whatever its value and also
when the exact key sits beside it (K-292). Absent or empty labels and recognised
labels keep their existing behaviour; manual import mapping, with its exact-key
rule, is unchanged. Survivors import from the same snapshot
(`VaultResidentService.importVaultToEstate`); rejection logs keep note paths private.
A rejected note is never imported or conflict-checked. While the rejection
stands, resident exports leave its file byte-unchanged, and the rejection is
recorded once as a `BlockedVaultImport` with reason `.screenRejected` in
`blockedImports` (path and detection time, never the note text); the hold and
its release are in VAULTKIT_SPEC § 6 (S-33). `blockedImports` is the
operator's list of vault imports to look at: only a screen rejection holds
export to its path (S-545). A note changed on both sides since its last sync, or an
edit to a previously synced path an export moved its lineage away from, is not
imported and records one `ResidentConflict`. Only an export moves
a lineage's synced path. A human rename or copy keeping a synced `moot_id` at
a new path imports with no conflict unless the estate body also changed; then
it records one double-change conflict and keeps the estate edit. An unchanged
body imports into the `moot_id` lineage (B-3); an edited body is filed under
its path lineage by the existing `moot_id` hijack guard
(`DrawerMapping.buildNoteFrame`), and the `moot_id` lineage keeps its prior
content. A copy follows the same rule as a rename. Neither moves the lineage's
synced path, so a later vault-only edit to either file imports
with no conflict. Only an exportable estate version is written back, through
the `.exportable` fence (`VaultResidentService.writeEstateToVault`); a
non-exportable one stays in the estate and the vault keeps its text.

The service reads and advances the B-7 export manifest (see Drift manifest
below), closing K-244's manifest part. Every cycle that sets a path's baseline
(an export write, an import, a double change) stamps that path with the SHA-256
of the baseline vault text and the `id` of the row the baseline estate body
came from, and merges its stamps once, after its baselines are set. An export
whose vault write throws stamps only the notes whose files read back as exactly
their rendered text. Before an export writes a path, and
before an import writes the estate for a path, the cycle pre-clears that path's
`drawerID` (keeping its hash when it has an entry). Once that pre-clear is
written, a crash inside the cycle leaves the path with no usable stamp, and the
restart treats it by the no-usable-stamp rule below. A manifest that cannot be
written, or read at startup, is logged; sync goes on, and its paths keep any
stamp the manifest already holds, or read as stampless when it holds none. A stamp is only compared: its row id against
the believed row's id, its hash against the file as just read. It never
selects, writes or supersedes a row (S-545 item 6).

On restart (no baselines), each exported note is decided as S-36 rules
(K-246). With a usable stamp (manifest `version` 2, an entry for the path, a
`drawerID`, and a believed row for the lineage): the vault changed when the
file's hash differs from the stamp's; the estate changed when the believed
row's `id` differs from the stamp's `drawerID` (compared as UUIDs when both
parse). Both changed records one `ResidentConflict`, keeps the estate version
and writes it back through the fence when exportable; vault only imports;
estate only waits for the startup export; neither does nothing. With no usable
stamp, S-35's row rules apply: a superseded-row match waits for the export, a
believed-row match takes the ordinary import path, and a body matching no row
of a lineage that has rows imports and, once the import returns, records one
`BlockedVaultImport` with reason `.importedWithoutStamp`, which holds nothing.

A FIFO gate serializes startup resync, timed vault ticks before watcher polling,
estate-poll ticks and manual checks/exports across actor suspension points
(`VaultResidentService.acquireCycle`, `VaultWatcher`). The vault drain, failed-import
retry and export run as one admitted cycle (`VaultResidentService.exportEstateToVault`);
inner imports and write-backs do not reacquire the gate. Estate polls retry
retained paths (or the full vault after a full-vault failure) even without
another watcher delta. Failures merge their scopes
and clear only on a covering import's success; one failing import
defers all exports. A startup-scope failure keeps the restart decision on each later import until one succeeds (K-543). The export report counts exported notes in `syncCount`,
with conflicts and blocked deletions from its inbound drain and retry. Stop
resumes queued entries with zero reports and lets an admitted cycle finish
without waiting. The failure state remains private, so K-247 is
still open for operator status.

```swift
public actor VaultResidentService {
    /// Conflicts recorded since start, in detection order. Never auto-cleared.
    public internal(set) var pendingConflicts: [ResidentConflict]
    /// Vault deletions detected and not applied to the estate.
    public internal(set) var blockedDeletions: [BlockedVaultDeletion]
    /// The operator's list of vault imports to look at (S-33, S-545): screen
    /// rejections and notes imported without a usable stamp. Only a screen
    /// rejection holds export to its path. One record per event, path and time
    /// only, never the note text; never auto-cleared.
    public internal(set) var blockedImports: [BlockedVaultImport]
    public init(kit: GeniusLocusKit,
                handle: EstateHandle,
                vaultURL: URL,
                pollIntervalSeconds: Int = 10,     // VaultWatcher poll interval
                estatePollSeconds: Int = 60,       // estate → vault export interval
                now: @escaping @Sendable () -> Date)   // clock, injected; no default
    /// Startup resync (whole-vault import with restart classification, then a
    /// drain of the vault edits made since a snapshot taken before that
    /// import, classified the same way with deletions blocked, then export
    /// `.exportable`), then watch from the drain's snapshot. No-op when
    /// running. Throws
    /// `.invalidPollInterval` when the vault, then the estate, poll interval
    /// is below 1 second, then `.vaultNotFound` when `vaultURL` is not an
    /// existing directory; a refused start leaves the service stopped.
    public func start() async throws
    /// Idempotent. Resume queued cycles with zero reports; an admitted cycle
    /// may finish, without making this call wait for it.
    public func stop() async
}
public enum VaultResidentError: Error, Equatable, CustomStringConvertible {
    case vaultNotFound(path: String)
    /// "VaultResidentService: the <setting> must be at least 1 second (got <seconds>)";
    /// `setting` is "vault poll interval" or "estate poll interval".
    case invalidPollInterval(setting: String, seconds: Int)
}
public actor VaultWatcher {
    public init(vaultURL: URL, pollIntervalSeconds: Int = 10)
    /// Polls `.md` modification dates (hidden files and symlinks skipped);
    /// calls `onChange(changedPaths, deletedPaths)` once per poll that finds
    /// a change. The first snapshot fires no callback. No-op when started.
    /// Throws `.invalidPollInterval(setting: "vault poll interval", ...)` when
    /// `pollIntervalSeconds` is below 1, before any read or timer.
    public func start(onChange: @Sendable @escaping ([String], [String]) async -> Void) throws
    public func stop()
}
public struct ReconcileReport: Sendable, Equatable {
    /// Imported drawers or exported notes; an export excludes its drain's syncs.
    /// Conflict/deletion counts include that export cycle's inbound drain/retry.
    public var syncCount: Int
    public var conflictsResolved: Int
    public var vaultDeletionsBlocked: Int
    public init(syncCount: Int = 0, conflictsResolved: Int = 0, vaultDeletionsBlocked: Int = 0)
}
public struct ResidentConflict: Sendable, Equatable {
    public let lineageID: UUID
    public let vaultPath: String
    /// The estate body at detection; reaches the vault only when exportable.
    public let estateContent: String
    public let detectedAt: Date
    public init(lineageID: UUID, vaultPath: String, estateContent: String, detectedAt: Date)
}
public struct BlockedVaultDeletion: Sendable, Equatable {
    public let vaultPath: String
    public let detectedAt: Date
    public init(vaultPath: String, detectedAt: Date)
}
/// One entry on the operator's list of vault imports to look at, with its
/// reason (S-33, S-545). `vaultPath` is vault-relative with `.md`. Only a
/// screen rejection holds export to its path. Not a `ResidentConflict`.
public struct BlockedVaultImport: Sendable, Equatable {
    public let vaultPath: String
    public let detectedAt: Date
    public let reason: BlockedVaultImportReason
    public init(vaultPath: String, detectedAt: Date,
                reason: BlockedVaultImportReason = .screenRejected)
}
public enum BlockedVaultImportReason: Sendable, Equatable {
    /// The inbound screen rejected the note. Its text stays in the vault, and
    /// export to its path is held while the rejection stands.
    case screenRejected
    /// Imported after a restart with no usable stamp, so a conflict with an
    /// estate change could not be ruled out (S-36). Nothing waits on it:
    /// export to the path goes on.
    case importedWithoutStamp
}
/// True unless `exportability` is `.public_`: the rule the `.exportable`
/// export scope enforces, stated as a predicate.
public func isVaultFenced(exportability: AdjectiveExportability) -> Bool
```

> **Rust port (K-241):** the `vault-kit` crate has a counterpart to every type
> in this section and runs the resident sync this section describes: import,
> export through the `.exportable` fence with held paths withheld, the
> conflict decision and baselines, rejection holds, failed-import retry, the
> export defer while a failure stands, the startup resync with the restart
> decision (S-36), the export-manifest stamps with their pre-clear, and the
> `BlockedVaultImport` reason (S-545). A manifest read or merge failure is
> one stderr line, never a failed cycle. Rust also builds for Windows, where
> `VaultExportManifest::merge` takes the same exclusive lock (`LockFileEx`)
> and refuses a linked lock file (row below), so the service writes the
> stamps and their pre-clear there too.

### Audit receipts (the data-movement contract Decision 2)

Every successful `export`, `importVault` (every form), `importMemPalace`,
`importPalace` and `importSeed` run writes exactly ONE receipt
into the estate diary: "what left, where, when, how many." The bitmap-audit
trail is per-row and cannot carry an estate-level payload, so receipts use
the diary: the estate-level event log whose `migration` event class
(spec § 5.6) exists for data moving in or out of an estate.

Receipt diary entry shape (both ports):

| Field | Value |
|---|---|
| `agentName` | `"vaultkit"` (`VaultBridge.receiptAgentName`) |
| `topic` | `"vault-receipt"` |
| `wing` / `room` | `"wing_vaultkit"` / `"receipts"` |
| `filedAt` | caller-supplied `now`, unconverted (Swift: `Date`; Rust: epoch **milliseconds**, the unit the diary's timestamp codec and the HLC boundary consume) |
| `embeddingModelID` | `"no-embedding"` |
| `operationalBitmap` | `DiaryEventClass.migration` ∣ `DiarySeverity.info << 4` ∣ `DiaryActorClass.migrationTool << 7` |
| `entry` | canonical JSON, fixed key order, identical across ports |

Entry JSON: export:
`{"operation":"vault-export","scope":"<raw>","destination":"<path>","notesExported":N,"excludedSecretTier":N,"excludedPrivateTier":N,"occurredAt":"<ISO8601>"}`

A resident export that withholds a note under a rejected-note hold (S-33,
VAULTKIT_SPEC § 6), or skips a note because its vault file changed after the
service last read or wrote it (BUG K-901, VAULTKIT_SPEC § 6), does not count
that note in `notesExported`, and the receipt carries the same count. The key
set is unchanged.

Entry JSON: import:
`{"operation":"vault-import","source":"<path>","drawersWritten":N,"drawersUpdated":N,"itemsSkipped":N,"tunnelsCreated":N,"drawersSkippedPartialWrite":N,"occurredAt":"<ISO8601>"}`

Both ports write this import shape, including `drawersSkippedPartialWrite` (`VaultBridge+WriteImportReceipt.swift:10-24`, `vault_bridge/import_notes.rs:177-186`; the Rust report field is `vault_bridge/import_report.rs:57`). `importMemPalace` / `import_mem_palace` share the import core, so their receipt has the same shape. The export, palace and JSON seed receipts match across ports.

Entry JSON: direct palace import (`PalaceBridge`; a refused update counts in
`drawersSkippedPartialWrite`, the same key and position as the vault-import
receipt):
`{"operation":"palace-bridge-import","source":"<path>","drawersWritten":N,"drawersUpdated":N,"itemsSkipped":N,"tunnelsCreated":N,"drawersSkippedPartialWrite":N,"occurredAt":"<ISO8601>"}`

Entry JSON: JSON seed import (`JsonImportBridge`):
`{"operation":"json-import","source":"<path>","seedName":"<name>","drawersWritten":N,"drawersAlreadyPresent":N,"factsWritten":N,"factsAlreadyPresent":N,"tunnelsCreated":N,"tunnelsAlreadyPresent":N,"subjectsProvided":N,"subjectsDebt":N,"seedSha256":"<hex>","occurredAt":"<ISO8601>"}`

The JSON seed import keeps its abort on a refused batch and carries no
refused-count report field or receipt key: phase 3 skips exactly matching
lineages or throws "lineage collision" before any write, so the occupied-lineage
typed refusal is unreachable for a single writer (S-49).

Receipts are read back via the existing diary query surface:
`GeniusLocusKit.readDiaryEntries(in:agentName:lastN:now:)` (Swift) /
`EstateCoordinator::diary_entries(handle, agent_name, last_n)` (Rust)
with `agentName == VaultBridge.receiptAgentName`.

### Sensitivity frontmatter passthrough (the data-movement contract Decision 2)

Export writes a `sensitivity:` frontmatter key (`elevated` / `restricted` /
`secret` labels; `normal` omitted as the default) so the tier survives a
round trip. Import reads the key into `CaptureFrame.sensitivity` when the
adapter supplies it; absent or unrecognised labels land at the `.normal`
capture default. Import itself is ungated: arrival is free.

**Sensitivity floor on re-import (declassification defense).** A re-import
may RAISE a drawer's tier but never LOWER it. `moot_id` values ride exported
notes by design (round-trip identity), so without a floor a hostile vault
file carrying a victim's `moot_id` plus `sensitivity: normal` would
downgrade the victim drawer through the supersession cascade and then ride
bulk export. `VaultBridge.importVault` snapshots the current tier of every
believed drawer across all sensitivity levels and `DrawerMapping.importNote`
raises the incoming `CaptureFrame.sensitivity` to `max(incoming, existing)`
before capture. Both ports.

The raise direction is intentional: a re-import MAY promote a drawer to a
higher tier. A hostile vault file can therefore raise (but not lower) a
victim drawer's tier: a bounded, reversible denial of bulk export of that
one drawer. The owner re-lowers via the in-app sensitivity control
(`Estate.mutate(.correctSensitivity(...))`), NOT through the file channel:
lowering via an untrusted file is the exact attack the floor blocks, so the
asymmetry is by design.

## aria-mcp tool family: `moot_vault_*` (the Vault MCP contract)

The aria-mcp server exposes `VaultBridge` (plus drift detection and a
candidate seam) as four tools. Both the Swift and Rust ports are live. All
four require `vaultPath`; `export`/`import` accept an optional `estateID`
(omit for the default estate). `moot_vault_export` accepts an optional
`scope` argument (any `VaultExportScope` raw value, including
`"believed-including-private"`: the tool layer parses scopes
data-driven from the enum, so the private-tier case flows through with no
tool-surface change).

| Tool | Args | Effect |
|---|---|---|
| `moot_vault_export` | `vaultPath`, `estateID?`, `scope?` | `VaultBridge.export(scope:)`, then stamp the drift manifest from the export's written-paths receipt (`ExportReport.notePaths`, manifest schema v2). Result: note count + path + scope used. `scope` defaults to `"exportable"` (CAND-032). |
| `moot_vault_import` | `vaultPath`, `estateID?` | `VaultBridge.importVault`. Result: `ImportReport` counts. |
| `moot_vault_status` | `vaultPath` | Report manifest presence + note count + last-export time. Pure filesystem read. |
| `moot_vault_reconcile` | `vaultPath`, `apply?` | Re-hash notes, diff vs the manifest, and surface the FULL import set, candidates union the notes the estate does not hold (`VaultBridge.reconcileSelection` in dry-run, `importVaultReconciling` in apply; one shared computation, so apply never imports a note the dry-run would not list, VR-01 Finding B). With `apply`, imports exactly the surfaced set and re-stamps the manifest for imported paths (schema v2 convergence); deletions are reported, never actioned. |

### Drift manifest (B-7, VaultKit owned)

VaultKit owns the manifest's codec, merge and lock (S-544 item 3). The
resident service reads and advances it (Resident vault sync, above); the
AriaMcpKit tools (`moot_vault_export`, `moot_vault_reconcile`) adopt it in
their own order. The manifest is a sidecar at `.moot/export-manifest.json` <!-- external -->
inside the vault (a hidden dir → invisible to `ObsidianAdapter.toIR`'s
`.skipsHiddenFiles` enumerator), mapping each note's vault-relative path →
**SHA-256** (CryptoKit, a system framework) and, from schema version 2, the
`id` of the drawer row the stamp certifies.

```swift
public struct VaultExportManifest: Sendable, Equatable {
    public static let relativePath = ".moot/export-manifest.json" // <!-- external -->
    public static let schemaVersion = 2
    public var version: Int?            // nil: legacy manifest (no `version` key)
    public var exportedAt: String       // ISO 8601 instant of the last merge
    public var noteCount: Int           // as read if present; else, and after a merge, the entry count
    public var files: [String: VaultExportManifestEntry]   // by vault-relative path
    public func merging(_ stamps: [String: VaultExportManifestEntry],
                        stampedAt: Date) -> VaultExportManifest
    public static func decode(_ data: Data) throws -> VaultExportManifest
    public func encoded() -> Data
    public static func read(vaultURL: URL) throws -> VaultExportManifest?
    @discardableResult
    public static func merge(_ stamps: [String: VaultExportManifestEntry],
                             stampedAt: Date, vaultURL: URL) throws -> VaultExportManifest
}
public struct VaultExportManifestEntry: Sendable, Equatable {
    public var sha256: String           // lowercase hex of the file's UTF-8 bytes
    public var drawerID: String?        // JSON key `drawerID`; nil when no row
    public init(sha256: String, drawerID: String?)
    public static func sha256Hex(of text: String) -> String
}
```

- **Decode** accepts any valid JSON layout (compact or pretty, `\/` or `/`)
  nested at most 127 deep. The root and `files` are objects, `exportedAt` a
  string, `version` an integer when present, `noteCount` an integer when
  present and, when absent, the number of entries in `files`, each entry an
  object with a string `sha256` and a string or absent/`null` `drawerID`.
  Anything else throws `VaultKitError.adapterError`. Unknown keys, top-level
  and in entries, are kept.
  Unknown numbers keep their JSON text. When two keys of an object are
  canonically equivalent (equal in Unicode NFC, the equality Swift's `String`
  uses), they are one key: the first keeps its own bytes and its value, and
  later values must still be valid JSON. Input that is not valid JSON, or that
  nests arrays and objects more than 127 deep (the root object counts as
  one), throws
  `VaultKitError.adapterError("The export manifest is not valid JSON")`.
- **Canonical bytes** (`encoded()`): compact; keys sorted by their UTF-8
  bytes; strings escape only `"`, `\` and U+0000–U+001F (`\b \f \n \r \t`,
  the rest as lowercase `\u00xx`), with `/` and non-ASCII raw; integers as
  plain decimals; `version` and `noteCount` keep their integer rule (decoded
  as integers, `2.0` and `1e0` accepted, written as plain decimals); unknown numbers, top-level
  and in entries (integers of any size, `7.0`, `1e2`, any precision), are
  written exactly as read; `drawerID` omitted when `nil`, `version` omitted when `nil`;
  no trailing newline. The golden vectors are
  `packages/kits/VaultKit/Tests/VaultKitTests/Fixtures/resident/export_manifest_v2_golden.json`.
- **Merge** (`merging`): a stamped path's entry is replaced whole, the entry
  being the one whose key is canonically equal to the path, and the replaced key
  keeps its existing bytes (nothing of the old entry carries over, because each
  stamp names the row it certifies); two stamps whose paths are canonically
  equal are one entry, under the first stamp's path bytes and holding the last
  stamp, in the order the stamps were made;
  unstamped entries and top-level unknown keys are kept; a legacy manifest's
  entries are dropped, since their hashes certify no row. The result is at
  version 2, `exportedAt` is `stampedAt` in UTC ISO 8601, and `noteCount` is
  the entry count.
- **Disk** (`read`, `merge`): `read` returns `nil` when there is no manifest.
  `merge` creates `.moot` when absent and holds an in-process lock and
  `flock(LOCK_EX)` on `.moot/export-manifest.json.lock` across the read, the <!-- external -->
  merge and the write; the new bytes go to a fresh temporary file in `.moot`,
  are fsynced, and are renamed over the manifest. Both refuse a `.moot` that is
  not a directory inside the vault after symlink resolution, and a manifest
  path that is a symbolic link or not a regular file. `merge` also refuses an
  existing manifest that does not decode or whose `version` is above 2, and
  leaves the file untouched. Every failure is `VaultKitError.adapterError`.

A manifest entry is a **certification** that the note's disk content agreed
with the estate's record at stamp time. Schema `version: 2` manifests
therefore stamp **only** the paths the export wrote
(`ExportReport.notePaths`): never a whole-disk enumeration, which would
certify foreign, scope-excluded, or user-edited-but-unexported notes that
nobody verified. `reconcile` recomputes each current `.md` file's SHA-256
and classifies: **added** (not in manifest → changed / needs review),
**modified** (hash differs), **deleted** (in manifest, gone from disk).
A **legacy manifest** (no `version` key) carries no trustworthy prior
hashes: every current note is classified changed / needs review, fail
toward surfacing, never silence.

### Candidate seam (return-only)

`reconcile` surfaces each changed/needs-review file as a candidate
(`stableSourceKey`, vault path, new content hash) for the downstream
dreaming/Proposal loop, and lists the missing set (estate-lacks) alongside:
the full import set an apply would action (the review gate, VR-01
Finding B). It is **return-only**: no QueueKit instance is mounted in the
MCP dispatch context (the Vault MCP contract decision d). The tool layer
produces candidates only: it writes no Proposal noun, and deletions are
reported, never actioned (no drawer is expunged). Apply mode's only
side-channel write is the manifest re-stamp for imported paths: the B-7
sidecar, not a substrate noun; the dry-run writes
nothing.

## Invariants honoured

- **I-5**: every captured drawer carries non-empty content/room/udcCode/
  addedBy/embeddingModelID. Empty-content notes are skipped, never emitted.
- **No new substrate enum case, bitmap bit, or SQLite column.**
- **Idempotent on `stableSourceKey`**: re-import supersedes (drawer count
  stable) and de-duplicates tunnels by stable (source wing, source room, target room, label, kind) signature.
- **Dates** serialized in LocusKit's ISO8601 form (`.withInternetDateTime`
  + `.withFractionalSeconds`).

## Swift/Rust Concordance

The Rust port is the crate `vault-kit` (lib target `vault_kit`). One row
per ported type; Swift-only and Rust-only types have a row with the other
side marked absent.

| Swift type | Rust type | Module | Notes |
|---|---|---|---|
| `Block` | `Block` | `vault_kit::note_ir` | Identical field names (`kind`, `text`). `Block::markdown(text)` convenience matches Swift default. |
| `WikiLink` | `WikiLink` | `vault_kit::note_ir` | `alias: Option<String>` matches Swift `alias: String?`. |
| `SourceRef` | `SourceRef` | `vault_kit::note_ir` | `byte_size: Option<i64>` (Rust) vs `byteSize: Int?` (Swift). |
| `OccurredAt` | `OccurredAt` | `vault_kit::note_ir` | `iso8601: String` in both. No `Date`-typed field in Rust (language-neutral boundary). |
| `NoteIR` | `NoteIR` | `vault_kit::note_ir` | `flattenedBody` -> `flattened_body()`. `frontmatter: [String:String]` -> `HashMap<String,String>`. `mootID: UUID?` -> `moot_id: Option<Uuid>`. `NoteIR(mootID:)` -> `NoteIR::with_moot_id(…, moot_id)`. Full-fidelity fields: `facts` -> `facts: Vec<FactIR>`, `pathComponents` -> `path_components`, `scope: [String:String]` -> `scope: BTreeMap<String,String>` (deterministic iteration), `kind` -> `kind`. Rust derives `PartialEq` (not `Eq`: `FactIR.confidence: Option<f64>`). JSON keys are the Swift Codable names verbatim via serde renames. |
| `FactIR` | `FactIR` | `vault_kit::note_ir` | `validFrom`/`validTo`/`confidence` -> `valid_from`/`valid_to`/`confidence` (serde-renamed to the Swift keys). `FactIR::new(s, p, o)` = bare triple convenience. |
| `CorpusDocument` | `CorpusDocument` | `vault_kit::corpus_document` | `currentFormatVersion` -> `CURRENT_FORMAT_VERSION` (`i64`). `canonicalJSON()` -> `canonical_json() -> Result<String, VaultKitError>`. `decode(_:)` -> `CorpusDocument::decode(&str)`. Same strict version gate; same golden fixture byte-for-byte. |
| `VaultClassMarker.backfill(storage:)` | `backfill(&dyn Storage)` | `vault_kit::vault_class_marker` | Returns the count changed (`Int` / `usize`); same rule (LocusKit `VaultImportRule.matches` / `vault_import_rule::matches`; sets bit 30 only, bit 18 untouched). `JsonImportBridge.addedBy` / `PalaceBridge.addedBy` and the Rust `ADDED_BY` consts are the rule's actor constants. Both refuse, before any row is changed, a store LocusKit's current open path refuses as needing migration (`frozenSchemaRequiresMigration` / `FrozenSchemaRequiresMigration`). |
| `VaultExportScope` | `VaultExportScope` | `vault_kit::vault_export_scope` | Same 5 cases (incl. `believedIncludingPrivate` -> `BelievedIncludingPrivate`). `filterChain: [Filter]` -> `filter_chain() -> Vec<Filter>`. `includesPrivateTier` -> `includes_private_tier()`. `rawValue` -> `as_str()`; `init(rawValue:)` -> `from_str(&str) -> Option<Self>`; `allCases` -> `all_cases()` (plus `all_strs()`). Rust `Default` = `Exportable` (mirrors Swift default). Rust uses `Filter::AutomatedConfirmedOnly` (mirrors Swift `automatedConfirmedOnly`). |
| `VaultAdapter` (protocol) | `VaultAdapter` (trait) | `vault_kit::vault_adapter` | `toIR(vaultURL:)` -> `to_ir(&Path)`. `toIR(vaultURL:includingPaths:)` -> `to_ir_filtered(&Path, Option<&HashSet<String>>)` (both defaulted: read all, then filter). `fromIR(_:to:)` -> `from_ir(&[NoteIR], &Path)`. `fromIR(_:to:progress:)` -> `from_ir_with_progress(&[NoteIR], &Path, Option<&VaultProgress>)`. |
| `ObsidianAdapter` | `ObsidianAdapter` | `vault_kit::obsidian_adapter` | OKF v0.1 superset in default mode. `pureObsidianLinks: Bool` (Swift) / `pure_obsidian_links: bool` (Rust), default `false`. `init(pureObsidianLinks:)` (Swift) / `with_options(pure_obsidian_links)` (Rust). Default `init()`/`new()` unchanged (source-compatible). Emits `type:` frontmatter key, frontmatter `tags:` array, standard-md links (default) or wikilinks (pure mode), `index.md` per folder. Skips `index.md`/`log.md` on read. Both ports parse wikilinks AND standard-md links on read (`parseAllLinks`/`parse_all_links`). Hidden files skipped. Parses `moot_id` frontmatter key into `NoteIR.moot_id`. |
| `ExchangeAdapter` | `ExchangeAdapter` | `vault_kit::exchange_adapter` | `decode(_:)` -> `decode(&[u8])`; `encode(_:) -> Data` -> `encode(&ExchangeExport) -> Result<String, VaultKitError>`. Identical field mapping, stable-source-key sort, canonical write form, and filename-derived corpus name in `fromIR`/`from_ir`. Both create the export file exclusively: an existing entry at the destination, a symbolic link included, is `exportTargetExists` / `ExportTargetExists`, refused at publish by a hard link (a link by a no-follow check before and again right before publishing), with the same exclusive-create fallback where hard links are unsupported. Decode failure: Foundation `DecodingError` (Swift) / `VaultKitError::Serialization` (Rust); encode failure: Foundation `EncodingError` (Swift) / `VaultKitError::Serialization` (Rust). Shared decode and canonical-encode fixtures (the latter byte-for-byte) exercised by both suites. |
| `ExchangeExport` | `ExchangeExport` | `vault_kit::exchange_adapter` | `name` + `notes`, identical. |
| `MemPalaceChromaAdapter` | `MemPalaceChromaAdapter` | `vault_kit::mem_palace_chroma_adapter` | Identical three-store read (chroma collections, tunnels.json, KG), identical field mapping, byte-identical `originDate` normalization (`canonicalISO8601(fromMemPalace:)` -> `canonical_iso8601_from_mem_palace`). Numeric metadata stringified by SQLite `CAST` in both. Swift opens through PersistenceKitSQLite's `SQLiteOpen.sqliteOpenV2` with `SQLITE_OPEN_READONLY`, on the vendored SQLCipher engine the binary links (SQLCipher 4.16.0 / SQLite 3.53.1). Rust opens through `persistence_kit::sqlite_open_v2` (`rusqlite` with persistence-kit's features plus `hooks`) with `SQLITE_OPEN_READ_ONLY` (`PalaceBridge`) and `SQLITE_OPEN_READ_ONLY | SQLITE_OPEN_NO_MUTEX` (`MemPalaceChromaAdapter`). On an initialisation refusal both ports propagate the typed StorageError with `rc`: Swift rethrows `StorageError.sqliteInitializeFailed(rc:)`; Rust returns `VaultKitError::SqliteInitializeRefused(StorageError)` (VAULTKIT_SPEC § 6). A shared fixture palace is asserted by both suites. |
| `MCPStdioClient` | `McpStdioClient` | `vault_kit::mcp_stdio_client` | Local stdio MCP client (JSON-RPC 2.0, one object per line). Swift is an `actor` with `async` methods (`connect`/`listTools`/`callTool(_:arguments:)`/`disconnect`); Rust is a blocking struct (`connect(command)`/`list_tools`/`call_tool(name, Value)`). Both launch via `/usr/bin/env` with leading `KEY=value` env-prefix tokens. A request written to a server that has exited or closed its stdin fails as a typed error (Swift `MCPClientError` with code `transport`: the stdin pipe is marked `F_SETNOSIGPIPE` and close-on-exec and written with the throwing write; Rust `McpClientError::Io` with `BrokenPipe` if the write fails, or `McpClientError::Protocol("stdio stream closed before a full message")` if the write is accepted and the read hits end of file, whichever the OS reports first; Rust's runtime ignores SIGPIPE), never a SIGPIPE that ends the caller (1.23.0). `MCPCallResult.textBlocks`/`rawResultJSON` -> `McpCallResult.text_blocks`/`raw_result_json`. |
| `PalaceJSONValue` | `serde_json::Value` | `vault_kit` (Swift `PalaceJSONValue.swift`) | The loosely-typed JSON carrier for the four-noun envelope-field maps. Swift defines a `PalaceJSONValue` Codable enum (null/bool/number/string/array/object) with canonical encoding + a `.foundationValue` bridge for `callTool`; Rust uses `serde_json::Value` natively. Both serialize maps key-sorted (Swift `.sortedKeys`; Rust `BTreeMap`) so envelopes are byte-identical. |
| `PalaceNoun` | `PalaceNoun` | `vault_kit::palace_item` | The four-noun discriminator (`drawer`/`tunnel`/`kgFact`/`diaryEntry`). Swift `enum: String` (lowerCamelCase raw values); Rust enum with `#[serde(rename)]` to the same raw values. Drives tool choice, the assigned-id key, the verify strategy. |
| `PalaceItem` | `PalaceItem` | `vault_kit::palace_item` | The language-neutral four-noun pump carrier: `noun`, `sourceID`/`source_id`, `body`, `nativeFields`/`native_fields`, `envelopeFields`/`envelope_fields`. The read seam: the caller projects each GLK noun to a `PalaceItem` and injects the stream (the Palace pump contract). Swift maps use `[String: PalaceJSONValue]`; Rust uses `BTreeMap<String, serde_json::Value>`. |
| `PalaceEnvelopePayload` | `PalaceEnvelopePayload` | `vault_kit::palace_payload_envelope` | The typed `NoteIR`-drawer envelope payload (frontmatter, links, tags, facts, …). Field names match the Swift Codable keys verbatim via serde renames. Used by the drawers-only `NoteIR` pump path. |
| `PalacePayloadEnvelope` (codec) | `palace_payload_envelope` (fns) | `vault_kit::palace_payload_envelope` | The ONE versioned envelope codec for all four nouns. Typed-payload path: `encode(body:payload:)`/`decode(content:)`/`reconstructNote(content:fallbackKey:)`. Generic four-noun path: `encodeFields(body:fields:)`/`decodeFields(content:)` -> `encode_fields`/`decode_fields`. Marker `<!-- MOOT-ENVELOPE v1 … MOOT-ENVELOPE -->`; canonical JSON (sorted keys, no slash escaping). Empty field map -> body unchanged (no empty envelope). `DecodeError`/`EnvelopeDecodeError`: `unsupportedVersion`/`unterminated`/`malformedJSON`. Byte-identical envelopes both ports: shared conformance vectors (bitmaps as integers to match Swift `JSONEncoder`). |
| `PalaceDrawerArgs` | `PalaceDrawerArgs` | `vault_kit::palace_pump_mapping` | The drawer-only `NoteIR` mapping result (wing/room/content/sourceFile/addedBy). `PalacePumpMapping.makeArgs(for:)` -> `make_args(note)`. |
| `PalaceCall` | `PalaceCall` | `vault_kit::palace_pump_mapping` | The four-noun mapping result: `tool` + `arguments` (`[String: PalaceJSONValue]` / `BTreeMap<String, serde_json::Value>`). `PalacePumpMapping.call(for:)` -> `call(item)` dispatches per noun to add_drawer / create_tunnel / kg_add / diary_write. KG envelope rides `source_closet` (never the 128-capped object); tunnel envelope rides `label`; an empty envelope sends no `source_closet`. |
| `PalacePumpMapping` | `palace_pump_mapping` | `vault_kit::palace_pump_mapping` | Tool-name constants (`addDrawerTool`/`createTunnelTool`/`kgAddTool`/`diaryWriteTool`/`getDrawerTool` -> `ADD_DRAWER_TOOL` etc.), `pumpActor`/`PUMP_ACTOR`, and the per-noun `placement`/`sanitize` for drawers. Pure, deterministic, byte-identical. |
| `PalaceResponseParsing` | `palace_response_parsing` | `vault_kit::palace_response_parsing` | `parseAddDrawerID`/`parseGetDrawer` -> `parse_add_drawer_id`/`parse_get_drawer`; `parseAssignedID(textBlocks:idKey:)` -> `parse_assigned_id`; `assignedIDKey(for:)` -> `assigned_id_key` (drawer→`drawer_id`, tunnel→`id`, kgFact→`triple_id`, diaryEntry→`entry_id`). `PalaceFetchedDrawer`/`PalaceResponseError` mirrored. |
| `PalaceDriftDetector` | `palace_drift_detector` | `vault_kit::palace_drift_detector` | `expectedManifest` -> `expected_manifest()`: the four write tools (one per noun) + read/verify tools (`get_drawer`/`list_tunnels`/`kg_query`/`diary_read`/`list_drawers`/`search`). `diff(live:expected:)` -> `diff(&live, &expected)`. `PalaceExpectedTool`/`PalaceLiveTool`/`PalaceDriftFinding`/`PalaceDriftError` mirrored; findings in deterministic order. |
| `PalacePump` | `PalacePump` | `vault_kit::palace_pump` | The outbound pump. `init(client:queue:delayPerItem:now:)` (holds the client, the QueueKit checkpoint and an injected clock) -> `new(delay_per_item)` (client, queue and `now_millis` passed per call). `checkDrift()` -> `check_drift(&mut client)`: the drift gate on its own. `PalacePumpError`: Swift `driftDetected`, `counterExhausted(HLCError)`; Rust `DriftDetected`, `Client`, `Io`, `Mapping`. Drawers-only `NoteIR` path: `enqueue`/`drain`/`run(estate:kit:scope:now:)` -> `run(client, queue, coordinator, handle, scope, now_millis)` (both ports take `now` last, after `scope`; Swift's `run` uses `now` for the projection and the clock from `init` for job stamps). Canonical four-noun path: `enqueueItems`/`drainItems`/`runItems(_:)` -> `enqueue_items`/`drain_items`/`run_items` (caller injects `[PalaceItem]`). Drift gate runs first. Per-noun write → assigned-id parse → read-back verify → checkpoint. Swift checkpoints with QueueKit (`PalaceItemJobPayload`); Rust uses a dependency-free maildir-style `CheckpointQueue` (avoids serde_json `preserve_order` feature unification: see module header). `PalacePumpItemResult`/`PalacePumpResult` mirrored. |
| `JsonImportBridge` | `JsonImportBridge` | `vault_kit::json_import_bridge` | The JSON seed import (fourth lane). `init(kit:limits: = .default)` -> `new(Arc<Mutex<EstateCoordinator>>)` / `with_limits(Arc<Mutex<EstateCoordinator>>, limits)`. `importSeed(at:into:defaultWing:now:progress:mode:)` -> `import_seed(seed_path, handle, default_wing, now, progress, mode)`: both return `JsonImportReport`. Swift `public var limits`; Rust private field. Resume-check helpers: Swift internal (`seedLineageIDs(file:)`, `occupiedLineageIDs(handle:among:)`, `firstMismatch(record:stored:names:defaultWing:)`, `presentRecords(file:handle:occupied:defaultWing:)`, `buildFrames(records:defaultWing:)`); Rust public (`seed_lineage_ids(file)`, `occupied_lineage_ids(&self, handle, lineage_ids)`, `first_mismatch(record, stored, names, default_wing)`, `present_records(&self, file, handle, occupied, default_wing)`, `build_frames(records, default_wing)`). `addedBy` / `ADDED_BY` = LocusKit's JSON importer actor. Not re-exported at the crate root. |
| `JsonImportBridge.PresentRecord` (internal) | `PresentRecord` | `vault_kit::json_import_bridge` | `drawerID`/`drawer_id`, `parentNodeID`/`parent_node_id`, `subjectMissing`/`subject_missing`. Swift internal, Rust public. |
| `JsonSeedFile` | `JsonSeedFile` | `vault_kit::json_import_bridge` | `parse(data:limits:now:)` -> `JsonSeedFile::parse(&[u8], &JsonImportLimits, now_ms)`. `supportedFormatVersion` -> `SUPPORTED_FORMAT_VERSION` (`i64`). `formatVersion`/`format_version`, `name`, `records` (file order), `facts`, `tunnels`. Validation messages pinned byte-identical. |
| `JsonSeedRecord` / `JsonSeedFact` / `JsonSeedTunnel` | `JsonSeedRecord` / `JsonSeedFact` / `JsonSeedTunnel` | `vault_kit::json_import_bridge` | Same fields; `eventTime: Date` -> `event_time_ms: i64`, `captureDate: Date?` -> `capture_date_ms: Option<i64>`, `recordID` -> `record_id`. |
| `JsonImportLimits` | `JsonImportLimits` | `vault_kit::json_import_bridge` | `maxSeedFileBytes`/`max_seed_file_bytes` (default 512 MiB), `maxRows`/`max_rows` (default 2,000,000). Swift `.default`; Rust `Default`. |
| `JsonImportReport` | `JsonImportReport` | `vault_kit::json_import_bridge` | Same twelve fields, snake_case in Rust; `subjectsProvided`/`subjectsDebt` are `Int` in Swift, `i64` in Rust; `drawerIDByRecordID: [String: String]` -> `drawer_id_by_record_id: BTreeMap<String, String>`. Not re-exported at the crate root. |
| `ImportPolicy` (internal) | `import_policy` (public module) | `vault_kit::import_policy` | `bulkWindow` -> `BULK_WINDOW` (2,000), `streamThreshold` -> `STREAM_THRESHOLD` (250,000), `useBulk(itemCount:)` -> `use_bulk(item_count)`. |
| `MemPalaceImportLimits` | `MemPalaceImportLimits` | `vault_kit::mem_palace_chroma_adapter` | Five limits, identical defaults (see the limits table). `sqliteProgressGrain: Int32` / `sqlite_progress_grain: usize`. Rust also exports each default as a `MAX_*` / `SQLITE_PROGRESS_GRAIN` constant. |
| `MemPalaceImportBudget` | `MemPalaceImportBudget` | `vault_kit::mem_palace_chroma_adapter` | One budget per import. Swift `final class` with `limits`, `rowsRead`, `bytesMaterialized` public and the charge methods internal; Rust struct with private fields and public `new`, `limits`, `install_progress_guard`, `vm_step_limit_exceeded`, `charge_row`, `charge_tunnels_file`, `step_limit_error`, `map_sql_error`. Rust's `install_progress_guard` returns `Result<(), VaultKitError>` because installing can fail on rusqlite 0.44; Swift's install cannot fail. |
| `VaultResidentService` | `VaultResidentService` | `vault_kit` | The resident vault sync (section above). Swift `actor`; Rust synchronous, on OS threads (a watcher tick thread and an estate-poll thread). `init(kit:handle:vaultURL:pollIntervalSeconds:estatePollSeconds:now:)` -> `new(coordinator: Arc<Mutex<EstateCoordinator>>, handle: EstateHandle, vault_path: impl Into<PathBuf>, config: VaultResidentConfig, now: ResidentClock)`. `start() async throws` -> `start(&self) -> Result<(), VaultResidentError>`; `stop() async` -> `stop(&self)`. `pendingConflicts` / `blockedDeletions` / `blockedImports` -> `pending_conflicts()` / `blocked_deletions()` / `blocked_imports()`, each returning a `Vec` copy, oldest first. One FIFO cycle gate admits every cycle (startup resync, vault check, estate export) one at a time. Dropping the Rust service stops it. Rust runs the import, export, conflict decision, rejection holds, failed-import retry, export defer and startup resync cycles as Swift does, with the export-manifest stamps and their pre-clear, the restart decision (S-36) and the `BlockedVaultImport` reason (S-545); each stamp's row id comes from the export projection's `drawer_id_by_lineage`. The restart decision is crate-private, as Swift's is internal. |
| `VaultWatcher` | `VaultWatcher` | `vault_kit` | Swift `actor`; Rust struct polling on one thread per `start`. `init(vaultURL:pollIntervalSeconds:)` (`Int`, default 10) -> `new(vault_path: PathBuf, poll_interval_seconds: u64)` (no default). `start(onChange:)` (async handler) -> `start(&self, on_change: impl Fn(Vec<String>, Vec<String>) + Send + Sync + 'static) -> Result<(), VaultResidentError>`, which refuses a zero poll interval with `InvalidPollInterval` (setting "vault poll interval") before the first snapshot; the handler gets changed paths, then deleted paths, each sorted. `stop()` -> `stop(&self)`; dropping the Rust watcher stops it. `vaultURL` / `pollIntervalSeconds`: no public accessor in either port (S-652: no caller in any zone). |
| `VaultResidentError` | `VaultResidentError` | `vault_kit` | `vaultNotFound(path:)` -> `VaultNotFound { path: String }`; `invalidPollInterval(setting:seconds:)` -> `InvalidPollInterval { setting: String, seconds: i64 }`. Rust's Display equals Swift's `description`: `VaultResidentService: vault directory not found at '<path>'` and `VaultResidentService: the {setting} must be at least 1 second (got {seconds})`. |
| `ReconcileReport` | `ReconcileReport` | `vault_kit` | `syncCount` / `conflictsResolved` / `vaultDeletionsBlocked` -> `sync_count` / `conflicts_resolved` / `vault_deletions_blocked`. `Int` -> `usize`. Swift's `init` defaults every count to 0; Rust's `Default` is all zero. |
| `ResidentConflict` | `ResidentConflict` | `vault_kit` | `lineageID: UUID` -> `lineage_id: Uuid`, `vaultPath` -> `vault_path`, `estateContent` -> `estate_content`, `detectedAt: Date` -> `detected_at: i64` (epoch milliseconds). No `id` in either port; use `lineageID` / `lineage_id` (S-652). |
| `BlockedVaultDeletion` / `BlockedVaultImport` | `BlockedVaultDeletion` / `BlockedVaultImport` | `vault_kit` | `vaultPath` -> `vault_path`, `detectedAt: Date` -> `detected_at: i64` (epoch milliseconds). `BlockedVaultImport.reason: BlockedVaultImportReason` -> `pub reason: BlockedVaultImportReason`; `init(vaultPath:detectedAt:reason: = .screenRejected)` -> `new(vault_path, detected_at)` (always `ScreenRejected`) and `with_reason(vault_path, detected_at, reason)`. |
| `isVaultFenced(exportability:)` | `is_vault_fenced(exportability: AdjectiveExportability) -> bool` | `vault_kit` | True unless the exportability is public, in both ports. |
| `init`'s `pollIntervalSeconds` / `estatePollSeconds` | `VaultResidentConfig { poll_interval_seconds: u64, estate_poll_seconds: u64 }` | `vault_kit` | Rust gathers the two intervals in one struct; `Default` is 10 and 60, Swift's parameter defaults. |
| _(none)_ | `ResidentClock` (`Arc<dyn Fn() -> i64 + Send + Sync>`) | `vault_kit` | Rust's service takes a required clock returning epoch milliseconds, the instant of every record it writes. Swift's `init` takes the clock as its `now: @escaping @Sendable () -> Date` parameter, also required; Rust names the type, Swift spells the closure inline. |
| `CorpusProjection.externalCorpus(name:notes:)` | `corpus_projection::external_corpus(name, notes)` | `vault_kit::corpus_projection` | Identical mapping to `genius_locus_kit::ExternalCorpus`. |
| `DrawerMapping` | `DrawerMapping` | `vault_kit::drawer_mapping` | `init(addedBy:embeddingModelID:)` (all defaulted) -> `new(added_by, embedding_model_id)` (all explicit). Neither port links EideticLib or has a classification flag: the GeniusLocusKit capture seam classifies imported drawers in both ports (R-118). `slug(from:id:)` (internal) -> `slug(content, id)`. `sanitizeSlug(_:)` (private) -> `sanitize_slug(input)` (public). `noteIR(from:wing:room:references:kgFacts:)` (internal) -> `note_ir_from(drawer, wing, room, references, kg_facts)`. `buildNoteFrame` / `applyNotePostCapture` / `makeCaptureFrame` (internal) -> `build_note_frame` / `apply_note_post_capture` / `make_capture_frame` (public). `export(kit:handle:now:scope:)` -> `export(coord, handle, now, scope)`: both return the tier-partitioned projection. `sensitivityLabel` / `sensitivity(fromLabel:)` -> `sensitivity_label` / `sensitivity_from_label` (identical label strings). |
| `DrawerMapping.ExportProjection` | `ExportProjection` | `vault_kit::drawer_mapping` | `notes` + `excludedSecretTier`/`excludedPrivateTier` -> `excluded_secret_tier`/`excluded_private_tier`. `drawerIDByLineage: [UUID: String]` -> `drawer_id_by_lineage: HashMap<Uuid, String>`: the exported drawers' row ids by lineage, the first row per lineage kept, in both ports. |
| `VaultExportManifest`, `VaultExportManifestEntry` | `VaultExportManifest`, `VaultExportManifestEntry` | `vault_kit` | `relativePath` / `schemaVersion` -> `RELATIVE_PATH` / `SCHEMA_VERSION` (2). `version: Int?` -> `version: Option<i64>`, `exportedAt` -> `exported_at`, `noteCount` -> `note_count: i64`, `files: [String: …]` -> `files: BTreeMap<String, …>`; entry `sha256`, `drawerID` -> `drawer_id: Option<String>`; unknown keys kept privately in both. `decode(_:)` -> `decode(&[u8]) -> Result<_, VaultKitError>` (`AdapterError` with Swift's messages): the same gate in both ports, valid JSON nested at most 127 deep, read without converting any number, so an unknown number of any size or precision is kept; input that is not valid JSON, or that nests arrays and objects more than 127 deep (the root object counts as one), is `AdapterError("The export manifest is not valid JSON")`. When two keys of an object are canonically equivalent (equal in Unicode NFC, the equality Swift's `String` uses), they are one key: the first keeps its own bytes and its value, and later values must still be valid JSON. `encoded()` -> `encoded() -> Vec<u8>`, the same canonical bytes (shared golden `export_manifest_v2_golden.json`); `merging(_:stampedAt: Date)` -> `merging(&stamps, stamped_at_epoch_seconds: i64)`; Rust adds `empty()` (Swift's merge base with no file); `VaultExportManifestEntry.init(sha256:drawerID:)` / `sha256Hex(of:)` -> `new(sha256, drawer_id)` / `sha256_hex(text)`. Unknown numbers, at the top level and in unstamped entries, are written exactly as read in both ports (`9007199254740993`, a 30-digit integer, `7.0`, `1e2` stay as written); `version` and `noteCount` accept an integer-valued number (`2.0`, `1e0`) and are written as plain integers, and an absent `noteCount` decodes as the number of entries in `files` in both ports (the shared golden's `noteCountAbsent*` cases). The shared golden's `losslessNumbers` case pins it. Disk: `read(vaultURL:)` -> `read(vault_path: &Path) -> Result<Option<_>, VaultKitError>`; `merge(_:stampedAt:vaultURL:)` -> `merge(&stamps, stamped_at_epoch_seconds, vault_path) -> Result<_, VaultKitError>`, the same exclusive `flock` on `.moot/export-manifest.json.lock`, no-follow opens and atomic temp-and-rename write, with Swift's messages (plus `Cannot resolve the vault path`, when Rust's path resolution fails). Rust builds for Windows (Swift does not): there `merge` holds `LockFileEx` (exclusive, waiting) on the same lock file across the read, the merge and the write; it opens the lock file, the manifest and the temporary file without following a final link (`FILE_FLAG_OPEN_REPARSE_POINT`), refuses a linked lock file with the unix text `Cannot open the export manifest lock: Too many levels of symbolic links` and writes nothing, and replaces the manifest by rename; `read` opens the manifest without following a link the same way. | <!-- external -->
| `BlockedVaultImportReason` | `BlockedVaultImportReason` | `vault_kit` | `screenRejected` / `importedWithoutStamp` -> `ScreenRejected` / `ImportedWithoutStamp`, with the same meaning: only `ScreenRejected` holds export to its path. Rust derives `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`. The `reason` field is in the `BlockedVaultImport` row above. |
| `DrawerMapping.ImportOutcome` | `ImportOutcome` | `vault_kit::drawer_mapping` | Same three cases: `Written`, `Updated`, `Skipped`. |
| `DrawerMapping.importNote(…existingSensitivityByLineage:…)` | `import_note(…existing_sensitivity_by_lineage…)` | `vault_kit::drawer_mapping` | Both take a `[UUID:AdjectiveSensitivity]` / `HashMap<Uuid,AdjectiveSensitivity>` map and enforce the no-downgrade sensitivity floor (`max(incoming, existing)`). The tunnel signature set (`existingTunnelSignatures` / `existing_tunnel_signatures`) holds each signature's UTF-8 bytes: `Set<[UInt8]>` / `HashSet<Vec<u8>>`, not a set of strings; the same on `applyNotePostCapture` (Swift internal) / `apply_note_post_capture`. |
| `DrawerMapping.lineageID(forStableSourceKey:)` | `DrawerMapping::lineage_id(key)` | `vault_kit::drawer_mapping` | FNV-1a 128-bit. Produces byte-identical `UUID`/`Uuid` for all inputs, verified by a shared conformance vector. |
| `ImportReport` | `ImportReport` | `vault_kit::vault_bridge` | `drawersWritten` -> `drawers_written`, etc. `Int` -> `usize`. `fieldsDropped: [String: Int]` -> `fields_dropped: BTreeMap<String, usize>` (BTree for deterministic iteration). `drawersSkippedUnchanged` -> `drawers_skipped_unchanged`, `drawersSkippedTombstoned` -> `drawers_skipped_tombstoned`, `drawersSkippedPartialWrite` -> `drawers_skipped_partial_write`, `enqueuedForEncode` -> `enqueued_for_encode`. All fields present in both ports. |
| `VaultBridge` | `VaultBridge` | `vault_kit::vault_bridge` | Rust is synchronous (no `async`); `now: i64` (ms-since-epoch) passed by caller (Swift: `now: Date`). `init(kit:adapter:mapping:)` (adapter and mapping defaulted) -> `new(Arc<Mutex<EstateCoordinator>>, Box<dyn VaultAdapter>, mapping)` (all explicit; `Mutex` is `std::sync::Mutex`, and the bridge locks it per step, VAULTKIT_SPEC I-19). `importVault(at:into:now:progress:mode:)` -> `import_vault(vault_path, handle, now, progress, mode)`. `export(estate:to:scope:now:progress:)` -> `export(handle, vault_path, now, scope, progress)`: both return `ExportReport`. `receiptAgentName` -> `RECEIPT_AGENT_NAME`. `importMemPalace(at:into:now:adapter:progress:mode:)` -> `import_mem_palace(palace_root, handle, now, &adapter, progress, mode)` (Rust takes the adapter explicitly; Swift defaults it). Path-scoped import: `importVault(at:includingPaths:into:now:progress:mode:)` -> `import_vault_filtered(vault_path, &candidate_paths, handle, now, progress, mode)`, the selection is pushed into the adapter, so unselected notes are never read. Reconcile import: `importVaultReconciling(at:allPaths:candidatePaths:into:now:progress:mode:)` -> `import_vault_reconciling(vault_path, &all_paths, &candidate_paths, handle, now, progress, mode)`, candidates union the notes the estate lacks, computed against the import's own estate snapshot; both ports return the report PLUS the selected set (Swift labeled tuple / Rust `(ImportReport, HashSet<String>)`). Dry-run twin: `reconcileSelection(allPaths:candidatePaths:into:now:)` -> `reconcile_selection(&all_paths, &candidate_paths, handle, now)`, same selection, no import; both ports pass `now` to the drawer-state scan. Swift's `now` is required. Both share one private import core (`importNotes` / `import_notes`) with `importVault` and one missing-set helper (`missingPaths` / `missing_paths`). Both write diary receipts on the same channel; both receipts match across ports: the export receipt, and the vault-import receipt with `drawersSkippedPartialWrite` written by both ports. |
| `PalaceBridge` | `PalaceBridge` | `vault_kit::palace_bridge` | Direct MemPalace → substrate import that bypasses NoteIR entirely. Reads all three palace stores (chroma.sqlite3 with collections `mempalace_drawers` / `mempalace_closets`, tunnels.json, knowledge_graph.sqlite3) and constructs native `CaptureFrame`/`TunnelCaptureFrame` calls. Swift: `init(kit: GeniusLocusKit, limits: MemPalaceImportLimits = .default)`; Rust: `new(Arc<Mutex<EstateCoordinator>>)` at the shipping limits, or `with_limits(Arc<Mutex<EstateCoordinator>>, MemPalaceImportLimits)`. Both carry `limits` (Swift `public var limits: MemPalaceImportLimits`; Rust a private field set by the constructor) and enforce the same four import ceilings as `MemPalaceChromaAdapter`: the palace root is untrusted input on this path too, and it is the one behind `moot_palace_import`. Applies four import guards (both ports): tombstone protection (withdrawn lineages not resurrected), content-idempotent dedup (unchanged active drawers skipped), sensitivity floor (re-import never downgrades tier), tunnel signature dedup (the source wing, source room, target room, label, kind signature prevents duplicates on re-import). KG entity and triple import also applies tombstone and content-idempotent guards. A KG entity or triple whose id is empty or NULL is refused and counted in `itemsSkipped` / `items_skipped` (both ports). A triple is a duplicate when its subject, predicate, object and palace key equal a stored fact's dedup anchor (`foreignSourceKey` / `foreign_source_key`, else `sourceDrawerID` / `source_drawer_id`); a triple with no palace key has the empty string as its key, and also matches a stored fact with no foreign key whose `sourceDrawerID` is the triple's own id; a keyed triple never matches by id. Tunnel and KG triple signatures are each one length-prefixed string per port (each part: its UTF-8 byte length, a colon, the text; `signatureKey` / `signature_key`), and the signature sets hold UTF-8 bytes. Both queue the import's drawers through GeniusLocusKit's enqueue-only entry and file a diary receipt under `VaultBridge.receiptAgentName` (`"vaultkit"`); the fact-vector pass runs in the background after the reply (Swift through `reindexMissingDeferred`, Rust through AriaMcpKit's `spawn_fact_vector_pass`), and a failed pass is logged with its facts left owed (ADR 0229). Swift: `async throws`; Rust: synchronous. `importPalace(at:into:now:progress:mode:)` -> `import_palace(palace_root, handle, now, progress, mode)`: both return `ImportReport`. Exposed as `moot_palace_import` MCP tool (PAR-PB-1). Returns the shared `ImportReport` (row above). Chroma rows are always written in `bulkWindow` / `BULK_WINDOW` windows; there is no streaming branch (VAULTKIT_SPEC I-17, B-10). |
| `ExportReport` | `ExportReport` | `vault_kit::vault_bridge` | `notesExported` -> `notes_exported`, `excludedSecretTier` -> `excluded_secret_tier`, `excludedPrivateTier` -> `excluded_private_tier`, `scope` -> `scope`, `notePaths` -> `note_paths` (written-paths certification receipt, VR-01). |
| `VaultKitError` | `VaultKitError` | `vault_kit::error` | Shared cases: `unsupportedFormatVersion(Int)` / `UnsupportedFormatVersion(i64)`, `adapterError(String)` / `AdapterError(String)`, `seedFileInvalid(String)` / `SeedFileInvalid(String)`, `exportBrickedEstate(drawerCount:reason:)` / `ExportBrickedEstate { drawer_count, reason }`, `exportTargetExists(String)` / `ExportTargetExists(String)` (the exchange export's destination already has an entry; payload the path). Swift conforms to CustomStringConvertible and LocalizedError; `description` and `errorDescription` are the Rust Display text for the five shared cases, pinned by the shared vector file `Tests/VaultKitTests/Fixtures/vault_kit_error_text_vectors.json`. Rust only: `Io`, `I5Violation`, `VerbError`, `StorageFailure { verb: String, class: persistence_kit::StorageErrorClass, reason: String }` (the verb that failed, the estate storage's error class and the reason text; Display `VaultKit storage failure: verb '<verb>' failed (<class>): <reason>`; `VerbError` stays for failures with no class), `Serialization`, `SqliteInitializeRefused(StorageError)`. Swift paths without a VaultKit case rethrow the GLK or Foundation error, and malformed corpus JSON surfaces as Foundation `DecodingError` (Rust's `Serialization` analogue). A MemPalace read whose read-only open is refused at SQLite initialisation: Swift rethrows `StorageError.sqliteInitializeFailed(rc:)` unchanged (typed, no VaultKit case); Rust returns `SqliteInitializeRefused` carrying the original StorageError, with `rc` kept and its Display verbatim, no prefix. Triggers: VAULTKIT_SPEC § 6. |
| `MCPClientError` | `McpClientError` | `vault_kit::mcp_stdio_client` | Swift: `public struct MCPClientError: Error, Sendable, CustomStringConvertible` with `code: Code` (`enum Code: String { case transport, unsupportedPlatform }`) and `description: String`, `public init(_ description: String, code: Code = .transport)`, and `public static let unsupportedPlatform` (the error raised where the stdio transport is unavailable). Rust: `pub enum McpClientError` with two cases: `Io(std::io::Error)` (spawn or pipe I/O, including `BrokenPipe`) and `Protocol(String)` (a JSON-RPC error or malformed response). Conceptually paired: both represent `MCPStdioClient`/`McpStdioClient` call failures. Names and shapes differ (Swift coded struct / Rust two-case enum). | 
| `PalacePayloadEnvelope.Decoded` | `Decoded` | `vault_kit::palace_payload_envelope` | Swift: `public struct Decoded` nested inside `PalacePayloadEnvelope`; carries a typed-payload `decode(content:)` result with `body: String` and `payload: PalaceEnvelopePayload`. Rust: top-level `pub struct Decoded`, same fields, flat not nested. Shape difference: Swift nested / Rust flat, sanctioned Swift-nested / Rust-flat idiom. |
| `PalacePayloadEnvelope.DecodedFields` | `DecodedFields` | `vault_kit::palace_payload_envelope` | Swift: `public struct DecodedFields` nested inside `PalacePayloadEnvelope`; carries a generic-field `decodeFields(content:)` result with `body: String` and `fields: [String: PalaceJSONValue]`. Rust: top-level `pub struct DecodedFields`, same fields, flat not nested. Shape difference: Swift nested / Rust flat, sanctioned Swift-nested / Rust-flat idiom. |
| `PumpJobPayload` (Swift internal) | `PumpJobPayload` | `vault_kit::palace_pump` | Swift: `struct PumpJobPayload: Codable, Sendable, Equatable` (internal); QueueKit job payload for checkpointing a pump item. Rust: `pub struct PumpJobPayload`, same fields. Shape: Swift internal struct (used within Swift QueueKit checkpointing path); Rust pub struct (exposed because Rust's `CheckpointQueue` writes the payload directly, and callers may need the type for deserialization). Behaviour is parity-bound via the pump item round-trip tests. |
| `PalaceItemJobPayload` (Swift internal) | `PalaceItemJobPayload` | `vault_kit::palace_pump` | The four-noun analogue of `PumpJobPayload`: the fully-built MemPalace call plus the noun and source id the drain needs for per-noun assigned-id parsing and round-trip verification. Fields: `noun: PalaceNoun`, `sourceID`/`source_id: String`, `body: String` (envelope-stripped, for verify comparison), `call: PalaceCall`. Swift: `struct PalaceItemJobPayload: Codable, Sendable, Equatable` (internal, used within the QueueKit checkpointing path). Rust: `pub struct PalaceItemJobPayload` (public because Rust's `CheckpointQueue.send_item`/`read_item_job` operate on it directly). Derives `Serialize`/`Deserialize` both legs. |
| _(no Swift equivalent)_ | `CheckpointQueue` | `vault_kit::palace_pump` | Rust-only dependency-free maildir-style filesystem checkpoint queue. The Rust pump cannot depend on `QueueKit` (a Swift package); this struct realises the same semantics locally. Each job is written atomically to `pending/` via a `.tmp-*` rename; draining moves completed jobs to `done/`, so a crash mid-run resumes from exactly where it stopped (GAP D). Public methods: `mount(root: &Path) -> Result<Self, io::Error>` (creates `pending/` and `done/` subdirectories, preserving any in-progress jobs on re-mount); `send(&mut self, payload: &PumpJobPayload)` (enqueues a drawer-only job); `send_item(&mut self, payload: &PalaceItemJobPayload)` (enqueues a four-noun job); `pending_jobs() -> Result<Vec<PathBuf>, io::Error>` (sorted drain order); `read_job(path: &Path)` / `read_item_job(path: &Path)` (deserialise a job file); `complete(path: &Path)` (move to `done/`). Swift equivalent is the `QueueKit` dependency injected into `PalacePump.init(queue:)`. |

**Test support, not product surface (S-506).** `vault-kit` has an off-by-default
`test-seams` feature, enabled only by the crate's own dev-dependency on itself.
It compiles the `vault_kit::test_seams` module (also compiled for the crate's
unit tests) for the crate's integration tests: `MemoryVault` (with
`manifest_bytes` / `set_manifest_bytes`, the export manifest's bytes, kept
apart from the notes), `service_over`,
the `ResidentServiceSeams` trait (`check_vault_now`, `export_estate_now`,
`is_running`, `waiting_cycle_count`, `set_cycle_hook`, `set_import_hook`),
`CycleStage`, `ImportStage`, `CycleGate`, `watcher_over` (a `VaultWatcher`
over a `MemoryVault`), `check_watcher_now`, `poll_watcher` (returning a
`SnapshotDelta`), `read_contained_vault_file`,
`read_contained_vault_file_after_open` (the contained read with a hook after
the no-follow open), `to_ir_before_read` (the import walk with a hook before
each note's read),
`from_ir_withholding`, `create_contained_parent` (the vault write's contained parent creation and symlink check), and the export-manifest disk helpers `lstat_type`,
`ensure_contained_directory`, `existing_bytes` and (Unix only) `lock_exclusive`
and `replace_export_manifest`, plus the exchange adapter's `stage_and_rename` and `publish_exclusive_with`. No product crate enables it, and the release build
carries none of it.

### Conformance anchor

`DrawerMapping::lineage_id` (Rust) and `DrawerMapping.lineageID(forStableSourceKey:)` (Swift) are cross-language conformance anchors. Both implement FNV-1a 128-bit over the key's UTF-8 bytes with the standard constants, then pack the 128-bit result big-endian into 16 UUID bytes. A shared conformance vector asserts bit-identical output for five canonical inputs including the empty string (which hashes to the raw FNV-1a offset basis).

### Deferred (Rust V1)

- Async `VaultBridge` methods (synchronous in Rust V1; the GLK Rust coordinator is synchronous).
Note: the aria-mcp `moot_vault_*` Rust mirror is delivered (see the Vault identity-and-scope contract). the Vault MCP contract decision a is superseded by that document.

## Out of scope (later missions)

CorpusKit RAG bundling; substrate-level origin-date and `SourceRef` primitive;
attachment blob custody; the QueueKit enqueue of reconcile candidates (leg a)
and dream → Proposal → Debrief consumption. The resident vault sync is
shipped in both ports (section above) and stays outside `VaultBridge`; the
parts of its planned lifecycle and automated data gate the code does not
meet are recorded as Known divergence (BUG K-244 to K-247) notes in
VAULTKIT_SPEC § 6, Resident vault sync.

---
