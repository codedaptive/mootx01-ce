---
title: ContextDistillLib Interface
status: active
authors: MOOTx01 maintainers
date: 2026-12-09
version: 3.2.6
description: "Interface contract for CONTEXTDISTILLLIB."
spec_type: kit
package: ContextDistillLib
languages: [swift, rust]
relates_to:
  - CONTEXTDISTILLLIB_SPEC.md  (the contract this interface implements)
purpose: |
  Public API surface of ContextDistillLib: the input type, the output type,
  the converter identity enum, the distiller entry point, and the supporting
  scanner and utility functions: in both the Swift and Rust ports.
---

# ContextDistillLib Interface

Product hydration calls this library at read time. The output is returned to
the caller without storing a second text representation.

## § 1: Package layout

**Swift:** `packages/libs/ContextDistillLib/`

- `Sources/ContextDistillLib/`: public API
  - `ContextDistiller.swift` (and `+CompleteRepresentation`), `DistilledRepresentation.swift`
    (and `+Encodable`), `JSONAny.swift`, `combine.swift`: `DistilledRepresentation`,
    `ContextDistiller`, `combine()`
  - `ContextDistillConverter.swift`: `ContextDistillConverter`
  - `DistillationInput.swift`: `DistillationInput`
  - `ShapeDecision.swift`: `ShapeDecision`
  - `ContextShape.swift`: `ContextShape` namespace
  - `intentAtoms.swift` and one file per symbol (`IntentAtom.swift`, `speakerTurns.swift`, …): `IntentAtom`, `SpeakerTurn`, `IntentAtomsResult`,
    and atom/turn extraction functions
  - `intentSpan.swift`, `IntentSpanResult.swift` and one file per function: `IntentSpanResult` and selection functions
  - `MatchResult.swift`, `finditer.swift`, `trailerRESearch.swift`, `<name>REFinditer.swift`: `MatchResult` and all `*REFinditer`/`*RESearch` functions
  - `py*.swift`, `isPython*.swift`, `utf8ByteOffset.swift`: Unicode utility functions mirroring Python str semantics
  - `sourceDigest.swift`, `estimateTokens.swift`, `splitEnrichment.swift`: `sourceDigest()`, `estimateTokens()`, `splitEnrichment()`
  - `LearnedEvidenceCompressor.swift` (and `+SourceProtection`, `+Units`) and one file per type: § 16 request, result and scorer types,
    `LearnedEvidenceCompressor`
  - `LLMLinguaSelection.swift`: `LLMLinguaProtection`, `LLMLinguaSelection`
- `Sources/ContextDistillLib/CompleteContentReducer.swift` (plus `ReferenceExpansionLimits.swift`, `ReferenceExpansionError.swift`, `CompleteContentResult.swift`, `CompleteContentError.swift`, `CompleteText*.swift`): pure complete API
- `Sources/ContextDistillLib/CompleteJSON.swift` (and `+Parser`, `+Tables`, `+Declarations`): internal JSON grammar
- `Sources/ContextDistillLib/PassageViews.swift` (and `+Tables`, `+Groups`, `+Render`, `PassageViewResult.swift`, `PassageViewPair.swift`, `PassageViewError.swift`): ordering and Skim APIs
- `Tests/ContextDistillLibTests/`: conformance harness
- `Tests/Validation/ContextDistillLibValidationTests/`: whole-bed conformance and the
  trailer-search time bounds (validation group, `GROUP=validation`); its `Vectors` is
  a symlink to the unit target's `Vectors` directory
- `Package.swift`: manifest (swift-tools-version 6.2, macOS 27 / iOS 27; depends on the
  `MootProductIdentity` package, which `ReferenceExpansionLimits.init(settings:)` uses
  and nothing else does)

**Rust:** `packages/libs/ContextDistillLib/rust/`

- `src/complete_content/` (root `complete_content.rs`; e.g. `reference_expansion_limits.rs`, `complete_content_reducer.rs`): complete API, `ReferenceExpansionLimits`
- `src/complete_content/json.rs` and `json/`: internal JSON grammar
- `src/passage_views/` (root `passage_views.rs`): ordering and Skim APIs
- `src/lib.rs`: module declarations (crate `context-distill-lib`)
- `src/shape/` (e.g. `shape_decision.rs`, `classify_record.rs`): `ShapeDecision`, `classify_record()`,
  `nuextract_method_order()`, `qwen3_method_order()`
- `src/converter/` (`context_distill_converter.rs`): `ContextDistillConverter`
- `src/input/` (`distillation_input.rs`): `DistillationInput`
- `src/distiller/` (e.g. `context_distiller.rs`): `DistilledRepresentation`, `ContextDistiller`,
  `combine()`, `project_intent_trailer()`, `render_peer_attributed_prose()`
- `src/atoms/`: `IntentAtom`, `SpeakerTurn`, `IntentAtomsResult`,
  `speaker_turns()`, `physical_lines()`, `known_speaker()`, `heading_level()`,
  `is_list_line()`, `indent_width()`, `append_exact_atom()`, `sentence_spans()`,
  `pipe_spans()`, `structured_atoms()`, `reindex_atoms()`, `dependency_closure()`,
  `intent_atoms()`, `intent_atoms_with_peer_dialogue()`
- `src/selection/`: `IntentSpanResult`, `SpanInfo`, `intent_span_selection()`,
  `intent_span_selection_with_peer_dialogue()`,
  `intent_span_selection_with_budget()`, `render_exact()`,
  `portable_span_offsets()`, `selection_bytes()`, `overlap_permille()`,
  `sentence_initial()`
- `src/scanners/`: `ScannerMatch`, all `scan_*_re` functions and
  `scan_by_name()`
- `src/python_text/`: Unicode utility functions mirroring Python str semantics
- `src/digest/`: `source_digest()`, `estimate_tokens()`, `split_enrichment()`,
  `find_trailer_pub()`
- `src/terms/`: term normalization utilities (`normalized_terms()`,
  `query_terms()`, stopword predicates, `SCORING_STOPWORDS`)
- `src/learned_evidence_compression/` (e.g. `compress.rs`): § 16 types, `compress()`,
  `source_protection_spans()`, `recall_protection_spans()`, `llmlingua_*()`
