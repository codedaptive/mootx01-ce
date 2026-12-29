---
title: VaultKit Specification
version: 13.0.1
status: active
date: 2026-12-28
description: "Behavioral specification for VaultKit: invariants, behavioral contracts, and the guarantees the kit makes to callers and the substrate, for four import lanes (Obsidian/OKF vault, MemPalace through NoteIR, MemPalace direct, JSON seed file), vault export, the outbound MemPalace pump, and the Swift resident vault sync."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/VAULTKIT_INTERFACE.md
  - docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#6-vault-and-data-movement
  - docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#7-federation-cryptography-and-sensitivity
  - docs/reference/GENIUSLOCUSKIT_INTERFACE.md
  - docs/reference/LOCUSKIT_INTERFACE.md
purpose: |
  VaultKit is the data-movement layer that bridges a MOOTx01 estate and
  the external world: human-readable Markdown vaults (Obsidian / OKF),
  programmatic exchange formats, and MemPalace. It owns import, export,
  and palace-pump operations: the substrate stays authoritative; the vault
  is a projection (export) or an external source (import). This SPEC
  defines the behavioral invariants the bridge enforces, the contracts it
  guarantees to callers, and the conformance requirements both the Swift
  and Rust ports must satisfy.
---

# VaultKit Specification

## § 1: What this package is

VaultKit is the bulk data-movement kit. It moves estate content out to
Markdown vaults (export), pulls external content in (import), and pumps
the four-noun data model into a live MemPalace instance. It sits directly
above GeniusLocusKit: it consumes GLK verbs and LocusKit value types
through their public surfaces and modifies no substrate primitive,
schema, bitmap, or enum case.

The kit has four import paths and one export path:

1. **Obsidian / OKF vault import** (`VaultBridge.importVault`): reads a
   directory of `.md` files through a `VaultAdapter` into `NoteIR`, then
   captures each note via GLK's capture seam.
2. **MemPalace NoteIR import** (`VaultBridge.importMemPalace`): reads
   the three MemPalace stores (chroma.sqlite3, tunnels.json,
   knowledge_graph.sqlite3) through `MemPalaceChromaAdapter` into
   `NoteIR`, then routes through the same capture path as vault import.
3. **Direct palace import** (`PalaceBridge.importPalace`): reads the
   same three MemPalace stores and constructs `CaptureFrame`s natively,
   bypassing `NoteIR`. Higher throughput for large palaces; same four
   import guards as the NoteIR path.
4. **JSON seed import** (`JsonImportBridge.importSeed` /
   `JsonImportBridge::import_seed`): reads one rigid, versioned JSON seed
   file (records, facts, tunnels; the format is defined in the kit's
   *VaultKit JSON Seed-File Format* document), validates the whole file
   before any write, and writes the records in file order through
   windowed `captureBatch` (B-10), then files the facts and tunnels.
   Resumable (B-12, JSON seed import).
5. **Export** (`VaultBridge.export`): projects believed drawers and their
   `.references` tunnels through a `VaultAdapter` to a vault directory.

Two further surfaces sit beside them. `PalacePump` moves the whole estate
to a live MemPalace MCP server item by item; it is an outbound pump, not a
read/write bridge. `VaultResidentService` (with `VaultWatcher`) keeps one
vault and one estate in step continuously by calling `VaultBridge` on a
timer and on vault file changes (§ 6, Resident vault sync).

Both the Swift (async) and Rust (synchronous) legs are live. All public
invariants and behavioral contracts in this spec apply to both ports
unless a port adaptation is explicitly noted. The resident vault sync runs
in both ports (§ 6, Resident vault sync).

## § 2: Scope

This specification defines:

- The privacy-tier enforcement contract on the export bulk channel.
- The sensitivity-floor invariant on import (no downgrade).
- The four import guards: tombstone, content-idempotent dedup, sensitivity
  floor, and tunnel signature dedup.
- The idempotency contract: what a re-import is guaranteed to produce.
- Audit receipt semantics: one per import/export run, diary-backed.
- The `CorpusDocument` format contract: strict versioned decode, canonical
  JSON byte-equality across ports.
- The FNV-1a 128-bit lineage derivation: the cross-language conformance
  anchor for vault identity.
- The `VaultAdapter` seam: the format-agnostic boundary contract.
- The `ImportPolicy` auto-size-gate: who chooses bulk vs stream write.
- The JSON seed import: total pre-write validation, file-order ingestion,
  resumable re-send (B-12, JSON seed import), and its encode accounting
  (B-6).
- The vault-class mark on vault-imported drawers and its upgrade backfill
  (B-12, vault-class).
- The resident vault sync: what the Swift service does, and the automated
  data gate it must satisfy (§ 6, Resident vault sync).
- MCP tool exposure: the `moot_vault_*`, `moot_palace_import` and
  `moot_json_import` tool contracts.
- Conformance requirements (§ 7) both ports must satisfy.

This specification does NOT define:

- The public API signatures: those live in `VAULTKIT_INTERFACE.md`.
- Substrate schema, bitmap bits, or enum cases: VaultKit modifies none.
- The FDC classification engine: EideticLib owns it. The GeniusLocusKit
  capture seam classifies every `"000"`-sentinel capture through it (an
  explicit frontmatter `udc` is preserved), in both ports;
  VaultKit has no EideticLib dependency and no classification flag (R-118).
- QueueKit itself. QueueKit is the Swift `PalacePump`'s checkpoint layer
  (one job per item, so a crashed pump resumes from the queue); the Rust
  pump uses its own `CheckpointQueue`. The dreaming pipeline and any
  QueueKit consumption of reconcile candidates are out of scope for this
  kit (B-8).

## § 3: Position in the kit family

```
SubstrateLib
   ▲
LocusKit + GeniusLocusKit      ← VaultKit calls these, never below
   ▲
VaultKit                       ← this kit (bulk data-movement)
   ▲
AriaMcpKit                     ← exposes VaultBridge as MCP tools
```

**Depends on:** GeniusLocusKit (capture verbs, recall, diary), LocusKit
(value types: Filter, Frame, CaptureFrame, TunnelCaptureFrame, DiaryEntry,
KGFact, and the `VaultImportRule` constants), and their transitive
substrate dependencies; QueueKit (the Swift pump's checkpoint layer). VaultKit
takes no EideticLib dependency: the GeniusLocusKit capture seam classifies
imported `"000"`-sentinel drawers through EideticLib in both ports (R-118). Estate data is
reached through public
kit surfaces only, with two named exceptions:

- **The vault-class backfill** (`VaultClassMarker.backfill` /
  `vault_class_marker::backfill`, B-12) takes a PersistenceKit `Storage`
  and rewrites the operational bitmap of matching `drawers` rows inside
  one transaction (Swift imports PersistenceKit; Rust depends on
  `persistence-kit`). It runs from `mootx01 upgrade`, not from an import.
- **The MemPalace readers** (`MemPalaceChromaAdapter` and `PalaceBridge`)
  open the palace's own *foreign* SQLite files (`chroma.sqlite3`,
  `knowledge_graph.sqlite3`) read-only. Swift opens through PersistenceKitSQLite's
  `SQLiteOpen.sqliteOpenV2` with `SQLITE_OPEN_READONLY`, on the vendored SQLCipher
  engine the binary links. Rust opens through `persistence_kit::sqlite_open_v2`
  with `SQLITE_OPEN_READ_ONLY` (`PalaceBridge`) and `SQLITE_OPEN_READ_ONLY |
  SQLITE_OPEN_NO_MUTEX` (`MemPalaceChromaAdapter`). Existence is checked before
  any open, so a palace that is absent is never reported as a refused open. These
  are not estate stores; nothing is written to them.

**Consumed by:** AriaMcpKit (the `moot_vault_*`, `moot_palace_import` and
`moot_json_import` tool handlers; the `AriaResident` daemon runs a
`VaultResidentService`), the mootx01 app (its community daemon's
`CommunityObsidianCoordinator` runs a `VaultResidentService`; its Rust
build uses the `vault-kit` crate), and product-level import/export flows.

## § 4: Invariants

