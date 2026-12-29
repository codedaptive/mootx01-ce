---
title: EideticLib Specification
version: 2.0.2
status: active
date: 2026-12-28
description: "Behavioral specification for EideticLib: invariants, conformance requirements, and the contract it guarantees."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/EIDETICLIB_INTERFACE.md
  - docs/reference/FDC_ENCODER_CANONICAL.md
  - docs/reference/GENIUSLOCUS_ARCHITECTURE_SPEC.md
  - docs/reference/COGNITIONKIT_SPEC.md
---

# EideticLib Specification

## Scored-anchor projection

`EideticLib.scoredAnchor(anchor:suggestion:)` and Rust
`eidetic_lib::scored_anchor::scored_anchor` are pure views over a supplied
`Anchor` and optional `LatticeScoreResult`. They preserve the original anchor
and suggestion. Only a suggestion with disposition scored supplies its first
score's code as `suggestedCode`; `agreement` then compares that code with the
unchanged anchor code. With no usable code, agreement is nil/None, never false
as a substitute for unscored. The result's optional disposition preserves the
supplied score disposition.

EideticLib performs no source/profile currency check, checkpoint read, model
call or write in this projection. A caller obtains an accepted current filing
suggestion from GLK before constructing the view; a stale result must be withheld
by that caller. There is no separate stale disposition in `ScoredAnchor`.
Displaying disagreement does not change the stored FDC classification; explicit
application and audit remain GLK responsibilities. Missing suggestions leave
deterministic lookup unchanged.

This is projection and consumer evidence, not a classifier-quality assessment.


## § 1: What this package is

EideticLib is the deterministic text-to-anchor utility at the base of the
reasoning layer. A caller hands it a term (a word, a phrase) and it
returns an `Anchor`: an FDC classification code, the resolved concept
bag's dominant CC0 Wikidata Q-ID, a confidence value, and the FDC
signatures version that produced the answer. NeuronKit is the primary
consumer (Swift `NeuronKit.swift`; Rust `LatticeAnchorInference` in
`lattice_anchor.rs`); it calls `EideticLib.lookup` to ground content before the reasoning layer records
the resulting anchor code rung (architecture spec § I-4, the
model-provenance invariant: though EideticLib's own resolution is
deterministic, not model-generated, and records the FDC signatures
version rather than a model id).

The grounding path is fixed and offline. `lookup` delegates to
LatticeLib's FDC encoder (`FDC.encodeAnchor`): the term is canonicalized
to a concept bag and matched against the pinned FDC signatures, producing
an FDC code; the bag's dominant CC0 Wikidata Q-ID is carried as the anchor
concept. No step consults a network. Determinism is guaranteed against
LatticeLib's pinned FDC artifacts (lexicon, frame, signatures), which are
parsed once per process and cached.

This package is a **Lib**: pure resolution functions over LatticeLib's
build-time-constant FDC reference data, with no managed estate or
lifecycle. It holds no classification data of its own: the FDC lexicon,
frame, and signatures are owned and cached by LatticeLib's FDC runtime.

## § 2: Scope

This specification defines:

- The `Anchor` (Eidetic) result and the meaning of each field, including
  the empty-anchor (unresolved) result and the crash-loud posture on a
  failed FDC-artifact load.
- The deterministic `lookup` path: delegate to LatticeLib's FDC encoder
  (concept-bag canonicalization → FDC code) and carry the bag's dominant
  CC0 Wikidata Q-ID.
- The confidence mapping for a resolved code.
- The FDC code-state classification (`malformed` / `known` / `pending`)
  and the round-trip guarantee for pending codes.
- Sentence segmentation: the deterministic delimiter reference and the
  optional Apple acceleration path.

This specification does NOT define:

- API signatures: those live in `EIDETICLIB_INTERFACE.md`.
- The FDC encoder internals, the FDC signatures, the frame, or the
  signatures-versioning scheme: those are LatticeLib's
  (`FDC_ENCODER_CANONICAL.md`). EideticLib resolves through the FDC
  encoder; it does not own it.