- `src/learned_evidence_compression/scorer_deadline_allowance_millis.rs` exports `SCORER_DEADLINE_ALLOWANCE_MILLIS`.
- `Cargo.toml`: manifest (crate name `context-distill-lib`; depends on
  `substrate-kernel` for SHA-256 and `moot-product-identity` only for
  `ReferenceExpansionLimits::from_settings`)
- `tests/main.rs`: the unit test program (the files directly in `tests/`)
- `tests/validation/main.rs`: whole-bed conformance and the trailer-search time bounds
  (validation group, `GROUP=validation`; `test = false` in `Cargo.toml`)

Naming follows port conventions: Swift uses camelCase, Rust uses snake_case.
The semantic contract (SPEC §§ 4–7) is identical in both ports; places where
the code does not yet meet it are listed in § 17.

## § 2: Entry point

### `ContextDistiller`

The primary entry point. Takes a `DistillationInput` and a
`ContextDistillConverter`, returns a `DistilledRepresentation`.

**Swift:**

```swift
public struct ContextDistiller: Sendable {
    public init(referenceExpansionLimits: ReferenceExpansionLimits)
    public func distill(
        _ input: DistillationInput,
        converter: ContextDistillConverter,
        boundedSelection: Bool = false
    ) -> DistilledRepresentation
}
```

The initializer takes the limits that every complete-form dispatch passes to
`CompleteContentReducer` (§ 13). There is no default; the caller always supplies them.

`boundedSelection: true` enables recall's structural admission gate. After
atomization, more than 1,500 atoms returns the complete source as the core,
recording `compression_skipped: true`, `unsafe_to_distill: true`,
`atom_count`, `atom_limit: 1500`, `unsupported_shapes: ["atom-budget"]`,
and `mode: "resource-budget"`. There is no byte-size or work cutoff and no
chunking. At or below 1,500 atoms, selection is unchanged. Offline callers
leave this false and retain the frozen recipe.

**Rust:**

```rust
pub struct ContextDistiller { /* holds the ReferenceExpansionLimits */ }

impl ContextDistiller {
    /// Takes the limits every complete-form dispatch passes to the complete reducer.
    /// No `Default` implementation exists; the caller always supplies them.
    pub fn new(limits: ReferenceExpansionLimits) -> Self;
    pub fn distill(
        &self,
        input: &DistillationInput,
        converter: ContextDistillConverter,
    ) -> DistilledRepresentation;
    /// `bounded: true` is the twin of Swift `boundedSelection: true`.
    pub fn distill_with_selection_budget(
        &self,
        input: &DistillationInput,
        converter: ContextDistillConverter,
        bounded: bool,
    ) -> DistilledRepresentation;
}
```

## § 3: Input type

### `DistillationInput`

**Swift:**

```swift
public struct DistillationInput: Sendable, Equatable {
    /// The raw source content to distill.
    public var original: String
    /// Structured enrichment data. May be empty.
    public var enrichmentTrailer: String
    public init(original: String, enrichmentTrailer: String = "")
}
```

**Rust:**

```rust
pub struct DistillationInput {
    /// The raw source content to distill.
    pub original: String,
    /// Structured enrichment data. May be empty.
    pub enrichment_trailer: String,
}
impl DistillationInput {
    pub fn new(original: impl Into<String>, enrichment_trailer: impl Into<String>) -> Self;
}
```

## § 4: Converter identity

### `ContextDistillConverter`

Identifies which converter ruleset produced an output row. Every output
row carries a `converterID` derived from this enum.

**Swift:**

```swift
public enum ContextDistillConverter: String, Sendable, Equatable, CaseIterable {
    case completeFormV6
    case intentSpanV23Attributed

    /// Complete: `"complete-form@complete-form-visible-v6"`.
    /// v23.2: `"intent-span-v23-attributed@intent-span-v23.2-attributed-prose"`.
    public var id: String { get }
    /// `"distill-plus-v1"`
    public var converterVersion: String { get }
    /// Complete: `"complete-form-visible-v6"`.
    /// v23.2: `"intent-span-v23.2-attributed-prose"`.
    /// Not yet in the Swift code: known gap G-2 (§ 17).
    public var rulesetVersion: String { get }
    /// `1`
    public var schemaVersion: Int { get }
}
```

Both ports expose the ruleset version on the converter as well as on
`DistilledRepresentation`. Swift does not yet have the converter accessor
(known gap G-2, § 17).

Both entry points require an explicit converter argument. Product hydration selects
`completeFormV6` / `CompleteFormV6`. The retained attributed variant's behavior
and recipe identities are defined in SPEC § 5.2.

**Rust:**

```rust
pub enum ContextDistillConverter {
    CompleteFormV6,
    /// v23.2 attributed peer-dialogue converter.
    /// Wire ID: `"intent-span-v23-attributed@intent-span-v23.2-attributed-prose"`.
    IntentSpanV23Attributed,
}
impl ContextDistillConverter {
    /// Wire ID for the converter.
    /// Complete: `"complete-form@complete-form-visible-v6"`.
    /// v23.2: `"intent-span-v23-attributed@intent-span-v23.2-attributed-prose"`.
    pub fn id(&self) -> &'static str;
    /// `"distill-plus-v1"` for all variants.
    pub fn converter_version(&self) -> &'static str;
    /// Complete: `"complete-form-visible-v6"`.
    /// v23.2: `"intent-span-v23.2-attributed-prose"`.
    pub fn ruleset_version(&self) -> &'static str;
    /// `1` for all variants.
    pub fn schema_version(&self) -> u32;
}
```

## § 5: Output type

### `DistilledRepresentation`

**Swift:** `@unchecked Sendable, Equatable` (uses `[String: Any]` for
heterogeneous dicts; Equatable implemented by field-by-field comparison).

