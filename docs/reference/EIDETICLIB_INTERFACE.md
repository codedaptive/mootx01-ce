---
title: EideticLib Interface
version: 2.0.1
status: active
date: 2026-11-08
description: Public API surface for EideticLib in both the Swift and Rust ports.
spec_type: kit
authors: MOOTx01 maintainers
package: EideticLib
languages: [swift, rust]
relates_to:
  - EIDETICLIB_SPEC.md  (the contract this interface implements)
  - FDC_ENCODER_CANONICAL.md  (the FDC encoder EideticLib.lookup grounds against)
purpose: |
  Public API surface of EideticLib in both ports. Documents the term→Anchor
  lookup path that other packages consume (the EideticLib namespace and the
  Anchor result), the FDC code-state classifier (classifyLatticeCode /
  LatticeCodeState), and the sentence segmenter consumed by
  CorpusKit.Chunker. lookup is FDC-backed: it delegates
  to LatticeLib's FDC encoder (FDC.encodeAnchor), so EideticLib holds no
  classification data of its own. The companion SPEC carries the
  behavioral contracts.
---

# EideticLib Interface

## Scored-anchor interface

`ScoredAnchor` contains the unchanged `anchor`, optional `suggestion`
(`LatticeScoreResult`), optional `suggestedCode`, optional `agreement`, and
optional `disposition` (`LatticeScoreDisposition`). It is Sendable/Equatable in
Swift; the Rust value exposes corresponding snake_case fields.

Swift adds
`EideticLib.scoredAnchor(anchor: Anchor, suggestion: LatticeScoreResult?) -> ScoredAnchor`.
Rust adds
`eidetic_lib::scored_anchor::scored_anchor(Anchor, Option<LatticeScoreResult>) -> ScoredAnchor`.
These synchronous functions perform no I/O or mutation. The new result is not
an estate record or a classifier request.

For scored suggestions with a first score, `suggestedCode` is that score's code
and `agreement` is its equality with `anchor.code`. Otherwise both are nil/None;
`disposition` still reflects any supplied result. The caller owns source/catalog
currency and accepted-suggestion lookup through GLK. This surface has no stale
flag or checkpoint-reading operation, and does not replace deterministic lookup
or apply a suggested code.

Sources:
[Swift](../../packages/libs/EideticLib/Sources/EideticLib/ScoredAnchor.swift),
[Rust](../../packages/libs/EideticLib/rust/src/scored_anchor.rs).


## § 1: Package layout

**Swift:** `packages/libs/EideticLib/`

- `Sources/EideticLib/EideticLib.swift`: the `EideticLib` namespace
  (`lookup`, `warm`, `classifyLatticeCode`, `version`) and the `Anchor` result.
  `lookup` delegates to LatticeLib's `FDC.encodeAnchor`; EideticLib holds
  no classification reference data of its own.
- `Sources/EideticLib/LatticeCodeState.swift`: `LatticeCodeState`,
  `LatticeCodeGrammar` (the FDC code grammar, dependency-free)
- `Sources/EideticLib/Segmenter.swift`: sentence segmentation
  (`sentences`, `sentencesByDelimiter`)
- `Sources/EideticLib/ScoredAnchor.swift`: `ScoredAnchor`, `scoredAnchor`
- `Sources/EideticLib/Resources/`: package resources
- `Tests/EideticLibTests/`, `Tests/SharedVectors/` (`lookup_vectors.json`,
  `grammar_vectors.json`, `segmenter_vectors.json`, `code_state_vectors.json`,
  `word_class_vectors.json`), `Package.swift`

The FDC reference artifacts (lexicon, frame, signatures) are owned and
cached by **LatticeLib**'s FDC runtime, not by EideticLib. EideticLib
depends on LatticeLib for the lookup path.

**Rust:** `packages/libs/EideticLib/rust/` (crate `eidetic-lib`,
lib name `eidetic_lib`)

- `src/lib.rs`: `lookup`, `lookup_no_record_with_kind`,
  `warm`, `classify`, `VERSION`, re-exports