- The anchor code rung's place in the memory ladder or the provenance
  fields it feeds: see `GENIUSLOCUS_ARCHITECTURE_SPEC.md`.
- How an estate stores or indexes anchors: see `LOCUSKIT_SPEC.md`
  and `SYNAPSEKIT_SPEC.md`.

## § 3: Position in the kit family

```
LatticeLib            (FDC encoder + signatures + Code grammar)
   ▲
EideticLib            ← depends on LatticeLib
   ▲
NeuronKit             (LatticeAnchorInference calls EideticLib.lookup)
   ▲
GeniusLocusKit / CognitionKit  (reasoning + behaviour recipes)
```

**Depends on:** LatticeLib (the FDC encoder `FDC.encodeAnchor`, the pinned
FDC artifacts, the signatures version). Foundation. No other Swift
package; the Rust version depends only on `serde`, `serde_json`, and the
`lattice-lib` crate.

**Consumed by:** NeuronKit (via `EideticLib.lookup` returning `Anchor`);
CorpusKit (via `EideticLib.sentences` in Swift and
`eidetic_lib::segmenter::sentences` in Rust, called by `CorpusKit.Chunker`);
GeniusLocusKit (the capture seam and enrichment stage call the `lookup`
and content-kind forms, none of which records (I-10); the
consolidation cycle and fingerprint lane call `sentences`); and AriaMcpKit
(the tool dispatch and data-mobility paths call the same non-recording
`lookup` forms).

## § 4: Invariants

**I-1 (offline lookup):** `EideticLib.lookup` never performs network I/O.
Every byte it reads is from LatticeLib's build-time-bundled FDC artifacts
(lexicon, frame, signatures). There is no network-touching surface in the
package.

**I-2 (determinism):** for a fixed bundled FDC signatures version and a
fixed input term, `lookup` returns a byte-identical `Anchor` on every call
and across both ports for artifact-resident inputs. No clock and no
randomness enters the lookup path.

**I-3 (unresolved-input behavior: two distinct paths):** the FDC encoder
uses hierarchy-first resolution and can return either `nil` or a code, so
`lookup` has two distinct non-error result paths:

- **Encoder returns `nil` (truly empty concept bag):** when the input is
  the empty string, or when tokenisation strips all tokens leaving an empty
  concept bag, `FDC.encodeAnchor` returns `nil`. `lookup` maps that to an
  **empty anchor**: `code == ""`, `wikidataQID == nil`, `confidence == 0`,
  plus the live FDC signatures version. The encoder trims the input first,
  so whitespace-only input takes this path. Punctuation-only input does not:
  it yields `"000"` (next bullet). The empty anchor is a legitimate
  "unresolvable input" result and is pinned by the cross-port conformance
  gate (the `empty_input` vector).
- **Encoder returns `"000"` (hierarchy-first unclassified sentinel):** when
  a non-empty concept bag forms but has no specific class-signature overlap,
  the FDC encoder's hierarchy-first resolver returns the root Generalities
  code `"000"` rather than `nil`. `lookup` carries that as a resolved
  anchor: `code == "000"`, `wikidataQID == nil`, `confidence == 32`
  (medium). This is a shipped, pinned, user-observable behavior verified by
  the cross-port conformance gate vectors `nonsense_token` and
  `punctuation_only_unclassified`.

Neither path is an error. A failed FDC-artifact load is a
build/configuration error, not a runtime condition, so `lookup` terminates
the process with `fatalError` (Swift) / `panic!` (Rust) rather than
returning any sentinel anchor. A persisted sentinel identity is a
fabricated identity; the only failure surface is crash-loud.

**I-4 (Anchor shape parity):** `Anchor` is pure data with a byte-identical
shape across the Swift and Rust ports, `code: String`,
`wikidataQID: String?`, `confidence: UInt8`, `dataVersion: String`. Its
JSON encoding is camelCase in both ports.

**I-5 (confidence value set):** `Anchor.confidence` only ever holds a value
from the substrate provenance confidence value set, `0` (null), `16`
(low), `32` (medium), `48` (high), `56` (verified). The FDC encoder
carries no calibrated confidence score, so EideticLib reports a resolved
code at `32` (medium) and a miss at `0`; it never emits an arbitrary
integer.