```swift
public struct DistilledRepresentation: @unchecked Sendable, Equatable {
    public let schemaVersion: Int
    public let converterVersion: String
    public let rulesetVersion: String
    public let converterID: String
    public let sourceSHA256: String
    public let shape: [String: Any]
    public let spanOffsetUnit: String         // always "unicode-code-point"
    public let spanUTF8OffsetUnit: String     // always "byte"
    public let selectedSourceSpans: [[String: Any]]
    public let compactCore: String
    public let appliedEnrichmentTrailer: String
    public let aiText: String
    public let miningBody: String
    public let metrics: [String: Any]
    public let selectionDetails: [String: Any]

    /// Serializes to a JSON-compatible dict (Foundation types only).
    public func asDict() -> [String: Any]
}

/// Encodable conformance. `CodingKeys` is public and maps each field to the
/// oracle JSONL snake_case key (`schema_version`, `converter_version`,
/// `ruleset_version`, `converter_id`, `source_sha256`, `shape`,
/// `span_offset_unit`, `span_utf8_offset_unit`, `selected_source_spans`,
/// `compact_core`, `applied_enrichment_trailer`, `ai_text`, `mining_body`,
/// `metrics`, `selection_details`).
extension DistilledRepresentation: Encodable {
    public enum CodingKeys: String, CodingKey { /* cases as listed above */ }
}
```

**Rust:** uses `serde_json::Value` for heterogeneous dicts; derives
`Serialize` / `Deserialize`.

```rust
pub struct DistilledRepresentation {
    pub schema_version: u32,
    pub converter_version: String,
    pub ruleset_version: String,
    pub converter_id: String,
    pub source_sha256: String,
    pub shape: Value,
    pub span_offset_unit: String,         // always "unicode-code-point"
    pub span_utf8_offset_unit: String,    // always "byte"
    pub selected_source_spans: Value,
    pub compact_core: String,
    pub applied_enrichment_trailer: String,
    pub ai_text: String,
    pub mining_body: String,
    pub metrics: Value,
    pub selection_details: Value,
}
```

## § 6: Shape classification

### `ShapeDecision`

Output of the record-shape classifier. Mirrors the dict returned by
the Python `record_shape_classifier.classify()`.

**Swift:**

```swift
public struct ShapeDecision: Sendable, Equatable {
    public let primary: String
    public let labels: [String]
    public let scores: [String: Int]
    public let features: [String: Int]
    public let confidenceMargin: Int
    public func has(_ label: String) -> Bool
    public func asDict() -> [String: Any]
    public func canonicalJSON() throws -> String
}
```

**Rust:**

```rust
pub struct ShapeDecision {
    pub primary: String,
    pub labels: Vec<String>,
    pub scores: HashMap<String, i32>,
    pub features: HashMap<String, i64>,
    pub confidence_margin: i32,
}
```

### `ContextShape` namespace (Swift) / free functions (Rust)

```swift
// Swift
public enum ContextShape {
    public static func classify(_ content: String) -> ShapeDecision
    public static func nuextractMethodOrder(_ decision: ShapeDecision) -> [String]
    public static func qwen3MethodOrder(_ decision: ShapeDecision) -> [String]
}
```

```rust
// Rust — src/shape/
pub fn classify_record(content: &str) -> ShapeDecision;
pub fn nuextract_method_order(decision: &ShapeDecision) -> Vec<&'static str>;
pub fn qwen3_method_order(decision: &ShapeDecision) -> Vec<&'static str>;
```

## § 7: Intent atom layer

### `IntentAtom`

**Swift:**

```swift
public struct IntentAtom: Sendable, Equatable {
    public let atomID: Int
    public let start: Int        // code-point offset in source
    public let end: Int          // code-point offset in source
    public let text: String
    public let kind: String
    public let speaker: String?
    public let dependencies: [Int]
    public let hardRequired: Bool
}
```

**Rust:**

```rust
pub struct IntentAtom {
    pub atom_id: usize,
    pub start: usize,      // code-point (char) offset in source
    pub end: usize,        // code-point (char) offset in source
    pub text: String,
    pub kind: String,
    pub speaker: Option<String>,
    pub dependencies: Vec<usize>,
    pub hard_required: bool,
}
```

### `SpeakerTurn`

**Swift:**

```swift
public struct SpeakerTurn: Sendable, Equatable {
    public let start: Int         // code-point offset
    public let end: Int
    public let firstLineEnd: Int
    public let bodyStart: Int
    public let speaker: String
}
```

**Rust:**

```rust
pub struct SpeakerTurn {
    pub start: usize,
    pub end: usize,
    pub first_line_end: usize,
    pub body_start: usize,
    pub speaker: String,
}
```

### `IntentAtomsResult`

**Swift:** `@unchecked Sendable`

```swift
public struct IntentAtomsResult: @unchecked Sendable {
    public let atoms: [IntentAtom]
    public let hardIDs: Set<Int>
    public let coverageIDs: Set<Int>
    public let unsupported: [String]
    public let mode: String
    public let modeExtras: [String: Any]
}
```

**Rust:**

```rust
pub struct IntentAtomsResult {
    pub atoms: Vec<IntentAtom>,
    pub hard: HashSet<usize>,
    pub coverage: HashSet<usize>,
    pub unsupported: Vec<String>,
    pub mode: String,
    /// Mode-specific metadata spread into `selection_details`.
    pub mode_details: Map<String, Value>,
}
```

### Atom-layer functions

**Swift:**

```swift
public func speakerTurns(_ scalars: [Unicode.Scalar]) -> [SpeakerTurn]
public func speakerTurns(_ source: String) -> [SpeakerTurn]           // convenience
public func structuredAtoms(_ scalars: [Unicode.Scalar], start: Int = 0,
                            stop: Int? = nil) -> ([IntentAtom], [String])
public func structuredAtoms(_ source: String) -> ([IntentAtom], [String])  // convenience
public func intentAtoms(_ scalars: [Unicode.Scalar],
                        peerDialogue: Bool = false) -> IntentAtomsResult
public func intentAtoms(_ source: String) -> IntentAtomsResult        // convenience
public func reindexAtoms(_ atoms: [IntentAtom], offset: Int = 0,
                         dependencyMap: [Int: [Int]] = [:],
                         hardIDs: Set<Int> = []) -> [IntentAtom]
public func normalizedTerms(_ text: String) -> [String]
```

**Rust (src/atoms/):**