- `src/anchor.rs`: `Anchor`
- `src/lattice_code_state.rs`: `LatticeCodeState`, `LatticeCodeGrammar`,
  `classify_lattice_code` (re-exported at the crate root)
- `src/segmenter.rs`: the segmentation reference and its tests
- `src/scored_anchor.rs`: `ScoredAnchor`, `scored_anchor`
- `tests/lookup_contract_test.rs`, `tests/lookup_conformance_test.rs`, `tests/shared_vectors_test.rs`,
  `tests/scored_anchor_test.rs`, `tests/warm_test.rs`
- `Cargo.toml`

Both versions expose the consumed surface: the term→Anchor lookup path,
the FDC code-state classifier, and the deterministic sentence segmenter.
The two ports produce byte-identical results for every shared input on
the segmenter reference path. Neither port leads: the shared vectors under
`Tests/SharedVectors` are the reference.

## § 2: Public types

The consumed surface is the term→Anchor lookup path (NeuronKit,
GeniusLocusKit and AriaMcpKit, via the `lookup` forms → `Anchor`), the
code-state classifier, and the sentence segmenter (CorpusKit.Chunker and
GeniusLocusKit).

#### `Anchor`

The result of a lookup: the Eidetic. Pure data; byte-identical shape
across ports (SPEC § 4, I-4).

**Swift:**

```swift
public struct Anchor: Equatable, Sendable, Codable {
    public let code: String            // "" for empty/whitespace input; "000" when no specific class matches (SPEC I-3)
    public let wikidataQID: String?    // the concept bag's dominant CC0 Q-ID, or nil
    public let confidence: UInt8       // provenance value set: 0/16/32/48/56
    public let dataVersion: String     // the FDC signatures version that produced this

    public init(code: String, wikidataQID: String?, confidence: UInt8, dataVersion: String)
    // No sentinel member: a failed FDC-artifact load crashes loud
    // (fatalError), it does not return a placeholder Anchor (I-3).
}
```

**Rust:**

```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Anchor {
    pub code: String,
    pub wikidata_qid: Option<String>,
    pub confidence: u8,
    pub data_version: String,
}
// No sentinel constructor: a failed FDC-artifact load panics, it does
// not return a placeholder Anchor (I-3).
```

#### `EideticLib` (namespace)

The module surface. Stateless from the caller's perspective; the FDC
reference data is parsed once by LatticeLib and cached for the process
lifetime (SPEC § 4, I-1, I-2). Functions are in § 3.

**Swift:**

```swift
public enum EideticLib {
    public static let version: String   // "0.1.0"
    // lookup(_:), warm() and classifyLatticeCode(_:knownCodes:) — see § 3
}
```

**Rust:**

```rust
pub const VERSION: &str = "0.1.0";
// pub fn lookup(term: &str) -> Anchor;                       // see § 3
// pub fn lookup_no_record_with_kind(term: &str, content_kind: FdcContentKind) -> Anchor;
// pub fn warm();                                            // see § 3
// pub fn classify(code: &str, known_codes: &HashSet<String>) -> LatticeCodeState;
```

#### `EideticLib.Segmenter` (sentence segmentation)

Centralizes sentence segmentation for the deterministic linguistic
pipeline. `sentencesByDelimiter` is the deterministic reference (always
available, identical across platforms and ports); `sentences` is the
platform-routed entry that may invoke `NLTokenizer(unit: .sentence)` on
Apple. Consumed by CorpusKit's Chunker.

**Swift:**

```swift
public extension EideticLib {
    /// Platform-routed sentence segmentation. Uses NLTokenizer on
    /// Apple platforms when available; falls back to
    /// `sentencesByDelimiter` elsewhere. Empty input → []; non-empty
    /// input always yields at least one covering substring.
    static func sentences(_ text: String) -> [Substring]

    /// Deterministic delimiter-based segmentation: splits on `.`,
    /// `!`, `?`, and newline while preserving the terminator at the
    /// end of each segment. The canonical reference, identical
    /// across platforms and ports. Always callable directly when
    /// strict cross-platform identity is required.
    static func sentencesByDelimiter(_ text: String) -> [Substring]
}
```