**I-6 (no hidden state):** EideticLib holds no mutable state on the lookup
path. The FDC reference data is owned and cached by LatticeLib's FDC
runtime; EideticLib reads through `FDC.encodeAnchor` and adds no cache of
its own.

**I-7 (pending-code round-trip):** a well-formed FDC code absent from the
caller's bound known-code set classifies as `.pending` and round-trips
intact through `Codable` storage. A pending code is queryable as pending
until a caller learns it as known; it is never silently dropped or
rewritten.

**I-8 (grammar parity):** `LatticeCodeGrammar.isWellFormed` is a
dependency-free reimplementation of LatticeLib's `Code.isWellFormed` and
agrees with it on every vector in `Tests/SharedVectors/grammar_vectors.json`,
in both ports: each port runs every vector through `LatticeCodeGrammar` and
through LatticeLib's `Code` check (Rust `is_well_formed`) and requires both to
equal the vector's `well_formed`. The `maxExtensionDigits` constant (8) is
locked across both implementations and both ports.

**I-11 (LatticeCodeState wire form):** `LatticeCodeState` has one JSON form in
both ports: `{"state":"<malformed|known|pending>","code":"<raw>"}`, with the
tag in lowercase and `code` the raw input string. Swift encodes and decodes
this form explicitly; Rust produces it with
`#[serde(tag = "state", content = "code", rename_all = "camelCase")]`. A code
stored by one port is readable by the other. An unknown `state` tag is a
decoding error. `Tests/SharedVectors/code_state_vectors.json` pins the form in
both ports.

**I-10 (nothing records unless asked by name):** the one EideticLib lookup
that records is the form whose name says so: Swift `lookupRecordingNovel(_:)`,
Rust `lookup_recording_novel` (B-6). The base `lookup(_:)` and the content-kind
lookup (Swift `lookup(_:contentKind:)`, Rust `lookup_with_kind`) never record;
no lookup takes a recording flag, and no Rust name carries `_no_record`. For the
same term and artifact bundle, the recording form, the base lookup and the
content-kind lookup with `.text` content return byte-identical `Anchor`s.
Recording controls a side effect only (novel-token pool accumulation in
LatticeLib's `sharedNovelCache`, LATTICELIB_SPEC I-5); it has no influence on
the resolved code, Q-ID, confidence, or data version. Status: not built. Today
the base `lookup` records, the Rust content-kind lookup is named
`lookup_no_record_with_kind`, and the recording form does not exist (ADR 0263).

**I-9 (sentence segmentation parity):** `EideticLib.sentencesByDelimiter`
(Swift) and `eidetic_lib::segmenter::sentences` (Rust) implement the same
delimiter-based algorithm and produce byte-identical segmentation for
every shared input. Both split on Unicode scalars, so `"\r\n"` splits after
the `\n` and a delimiter followed by a combining mark still splits after the
delimiter; `Tests/SharedVectors/segmenter_vectors.json` pins this. The Apple-platform `EideticLib.sentences` is a platform-
routed entry that may invoke `NLTokenizer(unit: .sentence)` on Apple
when available; on Apple it MAY diverge from the canonical reference for
language-specific edge cases (abbreviations, quotation handling), and
that divergence is federation-safe because downstream consumers (e.g.
`CorpusKit.Chunker`) content-address by `(sourceID, startOffset, text)`
under an append-only conflict policy: divergent segmentation yields a
superset of independently-addressed chunks across devices, never a
conflicting write.

## § 5: Behavioral contracts

**B-1 (lookup delegation):** `lookup(term)` delegates to
`FDC.encodeAnchor(term)`, which canonicalizes the term to a concept bag
and matches it against the pinned FDC signatures, returning an FDC code
(or none) and the bag's dominant CC0 Wikidata Q-ID (or none).

**B-2 (resolved result):** when the FDC encoder returns a code, `lookup`
builds an `Anchor` carrying that code, the dominant concept Q-ID, the
medium confidence (B-3), and the live FDC signatures version.

**B-3 (confidence mapping):** a resolved FDC code (including the `"000"`
hierarchy-first sentinel) → `32` (medium); encoder returns `nil` (empty
concept bag) → empty anchor at `0` (I-3). The FDC encoder does not produce
a calibrated per-result confidence, so all resolved codes (including
`"000"`) are reported uniformly at medium.

**B-4 (Q-ID carry):** the concept bag's dominant Wikidata Q-ID is carried
as `Anchor.wikidataQID`. When the encoder surfaces no dominant Q-ID, the
field is `nil`.

**B-5 (code-state classification):** `classifyLatticeCode(code,
knownCodes:)` returns `.malformed` if the grammar rejects the code,
`.known` if it is well-formed and in `knownCodes`, else `.pending`. The
grammar is three ASCII digits, optionally a dot and 1…8 ASCII digits.

**B-6 (recording lookup):** `lookupRecordingNovel(term)` /
`lookup_recording_novel(term)` is the only lookup that records. It calls
LatticeLib's explicit recording form (Swift `FDC.encodeAnchor(_:recordNovel: true)`,
Rust `Fdc::encode_anchor_recording_novel`), returns the same `Anchor` as
`lookup(term)`, and accumulates the term's novel tokens in LatticeLib's shared
novel cache, the input of LatticeLib's opt-in novel-token pool
(`LATTICE_POOL_DIR`). No caller passes user-supplied memory content to it:
capture, enrichment, query anchoring, maintenance, tool dispatch and data
mobility use the base or content-kind lookup, so plaintext from an estate never
reaches the pool submitter pipeline, even when `LATTICE_POOL_DIR` is configured
(I-10, ADR 0263).

