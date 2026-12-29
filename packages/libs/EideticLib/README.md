# EideticLib

A deterministic text-to-anchor utility: pass a term, get back an `Anchor` carrying an FDC code, the dominant concept's Wikidata Q-ID, a confidence value and the FDC data version that produced the answer. Pure Swift and pure Rust, conformance-gated against shared test vectors.

EideticLib holds no classification data. Every lookup goes to LatticeLib's FDC encoder (`FDC.encodeAnchor` in Swift, `Fdc::encode_anchor` in Rust), which owns the pinned lexicon, frame and signatures. EideticLib is the thin, stable surface in front of it, plus three small neighbours: the FDC code grammar, a deterministic sentence splitter and a scored-anchor view.

## What it does

```swift
import EideticLib

let anchor = EideticLib.lookup("organic chemistry")
// anchor.code         the FDC code ("" when the input is empty)
// anchor.wikidataQID  the dominant concept's Q-ID, or nil
// anchor.confidence   0 for empty input, 32 for any classified input
// anchor.dataVersion  the FDC data version that produced the answer
```

```rust
use eidetic_lib::lookup;

let anchor = lookup("organic chemistry");
// anchor.code, anchor.wikidata_qid, anchor.confidence, anchor.data_version
```

The lookup runs offline. The same term and the same FDC data version give the same `Anchor` in both ports. Empty and whitespace-only input give `code == ""` at confidence 0; any other input gives a code, and input with no specific match gives the root code `"000"` at confidence 32.

## Why it exists

Several systems need an inexpensive, offline, deterministic way to map terms to a controlled classification. The usual options trade off badly: pay an LLM API for every lookup, ship a neural inference runtime, or roll your own table. EideticLib is a single function call over a pinned classifier, with the same answer on every machine.

## Installation

EideticLib is a package inside the MOOTx01 repository and is not published to `crates.io` or a Swift package registry. Depend on it by path; it needs LatticeLib beside it. See [INSTALL](../../../docs/guide/EIDETICLIB_INSTALL.md).

## API

The same shape in both languages.

**`lookup(term) -> Anchor`** classifies a term. It records novel tokens in LatticeLib's novel-token pool.

**`lookup(term, contentKind) -> Anchor`** (Swift `EideticLib.lookup(_:contentKind:)`, Rust `lookup_no_record_with_kind`) is the content-aware form. It never records. `.code` content anchors non-empty input at `005`; for `.text` it gives the same anchor as `lookup`. Use it for user content at capture time.

**`warm()`** pays LatticeLib's one-time FDC load (and, in Swift, the word-class table) before the first lookup. It blocks, is idempotent and records nothing. Call it off the main thread.

**`classifyLatticeCode(code, knownCodes) -> LatticeCodeState`** (Rust `classify`) checks a code against the FDC grammar (three digits, optionally `.` and 1 to 8 digits) and a known set: `.malformed`, `.known` or `.pending`. Pending codes round-trip unchanged.

**`sentences(text)`** splits text into sentences. On Apple platforms it uses `NLTokenizer`; `sentencesByDelimiter` (Rust `segmenter::sentences`) is the delimiter split that is identical in both ports.

**`scoredAnchor(anchor:suggestion:)`** sets a filing suggestion beside an anchor without altering the anchor.

The `Anchor` type is identical between languages under JSON serialization (`code`, `wikidataQID`, `confidence`, `dataVersion`), so anchors can be persisted and exchanged across the boundary.

A lookup traps (`fatalError` / `panic!`) when the FDC artifacts did not load. It never returns a placeholder anchor.

The full contract is in `docs/reference/EIDETICLIB_SPEC.md` and `docs/reference/EIDETICLIB_INTERFACE.md` at the repository root.

## Classification data

The data lives in LatticeLib, not here: EideticLib has no `Resources` data files. A change to the lexicon, signatures, tokenizer, stemmer or normalizer is a change to LatticeLib.

## Cross-language conformance

The Swift and Rust ports are gated against shared contract files in `Tests/SharedVectors/`: `lookup_vectors.json` (26 term-to-anchor vectors), `grammar_vectors.json`, `segmenter_vectors.json`, `code_state_vectors.json` and `word_class_vectors.json`. Both languages read them and must agree on every vector. Any divergence is a hard conformance failure.

## Performance

A lookup after the first is cheap. The first call in a process loads LatticeLib's FDC bundle (about 13 MB), which takes seconds, longer under load. Call `warm()` ahead of the first capture to move that cost to a time you choose.

## Licensing

Two licenses inside this repo, kept on separate files so the boundary is unambiguous.

The **code** is licensed under the `LICENSE` file at the repository root.

The **UDC reference data** at `Sources/EideticLib/Resources/UDCSchedule.json` is licensed under [CC-BY-SA 3.0](LICENSE-DATA). It is derived from the Universal Decimal Classification Summary published by the UDC Consortium under the same license.

The **Wikidata reference data** at `Sources/EideticLib/Resources/WikidataSubset.json` is licensed under [CC0 1.0 Universal](https://creativecommons.org/publicdomain/zero/1.0/), matching Wikidata's own dedication.

CC-BY-SA only affects the UDC data file. Code that depends on EideticLib through its public API and uses the lookup function's outputs is unaffected by share-alike: the outputs are fact data (UDC codes and Wikidata Q-IDs are facts), and the "mere aggregation" doctrine covers software linkage to a separately-licensed data file. See [LICENSE-DATA](LICENSE-DATA) for the full boundary explanation.

If you redistribute the data files, you must comply with their respective licenses. If you only consume the lookup outputs, no obligations propagate.

## Contributing

See [CONTRIBUTING](../../../docs/guide/EIDETICLIB_CONTRIBUTING.md). Changes to the lookup path or the shared vectors need a conformance check in both ports.

## Status

Version 0.1.0 (`EideticLib.version`, crate `eidetic-lib`).

## Background

EideticLib started as a substrate primitive for the MOOTx01 deep-memory project: a way to anchor stored content to a controlled classification without depending on neural inference at write time. The substrate consumes it as a small library; NeuronKit, GeniusLocusKit, CorpusKit and AriaMcpKit are its callers.