**Rust:** the Rust version implements the canonical reference
(byte-for-byte parity with Swift's `sentencesByDelimiter`); on non-Apple
hosts `sentences` and `sentencesByDelimiter` are the same deterministic path.

```rust
pub fn sentences(text: &str) -> Vec<String>;   // in module eidetic_lib::segmenter
```

#### `EideticContentKind`

Discriminates the semantic kind of content passed to the content-aware
`lookup` overload. `.code` is authoritative shape metadata and causes the
FDC encoder to anchor any non-empty content at `005` (the Computer
science / programming general class) with a language Q-ID when detection
is decisive. `.text` is the default natural-language path.

**Swift:**

```swift
public enum EideticContentKind: Equatable, Sendable {
    case text
    case code
}
```

**Rust:** The equivalent discriminant is `FdcContentKind` from the
`lattice_lib` crate; `lookup_no_record_with_kind` accepts it directly.
`EideticContentKind` has no separate Rust type in EideticLib: callers
pass `lattice_lib::FdcContentKind` to `lookup_no_record_with_kind`.

#### Code-state types

| Type | One-line | Source (Swift) |
|---|---|---|
| `LatticeCodeState` | `.malformed` / `.known` / `.pending` code state (SPEC § 5, B-5; I-7) | `LatticeCodeState.swift` |
| `LatticeCodeGrammar` | dependency-free FDC code grammar; `maxExtensionDigits == 8` (I-8) | `LatticeCodeState.swift` |

## § 3: Public functions

The lookup path. Behavioral contracts: SPEC § 5 (B-1…B-8).

### `lookup`

Resolves a term to an `Anchor` deterministically and offline (SPEC § 4,
I-1/I-2; pipeline B-1). `lookup` delegates to LatticeLib's
`FDC.encodeAnchor`: the term is canonicalized to a concept bag and matched
against the pinned FDC signatures, producing an FDC code and the bag's
dominant CC0 Wikidata Q-ID. The network is never consulted.

**Swift:**

```swift
extension EideticLib {
    public static func lookup(_ term: String) -> Anchor
}
```

**Rust:**

```rust
pub fn lookup(term: &str) -> Anchor;
```

### `lookup` (content-kind, non-recording)

Content-aware non-recording lookup used by capture and recalculation. This
is the only non-recording lookup; use it for user-supplied memory content so
plaintext tokens never reach the pool pipeline. For `.text` content the
`Anchor` is byte-identical to `lookup(_:)` (SPEC § 4, I-10).
`.code` content is treated as authoritative shape metadata and anchors
any non-empty term at FDC `005`, with a language Q-ID when detection is
decisive. Never records novel tokens (SPEC § 5, B-7).

**Swift:**

```swift
extension EideticLib {
    public static func lookup(
        _ term: String,
        contentKind: EideticContentKind
    ) -> Anchor
}
```

**Rust:**

```rust
// FdcContentKind is imported from lattice_lib
pub fn lookup_no_record_with_kind(term: &str, content_kind: FdcContentKind) -> Anchor;
```

### `warm`

Loads LatticeLib's FDC artifacts (lexicon, frame, signatures, semantic
ranker) and the word-class table now, so the first `lookup` in the process
does not pay for them (SPEC § 5, B-8). In Swift the table load is one
non-recording encode of a fixed, table-resident word; in Rust the FDC bundle
seeds it. Blocks the calling thread for the duration of the load;
idempotent, each load runs once per process. Reads no caller term, records
no novel tokens, leaves the word-class table version unchanged and touches
no estate data. Crashes loud like `lookup`
when the artifacts are missing (SPEC § 4, I-3).

Call it off the Swift cooperative pool (for example on
`DispatchQueue.global(qos: .utility)`); in Rust, on a blocking-capable
thread rather than an async executor.

**Swift:**