**I-1 (no substrate primitives touched):** VaultKit never reads or writes
an estate SQLite column, schema row, LocusKit internal type, or bitmap bit
directly. Every substrate operation routes through GLK's public verb
surface (`capture`, `captureBatch`, `recallTunnels`, `addDiaryEntry`,
etc.). This is a layering invariant, not a performance recommendation: if
a future change requires VaultKit to call a lower-level surface, it is a
layering violation and requires an ADR. Two exceptions are named, and
there are no others (§ 3): the upgrade backfill `VaultClassMarker`
rewrites the operational bitmap of matching `drawers` rows through a
PersistenceKit `Storage` (B-12, vault-class: it sets LocusKit operational
bit 30 by LocusKit's own `VaultImportRule`), and the MemPalace readers open
the palace's foreign SQLite files read-only. Neither exception is on an
import or export path through `VaultBridge`, `PalaceBridge`'s estate writes
or `JsonImportBridge`; those reach the estate through GLK only.

**I-2 (deterministic wall clock: `now` is always injected):**
`VaultBridge`, `PalaceBridge` and `JsonImportBridge` never read the wall
clock internally. Every operation that stamps a timestamp (capture frame
`eventTime`, diary receipt `filedAt`, audit receipt `occurredAt`, a JSON
seed's fact filing time and capture-date skew gate) uses the `now`
parameter supplied by the caller. This applies to both ports: Swift's
`now: Date`, Rust's `now: i64` (milliseconds-since-epoch). `PalacePump`
takes its clock as an injected closure (`now: @Sendable () -> Date`) in
Swift, and that closure stamps the jobs it enqueues; Swift's
`run(estate:kit:scope:now:)` takes the caller's `now: Date` for the estate
projection, as its last parameter; the Rust pump takes `now_millis` last on
`run`. Tests inject a fixed `now` to assert deterministic outputs.

`VaultResidentService` takes its clock as an injected closure
(`now: @Sendable () -> Date`), as `PalacePump` does.

**I-3 (secret tier never rides bulk export):** the `.secret` sensitivity
tier never appears in a vault export, under any `VaultExportScope`. The
bulk channel enforces this AFTER the filter chain runs, by partitioning
the projection: so the secret-drawer exclusion count is always reported in
`ExportReport.excludedSecretTier`, never silently dropped.

**I-4 (private tier opt-in):** the `.restricted` sensitivity tier is
excluded from bulk export unless the caller explicitly selects
`VaultExportScope.believedIncludingPrivate`. Every other scope silently
excludes the private tier, and the drawer count is reported in
`ExportReport.excludedPrivateTier`. The owner-key ceremony that will gate
the `.believedIncludingPrivate` scope is the planned 1.1 vault
authorization gate; the scope is the enforcement hook it will attach to.

**I-3 and I-4 apply to facts:** both rules apply to each KG fact that rebuilds an exported note's tags and kind (`tag:<t>` / `tagged`, `record:kind` / `is`), read from the fact's own adjective bitmap, not only to its drawer: a fact can be filed stricter than its drawer and keeps that access (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor). A fact rides with its drawer only if the fact itself passes the rules its drawer passed: a secret fact never; a restricted fact only under `.believedIncludingPrivate`; under `.exportable`, only a fact whose own exportability is public. The `ExportReport` counts above count drawers; a fact dropped by these rules is not counted.

**I-5 (sensitivity floor on import: no downgrade):** a re-import may
RAISE a drawer's sensitivity tier but never LOWER it.
`DrawerMapping.importNote` / `import_note` snapshots the current tier of
every believed drawer before the import loop (across ALL sensitivity
tiers, including restricted and secret, via a lifted `.sensitivityAtMost(.secret)`
recall) and floors the incoming `CaptureFrame.sensitivity` to
`max(incoming, existing)`. This prevents a hostile vault file from
downgrading a victim drawer's tier through the supersession cascade.
Both ports enforce this; it is machine-tested by the `privacy_tiers`
fixture.

**I-6 (tombstone protection: no resurrection):** a lineage that has been
withdrawn (state `withdrawn`, i.e. deliberately operator-retracted) or
erased (cluster C tombstoned) is never resurrected by a vault or palace
re-import. The tombstone set is computed once before the import loop and
checked before any `CaptureFrame` is built. Both ports enforce this.

**I-7 (content-idempotent dedup, no spurious supersession):** a
re-import of a note whose lineage is already active with byte-identical
content produces no write, `drawersSkippedUnchanged` is incremented and
no supersession cascade fires. An exportability-only change (e.g.
public → private) on otherwise-identical content IS a meaningful write
that must not be suppressed; the skip gate checks all three conditions:
content match AND no sensitivity upgrade AND no exportability change.

**I-8 (tunnel signature dedup):** a tunnel whose `(sourceWing, sourceRoom,
targetRoom, label, kind)` signature is already present in the estate is
not recreated. The signature set is snapshotted once before the import
loop and checked per tunnel; the snapshot is taken under the I-19 hold in both ports. This makes import idempotent on tunnels even
across multiple runs. KG triples are deduplicated the same way: a triple
whose `(subject, predicate, object, source drawer)` signature is already
present in the estate is not recreated. A triple with no source drawer takes
the empty string for that part, never its triple id, so anchorless triples
with equal subject, predicate and object are one claim, as triples with
equal subject, predicate, object and source drawer are. Two signatures, tunnel or triple,
are equal only when every part is equal: each port builds them with one
length-prefixed encoding (each part's UTF-8 byte length, a colon, then the
part's text), used for both the estate snapshot and the per-item check.
Signatures are derived on each run and never stored.

**I-8a (palace re-import of a no-key triple an older Rust import filed):**
in the direct palace import only, a triple with no key also matches a stored
fact with equal subject, predicate and object, no foreign key, and the
triple's own id in `sourceDrawerID`. A Rust import filed such facts before
LocusKit's `kg_facts` identity backfill, which (run by `mootx01 upgrade`)
cannot tell a lone triple id there from a drawer id and leaves it in place, so
without this match a re-import would file each one again. A triple with a key needs no such rule: an older
fact holds that key, which the signature already matches. The MemPalace
NoteIR import needs none either: it files a triple's fact only after capturing
the triple's drawer, anchored to that drawer, and skips an unchanged note
before filing any fact (I-7).

**I-9 (I-5 compliance on every captured drawer):** every `CaptureFrame`
built by `DrawerMapping` satisfies GLK's invariant I-5 (`content`,
`room`, `udcCode`, `addedBy`, and `embeddingModelID` are all non-empty).
Notes with empty content are rejected before a frame is built: counted
in `ImportReport.itemsSkipped`, never silently discarded. A KG entity or
triple whose id is empty or NULL has no identity to key a lineage on, so it
is rejected the same way, in the `NoteIR` path and in the direct palace
import: counted in `ImportReport.itemsSkipped`, with nothing written. The mapping
uses `"000"` as the UDC sentinel (the GeniusLocusKit capture seam classifies
it through EideticLib, R-118) and
`"vaultkit-noembed-v1"` as the embedding model placeholder.

**I-10 (zero-loss accounting: C-13):** every `NoteIR` field that does
not ride into the substrate in a given import is recorded in
`ImportReport.fieldsDropped` (key = field name, value = note count). No
dropped field is silent. Currently all structured fields land (facts →
KGFacts, scope → KGFacts, tags → KGFacts, kind → KGFact), so the
dictionary is empty for fully-structured fixtures; the field remains on
the public struct for future additions.

**I-11 (audit receipts: one per run, diary-backed):** every successful
`export`, `importVault`, `importMemPalace`, `importPalace`, and
`importSeed` run writes exactly one diary receipt under agent name
`"vaultkit"`, topic `"vault-receipt"`, wing `"wing_vaultkit"`, room
`"receipts"`. The receipt carries a canonical JSON body (fixed key order,
no slash escaping) that is byte-identical across Swift and Rust for the
same inputs. The vault and MemPalace-NoteIR import receipts
(`"operation":"vault-import"`) and the direct palace import
(`"operation":"palace-bridge-import"`) include `drawersSkippedPartialWrite` in
the body, after `tunnelsCreated` and before `occurredAt`, so refused updates
(B-5) are auditable. The JSON seed receipt
(`"operation":"json-import"`) carries the seed name, the written and
already-present counts for drawers, facts and tunnels, the subject counts,
and the SHA-256 of the seed file's bytes. A run that throws before the
receipt write produces no receipt. The resident vault sync calls
`export` and `importVault`, so each of its cycles files receipts like any
other run.

**I-12 (CorpusDocument strict-versioned decode):** `CorpusDocument.decode`
reads `formatVersion` FIRST and throws `VaultKitError.unsupportedFormatVersion(n)`
for any value other than `currentFormatVersion` (currently `1`). There is
no silent best-effort decoding of an unknown format. Decoding a
pre-extension `NoteIR` JSON (missing `facts`, `pathComponents`, `scope`,
or `kind` keys) succeeds with the documented defaults: backward-compatible
but not forward-compatible.

**I-13 (canonical JSON byte-equality across ports):** `CorpusDocument.canonicalJSON()`
/ `canonical_json()` and `ExchangeAdapter.encode` / `PalacePayloadEnvelope.encodeFields`
produce byte-identical output in both ports for the same input. Rules:
object keys sorted ascending (Swift `.sortedKeys` / Rust `BTreeMap`),
compact (no whitespace), forward slashes unescaped, optional fields
omit their key when nil, `mootID` serialized as uppercase hyphenated UUID
string. A shared golden fixture is asserted byte-for-byte in both test
suites.

**I-14 (FNV-1a lineage ID: cross-language conformance anchor):**
`DrawerMapping.lineageID(forStableSourceKey:)` / `DrawerMapping::lineage_id(key)`
implement FNV-1a 128-bit over the key's UTF-8 bytes with the standard
constants, packed big-endian into 16 UUID bytes. A shared conformance
vector (five canonical inputs including the empty string) is asserted
bit-identical in both test suites. This function is the single identity
anchor for import deduplication; no other lineage-derivation path is
permitted.

**I-15 (VaultAdapter seam: adapter never reaches the substrate):** a
`VaultAdapter` conformer reads and writes only its vault format.
It is permitted to touch the filesystem under `vaultURL`. It must not
call any GeniusLocusKit or LocusKit verb, open any SQLite connection, or
read any estate handle. `DrawerMapping` is the only type that crosses the
adapter-to-substrate boundary.

**I-16 (path traversal: vault containment enforced on write):** every
vault-relative output path is validated before any filesystem write by
`ObsidianAdapter.containedVaultURL(forRelativePath:under:)` (lexical
layer: rejects `..`, absolute prefixes, a leading `~`, backslashes,
empty/`.` components, and a `:` in any component, so no Windows drive
prefix or NTFS alternate stream reaches a join; only a leading `~`
refuses, and `a/~b` and `a~` stay legal; both ports apply the lexical
rule per Unicode scalar: the first scalar must not be `/` or `~`, no
scalar may be `\`, the path splits on every `/` scalar, and no field may
contain `:`, so a combining mark after any of them cannot hide it; the
root-prefix checks compare per scalar too, so a field that starts with a
combining mark is inside the root)
and `ensureContainedInVault(_:under:)` (symlink layer: resolves symlinks
and verifies the physical path is inside the vault root). A pre-existing
symlink at the exact output file path is refused by
`ensureWritableFileTarget`. Fail-closed: errors surface as
`VaultKitError.adapterError`, never silent. Rust mirrors identically via
`contained_vault_path` and `write_contained_file`, and also refuses a
drive or UNC prefix component (`Component::Prefix`) in `contained_vault_path`
and in the contained read; every such name carries a `:` or a backslash,
so Swift refuses the same inputs. Both layers run for
every note write AND every `index.md` write.

**I-16a (on unix and in the Swift port, vault reads never follow a symbolic link, at any folder of the path):**
The import walk (`ObsidianAdapter.toIR` / `to_ir_filtered`) and the
contained read (`readContainedVaultFile` / `read_contained_vault_file`)
open the vault root, following links in the root's own path because the
root is the caller's, then open every folder and note below it relative
to its parent's open handle without following a link. They use one shared
open, `openVaultComponent` / `open_vault_component`: on unix (Rust) and in
the Swift port, `openat` with `O_NOFOLLOW`, plus `O_DIRECTORY` for a
folder and `O_NONBLOCK` for a note. The walk lists each folder through its
handle and reads each note from the handle it opened. A link, or a FIFO
or other non-regular entry, is skipped and never read, whether it is seen
at listing or found at the open; a missing note, or a socket found at the
open, fails the walk with the open's error. A folder swapped for a link
after the walk opened it is still listed and read through the held
handle, so the link's target is never read. The contained read
refuses a link at the note ("vault export path targets a symbolic link")
and a non-regular note ("vault export path targets a non-regular file").
Both split the path, and a folder link's target text, per Unicode scalar,
so a `/` followed by a combining mark cannot hide a separator from the
no-follow open.
It refuses a link at any folder of the path and never opens through it;
the text says whether the link points inside the vault; where that
cannot be decided, the outside text is given. It reads the link's own
target (`readlinkat` on the parent's handle; the Rust Windows and other
arms read it by path) and resolves it without following any link: a
relative target against the link's parent folder, where a leading `..`
climbs one folder of the path; an absolute target, which holds no `..`,
only when it lies under the vault root as given (Swift: standardized) or
under the root's resolved path. When the resolved path stays in the
vault and every folder on it, opened from the root without following a
link, is a real folder (the root itself counts), the read is refused
with "path contains a folder link". Otherwise the read is refused with
"vault export path resolves outside the vault root after symlink
expansion": a target outside the vault or above its root, one that
passes through another link (a chain is never followed), one with a `..`
after a name, or one that is missing, not a folder, not valid UTF-8 or
cannot be read. After the open it checks the held chain from the root
down. An entry swapped for a link after the open is refused as resolving
outside the vault root, wherever the link points; one removed or
replaced is refused with "vault export path changed while it was opened".
The bytes always come from the open handle. On unix (Rust) and in the
Swift port (macOS and iOS), no folder or note can be swapped for a link
that is then followed. The Rust Windows arm opens each component by path
as itself (`FILE_FLAG_OPEN_REPARSE_POINT`), treats a symlink, junction or
mount point as a link, and lists each folder by its path. It holds each
folder and the note without `FILE_SHARE_DELETE`, so they cannot be renamed
or removed while held. That arm is not built or tested on the development
machine. Other Rust platforms list each folder by its path and check each
component's type by path before opening it, which narrows the window
without closing it. The Swift walk returns no notes for a vault root it
cannot open and skips a subfolder it cannot open; the Rust walk fails with
the io error.

**I-17 (ImportPolicy auto-size-gate: caller never selects write strategy):**
no public API parameter controls the write strategy; `ImportPolicy`
(Swift internal, Rust public `vault_kit::import_policy`) holds the one
policy every import lane shares. The vault and MemPalace-NoteIR imports
(`VaultBridge`) choose between bulk `captureBatch` and per-item streaming
with `ImportPolicy.useBulk(itemCount:)` / `use_bulk`, threshold
`ImportPolicy.streamThreshold` / `STREAM_THRESHOLD` = 250,000 items. The
direct palace import (`PalaceBridge`) and the JSON seed import
(`JsonImportBridge`) always write bulk, in `ImportPolicy.bulkWindow` /
`BULK_WINDOW` = 2,000-row transaction windows (B-10).
`PalaceBridge` and `JsonImportBridge` have no per-item streaming branch. `mode: EncodeSpeed` controls the encode DRAIN speed
(foreground / background) only; it does not affect the write strategy.
This ensures no caller can accidentally issue a single transaction across
a hundred-thousand-row import.

**I-18 (OKF v0.1 superset in default mode):** `ObsidianAdapter` in
default mode (`pureObsidianLinks = false`) emits output that satisfies
OKF v0.1: the `type:` frontmatter key is set on every note (derived from
`NoteIR.kind`), relationship links are rendered as standard-md
`[alias](relpath.md)`, and a frontmatter `tags:` array is emitted. The
skip rule (a name whose stem, after removing every trailing `.md`, is
`index` or `log` is skipped during `toIR`; a note's key loses one `.md`)
prevents OKF navigation files from re-importing as spurious notes.

**I-19 (an import holds its estate per step, never for a bridge's
life):** no other import lands a lineage or tunnel between an import's dedup
snapshot and its captures. In Rust, `VaultBridge`, `JsonImportBridge` and
`PalaceBridge` take the shared `Arc<Mutex<EstateCoordinator>>`
(`std::sync::Mutex`, the handle `VaultResidentService` holds) and lock it
per step. One guard runs from the import's dedup snapshot (for
`JsonImportBridge`, its resume check) through its last capture and
relationship write, and is released before the encode enqueue (B-6). Under
that guard also run the palace knowledge-graph reads, the notes
`import_vault_reconciling` selects, the JSON relationship pass's fact-vector
batches, and each windowed `progress` callback. A `progress` callback must
not call the shared coordinator: the lock is not reentrant, and the call
deadlocks. After the enqueue, one more lock covers the tail: the vault
import's fact-vector pass, and every receipt. The
palace chroma rows need no estate state, so they may be read before the
guard. An export locks twice, once to
build the projection and once to write the receipt (B-1). The adapter's
vault writes and the resident `on_projection` callback run unlocked, so an
estate change made during the writes is missed by that run's projection and
exported by the next run. Between steps another caller of the coordinator
runs, so an import never holds recall or the duties for the whole of its
enqueue passes (GENIUSLOCUSKIT_SPEC § Calm scheduling; ADR 0236).

In Swift, the same per-step hold is a per-estate import exclusion, keyed by
the estate's UUID and shared by every bridge in the process: `importVault`
(both forms), `importMemPalace`, `importVaultReconciling`, `importPalace` and
`importSeed` each take two holds: a window hold and a tail hold. The exclusion
is a FIFO queue whose waiters suspend; no
thread blocks. The window hold runs from the dedup snapshot (for
`importSeed`, its resume check; for `importVaultReconciling`, the selection
snapshot) through the last capture and tunnel write, and is released before
the encode enqueue. The window hold also covers `importSeed`'s
relationship-pass fact-vector batches and each `progress` callback. The tail
hold is for the receipt and covers receipts only; the palace fact pass runs
detached after the reply, under no hold. A task
cancelled while it waits for the window hold throws `CancellationError` and
writes nothing. The tail hold ignores cancellation, so an import whose writes
landed always files its receipt. The hold is not reentrant: a `progress`
callback, which may run under the window hold, must not start another import
into the same estate. Other GeniusLocusKit callers are not held off; they run
between the import's awaits. Swift reads the palace chroma rows before the
window hold; Rust reads them under its guard (ADR 0237).

## § 5: Behavioral contracts

**B-1 (export is a projection, not a destructive operation):** export
reads the estate but never writes to it. The vault directory receives the
output; the estate is unchanged. The only estate write is the audit
receipt (I-11). Rust export takes the shared coordinator's lock twice
(I-19), for the projection and for the receipt; the adapter's vault writes
and the resident `on_projection` callback run unlocked between them.

**B-2 (import is idempotent on `stableSourceKey`):** running the same
import twice with no estate changes between runs produces the same final
estate as running it once. The second run increments
`drawersSkippedUnchanged` for every unchanged note and `itemsSkipped` for
empty-content notes and for KG entity or triple notes with an empty id; `drawersWritten` and `drawersUpdated` are both 0.
The dedup snapshot and the captures of one run share one estate import hold
(I-19), in both ports, so an import running into the same estate at the same
time cannot land a lineage or tunnel between them.

**B-3 (round-trip identity: `moot_id` rename safety):** an exported
note carries its drawer's `lineageID` as the `moot_id` frontmatter key.
On re-import, `DrawerMapping` uses `moot_id` as the capture frame's
`lineageID`, so the supersession cascade maps the re-import to the same
substrate lineage even when the human renames the file. Identity priority
order: (1) `NoteIR.mootID` parsed from `moot_id` frontmatter, (2)
`frontmatter["moot_id"]` → UUID, (3) FNV-1a hash of `stableSourceKey`.

**B-4 (sensitivity floor applies before the content-idempotent skip):**
the sensitivity floor check (I-5 guard) runs BEFORE the
content-idempotent dedup check (I-7 guard). A re-import of an unchanged
note that carries a HIGHER sensitivity tier still applies the upgrade
(the skip guard must not short-circuit a pending tier promotion).
Conversely, an exportability-only change (e.g. `public → private`) on
byte-identical content is also a meaningful write that bypasses the skip.

**B-5 (refused-update events are surfaced, never absorbed):**
the supersession cascade refuses a predecessor belief-state flip on a
re-import, and the refusal is a typed case, classified on GLK's typed error
and never by matching text: Swift
`VerbError.disciplineViolation(verb:from:to:reason:)`, Rust
`VerbDispatchError::Verb(VerbError::DisciplineViolation { .. })`. The
cascade is all-or-nothing (LOCUSKIT_SPEC 3.92.0, B-2): the refusal rolls back
the successor drawer, its tunnel and its audit, so the estate is unchanged and
the predecessor keeps its state.

A bulk `captureBatch` / `capture_batch` refused with that typed case is
handled as follows on all four imports (S-49):

- The vault import and the MemPalace-through-NoteIR import (`importMemPalace` /
  `import_mem_palace`) share the VaultBridge import core. VaultBridge re-runs
  the refused batch's qualified notes per item.
- The direct palace import (`importPalace` / `import_palace`, PalaceBridge)
  re-runs a refused `bulkWindow` window's frames one at a time, each as a
  `captureBatch` batch of one (B-10). Committed frames alone count
  `drawersWritten`, `drawersUpdated` and `fdcUnclassified` and advance
  processed/progress.
- The JSON seed import keeps its abort, with no new report field or receipt
  key: phase 3 (`presentRecords` / `present_records`, Swift
  `JsonImportBridge+PresentRecords.swift:19-62`, Rust `json_import_bridge/present_records.rs:12-95`)
  skips an exactly matching lineage or throws "lineage collision" before any
  write, so only unoccupied lineages reach `captureBatch` / `capture_batch`;
  LocusKit's typed refusal requires an occupied lineage and is therefore
  unreachable for a single writer.
- The palace KG entity capture (`importKGEntity` / `import_kg_entity`, a
  single capture) classifies a typed refusal the same way, and the import
  continues.

On the VaultBridge and PalaceBridge paths, each refusal is classified. On the
update path it is a refused update, counted in `drawersSkippedPartialWrite`
(Rust `drawers_skipped_partial_write`). On a new lineage it is a plain skip.
The import continues and writes its receipt (`"vault-import"` or
`"palace-bridge-import"`). Any other error still throws.

The name `drawersSkippedPartialWrite` / `drawers_skipped_partial_write` is
kept; it no longer means a partial write. These events are always surfaced in
`ImportReport` and in the import audit receipt; they must not be absorbed
into `itemsSkipped`. Both ports write the count into the vault-import and
palace-bridge-import receipts.

**B-6 (bulk `captureBatch` path enqueues encoding post-batch):** the bulk
write path intentionally skips per-item encode enqueue to avoid O(N)
queue writes inside a single transaction on large imports. After the
batch write completes, `importNotes` / `import_notes` calls
`reindexMissing` / `sweep_reindex_missing` over the whole estate and
enqueues every missing drawer in passes of at most `reindexMaxJobs` /
`reindex_max_jobs` (10,000 by default) each, up to 1000 passes, in both
ports. Swift waits for each pass to drain, or for a no-progress window
(600 s by default), before the next; Rust enqueues the passes back to back,
waits for none, and no caller paces them. Rust locks the shared coordinator
once for the plan, once per pass and once for the rollup (I-19), so another
caller runs between passes. An estate closed between passes ends the import
with `VerbError("enqueue_missing_drawers failed: estate <UUID> is not open in this kit")`,
where `<UUID>` is the estate UUID, uppercase hyphenated, as Swift prints it:
the drawers already written and the passes already queued stay, the rest
waits for the next sweep, and no `ImportReport` and no receipt is returned.
`ImportReport.enqueuedForEncode` is the
total enqueued across passes, the same in both ports. A value of 0 means every drawer was already indexed (idempotent
re-import), already queued on a live encode job, or indexed or queued by a
concurrent sweep or the encode worker between the sweep and its pass, or the
estate has no registered Corpus. The JSON
seed import (`JsonImportBridge`) reports every drawer still owed an encode
in `JsonImportReport.enqueuedForEncode`, never a count stopped at the
10,000 slice: Swift counts every pending drawer and backfills them in
bounded background passes; Rust sweeps once, uncapped
(`sweep_reindex_missing`), and enqueues every missing drawer in
10,000-drawer slices.

Every import tail runs the fact-vector pass (GENIUSLOCUSKIT_SPEC
§ FACT_VECTORS): the vault import before its receipt, and the palace and JSON
imports in the background after they reply. The pass attempts to delete span rows of retired kg-facts still
holding them and write the two span vectors owed to active kg-facts. Each set
is walked once in id order so a fact that fails does not hold back the ones
behind it (it stays in its set for the span-encode duty).
The pass needs the span encoder and the vector store, not the Corpus, so it
runs whether or not the drawer sweep found work; with no encoder or vector
store the facts stay owed. Per tail:

- **Vault import** (`importNotes` / `import_notes`): Swift runs it inside
  `reindexMissing`, after the drawer pass; Rust calls
  `encode_owed_fact_vectors` through its vault fact pass
  (`vault_fact_pass`) after its drawer passes. Before the
  receipt, in both ports.
- **Palace import:** the fact pass runs in the background after the import
  replies, in both ports (ADR 0225, ADR 0229). The import files its receipt
  before the facts are paid. A failed pass is logged, and its facts stay owed
  for the next import tail or the span-encode duty. Palace import queues,
  through GeniusLocusKit's enqueue-only entry, every drawer its palace names
  that is live after the call: the drawers it writes and the drawers already
  present with unchanged content (chroma rows and KG entities), mapped from
  lineage to drawer id with the snapshot the import takes before it writes.
  Tombstoned and refused rows are not queued. GeniusLocusKit skips drawers
  already indexed or queued, so a retry after an aborted import queues the first
  try's unindexed drawers and a clean re-import queues none. Swift
  `PalaceBridge.importPalace` queues them through
  `enqueueMissingDrawers(handle:among:now:)` after its last batch, with no
  per-row probe. The JSON import queues, among its seed records' drawers (those
  it writes and those already present exactly as the seed says), the ones not yet
  indexed or queued. It finds the present ones by lineage in its resume check,
  which refuses the whole import when a lineage is present and no live row under
  it matches the record. Swift
  `importPalace` then files the receipt, and calls `reindexMissingDeferred(handle:now:among:)`.
  That call finds the drawers already queued, so it runs only the detached fact
  pass. Rust `PalaceBridge::import_palace` runs no fact pass: it queues through
  `enqueue_missing_drawers` and files the receipt, and AriaMcpKit's
  `moot_palace_import` starts `spawn_fact_vector_pass` after `import_palace`
  returns, as `moot_json_import` does. Palace import has no fact-pass error. A
  close during the import's triple captures surfaces the capture's own refusal
  unwrapped (Swift `GeniusLocusKitError.estateNotOpen`, Rust `VerbError`
  estate not open), the drawers and fact rows already written stay, and no
  receipt is filed.
- **JSON import** (`moot_json_import`): Swift runs it from
  `reindexMissingDeferred` on every exit, the auto-continued backfill and the
  early exits alike, in the background. Rust runs it in the background, on
  its own; the `import_json_seed` helper runs it at the end of its continued
  backfill when the import reached one 10,000-drawer slice.

Each import tail asks GeniusLocusKit for the basis retrain
(`requestRetrainIfResident` / `request_retrain_if_resident`; the result is
ignored) after the encode enqueue and before the receipt, only when the import
queued at least one drawer for encode; an unchanged reimport asks for nothing. On
a resident serve the request queues the retrain-basis duty unless a foreground
call holds the gate or the duty is already queued; on a stdio serve it queues
nothing. The palace request precedes the palace fact pass.

The import report is unchanged: a nonzero count of facts paid is logged, not counted in
`ImportReport`.

**B-7 (VaultKit owns the drift manifest codec):** VaultKit owns the B-7
codec (`VaultExportManifest`, `VaultExportManifestEntry`): canonical bytes,
read-merge-write under an exclusive lock on `.moot/export-manifest.json.lock`
(`flock` on unix, `LockFileEx` on Windows; a lock file that is a link is
refused and nothing is written) with temp-and-rename. The resident service and the `moot_vault_*` tools of both
ports write through it (S-575). Each entry may carry `drawerID`, the row its stamp
certifies (S-36, S-544 item 3). A manifest with no `noteCount` (the earlier
Rust export wrote none) decodes with the number of its entries as the count;
a present `noteCount` must be an integer-valued number (`2.0` is read as 2)
(S-597). The manifest sits at
`.moot/export-manifest.json` inside the vault (a hidden directory,
invisible to `ObsidianAdapter.toIR`'s `.skipsHiddenFiles` enumerator).
`VaultBridge.export` itself does not stamp per-note hashes: its callers
stamp; the bridge contributes only
its written-paths receipt (`ExportReport.notePaths`). A manifest entry is
a certification that the note's disk content agreed with the estate's
record at stamp time, so schema-v2 manifests stamp ONLY the paths a
cycle wrote or imported: never a whole-disk enumeration. `moot_vault_reconcile`
recomputes SHA-256 hashes and classifies notes as added (unstamped:
changed / needs review), modified, or deleted; under a legacy manifest
(no `version` key) prior hashes are unavailable and every current note
classifies changed / needs review. After a successful apply import the
tool layer re-stamps the manifest for the imported paths (hashes captured
at reconcile start), converging certification to schema v2 so surfaced
notes do not re-surface forever. Deleted notes are reported only, never
actioned.

**B-8 (candidate seam is return-only):** `moot_vault_reconcile` produces
a candidate list (changed / needs-review notes) plus the missing set
(estate-lacks), the full import set an apply would action, surfaced in
both modes so apply never imports a note the dry-run would not list
(VR-01 Finding B), but writes no Proposal noun and mounts no QueueKit
instance. The dry-run writes nothing at all; apply's only side-channel
write is the B-7 manifest re-stamp. Deletions are reported in the diff,
never actioned (no drawer is expunged through the vault channel).

**B-9 (palace pump KG envelope rides `source_closet`):** when
`PalacePumpMapping.call(for:)` / `call(item)` maps a KG fact, the
envelope rides the `source_closet` field, never the `object` field.
MemPalace caps entity-name fields at 128 chars (`MAX_NAME_LENGTH`);
putting a large envelope on `object` would be rejected. A
`PalaceDriftDetector` diff runs before any write; a renamed tool or
changed required arg halts the pump with a precise finding list.

**B-10 (PalaceBridge bulk window is always used for chroma rows):**
PalaceBridge has no per-item streaming path for chroma rows. All chroma rows are imported through `captureBatch`
in `ImportPolicy.bulkWindow`-sized transaction windows (2,000 rows, so no
transaction holds the estate's one write connection for more than a few
seconds (about 2-4 s in a debug build; validation bound 10 s, S-474); every other writer queues behind it, PERSISTENCEKIT_SPEC B-23). The
JSON seed lane writes its records through the same window. KG entities,
triples, and tunnels continue to be imported per-item (they require
individual post-capture work). Both ports maintain the same window
discipline.

When a PalaceBridge window's `captureBatch` / `capture_batch` is refused with
the typed `DisciplineViolation` case, the window's frames are re-run one at a
time, each as a `captureBatch` batch of one (S-49). Every chroma row still goes
through `captureBatch`, no window exceeds `bulkWindow`, and no new writer is
added. A refused update counts in `drawersSkippedPartialWrite`; a refused new
lineage is a plain skip. Any other error still throws.

The JSON seed import's windows keep their abort, not the batch-of-one re-run,
because phase 3 skips exactly matching lineages or throws "lineage collision"
before any write, leaving only unoccupied lineages for `captureBatch` /
`capture_batch` and making LocusKit's occupied-lineage typed refusal unreachable
for a single writer (S-49).

**B-12 (JSON seed import is resumable; its estate check is O(records in the seed)):**
re-sending a seed into an estate that already holds some of its records RESUMES the
import; it is the default behaviour of `JsonImportBridge` (both ports), with no mode
argument, because skipping a record stored exactly as the seed says can neither lose nor
change data. The check compares only the lineage ids of the seed's own records
(`DrawerMapping.lineageID` of each record id) against the estate, by indexed lookup of
those lineages through GeniusLocusKit's `occupiedLineageIDs` / `occupied_lineage_ids`; it
never reads the estate's drawers, so its cost does not grow with the estate, and it
carries no row limit that could truncate it. A lineage is occupied when ANY drawer row
carries it (live, withdrawn, erased, absorbed constituent; every trust and sensitivity
level; whatever its bitmaps say). For the occupied lineages only, the rows are read
through `drawers(in:carryingLineages:)` / `drawers_carrying_lineages` in slices of one
bulk window and compared with the seed record:

- A record whose lineage is held by a live row (not tombstoned, state in the
  currently-believed cluster) that IS the record is skipped, not written, and counts in
  `JsonImportReport.drawersAlreadyPresent`. The identity fields are `content`, `kind`,
  `eventTime` (to the millisecond), the wing and room the row is filed under (compared
  as the node tree matches names, `Node.normalizeLookupName`; the wing only when the
  record or the caller names one), and `subject` when both the seed record and the
  stored row carry one. Sensitivity, exportability and `captureDate` are not compared
  (an owner may reclassify a drawer without changing what it says; `captureDate` is the
  ingest clock), and a stored subject is not compared when the seed has none (the
  backfill lane may have written it). A present record whose seed subject the stored row
  lacks (an earlier run stopped between the row write and the subject write) gets the
  subject written.
- A record whose lineage is held by any row that is NOT the record (different identity
  field, or only withdrawn, erased or superseded rows) is a hard error naming the first
  such record in file order and the differing field, before any write. The import never
  overwrites, resurrects or shadows a row it did not just write.
- A record whose lineage is absent is written as a fresh import writes it (same frames,
  same bulk windows).

Facts and tunnels: a fact or tunnel can already exist only where its anchor (fact) or
source (tunnel) record was already present; for those the anchor's active facts
(`kgFacts(sourceDrawerIDEq:)`, indexed on `sourceDrawerID`) and the source's active
tunnels (`activeTunnelsFrom`) are read once, and each seed fact (subject, predicate,
object) or tunnel (target drawer, kind, and label when the seed gives one) consumes at
most one matching stored one, counting in `factsAlreadyPresent` / `tunnelsAlreadyPresent`
instead of being filed again. Everything else is filed, so a fact listed twice in a seed
is still filed twice. A tunnel an operator retired is no longer active and is filed
again on a re-send. `drawerIDByRecordID` carries every record, written now or present.
A plain import into an empty estate reads nothing extra and behaves as before. Both
ports.

**B-11 (ExchangeAdapter canonical encode is idempotent and legacy-safe):**
`encode(decode(bytes))` is byte-stable: a legacy flat-note JSON (no
extended fields) re-encodes in the legacy flat shape (extended keys at
their defaults are omitted). `decode(encode(x)) == x` for format-
representable notes. Fields the exchange format cannot carry are
documented in the INTERFACE doc; none are silently dropped: this is the
enumerated list.

**B-11a (the exchange export never replaces an entry):** `fromIR` /
`from_ir` create the export file exclusively: any entry already at the
destination (a file, a directory, or a symbolic link, live or broken) is
refused with `exportTargetExists` / `ExportTargetExists`, carrying the
destination path. The entry is left untouched (a link is never followed or
removed) and no stage file is left. Both ports.

**B-12 (every vault-imported drawer is vault-class):** `DrawerMapping`
sets LocusKit operational bit 30 (`isVaultClass` / `IS_VAULT_CLASS`, the
vault-class mark, LOCUSKIT_SPEC § operationalBitmap bit 30) on every
`CaptureFrame` it builds, and never bit 18 (the reserved locked zone),
whatever the note's frontmatter says, so every drawer a vault import captures (`importVault`, the path-filtered and
reconciling imports, the resident service, `importMemPalace`, the palace pump)
carries it, an update of an existing lineage included; the Jev judge's gate
keeps its text on the device (rulings J2 A and V1 A). The JSON import and
`PalaceBridge.importPalace` build their own frames, are not vault import, and
do not set it. `VaultClassMarker.backfill` / `vault_class_marker::backfill`
marks drawers imported before: rows that match LocusKit's vault-import rule
(`VaultImportRule.matches` / `vault_import_rule::matches`: operational
capture channel `importedFile` and an `addedBy` that is not one of the two
other importers' fixed actors, `jsonimportbridge-import` and
`palacebridge-import`) gain bit 30 and no other bit. Bit 18 is untouched on
every row (ruling R2 A, v0.10). One transaction; it returns the number of
rows changed, and a second run changes nothing. The importers' actors
(`JsonImportBridge.addedBy`, `PalaceBridge.addedBy`; Rust `ADDED_BY` in each)
are the rule's constants, so the two cannot drift apart. The same rule is
what the Jev gate and the inbound sync seam read (LOCUSKIT_SPEC § bit 30),
so a drawer the backfill has not reached is still refused by the gate.
`DrawerMapping` marks every vault frame without consulting the rule (it runs
before a bitmap exists), which is stricter. The vault mapping's actor is not
fixed (a note's frontmatter `addedBy`, which moot's own export writes,
replaces `vaultkit-import`). A frontmatter `addedBy` that names one of the two
other importers is stored as `vaultkit-import` (`DrawerMapping.defaultAddedBy` /
`DEFAULT_ADDED_BY`) instead, on the drawer and, in Rust, on the tunnels that read
the frontmatter actor (ruling R-V1 A, v0.11): a drawer those importers filed,
exported to the vault and re-imported then always matches the rule, even when its
bit 30 is missing. The rule excludes the known non-vault
importers and errs toward marking (an older estate's agent-filed drawers
that an earlier ARIA handler stamped `importedFile` are marked too). A
re-import of an unchanged note writes nothing; the backfill is what marks
drawers imported before. Before it writes, the backfill opens the store through
LocusKit's current open path (`LocusKitSchema.openCurrent` /
`locus_kit::schema::open_current`): a store that path refuses as needing
migration fails with `StorageError.frozenSchemaRequiresMigration` /
`StorageError::FrozenSchemaRequiresMigration` (kit `LocusKit`, the stored and
declared versions), and no row is changed. `mootx01 upgrade` runs the backfill
(INSTALLER_INTERFACE). Both ports (v0.8).

## § 6: Error model

Errors are surfaced as `VaultKitError` (Swift) / `VaultKitError` (Rust).

| Category | Trigger | Recovery posture |
|---|---|---|
| `unsupportedFormatVersion(n)` | `CorpusDocument.decode` sees a `formatVersion` other than `currentFormatVersion` | Abort; the format is not supported |
| `adapterError(String)` / `AdapterError(String)` | Adapter-level failure: path traversal rejection, vault containment violation, malformed vault input, MemPalace write attempt; for the JSON seed lane an unresolved path, the on-disk byte ceiling, an unreadable file, or a lineage collision; for a palace read, an ordinary SQLite failure on a palace store. A prepare failure reads `prepare <query name>: <SQLite diagnostic>`, the same in both ports (e.g. `prepare segment lookup: …`); the diagnostic is SQLite's own message, not normalized. The wording of bind and step failures is not part of the contract | Surface to caller; describes the specific violation |
| `seedFileInvalid(String)` / `SeedFileInvalid(String)` | A JSON seed file failed to decode or validate in `JsonSeedFile.parse` / `JsonSeedFile::parse` (malformed JSON, wrong `format_version`, a record missing `event_time`, an unknown key, a subject or date rule); the message names the first offending element | The caller's file to fix; ARIA answers it as an `invalid_argument` refusal carrying the message, never as an availability refusal |
| `exportBrickedEstate(drawerCount:reason:)` / `ExportBrickedEstate { drawer_count, reason }` | `DrawerMapping.export` / `export`: the scoped recall returned no drawer, the drawers table holds at least one row, and an unfiltered one-row recall also returns nothing, so every row failed to decode (typically a poison timestamp) | Abort the export; an empty vault would be silent data loss. Repair the estate, then export |
| `StorageError.sqliteInitializeFailed(rc:)` (Swift, rethrown unchanged) / `SqliteInitializeRefused(persistence_kit::StorageError)` (Rust, carries the StorageError) | A MemPalace palace read's read-only open is refused by PersistenceKit's SQLite initialisation gate (ESTATEENCRYPTION_SPEC § 7): the `chroma.sqlite3` and `knowledge_graph.sqlite3` opens in `PalaceBridge` and the `MemPalaceChromaAdapter` read-only open (`SQLiteReadOnly` in Swift; `sqlite_open_v2` in Rust). Rust carries the original `StorageError` (`SqliteInitializeFailed { rc }`), so `rc` and typed matching are kept; its Display is the StorageError's Display verbatim, with no `VaultKit` or file-name prefix, and `source()` is the StorageError. Never reported as palace not found or as an ordinary open failure; nothing is written. Ordinary SQLite open failures keep their `AdapterError` mapping | Abort the palace read; the refusal names the initialisation failure, not the palace |
| `i5Violation` (Rust) | A frame fails the GLK I-5 pre-submission check | Abort; programmer error in frame construction |
| `verbError` (Rust) | A failure with no storage class: the estate is not open, the vault or JSON import's fact-vector pass fails, or a GLK verb or LocusKit call fails without a class (`enqueueMissingDrawers` reports its storage failures this way) | Surface and abort the current import/export run |
| `storageFailure { verb, class, reason }` (Rust) | A GLK verb or LocusKit call fails in PersistenceKit storage; it carries the `StorageErrorClass`, and `verb` is the Swift name of the call (`addDiaryEntry`, `resolveNodeNames`, `capture`, `captureBatch`, `captureKGFact`, `setSubjectRepresentation`, `kgFacts`, `activeTunnels`, `recallTunnels`, `recallKGFacts`, `drawersCarryingLineages`, `tombstonedLineageIDs`, `occupiedLineageIDs`, `countDrawerRows`). Display: `VaultKit storage failure: verb '<verb>' failed (<class>): <reason>`. Swift has no such case: it rethrows the typed `StorageError` or GeniusLocusKit's underlying storage failure, so callers in both ports can match the class (ADR 0303). Status: built in VaultKit's storage-class change, not yet on develop | Surface and abort the current import/export run |
| `io` (Rust) | OS-level I/O error | Surface to caller |
| `CancellationError` (Swift) | The calling task was cancelled while an import waited for the estate's import hold (I-19) | Nothing was written; retry the import |
| `serialization` (Rust) | JSON encode/decode failure | Surface to caller |

Swift surfaces non-`VaultKitError` errors as the originating Foundation
`DecodingError` / `EncodingError` (for corpus JSON) or rethrows the
underlying GLK or filesystem error. The Rust `Serialization` case is the
analogue for JSON failures.

Swift `VaultKitError` conforms to `CustomStringConvertible` and
`LocalizedError`, and the five cases it shares with Rust print the Rust Display
text, pinned for both ports by
`Tests/VaultKitTests/Fixtures/vault_kit_error_text_vectors.json`.

Fail-closed for security: path traversal, vault containment violations,
and pre-existing symlink detections all throw, the write is never
performed silently.

### Resident vault sync

An optional resident control layer automates eligible vault import,
export, and resync. It is not a `VaultBridge` responsibility: the bridge
remains a deterministic per-call adapter, and the resident layer calls it.
The resident layer owns filesystem watching, estate-change observation,
debounce/coalescing, retry, lifecycle, and operator status.

**What ships.** In both ports, `VaultResidentService` and `VaultWatcher`
(Swift actors; Rust synchronous types that run their own threads), with the outcome
types `ResidentConflict`, `BlockedVaultDeletion`, `BlockedVaultImport` (with
`BlockedVaultImportReason`), `ReconcileReport`, the B-7 codec
`VaultExportManifest` and `VaultExportManifestEntry`, the
error `VaultResidentError`, and the predicate `isVaultFenced(exportability:)`.
The AriaMcpKit `AriaResident` daemon and the mootx01 app's
`CommunityObsidianCoordinator` construct and run the service.

- **Construction.** `VaultResidentService(kit:handle:vaultURL:pollIntervalSeconds:estatePollSeconds:now:)`,
  defaults 10 s (watcher poll) and 60 s (estate poll); `now` is required and
  has no default. It builds its own
  `VaultWatcher`. Each import and export builds its own
  `VaultBridge(kit:adapter:)`, whose adapter reads or writes the vault through
  `ObsidianAdapter`.
  The kit reads no environment variable; the caller chooses the intervals
  (the `AriaResident` daemon reads `MOOTX01_VAULT_ESTATE_POLL_S`).
  Rust: `VaultResidentService::new(coordinator, handle, vault_path, config, now)`,
  with `VaultResidentConfig` holding the two intervals (same defaults) and
  `now` a required `ResidentClock` (epoch milliseconds, S-544 item 1).
- **Start.** `start()` refuses a poll interval below 1 second (Rust: 0,
  its intervals being unsigned) with `VaultResidentError.invalidPollInterval`
  (Rust `InvalidPollInterval`), the same text in both ports, checking the
  vault poll interval, then the estate poll interval; it then throws
  `VaultResidentError.vaultNotFound(path:)`
  when `vaultURL` is not an existing directory. A refused start leaves the
  service stopped. `start()` is a no-op when the
  service is already running. It snapshots the vault's modification dates,
  runs a startup resync (a whole-vault `importVault` at `mode: .background`,
  then the startup drain, then an `export` at scope `.exportable`), then
  starts the watcher from the drain's snapshot, then starts the estate
  poll loop, which runs an `.exportable` `export` every
  `estatePollSeconds`. `stop()` is idempotent; it stops the watcher and
  cancels the poll loop.
- **Watching.** `VaultWatcher` polls rather than subscribing to file
  events, so the same code runs on macOS and Linux. Every
  `pollIntervalSeconds` it walks the vault and records the modification
  date of every `.md` file, skipping hidden files and symlinks. The first
  snapshot is taken at `start(onChange:)` without a callback. The resident
  service's startup drain compares the vault with the snapshot taken
  before the startup import, before the startup export writes, and imports
  the changed paths with startup classification (deletions are blocked as
  below), so an edit made after the import's read to a note with no
  baseline is decided by the restart rule below (S-36, or S-35 with no
  usable stamp): with a usable stamp a double change is recorded as a
  `ResidentConflict` and a vault-only change imports
  (`drainStartupWindow(since:)`; Rust `drain_startup_window`). The
  watcher starts from the drain's snapshot, so an edit made after the
  drain's read is a delta on the first poll, unless the startup export
  writes that note first, which it does only in the interval BUG K-901
  leaves open below (the export's recheck skips a changed note). Each poll
  that finds a new or changed file, or a file gone since the last poll,
  calls `onChange(changedPaths, deletedPaths)` once with vault-relative
  paths; every change inside one interval coalesces into that one call.
- **Vault to estate.** Changed paths are imported with
  `importVault(at:includingPaths:into:now:mode: .background)`, so only
  the changed notes are read, and every import guard, the sensitivity
  floor, and the vault-class mark apply as for a manual import. The
  startup resync and this path both screen their candidate notes first
  (§ 6 Automated mode).
- **Deletions.** A path in `deletedPaths` is appended to
  `blockedDeletions` as a `BlockedVaultDeletion` and never applied to the
  estate. Deletion is report-only.
- **Rejected notes (S-33).** While a note the inbound screen rejected sits at
  a path, every resident export (startup resync, estate poll, conflict
  write-back) leaves that file byte-unchanged. Other paths export as usual and
  byte-identical to an export with no hold. Link resolution and the folder
  `index.md` still include the held note, whose file still exists. The resident
  export's `notesExported`, `ExportReport.notePaths` and the export receipt
  exclude a withheld note.
  - **Record.** `blockedImports` is the operator's list of vault imports to
    look at. Each `BlockedVaultImport` carries a `reason`: `screenRejected`
    (the hold described here) or `importedWithoutStamp` (imported after a
    restart with no usable stamp; nothing waits). Only a screen rejection
    holds export to its path (S-545). Each standing rejection is recorded
    once as a `screenRejected` record (vault-relative path with `.md`, and
    the detection time). No record carries the note text, and the list is
    never auto-cleared. A record is not a `ResidentConflict`; for a screen
    rejection nothing won, and the vault keeps its text.
  - **Same rejection.** A standing rejection is the pair (path, SHA-256 digest
    of the rejected file text). Re-screening the same text (another poll, a
    failed-import retry, or a stop and start of the same service instance)
    records nothing. A further edit at a path that is still rejected is a new
    rejection, a distinct vault-side change the operator has not seen, and
    records one more. Only the digest is held in process, never the text. The
    standing-rejection set survives stop and start of the same instance; the
    startup whole-vault screen rebuilds it. If the rejected file cannot be read for its digest, the path is still held, and the rejection is recorded once if the path was not already held; a failed read never replaces a known digest, and a readable text that first arrives after a failed read of a hold with no known digest does not record again.
  - **Release.** The hold ends when the note at the path next passes the screen.
    It then follows the ordinary import path as a vault-side change: imported,
    skipped as unchanged, awaiting the startup export, or a recorded conflict.
    Export to the path resumes. The hold also ends when the note leaves the
    path: a vault deletion (still recorded as a `BlockedVaultDeletion`), or
    absence from a whole-vault scan.
  - **Reasons.** Every screen rejection reason holds the note this way: private
    or unrecognised exportability, restricted, secret or unrecognised
    sensitivity (K-261), a mis-cased label key (K-292, K-293), and an existing
    restricted or secret lineage. The verdict applies once both screen stages
    complete. A failed lineage lookup leaves holds unchanged; the export is
    deferred in that case anyway.
  - **Rust.** The same rule: the Rust service holds a rejected path against
    export, records the rejection once, and releases the hold on the same
    events (`rejection_holds.rs`).
- **Estate to vault.** Every export uses `VaultExportScope.exportable`:
  only drawers marked exportable leave, `.restricted` and `.secret` are
  excluded by the I-3 / I-4 partition, and `.believedIncludingPrivate` is
  never used. `isVaultFenced(exportability:)` states the same rule as a
  predicate: true unless the exportability is `.public_`.
- **Drain before export.** Each estate poll holds one cycle gate while it runs
  the import and conflict check over watcher deltas, retries any outstanding
  failed import, and exports (`exportEstateToVault`). No other
  resident cycle polls or exports during that sequence. If the retry fails,
  all exports remain deferred so no unimported vault edit is overwritten
  (`exportEstateToVault`). The report's `syncCount` counts exported notes only; its
  conflicts and blocked deletions include the inbound drain and retry.
- **Failures.** An import or export that throws is logged (OSLog category
  `VaultKit.ResidentService`; the catch blocks of `importVaultToEstate` and
  `writeEstateToVault`). A failed import retains its changed-path set, or the full-vault
  scope of a failed startup import (`FailedImport`). Later import attempts
  include that scope; failed batches merge their paths, and a full-vault failure
  stays full-vault (`VaultResidentService+VaultChange.swift:44-49`). The failure clears only after a covering import
  succeeds (`VaultResidentService+ImportVaultToEstate.swift:286-288`). Each failure takes the next value of a monotonic
  generation counter (`VaultResidentService+Cycle.swift:28-32`), so an older in-flight success cannot clear a
  newer failure. Each estate poll retries the outstanding scope after draining
  watcher deltas, even when the vault has not changed again (`VaultResidentService+ExportEstate.swift:34-40`).
  Exports remain deferred while a failure is outstanding (`exportEstateToVault`). A failed
  export is logged and retried on the next estate poll. A startup-scope failure
  keeps the restart classification (S-35, S-36) on every later import until one
  succeeds: the estate-poll retry, and any watcher or manual import that absorbs
  the full-vault scope, classify as the startup import does
  (`VaultResidentService+ImportVaultToEstate.swift:80`, `:293-297`; K-543). A failure that begins while no startup-scope failure stands retries
  ordinary.

Rust: the same service in the `vault-kit` crate (`VaultResidentService`,
`VaultWatcher`, the outcome types, `is_vault_fenced`), with the same screen,
holds, conflict decision, retry, export defer and restart decision. It is
synchronous: a poll thread and an estate-poll thread, not actors.

The resident layer builds on the B-7 export manifest:

- incremental sync handles ordinary eligible changes;
- full resync re-hashes the vault at startup, after watcher overflow or a
  detected event gap, on a periodic integrity cadence, and on explicit request;
- deletion remains report-only;
- a stamp advances once its cycle's baselines are set: an export whose vault
  write throws stamps only the notes whose files read back as their rendered
  text, and an import that fails stamps nothing;
- failures and policy-blocked candidates remain visible to the operator.

The service reads `.moot/export-manifest.json` at startup and stamps each path
whose baseline it sets with the SHA-256 of the baseline vault text and the id
of the certified row, merged after the cycle succeeds; when an export's vault
write throws partway, only notes whose files read back as exactly their
rendered text are stamped, as their baselines are (below). Paths a cycle will
touch first lose their row id, so a crash inside the cycle leaves no usable
stamp once that pre-clear is written. Change detection is by
modification date (`DiskResidentVaultFiles`, reached from `VaultWatcher`'s
`poll`).

After a restart, `start()` runs the startup import before the startup export
(`performStartupResync`). The import, and the startup drain of vault edits
made after the import's read, decide each exported note with no baseline
by its stamp (`ResidentRestartDecision`, S-36). With a usable stamp,
the vault changed when the SHA-256 of the file differs from the stamp's, and
the estate changed when the believed row is not the stamped row: both changed
records one `ResidentConflict` and writes the estate version back through the
fence; one side changed imports or exports; neither does nothing. With no
usable stamp (no readable manifest, no entry, no `drawerID`, no believed row,
or a version other than 2), S-35 applies: a body equal to a superseded row
awaits the export, a body matching no row of a lineage that has rows imports
with one `importedWithoutStamp` record, and any other body takes the ordinary
import path. Startup classification ignores tombstoned rows: a tombstoned row
never matches (`ResidentRestartDecision.decide` and `believedRow`,
`VaultResidentService.startupClassification`).

> **Known divergence (BUG K-246):** if the import that clears a startup
> failure is a timed watcher tick rather than an estate poll, a note left
> awaiting the startup export has no baseline until the next export, and a
> human edit to it in that window imports as a plain vault edit, with no
> conflict check and no record. K-246 stays open at sev 1 for this case.
>
> **Known divergence (BUG K-901):** before an export writes any note (the
> startup export, each estate poll's export, a conflict write-back), the
> service reads each note's vault file and compares it with the text it last
> read there (an import's reread) or wrote there (an export), kept in
> `ResidentReadTexts` (Swift `changedSinceRead`, Rust `changed_since_read`,
> called from `writeEstateToVault` / `write_estate_to_vault` once the
> projection is built). A file that reads and differs, or that exists where
> the service has read or written nothing, is not written in that export: it
> is not counted or receipted, its manifest row id is not pre-cleared, and it
> gets no baseline and no stamp from that export; the rest of the export goes
> on and no error is raised. The next import that reads the note decides it:
> with a baseline, by the baseline conflict check; with none, by its stamp, or
> by S-35's row rules when no stamp is usable (`ResidentRestartDecision`). So
> a vault-only edit imports, and an edit on both sides records one
> `ResidentConflict` and keeps the estate version (the record does not hold
> the vault text). A missing or unreadable file is written again: deletions
> stay report-only. What is left is the interval between that comparison and
> the note's replace: a human edit made in it is overwritten with no conflict
> record. K-901 stays open for that interval.
>
> **Known divergence (BUG K-245):** full resync runs only from `start()`
> (a failed full-vault import is retried by `exportEstateToVault`,
> Rust `export_estate_to_vault`). There is no resync on a periodic
> integrity cadence and no entry point for an explicit resync request.
> (A polling watcher has no event queue to overflow, so the overflow and
> event-gap triggers have no counterpart.)
>
> **Known divergence (BUG K-247):** failures are logged
> (the catch blocks of `importVaultToEstate` and `writeEstateToVault`). A failed import is retried
> on the next estate poll for its retained scope, without requiring another
> watcher delta; one failing import defers all exports until a covering import succeeds. There is
> no backoff, and the failure is still not exposed anywhere an operator can
> read it. K-247 remains open for operator-visible status.

Conflict policy (estate is authority): resident import and export cycles never
overlap across actor suspension points. A FIFO cycle gate admits startup resync,
each timed vault tick, each estate-poll tick, and manual vault checks and estate
exports (the cycle gate: `acquireCycle`, `checkVaultNow`, `exportEstateNow`). The watcher's internal
tick callback enters the service gate before `poll()` consumes a delta
(`VaultWatcher.swift:75-107`, `:119-132`). An estate cycle holds the gate across
its vault drain, failed-import retry and export (`exportEstateToVault`);
nested imports, polls and conflict write-backs do not reacquire it. `stop()`
resumes queued entries with zero reports and does not wait for an admitted
cycle to finish (`stop()`). This gate serializes resident cycles, not external
filesystem edits or estate writes.

When the vault and the estate both changed the same note since the last sync,
the estate version is kept and the vault text is not imported. The event is
recorded as a `ResidentConflict` in `pendingConflicts` for the operator, never
resolved silently. The check runs per note in the import, against the baseline
held for that lineage (`importVaultToEstate`'s baseline conflict check). At the currently
synced path, when the vault text differs from the baseline vault text and the
believed estate drawer differs from the baseline estate body, the note is not
imported and one `ResidentConflict` is appended (`importVaultToEstate`'s baseline
conflict check). The baseline then
advances to the current estate body and current vault text (the double-change branch's `setBaseline`), so the
event is recorded once, whatever becomes of the write-back. When the drawer is
exportable, the write-back exports every exportable note (`needsWriteBack`, then `writeEstateToVault`),
so the vault-side text is replaced and not kept. When the drawer is not
exportable, the privacy fence keeps the estate version out of the vault:
nothing is written back, the vault keeps its text, and the record's
`estateContent` is held in process only. Either way a later vault-only edit
imports as an ordinary change, and a later change on both sides is a new event.

Only an export moves a lineage's baseline path: it sets each exported note's
baseline at the path it wrote (the baseline loop of `writeEstateToVault`). An import sets a lineage's baseline
only when the lineage has none or is synced at that path (`VaultResidentService+ImportVaultToEstate.swift:269-282`), and a
double change at a new path advances only the baseline estate body, keeping
the synced path and its vault text (the double-change branch's `setBaseline`).

The conflict check follows a synced `moot_id` across a human rename or copy to
a new vault path (`VaultResidentService+ImportVaultToEstate.swift:162-169`). A new path is a vault-side change even when its
bytes are unchanged. If the believed estate body still equals the lineage's
baseline estate body, the note imports with no conflict. An unchanged body
imports into the `moot_id` lineage (B-3). An edited body does not: the existing
`moot_id` hijack guard (`DrawerMapping+BuildNoteFrame.swift:35-93`) files a note whose path
is not the claimed lineage's export path and whose body differs under its own
path lineage, `DrawerMapping.lineageID(forStableSourceKey:)` of the new path,
and the `moot_id` lineage keeps its prior believed content. If the estate body
also changed, the new-path note is a double change: one conflict is recorded,
the vault text is not imported, and fenced write-back uses the
estate-projected path (`importVaultToEstate`'s baseline conflict check). The new path
keeps no record of the contested text, so when the watcher next reports that
file, even with the same text, it is a vault-only change: a body that differs
from the estate version is filed under its path lineage by the hijack guard,
and the `moot_id` lineage keeps the estate version. A copy keeping a
synced `moot_id` follows exactly the same rule as a rename; keeping the
original file does not by itself create a conflict. Neither moves the
lineage's baseline path, so a later vault-only edit to the original, the copy
or the renamed file imports with no conflict, also after the next estate poll
writes the lineage back at its projected path.

A different path is stale only when the service remembers it as a previously
synced path an export moved the lineage away from (`VaultResidentService+ImportVaultToEstate.swift:170-186`, `VaultResidentService+Baseline.swift:11-20`),
such as the old file an estate heading rename leaves. An edit there is not
imported: one `ResidentConflict` is appended with that path as `vaultPath`
and the believed estate body. The same text at that path does not record it
again, and the unchanged old file is no conflict. Path history is held for
one run; after a restart a leftover file has no stale-path marker and is
reconciled as a new path against any freshly seeded lineage baseline.
A note none of whose lineages has a baseline in this run has no conflict
check outside the startup import and the startup drain (there S-36's
restart rule decides it, as in the restart paragraph above); outside them
it imports as an ordinary change (`importVaultToEstate`'s ordinary import
path).
`pendingConflicts` is append-only. `ResidentConflict.id` is its `lineageID`,
so two events on one lineage share an id; both are appended.

The baseline vault text comes from the bytes that were synced. An import reads
each surviving note once more for its baseline text, and that text must parse
to the screened note the import uses, or the batch fails and is retried
(`VaultResidentService+ImportVaultToEstate.swift:136-150`). An export sets each exported note's baseline to the text it
rendered and wrote, not to a later read (the same loop). When the export's vault
write throws partway, a note's baseline refreshes only if its file reads back
as exactly its rendered text; a note changed between its write and that read
keeps its old baseline, so a later tick may record a spurious conflict for it.

Automated mode is fail-closed and narrower than manual import/export:

- outbound selection is limited to public/exportable content;
- `.restricted` and `.secret` sensitivity tiers are always excluded;
- private/non-exportable content is excluded;
- inbound candidates marked private, restricted, or secret are rejected or
  quarantined before `DrawerMapping.importNote`;
- an existing restricted/secret lineage cannot be changed through the
  automated vault path;
- `.believedIncludingPrivate` is never a scheduler scope.

The three outbound rules and the scope rule hold (above), and so do the two
inbound rules. The resident import screens every candidate note before
`DrawerMapping.importNote` (the mark screen in `ResidentInboundScreen` and the
lineage screen in `VaultResidentService`). It rejects
a note marked `exportability: private`, or `sensitivity: restricted` or
`secret`, and a note whose explicit (`moot_id`) or path lineage already holds
a restricted or secret row; each rejection logs its path as private. A
rejection is a drop, not a quarantine. A rejected note is never imported and
never conflict-checked. While the rejection stands, resident exports hold the
note's path (the Rejected notes bullet under Resident vault sync, below), and
the rejection is recorded once as a `BlockedVaultImport`. Survivors import from that
same screened snapshot; the import never rereads the vault, and the one further
read of each survivor only checks it and supplies its baseline text
(`VaultResidentService+ImportVaultToEstate.swift:136-150`). A present, non-empty
`sensitivity` or `exportability` label the mapping does not recognise is also
rejected (K-261); an absent or empty label is unchanged, and recognised labels
keep their existing behaviour. A `sensitivity` or `exportability` key that is
not spelled exactly, but equals one of them when lowercased (`Sensitivity`,
`EXPORTABILITY`), is also rejected whatever its value, even beside the exact
key (K-292); manual import keeps its exact-key rule. Manual import mapping is
unchanged: an absent or unrecognised sensitivity label still falls back to
`normal`.

Manual, explicit, authorization-gated operations remain the only path for an
intentional private transfer. Secret content never rides bulk export.

The product calls this **insecure mode** because eligible content is
continuously projected into an ordinary filesystem vault whose permissions,
backups, sync providers, and plugins sit outside MOOTx01's estate boundary.
The label does not relax the automated data gate. Correct classification
remains necessary: automation cannot protect private text incorrectly marked
public/exportable and below the protected sensitivity tiers.

The always-running scheduler requires the resident service. Direct-stdio
processes are client-lifetime transports and do not own continuous vault
maintenance. `moot-mgr` is the operator surface for configured path, watcher
health, last successful cycle, resync reason, blocked-candidate counts, and
failures.

> **Known divergence (BUG K-247):** the service exposes only `pendingConflicts`,
> `blockedDeletions` and `blockedImports`. It keeps
> no last-successful-cycle time, resync reason, blocked-candidate count,
> failure record, or watcher-health state for an operator surface to read;
> cycle outcomes go to the log only (the import and export log calls in
> `importVaultToEstate` and `writeEstateToVault`).

## § 7: Conformance requirements

**C-1 (cross-port byte-identical canonical JSON):** `CorpusDocument.canonicalJSON()` /
`canonical_json()` and `ExchangeAdapter.encode` / `ExchangeExport.encode`
produce byte-identical output in both Swift and Rust for the same input.
A shared golden fixture is asserted byte-for-byte in both test suites.

**C-2 (FNV-1a conformance vector):** `DrawerMapping.lineageID(forStableSourceKey:)` /
`DrawerMapping::lineage_id(key)` produce bit-identical UUID output for
the five canonical conformance inputs (including the empty string) in
both test suites. Any change to the FNV implementation breaks this
vector and must be treated as a breaking contract change.

**C-3 (privacy-tier enforcement):** the `export_cap` / `privacy_tiers`
fixture asserts that secret-tier drawers never appear in any export
scope, and that private-tier drawers appear only under
`.believedIncludingPrivate`. Both ports assert this fixture.

**C-4 (import idempotence):** the `idempotent_import` fixture asserts
that importing the same vault or palace twice produces `drawersWritten = N`
on the first run and `drawersSkippedUnchanged = N` on the second, with
`drawersWritten = 0` on the second. Both ports assert this fixture.

**C-5 (sensitivity floor: no downgrade):** the `privacy_tiers` fixture
asserts that a re-import carrying a lower sensitivity tier for a
lineage that was previously elevated is rejected (floor enforced). Both
ports assert this fixture.

**C-6 (vault containment):** each port's containment tests refuse, with
`VaultKitError.adapterError` and before any filesystem write, a
vault-relative path of every kind I-16 names: a `..` component
(`../escape`, `notes/../../etc/passwd`), an absolute path
(`/absolute/path.md`), a leading `~` (`~notes`, `~/x`, and `~` followed
by a combining mark), a backslash
(`folder\evil`), an empty or `.` component (`a//b`, `a/./b`, `a/`), and a
`:` in any component (`C:secret.md`, `safe/C:secret.md`, `a:b`, and `a:`
followed by a combining mark). They accept a `~` that is not leading
(`a/~b`, `a~`). Swift asserts them on
`ObsidianAdapter.containedVaultURL(forRelativePath:under:)`; Rust asserts
them through `ObsidianAdapter::from_ir`, checking that the vault stays
empty, and asserts the leading-`~` and `:` cases on the contained read
too.

**C-7 (MemPalace adapter golden fixture):** the `mem_palace_adapter`
fixture asserts that both ports produce an identical `[NoteIR]` slice
from the shared fixture palace directory. `originDate` normalization
(`canonicalISO8601(fromMemPalace:)` / `canonical_iso8601_from_mem_palace`)
is asserted for all four MemPalace timestamp shapes.

**C-8 (palace four-noun pump):** the `palace_four_noun` fixture asserts
byte-identical `PalacePayloadEnvelope` output for all four noun types in
both ports.

**C-9 (OKF round-trip):** the `wing_vault_layout` / `structured_import`
fixtures assert that a vault written by `ObsidianAdapter.fromIR` in
default OKF mode is readable by `ObsidianAdapter.toIR` with identical
`links`, `tags`, `frontmatter`, and `stableSourceKey` values. The
`type:` key written on export is NOT parsed back into `NoteIR.kind`
(it remains in the frontmatter map only: one-way derivation).

**C-10 (cross-port parity for `ObsidianAdapter`):** parity is held by twin tests:
the Swift tests (`ObsidianAdapterTests`, `ObsidianAdapterDiskTests`,
`ObsidianAdapterWithholdingTests`, and `distilledFromProvenanceRoundTrips` in
`VaultBridgeTests`) and the Rust tests (`obsidian_adapter_disk`,
`obsidian_adapter_withholding`, `charter_and_provenance`) assert the same outcomes
for the same inputs. No fixture for `ObsidianAdapter` is compared byte for byte
across the ports. (Other shared fixtures are: the exchange golden and canonical
JSON, `corpus_document_v1.json`, and the resident export manifest golden.)