```rust
pub fn speaker_turns(source_chars: &[char]) -> Vec<SpeakerTurn>;
pub fn physical_lines(source_chars: &[char], start: usize, stop: usize)
    -> Vec<(usize, usize, String)>;
pub fn known_speaker(line: &str) -> Option<(String, usize)>;
pub fn heading_level(line: &str) -> Option<usize>;
pub fn is_list_line(line: &str) -> bool;
pub fn indent_width(line: &str) -> usize;
pub fn sentence_spans(paragraph: &str, base: usize) -> Vec<(usize, usize, String)>;
pub fn pipe_spans(text: &str, start_cp: usize) -> Vec<(usize, usize, String)>;
pub fn structured_atoms(source_chars: &[char], start: usize, stop: usize)
    -> (Vec<IntentAtom>, Vec<String>);
pub fn reindex_atoms(atoms: &[IntentAtom], offset: usize,
    dependency_map: Option<&HashMap<usize, Vec<usize>>>,
    hard_ids: Option<&HashSet<usize>>) -> Vec<IntentAtom>;
pub fn dependency_closure(atom_by_id: &HashMap<usize, &IntentAtom>,
    initial: HashSet<usize>) -> HashSet<usize>;
pub fn intent_atoms(source: &str) -> IntentAtomsResult;
pub fn intent_atoms_with_peer_dialogue(source: &str, peer_dialogue: bool)
    -> IntentAtomsResult;
// append_exact_atom(): the atom-construction helper shared by the builders.
```

The Rust atom-builder helpers above (`physical_lines` to `pipe_spans`) are
public in Rust only; Swift has them as internal functions (known gap G-9, § 17).

**Rust (src/terms/):** `normalized_terms(&str) -> Vec<String>`,
`query_terms(&str) -> HashSet<String>`, `is_stopword`, `is_scoring_stopword`,
`is_query_stopword`, and the `SCORING_STOPWORDS` table.

## § 8: Selection layer

### `IntentSpanResult`

**Swift:** `@unchecked Sendable`

```swift
public struct IntentSpanResult: @unchecked Sendable {
    public let core: String
    public let selectedSpans: [[String: Any]]
    public let selectionDetails: [String: Any]
    public let projectedTrailer: String
}
```

**Rust:**

```rust
pub struct IntentSpanResult {
    pub compact_core: String,
    pub selected_source_spans: Vec<Value>,
    pub selection_details: Map<String, Value>,
}
```

Swift `intentSpan` takes the trailer text and returns the projected trailer;
Rust takes the applied trailer byte count and returns none (known gap G-12,
§ 17).

### Span record

Both ports render one span record per selected atom with the keys `atom_id`,
`start`, `end`, `kind`, `speaker`, `dependencies` and `hard_required`. Rust
types it as `SpanInfo`; Swift carries it as a `[String: Any]` dictionary with
the same keys.

```rust
pub struct SpanInfo {
    pub atom_id: usize,
    pub start: usize,
    pub end: usize,
    pub kind: String,
    pub speaker: Option<String>,
    pub dependencies: Vec<usize>,
    pub hard_required: bool,
}
```

### Selection functions

**Swift:**

```swift
public func intentSpan(
    _ source: String,
    trailer: String,
    peerDialogue: Bool = false,
    bounded: Bool = false
) -> IntentSpanResult
public func dependencyClosure(
    atomByID: [Int: IntentAtom],
    initial: Set<Int>
) -> Set<Int>
public func selectionBytes(
    scalars: [Unicode.Scalar],
    atoms: [IntentAtom],
    selected: Set<Int>
) -> Int
public func renderExact(
    scalars: [Unicode.Scalar],
    atoms: [IntentAtom],
    selected: Set<Int>,
    hardIDs: Set<Int> = []
) -> (String, [[String: Any]])
public func portableSpanOffsets(
    scalars: [Unicode.Scalar],
    spans: [[String: Any]]
) -> [[String: Any]]
public func sourceOccurrences(
    scalars: [Unicode.Scalar],
    value: String
) -> [(start: Int, end: Int)]
public func sentenceInitial(scalars: [Unicode.Scalar], start: Int) -> Bool
public func projectIntentTrailer(
    scalars: [Unicode.Scalar],
    trailer: String
) -> (projected: String, projection: [String: Any])
```

**Rust (src/selection/):**

```rust
pub fn intent_span_selection(source: &str, applied_trailer_bytes: usize) -> IntentSpanResult;
pub fn intent_span_selection_with_peer_dialogue(source: &str,
    applied_trailer_bytes: usize, peer_dialogue: bool) -> IntentSpanResult;
/// `bounded: true` applies the 1,500-atom admission gate (SPEC I-6).
pub fn intent_span_selection_with_budget(source: &str,
    applied_trailer_bytes: usize, peer_dialogue: bool, bounded: bool)
    -> IntentSpanResult;
pub fn sentence_initial(source_chars: &[char], start: usize) -> bool;
pub fn selection_bytes(source_chars: &[char], atoms: &[IntentAtom], selected: &HashSet<usize>) -> usize;
pub fn overlap_permille(left: &HashSet<String>, right: &HashSet<String>) -> i64;
pub fn render_exact(source_chars: &[char], atoms: &[IntentAtom],
    selected: &HashSet<usize>, hard: &HashSet<usize>) -> (String, Vec<SpanInfo>);
pub fn portable_span_offsets(source_chars: &[char], spans: &[SpanInfo]) -> Vec<Value>;
```

**Rust (src/distiller/):**

```rust
pub fn project_intent_trailer(source_chars: &[char], trailer: &str)
    -> (String, Map<String, Value>);
pub fn render_peer_attributed_prose(text: &str) -> String;
```

## § 9: Scanner layer

### `MatchResult` (Swift) / `ScannerMatch` (Rust)

**Swift:**

```swift
public struct MatchResult: Sendable, Equatable {
    public let start: Int      // code-point start offset
    public let end: Int        // code-point end offset (exclusive)
    public let groups: [String?]
    public init(start: Int, end: Int, groups: [String?])
}
```

**Rust:**

```rust
pub struct ScannerMatch {
    pub start_cp: usize,   // code-point start offset
    pub end_cp: usize,     // code-point end offset (exclusive)
    pub groups: Vec<Option<String>>,   // groups[0] is the full match
}
```

The group index convention differs: Swift `groups` holds the capturing groups
only, Rust `groups[0]` is the full match (known gap G-10). See § 17.

### Scanner dispatch

**Swift:** `public func finditer(pattern name: String, in scalars: [Unicode.Scalar]) -> [MatchResult]`