```swift
extension EideticLib {
    public static func warm()
}
```

**Rust:**

```rust
pub fn warm();
```

### `classifyLatticeCode`

Classifies a candidate FDC code string against the grammar and a supplied
known-code set, without loading the FDC reference data (SPEC § 5, B-5;
I-7).

**Swift:**

```swift
extension EideticLib {
    public static func classifyLatticeCode(
        _ code: String,
        knownCodes: Set<String> = []
    ) -> LatticeCodeState
}
```

**Rust:**

```rust
pub fn classify_lattice_code(code: &str, known_codes: &HashSet<String>) -> LatticeCodeState;
// Also exported at the crate root as a thin wrapper with the same behaviour:
pub fn classify(code: &str, known_codes: &HashSet<String>) -> LatticeCodeState;
```

### `sentences` / `sentencesByDelimiter`

Sentence segmentation for the deterministic linguistic pipeline.
Behavioral contracts: SPEC § 5 (B-10); cross-port parity: SPEC § 7
(C-11). Full signatures live in § 2 under `EideticLib.Segmenter`.

## § 4: Errors

The lookup and code-state surfaces are non-failable on valid input (SPEC
§ 6): no thrown errors, no error enum. Absence of a match is the empty
`Anchor` (SPEC § 4, I-3). A failed FDC-artifact load is a
build/configuration error that crashes loud (`fatalError` / `panic!`): it
never returns a sentinel `Anchor`. There is no `EideticLibError` type and
the package does not use the `MOOTx01Error` umbrella.

## § 5: Conformance test entry points

**Swift:**

```
make test-one DIR=packages/libs/EideticLib
```

Target `EideticLibTests`. Suites: `EideticLibTests`
(lookup determinism, empty anchor, C-1/C-2), `AnchorMappingTests`
(encoded-result mapping and JSON keys), `LatticeCodeStateTests`
(grammar parity, pending round-trip, C-4/C-5), `SegmenterTests`
(canonical reference + routed-entry round-trip), `SharedVectorTests` (the
grammar, segmenter and code-state vector gates: C-4, C-5, C-11, I-11),
`LookupConformanceTests` (exact-code/Q-ID cross-language gate against
`Tests/SharedVectors/lookup_vectors.json`, concordance § 7),
`StemmerTests` (the corpus pair), `WordClassSharedVectorTests` in
`WordClassTaggerTests.swift` (the shared-vector pair),
`ScoredAnchorTests` (the scored-anchor projection), and `WarmTests`
(the `warm()` contract, C-12).

**Rust:**

```
make test-one DIR=packages/libs/EideticLib/rust
```

The in-crate `#[cfg(test)]` modules (`anchor` round-trip and `wikidataQID`
keys: C-10; `lib` encoded-result mapping; `lattice_code_state` grammar and classification; `segmenter` C-11
cases), `tests/lookup_contract_test.rs` (lookup determinism and contract),
`tests/lookup_conformance_test.rs` (the shared lookup vectors),
`tests/shared_vectors_test.rs` (the grammar, segmenter and code-state vectors)
`tests/scored_anchor_test.rs` (the scored-anchor projection) and
`tests/warm_test.rs` (the `warm` contract, C-12).

## § 6: Examples

```swift
import EideticLib

// The consumed path (NeuronKit does exactly this):
let anchor = EideticLib.lookup("organic chemistry research")
// anchor.code        — resolved FDC code; "000" when no specific class matches; "" for empty input
// anchor.wikidataQID — the concept bag's dominant CC0 Q-ID, or nil
// anchor.confidence  — 32 (medium) for a resolved code, 0 for a miss
// anchor.dataVersion — the FDC signatures version that produced the answer

// Classify a stored code against a known-code set (pending round-trips):
switch EideticLib.classifyLatticeCode("547.1", knownCodes: known) {
case .malformed(let raw): // grammar rejected raw
case .known(let code):    // resolvable now
case .pending(let code):  // valid, resolves once the code is learned
}
```