**B-7 (content-kind lookup):** `lookup(term, contentKind: .code)` /
`lookup_with_kind(term, FdcContentKind::Code)` routes through the
FDC content-kind encoder. For `contentKind == .code` (Rust: `FdcContentKind::Code`),
any non-empty term is anchored at FDC code `005` (Computer science / programming:
the general class for code artifacts), with a language Q-ID when language
detection is decisive. For `contentKind == .text` / `FdcContentKind::Text`, the
path is identical to the base `lookup`. The content-kind lookup never records
novel tokens in either port.

**B-8 (warm-up):** `warm()` (Swift `EideticLib.warm()`, Rust
`eidetic_lib::warm()`) forces LatticeLib's one-time FDC artifact load (the
lexicon, frame, signatures and, in Swift, the semantic ranker) and the
word-class table, in both ports, so the first `lookup` in a process does not
pay for either. In Rust, building the FDC bundle seeds the word-class table
(and the novel-token cache). In Swift the table is a separate lazy static, so
`warm()` also runs one non-recording encode of a fixed word that is in the
table's noun list: the tagger reads the table, answers from it, and never
reaches the novel-token path or the novel-token cache. It blocks the calling
thread for the duration of the load and is idempotent: each load runs once
per process. It reads no caller term, records no novel tokens, does not
change the word-class table version, and has no effect on estate data or on
any later `lookup` result (I-2). When the artifacts are missing it crashes loud with the same
message as `lookup` (I-3, § 6). Callers run it off the Swift cooperative
pool, or on a blocking-capable thread in Rust.

**B-10 (sentence segmentation: reference and routed entry):**
`sentencesByDelimiter(text)` splits on `.`, `!`, `?`, and newline,
preserving the terminator at the end of each segment; empty input
yields an empty result; non-empty input yields at least one substring
covering the entire input. `sentences(text)` returns
`sentencesByDelimiter(text)` on non-Apple platforms; on Apple
platforms it invokes `NLTokenizer(unit: .sentence)` and may yield a
different segmentation for language-specific edge cases. Both
functions are pure and total over their inputs.

## § 6: Error model (conceptual)

The deterministic `lookup` path is non-failable on valid input: there are
no thrown errors. Absence of a match is data, not an error (the empty
anchor, I-3). The one fatal condition is a failed FDC-artifact load (a
build/configuration error) which crashes loud (`fatalError` / `panic!`)
rather than returning a sentinel anchor; `warm()` crashes the same way
(B-8). The code-state and segmentation
surfaces are non-failable. The package has no error enum and does not use
the `MOOTx01Error` umbrella.