**Rust:** `pub fn scan_by_name(name: &str, text: &str) -> Option<Vec<ScannerMatch>>` (`None` for an unknown name)

An unknown name is reported to the caller, not fatal. Swift currently traps on
an unknown name (known gap G-7, § 17).

### Scanner functions (both ports)

Each function mirrors a named Python `re` pattern. Swift names are camelCase
with `REFinditer`/`RESearch` suffix and take `[Unicode.Scalar]`; Rust names are
`scan_<name>_re` and take `&str`. In both ports the trailer search form returns
the first match of the iteration form; Rust exposes only the iteration form. The
first match is the leftmost start the oracle takes, and Rust's `scan_trailer_re` takes
the same leftmost start.

| Purpose | Swift name | Rust name |
|---|---|---|
| Trailer presence | `trailerRESearch` | `scan_trailer_re` (first match) |
| Trailer iteration | `trailerREFinditer` | `scan_trailer_re` |
| Pipe-split items | `pipeSplitREFinditer` | `scan_pipe_split_re` |
| Inline numbered lists | `inlineNumberedREFinditer` | `scan_inline_numbered_re` |
| List markers | `listMarkerREFinditer` | `scan_list_marker_re` |
| Word tokens | `wordREFinditer` | `scan_word_re` |
| Number tokens | `numberREFinditer` | `scan_number_re` |
| Date patterns | `dateREFinditer` | `scan_date_re` |
| Capitalized words | `capitalizedREFinditer` | `scan_capitalized_re` |
| Greeting prefixes | `greetingPrefixREFinditer` | `scan_greeting_prefix_re` |
| Greeting-only lines | `greetingOnlyREFinditer` | `scan_greeting_only_re` |
| Dialogue fillers | `dialogueFillerOnlyREFinditer` | `scan_dialogue_filler_only_re` |
| Revision markers | `revisionMarkerREFinditer` | `scan_revision_marker_re` |
| Initial-draft markers | `initialDraftMarkerREFinditer` | `scan_initial_draft_marker_re` |
| Operative verbs | `operativeREFinditer` | `scan_operative_re` |
| Turn fillers | `turnFillerREFinditer` | `scan_turn_filler_re` |
| Assistant boilerplate | `assistantBoilerplateREFinditer` | `scan_assistant_boilerplate_re` |
| Embedded user facts | `embeddedUserFactREFinditer` | `scan_embedded_user_fact_re` |
| Fence opens | `fenceOpenREFinditer` | `scan_fence_open_re` |
| Markdown headings | `markdownHeadingREFinditer` | `scan_markdown_heading_re` |
| Bold headings | `boldHeadingREFinditer` | `scan_bold_heading_re` |
| Field lines | `fieldLineREFinditer` | `scan_field_line_re` |
| Table separators | `tableSeparatorREFinditer` | `scan_table_separator_re` |
| Diagrams | `diagramREFinditer` | `scan_diagram_re` |
| Polarity-only | `polarityOnlyREFinditer` | `scan_polarity_only_re` |
| Transform followup | `transformFollowupREFinditer` | `scan_transform_followup_re` |
| Quantity values | `quantityValueREFinditer` | `scan_quantity_value_re` |

## § 10: Text utilities (PythonText)

Functions that mirror Python `str` and Unicode behavior. Both ports must give
the same Python semantics. The two sets below are not yet counterparts: the
character classes differ (known gap G-8) and the helper sets differ (known gap
G-9); see § 17.

**Swift:**

```swift
public func isPythonWhitespace(_ s: Unicode.Scalar) -> Bool
public func isPythonWordChar(_ s: Unicode.Scalar) -> Bool
public func pyWordBoundary(at index: Int, in scalars: [Unicode.Scalar]) -> Bool
public func pyIsAlnum(_ s: Unicode.Scalar) -> Bool
public func pyIsAlpha(_ s: Unicode.Scalar) -> Bool
public func pyIsDigit(_ s: Unicode.Scalar) -> Bool
public func pyIsUpper(_ s: Unicode.Scalar) -> Bool
public func pyLower(_ scalars: [Unicode.Scalar]) -> [Unicode.Scalar]
public func pySplit(_ scalars: [Unicode.Scalar]) -> [[Unicode.Scalar]]
public func pyStrip(_ scalars: [Unicode.Scalar]) -> [Unicode.Scalar]
public func pyLstrip(_ scalars: [Unicode.Scalar]) -> [Unicode.Scalar]
public func pyRstrip(_ scalars: [Unicode.Scalar]) -> [Unicode.Scalar]
public func utf8ByteOffset(forCodePoint cpIndex: Int, in scalars: [Unicode.Scalar]) -> Int
```

**Rust (src/python_text/):**

```rust
pub fn is_python_whitespace(c: char) -> bool;
pub fn py_lstrip(chars: &[char]) -> &[char];
pub fn py_rstrip(chars: &[char]) -> &[char];
pub fn py_strip(chars: &[char]) -> &[char];
pub fn py_split(chars: &[char]) -> Vec<&[char]>;
pub fn py_lower_char(c: char) -> Vec<char>;
pub fn py_lower(chars: &[char]) -> Vec<char>;
pub fn py_word_char(c: char) -> bool;
pub fn py_digit(c: char) -> bool;
pub fn py_ascii_alnum(c: char) -> bool;
pub fn py_ascii_alpha(c: char) -> bool;
pub fn py_ascii_upper(c: char) -> bool;
pub fn word_boundary_at(chars: &[char], pos: usize) -> bool;
pub fn word_start_boundary(chars: &[char], pos: usize) -> bool;
pub fn word_end_boundary(chars: &[char], end: usize) -> bool;
pub fn cp_to_utf8_offset(chars: &[char], cp_idx: usize) -> usize;
```

**Frozen character classes.** `isPythonWordChar` / `py_word_char` is Python regex `\w` (L\*, Nd, Nl, No, underscore) and `pyIsDigit` / `py_digit` is Python regex `\d` (Nd only, not `str.isdigit()`). Both sets are frozen at Unicode 17.0 from the oracle and do not depend on the toolchain's Unicode data. They apply to all callers. Swift: the ranges are in `Sources/ContextDistillLib/PythonRegexClasses.swift` (`pythonRegexWordRanges`, `pythonRegexDigitRanges`), reached through `isPythonWordChar` (`isPythonWordChar.swift`) and `pyIsDigit` (`pyIsDigit.swift`). Rust: the word table is `PYTHON_WORD_RANGES` in `rust/src/python_regex_classes.rs`, included by `python_text/py_word_char.rs`; the Nd ranges are inlined in `py_digit` in `rust/src/python_text/py_digit.rs`. Explicit `[0-9]` classes stay ASCII.