```rust
use eidetic_lib::lookup;

let anchor = lookup("organic chemistry research");
// anchor.code        — resolved FDC code; "000" when no specific class matches; "" for empty input
// anchor.wikidata_qid — the concept bag's dominant CC0 Q-ID, or None
// anchor.confidence  — 32 (medium) for a resolved code, 0 for a miss
```

## § 7: Swift/Rust Concordance

Neither port leads. The shared vectors in `Tests/SharedVectors` are the reference both ports must match.

### `LatticeCodeState` enum

| Aspect | Swift | Rust | Status |
|---|---|---|---|
| Type | `enum LatticeCodeState` (Sendable, Hashable, Codable) | `enum LatticeCodeState` (Serialize, Deserialize) | Parity |
| Cases | `.malformed(String)`, `.known(String)`, `.pending(String)` | `Malformed(String)`, `Known(String)`, `Pending(String)` | Parity |
| `rawCode` / `raw_code()` | computed var returning the associated value | method returning `&str` | Parity |
| `isWellFormed` / `is_well_formed()` | computed Bool | method returning bool | Parity |
| JSON round-trip | Codable, explicit `init(from:)` / `encode(to:)` | Serde tagged enum (`#[serde(tag="state", content="code")]`) | Parity: round-trip tested |
| JSON wire form | `{"state":"pending","code":"547.1"}` | `{"state":"pending","code":"547.1"}` | Parity: pinned by `code_state_vectors.json` (SPEC I-11) |
| Source | `Sources/EideticLib/LatticeCodeState.swift` | `rust/src/lattice_code_state.rs` | |

### `LatticeCodeGrammar`

| Aspect | Swift | Rust | Status |
|---|---|---|---|
| Type | `enum LatticeCodeGrammar` (caseless namespace) | `struct LatticeCodeGrammar` (unit struct) | Equivalent |
| `maxExtensionDigits` / `MAX_EXTENSION_DIGITS` | `public static let maxExtensionDigits: Int = 8` | `pub const MAX_EXTENSION_DIGITS: usize = 8` | Parity: locked |
| `isWellFormed(_:)` / `is_well_formed(_:)` | grammar: 3 ASCII digits, optional `.` + 1–8 ASCII digits | Same grammar | Parity: `grammar_vectors.json` checks it and LatticeLib's `Code` check in both ports |
| Source | `Sources/EideticLib/LatticeCodeState.swift` | `rust/src/lattice_code_state.rs` | |

### `classifyLatticeCode` / `classify_lattice_code`

| Aspect | Swift | Rust | Status |
|---|---|---|---|
| Signature | `EideticLib.classifyLatticeCode(_ code: String, knownCodes: Set<String>) -> LatticeCodeState` | `classify_lattice_code(code: &str, known_codes: &HashSet<String>) -> LatticeCodeState` | Parity |
| Behavior | malformed → `.malformed`; in knownCodes → `.known`; else → `.pending` | Same logic | Parity |
| FDC data loaded | No: grammar check only | No: grammar check only | Parity |
| Source | `Sources/EideticLib/EideticLib.swift` | `rust/src/lattice_code_state.rs` (fn) + `rust/src/lib.rs` (re-export as `classify`) | |

### `lookup` / `lookup`

| Aspect | Swift | Rust | Status |
|---|---|---|---|
| Signature (base) | `EideticLib.lookup(_ term: String) -> Anchor` | `pub fn lookup(term: &str) -> Anchor` | Parity |
| Delegation | `FDC.encodeAnchor(term)` in LatticeLib | `Fdc::encode_anchor(term)` in lattice-lib | Parity |
| Confidence for resolved code | 32 (medium) | 32 (medium) | Parity |
| Confidence for unresolved | 0 | 0 | Parity |
| Missing FDC artifacts | `fatalError` if `FDC.isAvailable == false` | `panic!` if `Fdc::is_available() == false` | Parity: crash loud, no sentinel |
| Behavioral tests | Pass | Pass | Parity |
| Exact-code conformance (SharedVectors/lookup_vectors.json) | Pass | Pass | Parity |
| Source | `Sources/EideticLib/EideticLib.swift` | `rust/src/lib.rs` | |