## § 7: Conformance requirements

**C-1 (lookup determinism):** `lookup(term)` returns the same `Anchor` for
the same term and bundled FDC signatures version on repeated calls (I-2).
Verified by Swift `lookupIsDeterministic` in `EideticLibTests` and Rust
`lookup_is_deterministic` in `tests/lookup_contract_test.rs`.

**C-2 (unresolved-input conformance):** the two distinct paths from I-3
are both pinned by the cross-port conformance gate (`lookup_vectors.json`):
the empty string yields the empty anchor (`code == ""`, `confidence == 0`);
a non-empty term with no specific signature overlap yields the
hierarchy-first sentinel (`code == "000"`, `confidence == 32`,
`wikidataQID == nil`). Neither result is a guessed or fabricated code:
`"000"` is the FDC encoder's hierarchy root, not a default invented by
EideticLib (I-3).

**C-4 (grammar parity):** `LatticeCodeGrammar.isWellFormed` agrees with
LatticeLib's `Code.isWellFormed` on every vector in `grammar_vectors.json`, and
`maxExtensionDigits == 8` in both (I-8). Verified in both ports by the
`grammar_vectors_match_lattice_code_grammar_and_lattice_lib_code` and
`max_extension_digits_agree_with_lattice_lib` tests (Swift
`SharedVectorTests`, Rust `tests/shared_vectors_test.rs`).

**C-5 (pending round-trip):** a well-formed unknown code classifies as
`.pending` and survives a `Codable` encode/decode round-trip unchanged
(I-7). The encoded form is the I-11 wire form, checked in both ports by the
`code_state_vectors_pin_the_wire_form` test.

**C-10 (Anchor shape parity):** the Swift `Anchor` and Rust `Anchor`
encode to identical camelCase JSON for the same field values (I-4).
Partially checked by Swift `anchorJsonKeyMatchesSwiftCodable` and Rust
`anchor_json_key_matches_swift_codable`, which check that an Anchor with a non-nil
`wikidataQID` encodes exactly the keys `code`, `wikidataQID`, `confidence`, and
`dataVersion` in each port. The round-trip tests (Rust `anchor_round_trips_through_json`,
Swift `anchorRoundTripsThroughJSON`) check that each port decodes its own encoding.
No test compares the two ports' bytes, and a nil `wikidataQID` is not covered.

**C-11 (sentence segmentation parity):** for every input in
`Tests/SharedVectors/segmenter_vectors.json`, Swift `EideticLib.sentencesByDelimiter` and Rust
`eidetic_lib::segmenter::sentences` produce identical segment counts and
identical segment contents (B-10, I-9). The Swift routed entry
`EideticLib.sentences` round-trips back to the original input on inputs
that don't exercise language-specific edge cases. Verified in both ports by
the `segmenter_vectors_match_delimiter_segmentation` test (Swift
`SharedVectorTests`, Rust `tests/shared_vectors_test.rs`), alongside Swift
`SegmenterTests` and the Rust in-crate tests in `src/segmenter.rs`.

**C-12 (warm-up):** after `warm()` returns, the FDC engine reports itself
available; repeated calls leave it available on the same data version; and
`lookup` returns the same `Anchor` for a term before and after `warm()`
(B-8); and the word-class table version is the same before and after
`warm()`. Verified in both ports by `warmMakesFdcAvailable` /
`warm_makes_fdc_available`, `warmIsIdempotent` / `warm_is_idempotent`,
`lookupAfterWarmMatchesLookupWithoutWarm` /
`lookup_after_warm_matches_lookup_without_warm` and
`warmLeavesWordClassTableVersionUnchanged` /
`warm_leaves_word_class_table_version_unchanged` (Swift `WarmTests`, Rust
`tests/warm_test.rs`). No test asserts timing: the bundle and the table are
process-wide, so a test cannot tell whether `warm()` or an earlier lookup did
the load.