## § 11: Digest utilities

**Swift:**

```swift
/// SHA-256 (lowercase hex) of `content` encoded as UTF-8.
/// Mirrors `hashlib.sha256(content.encode()).hexdigest()`.
public func sourceDigest(_ content: String) -> String

/// Advisory token estimate: 0 when the text has no whitespace-separated
/// words, else (3 * UTF-8 bytes + 16 * words + 12) / 24 (floor).
/// Mirrors Python `estimate_tokens()`.
public func estimateTokens(_ text: String) -> Int

/// Splits a combined string into (body, trailer) at the enrichment boundary.
/// Mirrors Python `split_enrichment()`.
public func splitEnrichment(_ text: String) -> (body: String, trailer: String)
```

**Rust (src/digest/):**

```rust
pub fn source_digest(content: &str) -> String;
pub fn estimate_tokens(text: &str) -> u64;
// Trailer candidate: the leftmost valid `(*[` start, as in the oracle and Swift; see § 9.
pub fn split_enrichment(distilled: &str) -> (String, String);
pub fn find_trailer_pub(text: &str) -> Option<(usize, String)>;
```

## § 12: Combination utility

**Swift:**

```swift
/// Combines `core` and `trailer` into a single AI-readable string.
/// When `trailer` is empty, returns `core` unchanged.
public func combine(_ core: String, trailer: String) -> String
```

**Rust (src/distiller/):**

```rust
pub fn combine(core: &str, trailer: &str) -> String;
```


## § 13: Complete-content API

See SPEC §§ 5.1–5.2 and § 6. Module: `complete_content` in Rust.
This is the pure counter-injection seam, distinct from standard envelope dispatch.

```swift
public struct CompleteContentResult: Sendable {
    public let version: String
    public let text: String
    public let sourceSHA256: String
    public let representationSHA256: String
    public let visibleRefs: Bool
    public let originalTokens: Int
    public let outputTokens: Int
    public let referenceExpansionError: ReferenceExpansionError?
    public let qualityQualified = false
    public let modelAssistance = false
}
public struct ReferenceExpansionError: Codable, Equatable, Sendable {
    public let code: String
    public let message: String
    public let attemptedBytes: Int
    public let maxBytes: Int
    public let maxRatio: Int
}
/// Caller-supplied limits on repeated-text expansion, in UTF-8 bytes.
public struct ReferenceExpansionLimits: Sendable, Equatable {
    public let maxBytes: Int
    public let maxRatio: Int
    public init(maxBytes: Int, maxRatio: Int)
    /// Copies `contextDistillReferenceExpansionMaxBytes` and
    /// `contextDistillReferenceExpansionMaxRatio`. Reads no disk.
    public init(settings: MootProductIdentity.Settings)
}
public enum CompleteContentError: Error {
    case invalidRepresentation(String)
}
public enum CompleteContentReducer {
    public static let version = "complete-form-visible-v6"
    public static func distill(
        _ source: String,
        limits: ReferenceExpansionLimits,
        count: (String) -> Int = estimateTokens
    ) throws -> CompleteContentResult
}
```

`CompleteContentReducer.distill` never reads the product settings. The caller
supplies `limits`, built either from values or from a `MootProductIdentity.Settings`
value the caller has already loaded.

```rust
pub struct CompleteContentResult {
    pub version: String,
    pub text: String,
    pub source_sha256: String,
    pub representation_sha256: String,
    pub visible_refs: bool,
    pub original_tokens: u64,
    pub output_tokens: u64,
    pub quality_qualified: bool,
    pub model_assistance: bool,
    pub reference_expansion_error: Option<ReferenceExpansionError>,
}
pub struct ReferenceExpansionError {
    pub code: String,
    pub message: String,
    pub attempted_bytes: usize,
    pub max_bytes: usize,
    pub max_ratio: usize,
}
/// Caller-supplied limits on repeated-text expansion, in UTF-8 bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReferenceExpansionLimits { pub max_bytes: usize, pub max_ratio: usize }
impl ReferenceExpansionLimits {
    pub fn new(max_bytes: usize, max_ratio: usize) -> Self;
    /// Copies the product settings `contextDistillReferenceExpansionMaxBytes` and
    /// `contextDistillReferenceExpansionMaxRatio`. Reads no disk.
    pub fn from_settings(settings: &moot_product_identity::settings::ProductSettings) -> Self;
}
pub struct CompleteContentReducer;
impl CompleteContentReducer {
    pub fn distill(source: &str, limits: ReferenceExpansionLimits,
                   count: impl Fn(&str) -> u64)
        -> Result<CompleteContentResult, String>;
}
```

Rust result and reference-expansion error derive Debug, Clone, PartialEq, Eq,
Serialize and Deserialize. The optional error is omitted during serialization
when no limit fired and defaults to `None` when decoding older vectors.
Rust errors are strings, not a typed error enum. Pass
`context_distill_lib::digest::estimate_tokens` for the advisory default equivalent.
`CompleteContentReducer::distill` never reads the product settings; the caller
supplies `limits`.

Rust also publishes the grammar constants in `complete_content`:

```rust
pub const VERSION: &str = "complete-form-visible-v6";
pub const REPEAT_LEGEND: &str = "Repeated-text notation: [[TSREF:n DEFINE]] introduces one exact line; [[TSREF:n REPEAT]] repeats that complete line at its current position.\n";
pub const VISIBLE_NOTICE: &str = "Linked repeats show their original numeric link prefix before the reference; the reference still denotes the whole original entry.\n";
```

## § 14: Prototype orderReducer and Skim

See SPEC §§ 5.3–5.4 and § 6. Rust module: `passage_views`.

```swift
public struct PassageViewResult: Codable, Equatable, Sendable {
    public let version: String
    public let text: String
    public let continuation: String
    public let fullText: String
    public let complete: Bool
    public let budgetHonored: Bool
    public let budget: Int
    public let returnedBytes: Int
    public let spans: [[Int]]
    public let groupOrder: [Int]
}
public struct PassageViewPair: Codable, Equatable, Sendable {
    public let plain: PassageViewResult
    public let ordered: PassageViewResult
}
public enum PassageViewError: Error, Equatable { case invalidBudget }
public enum PassageViews {
    public static let version = "dependency-groups-utf8-v1"
    public static func build(body: String, query: String, budget: Int)
        throws -> PassageViewPair
    public static func orderReducer(body: String, query: String = "") -> String
    public static func skim(body: String, query: String = "", budget: Int,
                            ordered: Bool = true) throws -> PassageViewResult
}
```

```rust
pub struct PassageViewResult {
    pub version: String,
    pub text: String,
    pub continuation: String,
    pub full_text: String,
    pub complete: bool,
    pub budget_honored: bool,
    pub budget: usize,
    pub returned_bytes: usize,
    pub spans: Vec<[usize; 2]>,
    pub group_order: Vec<usize>,
}
pub struct PassageViewPair {
    pub plain: PassageViewResult,
    pub ordered: PassageViewResult,
}
pub fn build_views(body: &str, query: &str, budget: usize)
    -> Result<PassageViewPair, &'static str>;
pub fn order_reducer(body: &str, query: &str) -> String;
pub fn skim(body: &str, query: &str, budget: usize, ordered: bool)
    -> Result<PassageViewResult, &'static str>;
```

Rust view structs derive Debug, Clone, PartialEq, Eq, Serialize and Deserialize.
The module exports `pub const VERSION: &str = "dependency-groups-utf8-v1";`.
Swift Codable keys match Rust snake_case keys, including `full_text`,
`budget_honored`, `returned_bytes` and `group_order`.
Rust invalid-budget error: `budget must be a positive integer UTF-8 byte count`.

## § 15: Invocation and conformance entry points

ARIA exposes source-order Skim through `moot_memory_get(depth: "skim")`, with a
fixed 512 UTF-8 byte target. Only preview text, completeness/budget flags, and
savings leave that boundary; `continuation` and `fullText` remain internal.

Normal distillation (Skim and ordering are explicit optional calls):

```swift
let limits = ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64)
let result = ContextDistiller(referenceExpansionLimits: limits).distill(
    DistillationInput(original: body), converter: .completeFormV6)
let distilled = result.aiText
let ordered = PassageViews.orderReducer(body: distilled, query: question)
let preview = try PassageViews.skim(
    body: distilled, query: question, budget: 512)
```

```rust
use context_distill_lib::{complete_content::ReferenceExpansionLimits,
    converter::ContextDistillConverter, distiller::ContextDistiller,
    input::DistillationInput, passage_views::{order_reducer, skim}};
let limits = ReferenceExpansionLimits::new(8_388_608, 64);
let result = ContextDistiller::new(limits).distill(
    &DistillationInput::new(body, ""), ContextDistillConverter::CompleteFormV6);
let ordered = order_reducer(&result.ai_text, question);
let preview = skim(&result.ai_text, question, 512, true)?;
```

Run the native tests through the repository Makefile, from the repository root:

```sh
make test-one DIR=packages/libs/ContextDistillLib        # Swift
make test-one DIR=packages/libs/ContextDistillLib/rust   # Rust
```

CompleteContentReducer/CompleteDispatch/PassageViews tests (Swift) and
complete_content_conformance/complete_dispatch/passage_views tests (Rust)
exercise SPEC § 7. Existing v23.2 golden tests remain.
The benchmark-only TokenSaver lab supplies semantic evaluation machinery;
it is not a runtime dependency.

## § 16 — Optional learned evidence compression

Swift module `ContextDistillLib` declares these types in
`LearnedEvidenceCompressor.swift` and its sibling files. Rust exposes module
`learned_evidence_compression`; Rust fields use snake_case.

| Value | Fields / semantics |
|---|---|
| EvidenceSpan | startScalar, endScalar, startUTF8Byte, endUTF8Byte; half-open source offsets |
| AttributedEvidenceBlock | sourceID, sourceRevision, text, originalSpans, attribution, protectedSpans |
| CompressionRequest | blocks, strategy, targetTokens, tokenizerBudgetID, workLimit, preservationPolicy, optional retentionRate, optional query (recall query, SPEC optional compression; Swift: known gap G-3) |
| CompressionStrategy | deterministic, learnedPreferred / `learned_preferred`, learnedRequired / `learned_required` |
| PreservationPolicy | bounded, completeSourceOnFailure |
| TokenScoreRequest | blockID, text, protectedSpans; Swift Date deadline / Rust deadline_millis |
| TokenKeepScore | tokenIndex, span (EvidenceSpan), keepScore |
| TokenScoreResult | packageID, tokenizerID, recipeID, coveredSpans, scores, truncated |
| LLMLinguaWordScore | span, text, keepScore, chunkIndex, budgetTokenCount (exact cl100k count) |
| LLMLinguaScoreResult | packageID, tokenizerID, family (wordPiece/sentencePiece), words |
| CompressionResult | blocks, retainedOriginalSpans, requestedTokens, actualTokens, tokenizerBudgetID, strategyApplied, providerIdentity, status, reason |
| CompressionStatus | compressed, unchanged, compression_skipped, budget_unmet, unavailable |

Swift: `TokenScorer.score(_:) async throws -> TokenScoreResult` and
`LearnedEvidenceCompressor.compress(_:scorer:now:deterministic:) async -> CompressionResult`.
The fallback is `@Sendable (AttributedEvidenceBlock) -> AttributedEvidenceBlock`.
`LearnedEvidenceCompressor.scorerDeadlineAllowance: TimeInterval = 30`. Every
`TokenScoreRequest.deadline` is `now + scorerDeadlineAllowance`; `now` is the caller's `Date`.
Rust: `TokenScorer::score(&TokenScoreRequest) -> Result<TokenScoreResult, String>`
and `compress(&CompressionRequest, Option<&dyn TokenScorer>, now_millis: i64, F) -> CompressionResult`,
where `F: Fn(&AttributedEvidenceBlock) -> AttributedEvidenceBlock`. `now_millis` is the
same instant as Swift `now`, as Unix epoch milliseconds. Every `deadline_millis` is
`now_millis.saturating_add(SCORER_DEADLINE_ALLOWANCE_MILLIS)` with
`learned_evidence_compression::SCORER_DEADLINE_ALLOWANCE_MILLIS: i64 = 30_000`.
Neither port reads the wall clock inside `compress`.

Generic-scorer output joins kept words the same way in both ports: adjacent kept
words keep the source text between them; non-adjacent kept words are separated by
`" … "`, or by `"\n…\n"` when the source gap between them contains a newline (U+000A);
the text before the first and after the last kept word is dropped. Native LLMLingua
output is not joined by this rule.

On the generic-scorer path, speaker labels stay with their turn: a word inside a
speaker turn carries that turn's label words, the words before the turn body on its
opening line, from `speakerTurns` (Swift) and `atoms::speaker_turns` (Rust). Seeding
is unbudgeted: every word that protection keeps also keeps its turn's label words, so
protected words and their labels can leave `budget_unmet` (Swift `budgetUnmet`). Each
budget candidate is admitted together with its turn's label words; if the total cost
then exceeds `targetTokens`, the candidate and its label words are rolled back
together. Candidates rank by keep score, highest first; `-0.0` equals `0.0`, and equal
scores rank by block index, then word index (source order). Non-finite scores never
reach ranking (coverage validation rejects them). When the scorer's `score` call, the
native LLMLingua `score_llmlingua` call or the native LLMLingua projection fails, the
`reason` is the fixed prefix `learned provider failed: ` followed by a detail; the
detail is the platform's error text and is not contractual.

Native LLMLingua providers additionally implement
`scoreLLMLingua(_:) async throws -> LLMLinguaScoreResult?` and
`countBudgetTokens(_:) async throws -> Int?`; Rust exposes `score_llmlingua`
and `count_budget_tokens`. Default nil implementations retain legacy scorer
compatibility. Wrappers must forward both methods. The native path uses exact
cl100k budgets, word-mean scores, chunk-local weighted percentiles and fast
model-tokenizer rendering. `LLMLinguaProtection.forceTokens` supplies the tested
protected surface forms; `LLMLinguaSelection` owns decoding and projection.
When exact counting is unavailable, fallback receipts say `whitespace-estimate`.

Rust builds requests with `CompressionRequest::new(blocks, strategy, target_tokens,
tokenizer_budget_id, work_limit)` and the `with_retention_rate`, `with_policy` and
`with_query` builders. Swift `CompressionRequest` carries the same optional
query; it is not yet in the Swift code (known gap G-3, § 17). With a query
set, the generic-scorer path adds `recall_protection_spans(text, query)` to
each block's protected spans and does not apply the default word-retention
heuristic; the native LLMLingua request carries only the block's explicit
protected spans (known gap G-14, SPEC § 10). Rust exposes the LLMLingua helpers as free functions:
`llmlingua_force_tokens(&str) -> Result<Vec<String>, String>`,
`llmlingua_decode_tokens(&[String], LLMLinguaTokenizerFamily) -> String` and
`llmlingua_project(&LLMLinguaScoreResult, &str, f64) -> Result<(String, Vec<EvidenceSpan>), String>`;
Swift has `LLMLinguaProtection.forceTokens(_:) throws`,
`LLMLinguaSelection.decode(tokens:family:)` and
`LLMLinguaSelection.project(_:source:rate:) throws -> Projection`.

`sourceProtectionSpans(_:)` / `source_protection_spans(&str)` derive conservative
source protection. The consumer may supply stronger explicit protection spans.
A scorer cannot write estate state through this contract. Its adapter owns
model tokenization and exact source alignment; this Lib reconstructs whole
retained words. Existing deterministic APIs remain unchanged. Status and fallback
semantics are specified in the optional compression section of the companion spec.

## § 17: Known gaps

The interface above is the contract for both ports. These rows are places where
the code does not yet provide it; IDs match SPEC § 10, which also lists the
behavioural gaps G-1, G-4, G-13 and G-14 and states each row in full.

| Gap | Section | Where |
|---|---|---|
| G-2: Swift `ContextDistillConverter` has no `rulesetVersion`. | § 4 | Swift `ContextDistillConverter` |
| G-3: Swift `CompressionRequest` has no `query`, and Swift has no recall-protection function. | § 16 | Swift `LearnedEvidenceCompressor.swift` |
| G-7: Swift `finditer(pattern:in:)` traps on an unknown name; Rust `scan_by_name` returns `None`. | § 9 | Swift `finditer.swift` |
| G-8: Rust `py_ascii_alnum`, `py_ascii_alpha` and `py_ascii_upper` are ASCII-only; Swift `pyIsAlnum`, `pyIsAlpha` and `pyIsUpper` are Unicode. Neither port has the other's class. The regex classes are shared and frozen at Unicode 17.0 in both ports: Rust `py_word_char` and Swift `isPythonWordChar` use the Python word class (L*, Nd, Nl, No, `_`); Rust `py_digit` and Swift `pyIsDigit` use Nd. | § 10 | text utilities, both ports |
| G-9: Public in Rust only: atom-builder helpers, `overlap_permille`, `render_peer_attributed_prose` (internal in Swift), `terms` helpers other than `normalized_terms`, `find_trailer_pub`, `word_start_boundary`, `word_end_boundary`, `py_lower_char`. Public in Swift only: `sourceOccurrences`, `String` convenience overloads, `ShapeDecision.has`/`asDict`/`canonicalJSON`. Which set is the contract is unruled. | § 6, § 7, § 8, § 10, § 11 | both ports |
| G-10: Swift `MatchResult.groups` holds captures only; Rust `ScannerMatch.groups[0]` is the full match. Convention unruled. | § 9 | scanner match records |
| G-12: Swift `intentSpan` takes the trailer text and returns `projectedTrailer`; Rust `intent_span_selection*` takes the applied trailer byte count and returns none. Division unruled. | § 8 | selection layer, both ports |
| G-15: Rust returns string errors where Swift throws `CompleteContentError`, `PassageViewError` and `LLMLinguaSelection.Error`; the contract is the typed error. Scorer errors are untyped in both ports (ruling pending). | § 13, § 14, § 16 | Rust error returns |