### Non-recording `lookup` variants

| Aspect | Swift | Rust | Status |
|---|---|---|---|
| Signature (content-kind, non-recording) | `EideticLib.lookup(_ term: String, contentKind: EideticContentKind) -> Anchor` | `pub fn lookup_no_record_with_kind(term: &str, content_kind: FdcContentKind) -> Anchor` | Equivalent; Rust uses `FdcContentKind` directly |
| Novel-token accumulation (content-kind) | Never recorded | Never recorded | Parity |
| `.text` result vs base `lookup` | Byte-identical `Anchor` for same artifacts | Byte-identical `Anchor` for same artifacts | Parity: tests `contentKindLookupAnchorsCodeAndText` / `content_kind_lookup_anchors_code_and_text` |
| Code content behavior | `.code` kind anchors non-empty term at `005`; `.text` is normal path | Same via `FdcContentKind` | Parity |
| Source | `Sources/EideticLib/EideticLib.swift` | `rust/src/lib.rs` | |

### `warm` / `warm`

| Aspect | Swift | Rust | Status |
|---|---|---|---|
| Signature | `EideticLib.warm()` | `pub fn warm()` | Parity |
| Effect | Forces `FDC.isAvailable` (the lazy FDC bundle), then one non-recording `FDC.encodeAnchor` of a table-resident word, which loads `WordClassTableCache` | Forces `Fdc::is_available()` (the once-built bundle, which also seeds the word-class table and novel-token cache) | Parity: both load the FDC bundle and the word-class table. Swift's HMM model stays lazy (loaded on the first novel token) |
| Missing artifacts | `fatalError`, same message as `lookup` | `panic!`, same message as `lookup` | Parity |
| Tests | `warmMakesFdcAvailable`, `warmIsIdempotent`, `lookupAfterWarmMatchesLookupWithoutWarm`, `warmLeavesWordClassTableVersionUnchanged` | `warm_makes_fdc_available`, `warm_is_idempotent`, `lookup_after_warm_matches_lookup_without_warm`, `warm_leaves_word_class_table_version_unchanged` | Parity (R-14 names) |
| Source | `Sources/EideticLib/EideticLib.swift` | `rust/src/lib.rs` | |

### `Anchor` struct

| Aspect | Swift | Rust | Status |
|---|---|---|---|
| Fields | `code: String`, `wikidataQID: String?`, `confidence: UInt8`, `dataVersion: String` | `code: String`, `wikidata_qid: Option<String>`, `confidence: u8`, `data_version: String` | Parity |
| Sentinel constructor | none: failed load crashes loud (I-3) | none: failed load panics (I-3) | Parity |
| JSON | Codable (camelCase keys) | Serde `rename_all = "camelCase"` plus an explicit `wikidataQID` rename | Parity: key checked by `anchor_json_key_matches_swift_codable` |
| Source | `Sources/EideticLib/EideticLib.swift` | `rust/src/anchor.rs` | |

### Conformance gate: lookup_vectors.json

Cross-language lookup conformance is gated by `SharedVectors/lookup_vectors.json`,
whose `expected_code` field carries the FDC code each term must resolve to.
These codes are FDC codes (not UDC/Universal Decimal Classification codes);
the Swift and Rust engines produce identical results for every shared input.
Conformance is exercised by `LookupConformanceTests` (Swift) and
`rust/tests/lookup_conformance_test.rs` (Rust).

---

*End of EideticLib Interface.*

## Changelog

### 2.0.1 — 2026-11-08

Updated the test-target inventory to match the current suites and files. No API change.

### 2.0.0 — 2026-10-17

Breaking (major bump, VERSIONING.md): public functions are removed. Removed Swift `lookup(_:recordNovel:)` and `lookup(_:contentKind:recordNovel:)`
and Rust `lookup_no_record` (eidetic-content-lookup; no caller remained
outside EideticLib). The content-kind lookup is now the only non-recording
form in both ports. §1, §2, §3 and the §7 concordance updated; the §7
result-identity row now names the renamed test pair
`contentKindLookupAnchorsCodeAndText` / `content_kind_lookup_anchors_code_and_text`.

### 1.8.2 — 2026-10-16

§1 and §5 name the scored-anchor test files by behaviour: Swift
`ScoredAnchorTests.swift`, Rust `tests/scored_anchor_test.rs`. No API change.

### 1.8.1 — 2026-10-16

`warm()` loads the word-class table in both ports (SPEC B-8): Swift adds one
non-recording encode of a table-resident word after the FDC load; Rust's FDC
bundle already seeded it. §3 and §7 updated; §7 lists the new test pair
`warmLeavesWordClassTableVersionUnchanged` /
`warm_leaves_word_class_table_version_unchanged`.

### 1.8.0 — 2026-10-16

Added `warm()` in both ports: loads the FDC artifacts ahead of the first
lookup, blocking and idempotent, crashing loud like `lookup` on missing
artifacts (SPEC B-8, C-12). §1, §2, §3, §5 and §7 list it and its tests
(`WarmTests`, `tests/warm_test.rs`).

### 1.7.0 — 2026-10-14

Version aligned with the SPEC. §1 lists the new shared vector files and
`rust/tests/shared_vectors_test.rs`; §5 names `SharedVectorTests` and the Rust
twin. §7 changes the `LatticeCodeState` JSON wire form from "Differs" to
"Parity": Swift now encodes `{"state":…,"code":…}` explicitly, as Rust does
(ruling R-19). The grammar row cites `grammar_vectors.json`. The intro no
longer calls Swift the authoritative design surface.

### 1.6.0 — 2026-10-14

§7 no longer calls Swift the reference of record; the shared vectors are the reference and neither port leads. Added Swift `lookup(_:contentKind:)`, the non-recording content-kind lookup that matches Rust `lookup_no_record_with_kind` (ruling R-16). The `recordNovel:` form of the content-kind overload is marked as retained until its callers move.

### 1.5.1 — 2026-10-14

Version aligned with the SPEC (the pair carries one version, VERSIONING §5).
The Rust tests were renamed to pair by name with their Swift twins (ruling
R-14) and the pinned vector `punctuation_only_drops_to_empty` became
`punctuation_only_unclassified` (R-15); no interface changed.

### 1.5.0 — 2026-10-14

Version aligned with the SPEC (the pair carries one version, VERSIONING §5).
§1 and §5 no longer list `tests/segmenter_tests.rs` or `examples/benchmark.rs`,
which do not exist; the segmenter's C-11 tests are the in-crate `#[cfg(test)]`
module in `src/segmenter.rs`.

### 1.3.0 — 2026-10-14

Brought in step with the code. §1 lists the files each port has, including
`ScoredAnchor.swift`, `lattice_code_state.rs`, `scored_anchor.rs` and the Rust
integration tests. §2 and §6 describe `Anchor.code` as SPEC I-3 does (`""` for
empty or whitespace input, `"000"` when no specific class matches) and name the
current consumers. §2 and §3 add the Rust `lookup_no_record`,
`lookup_no_record_with_kind` and root-level `classify` exports. §5 gives the
`make test-one` commands and the full suite list. §7 records that the
`LatticeCodeState` JSON wire form differs between ports and that the `Anchor`
`wikidataQID` key is test-checked.

### 1.2.1 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 1.2.0 — 2026-09-23

Filing-score projection contracts. Existing APIs preserved.


### 1.1.0 -- 2026-07-16
Added `EideticContentKind` type (§2); added `lookup(_ term:, recordNovel:)`
and `lookup(_ term:, contentKind:, recordNovel:)` Swift overloads and their
Rust equivalents `lookup_no_record` / `lookup_no_record_with_kind` (§3);
expanded §5 test suite list to include `LookupConformanceTests` and the
LatticeLib linguistic-primitive suites; added non-recording variants
concordance table (§7).

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.
