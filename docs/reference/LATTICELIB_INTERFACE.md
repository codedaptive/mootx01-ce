---
title: LatticeLib Interface
version: 5.1.6
description: Public API surface for LatticeLib in both the Swift and Rust ports.
status: active
spec_type: lib
authors: MOOTx01 maintainers
date: 2026-12-29
package: LatticeLib
languages: [swift, rust]
relates_to:
  - docs/reference/FDC_ENCODER_CANONICAL.md
  - docs/engineering/FDC_ENCODER_COOKBOOK.md
purpose: |
  Public API surface of LatticeLib in the Swift and Rust ports. LatticeLib is
  the FDC (Frame-Directed Classification) encoder library: it turns a block
  of text into an FDC decimal code via a pure string/bag pipeline
  (normalize -> tokenize -> stem -> lexicon canonicalize -> concept bag ->
  signature match -> frame descent). Both ports carry the whole runtime
  surface: the encode path and semantic micro-ranker, the code grammar
  validator (Code/code module), code-language detection, the label catalog
  and scorer contract, the Q-ID closure and Q-ID facts, and the novel-token
  learning loop (pool cache, pool submitter, pool reducer, live table swap).
  The build-time editorial tooling (LexRank, CodeSignature, SignatureAssembler,
  SourceWeights, LexiconBuilder) is sanctioned-exempt from parity: the Rust
  server loads the bundled canon artifacts; it does not assemble them. The
  Apple NaturalLanguage novel-token fallback (`NLTagger`) has no Rust counterpart
  and is Apple-Swift-only by design (cookbook §2.2/§8). The cross-port novel-token
  contract is the integer-Viterbi HMM (`HMMTagger.tag` == `hmm_tag`), which Rust
  uses for all platforms. See the Concordance section.
---

> **Supersedes** the archived LatticeKit interface document, relocated +
> renamed LatticeKit -> LatticeLib. The MDCC canon/code-grammar machinery
> the archived doc described was removed in the MDCC->FDC migration; the
> shipped library is the FDC encoder. This document describes the current
> `packages/libs/LatticeLib` reality.

# LatticeLib Interface

## Label catalog and scorer surface

| Value | Implemented fields or cases |
|---|---|
| `LatticeLabel` | `code`, `labelID`, `descriptiveText`, `hierarchyPath` |
| `LatticeLabelCatalog` | `catalogID`, `latticeDigest`, `language`, `depth`, ordered `labels` |
| `LatticeScoreRequest` | `sourceRevision`, `text`, `currentCode`, `catalog`, `keep`, integer `workBudget` |
| `LatticeScoreKind` / `LatticeScore` | sigmoid or logit; `code`, `rawScore`, `scoreKind` |
| `LatticeScoreCoverage` | `requestedLabels`, `coveredLabelIDs`, `inputTruncated` |
| `LatticeScoreResult` | `sourceRevision`, `packageID`, `providerRecipeID`, `catalogID`, `policyProfileID`, `scores`, `coverage`, `disposition` |
| `LatticeScoreDisposition` | scored, abstained, partial, unsupported |

**Wire keys and number form (`fdc-score.v2`, 1.9.0 and 1.10.0).** The JSON keys of `LatticeScoreResult` and
its nested `LatticeScoreCoverage` and `LatticeScore` are the Swift property
names in both ports: `sourceRevision`, `packageID`, `providerRecipeID`,
`catalogID`, `policyProfileID`, `scores` (`code`, `rawScore`, `scoreKind`),
`coverage` (`requestedLabels`, `coveredLabelIDs`, `inputTruncated`) and
`disposition`. Swift has no `CodingKeys`; Rust keeps `rename_all = "camelCase"`
and renames the five id fields to the `...ID` / `...IDs` spelling, so each port
decodes the other's artifact (GeniusLocusKit shared fixture
`Tests/Fixtures/adr032033/P10-fdc-score-artifact.json`).

The artifact kind is `fdc-score.v2` (GeniusLocusKit `LatticeSuggestionAdapter.artifactKind` /
`ARTIFACT_KIND`; artifact id `fdc-score-v1`, reference `contractVersion` 1). Its bytes
are the canonical encoding (sorted keys, no whitespace) with every `rawScore` in Swift
`JSONEncoder`'s number form: `Double.description` without a trailing `.0` (shortest
round-trip digits; of two equally close, the even last digit), decimal
for zero and 1e-4 <= |x| <= 2^53 (`0`, `-0`, `1`, `0.0001`, `9007199254740992`),
otherwise exponential with a sign and at least two exponent digits (`9.99e-05`,
`1e-07`, `5e-324`, `9.007199254740994e+15`, `1e+16`). Swift's
`DerivationIdentity.canonicalData` writes it; Rust's
`DerivationIdentity::canonical_data_swift_numbers` writes it, where plain serde_json
would print `1.0`, `0.00001`, `1e-7`. Both receivers re-encode a received score in
this form and require the received bytes. The shared fixture
`Tests/Fixtures/adr032033/P10-fdc-score-numbers.json` pins 27 values in both ports,
four of them exact ties.
A result of kind `fdc-score.v1` is no longer accepted; its source is re-scored.
Bytes in the
earlier Rust spelling (`packageId`, `providerRecipeId`, `catalogId`,
`policyProfileId`, `coveredLabelIds`) do not decode in either port.

Swift `FDC.labelSet(depth: Int, language: String) -> LatticeLabelCatalog?`
corresponds to Rust
`lattice_lib::lattice_scoring::label_set(usize, &str) -> Option<LatticeLabelCatalog>`.
There is no new `Fdc::label_set` associated method. Both accept English (`en`)
and depths 1–3, return an ordered catalog over the same pinned FDC frame, and
return nil/None outside that supported set. IDs and the digest are deterministic.

Swift `LatticeScorer` is Sendable and exposes `packageID`, `providerRecipeID`,
`policyProfileID`, `supportedLanguages`, `labelLimit`, `inputLimit`, and
`score(request:) async throws -> LatticeScoreResult`. Rust's Send + Sync trait
exposes the corresponding snake_case methods and
`score(&LatticeScoreRequest) -> Result<LatticeScoreResult, String>`.
Neither protocol contains a Core AI/GLiClass handle or an estate reference.

`LatticeScoreResult.validate(request:packageID:providerRecipeID:policyProfileID:scores:coveredLabelIDs:inputTruncated:)`
and Rust `LatticeScoreResult::validate` perform the pure validation and ranking
step. `workBudget` bounds supplied score-row count; `keep` bounds returned rows.
Invalid rows produce abstention; full label coverage without truncation produces
scored output; valid incomplete coverage produces partial output. `unsupported`
is a declared provider disposition, not a value synthesized by this validator.
Nonfinite scores, unknown or duplicate codes and out-of-domain sigmoid values
cannot become a successful score. Equal scores are ordered by catalog label ID.
Coverage contains label IDs and a truncation flag, not source-span coordinates.

GLK's runtime adapter consumes this protocol, stores source/profile-bound
suggestions, and offers separate review and explicit apply operations. Existing
FDC encoding remains deterministic. Paired contract tests and the normal FDC
Runtime sharing is not an accuracy or calibration claim. Implementation:
Swift [LatticeScoring.swift](../../packages/libs/LatticeLib/Sources/LatticeLib/LatticeScoring.swift),
[LatticeLabel.swift](../../packages/libs/LatticeLib/Sources/LatticeLib/LatticeLabel.swift),
[LatticeLabelCatalog.swift](../../packages/libs/LatticeLib/Sources/LatticeLib/LatticeLabelCatalog.swift),
[LatticeScoreRequest.swift](../../packages/libs/LatticeLib/Sources/LatticeLib/LatticeScoreRequest.swift),
[LatticeScoreKind.swift](../../packages/libs/LatticeLib/Sources/LatticeLib/LatticeScoreKind.swift),
[LatticeScore.swift](../../packages/libs/LatticeLib/Sources/LatticeLib/LatticeScore.swift),
[LatticeScoreCoverage.swift](../../packages/libs/LatticeLib/Sources/LatticeLib/LatticeScoreCoverage.swift),
[LatticeScoreDisposition.swift](../../packages/libs/LatticeLib/Sources/LatticeLib/LatticeScoreDisposition.swift),
[LatticeScoreResult.swift](../../packages/libs/LatticeLib/Sources/LatticeLib/LatticeScoreResult.swift),
[FDC+LabelSet.swift](../../packages/libs/LatticeLib/Sources/LatticeLib/FDC+LabelSet.swift);
Rust [lattice_scoring.rs](../../packages/libs/LatticeLib/rust/src/lattice_scoring.rs),
[lattice_scoring/](../../packages/libs/LatticeLib/rust/src/lattice_scoring/).


## § 1: Package layout

**Swift:** `packages/libs/LatticeLib/` (Swift package `LatticeLib`,
`Package.swift`). `Sources/LatticeLib/` holds 68 `.swift` files and
`Resources/`:

- Module surface and word class: `LatticeLib.swift` (`LatticeLib`),
  `WordClass.swift`, `WordClassTagger.swift` (`LatticeLib.wordClass`),
  `LatticeLib+NovelTokenTagging.swift`, `LatticeLib+TaggerChoice.swift`,
  `HMMTagger.swift` (internal integer-Viterbi tagger),
  `HMMTagger+Observation.swift`, `NovelTokenTaggerChoice.swift`,
  `WordClassTable.swift` (`WordClassTable`), `WordClassTable+Loading.swift`,
  `WordClassTableCache.swift` (`WordClassTableCache`),
  `WordClassTableSnapshot.swift`.
- Text primitives: `Normalizer.swift`, `NFKCSubset.swift` (internal),
  `NFKCSubset+Fold.swift`, `Tokenizer.swift`, `Stemmer.swift`,
  `Stemmer+ReferenceCorpus.swift`.
- FDC runtime: `FDCRuntime.swift` (`FDC`), `FDC+Bundle.swift`,
  `FDC+SignaturesFile.swift`, `FDCContentKind.swift` (`FDCContentKind`),
  `FDCMatcher.swift` (`FDCMatcher`), `FDCMatcher+BuildPhases.swift`,
  `FDCMatcher+ScoreMode.swift`, `FDCMatcher+SourceTables.swift`,
  `FDCSignatureSources.swift` (`FDCSignatureSources`),
  `FDCSemanticRanker.swift`, `FDCSemanticRanker+Features.swift`,
  `FDCSemanticRanker+HierarchyDecision.swift`,
  `FDCSemanticRanker+Metadata.swift`, `FDCSemanticCandidate.swift`,
  `FDCSemanticDecision.swift`, `FDCFrame.swift` (`FDCFrame`),
  `FDCEntry.swift` (`FDCEntry`), `FDCCodeLanguage.swift`,
  `ConceptBag.swift` (`ConceptBag`, `BagBuilder`), `Lexicon.swift`
  (`CanonicalizationLexicon`), `LexiconKeyPolicy.swift` (internal),
  `Code.swift`.
- Label catalog and scorer contract: `LatticeScoring.swift` (`LatticeScorer`),
  `LatticeLabel.swift`, `LatticeLabelCatalog.swift`,
  `LatticeScoreRequest.swift`, `LatticeScoreKind.swift`, `LatticeScore.swift`,
  `LatticeScoreCoverage.swift`, `LatticeScoreDisposition.swift`,
  `LatticeScoreResult.swift`, `FDC+LabelSet.swift`.
- Q-ID surfaces: `QIDClosure.swift`, `QIDClosure+Ordering.swift`,
  `QIDFacts.swift`.
- Novel-token learning (runtime): `NovelTokenCache.swift` (`NovelTokenCache`,
  `Submitter`), `PoolEntry.swift`, `PoolSubmission.swift`,
  `WordClass+PoolTag.swift`, `LatticeLib+NovelCache.swift`,
  `NovelPoolSubmitter.swift`, `NovelPoolSubmitter+Make.swift`,
  `NovelPoolSubmitter+PoolDirectory.swift`, `PoolReducer.swift`,
  `PoolReduceResult.swift`, `PoolReducerError.swift`.
- Build-time/seed surface: `CodeSignature.swift` (`SourceWeights`,
  `CodeSignature`, `SignatureAssembler`), `LexRank.swift`,
  `LexiconBuilder.swift` (`LexiconBuilder`) and `LexiconBuilder+Inputs.swift`.

`Sources/LatticeLib/Resources/` holds the 11 bundled resources:
`FDCFrame.json`, `FDCSemanticRanker.bin`, `FDCSemanticRanker.json`,
`FDCSignatures.json`, `HMMTaggerModel.json` (with its attribution
`HMMTaggerModel.NOTICE.md`), `Lexicon.json`, `QIDClosureEdges.json`,
`QIDFacts.json`, `SnowballEnglish.json` (stemmer reference corpus) and
`WordClassTable.json`. Tests live in `Tests/LatticeLibTests/` (§ 5).

**Rust:** `packages/libs/LatticeLib/rust/` (crate `lattice-lib`,
lib `lattice_lib`). `src/lib.rs` declares 20 public modules: `normalizer`,
`stemmer`, `tokenizer`, `word_class`, `word_class_table`, `lexicon`,
`fdc_frame`, `fdc_signatures`, `fdc_semantic_ranker`, `concept_bag`,
`fdc_matcher`, `fdc_runtime`, `lattice_scoring`, `fdc_code_language`, `code`,
`novel_token_cache`, `novel_pool_submitter`, `pool_reducer`, `qid_closure`
and `qid_facts`. The crate embeds the same resources with `include_bytes!`
from the Swift `Resources/` folder. The build-time editorial surface is
deliberately absent (see § 7). The Apple NaturalLanguage novel-token tagger
(`NLTagger`) is Apple-Swift-only and opt-in; both ports use the
integer-Viterbi HMM (`HMMTagger.tag` / `hmm_tag`) for novel tokens by
default, and that is the cross-port contract.

**Providers:** the repo also ships the Swift package `swift/providers/`
(`packages/libs/LatticeLib/swift/providers/`, its own `Package.swift`, library product
`LatticeLibProviders`, sources under `swift/providers/Sources/LatticeLibProviders/`) and the
Rust crate `lattice-lib-providers`
(`packages/libs/LatticeLib/rust/providers/`). Neither is part of the `LatticeLib`
surface above; § 8 lists them.

## § 2, Public types (Tier 1, runtime contract)

#### `LatticeLib`

The module surface (version) plus the Step-1 word-class entry point
(`wordClass(_:)`, defined as an extension in `WordClassTagger.swift`).

```swift
public enum LatticeLib {
    public static let version: String                 // "1.0.0"
}
public extension LatticeLib {
    // Cross-platform default: always uses the deterministic HMM/Viterbi tagger
    // for novel tokens on ALL platforms (including Apple). NLTagger is opt-in
    // only via the `tagger: .nlTagger` overload.
    static func wordClass(_ token: String) -> WordClass

    // No-record variant: identical result to `wordClass(_:)` but novel-token
    // results are NOT accumulated into the pool cache. Use when classifying
    // user-memory content that must not leak plaintext tokens to the pool
    // pipeline (the FDC anchor-encode seam). Mirrors Rust `word_class_no_record`.
    static func wordClass(_ token: String, recordNovel: Bool) -> WordClass

    // Estate-choice overload (Layer-2a) — threads the tagger choice from
    // EstateConfiguration.novelTokenTagger (bridged to LatticeLib.NovelTokenTaggerChoice).
    // .hmm: always uses the deterministic HMM/Viterbi tagger (cross-platform).
    // .nlTagger: uses NLTagger on Apple; falls back to HMM on non-Apple builds.
    static func wordClass(_ token: String, tagger: NovelTokenTaggerChoice) -> WordClass

    // Estate-choice + no-record: combines tagger choice with pool suppression.
    // Used by the distillation extractor to classify private content without
    // leaking tokens to the pool pipeline.
    static func wordClass(_ token: String, tagger: NovelTokenTaggerChoice, recordNovel: Bool) -> WordClass

    // Whether the platform NLTagger may run, given the running OS and the
    // table's min_os_version.
    static func taggerEnabled(osVersion: OperatingSystemVersion, minOSVersion: String) -> Bool
}
```

**`NovelTokenTaggerChoice` (Layer-2a)**: LatticeLib-scoped enum; mirrors
`PersistenceKit.NovelTokenTaggerChoice` case-for-case. Defined independently
(topology: PersistenceKit is upstream of LatticeLib). Consumers bridge with a
trivial switch at the GLK/NeuronKit boundary.

```swift
public enum NovelTokenTaggerChoice: Sendable, Hashable {
    case hmm        // Deterministic HMM/Viterbi — default and cross-port baseline
    case nlTagger   // Apple NLTagger — Apple-only; not federatable with hmm estates
}
```

**Rust port** carries `WordClassTableCache::word_class(&str)` (table fast path
+ HMM fallback) and the new `WordClassTableCache::word_class_with_tagger(&str, NovelTokenTaggerChoice)`
overload. `NovelTokenTaggerChoice { Hmm, NlTagger }` exists in
`word_class/novel_token_tagger_choice.rs:21`; on Rust both variants dispatch to HMM (NaturalLanguage is absent).
The `hmm_tag_with_choice` free function is the novel-token-only dispatch primitive.

**The HMM novel-token tagger.** Swift keeps it internal; Rust exposes it from
the `word_class` module (not re-exported at the crate root):

```swift
enum HMMTagger {                                       // internal
    static func tag(_ lowered: String) -> WordClass    // integer Viterbi over HMMTaggerModel.json
}
```
```rust
pub fn hmm_tag(lowered: &str) -> WordClass;
pub fn hmm_tag_with_choice(lowered: &str, choice: NovelTokenTaggerChoice) -> WordClass;  // both variants -> hmm_tag
pub const HMM_VITERBI_VERSION: &str = "hmm-viterbi-3";  // novel_token_cache.rs; Swift currentTaggerVersion (internal)
```

#### `FDCContentKind` / `FdcContentKind`

Discriminates text-document input from source-code input. Passed to the
content-aware `encodeAnchor` overloads so the runtime can apply the FDC `005`
anchor rule (explicit code content always maps to `005`) before the general
bag/signature pipeline runs.

```swift
public enum FDCContentKind: Equatable, Sendable {
    case text   // ordinary text input — full pipeline
    case code   // source code — anchors at FDC 005, language Q-ID refinement
}
```
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FdcContentKind { Text, Code }
```

Both ports are used by the same content-aware encode seam:
`FDC.encodeAnchor(_:contentKind:recordNovel:)` (Swift) /
`Fdc::encode_anchor_for_content_no_record(_, content_kind)` (Rust). Confirmed
parity: identical two-case discriminant; idiomatic casing differs (Swift `.text`/`.code`,
Rust `::Text`/`::Code`).

#### `FDCCodeLanguage` / `FdcCodeLanguage` and `FDCCodeLanguageDetector` / `detect_code_language`

Deterministic programming-language identification for the FDC `005` code
refinement path. When `contentKind == .code` (or when the bag encoder produces
`005` from text), the detector checks for a fenced-code-block hint first (the
opening fence line `\`\`\`rust`, etc.) and then scores signal phrases. A
language is returned only when a single definition exceeds a score threshold of
`3` with no tie; ambiguous or unrecognized text returns `nil`/`None`. The
detector recognizes 13 languages: Objective-C, TypeScript, JavaScript, Swift,
Rust, Python, Kotlin, Go, Ruby, C#, C++, C, and Java. Detection is local and
rule-based: no network access; Q-IDs are pinned public Wikidata identifiers.

```swift
public struct FDCCodeLanguage: Equatable, Sendable {
    public let identifier: String    // e.g. "swift", "rust", "python"
    public let label: String         // human-readable, e.g. "Swift", "Rust"
    public let wikidataQID: String   // e.g. "Q17118377" (pinned Wikidata ID)
}
public enum FDCCodeLanguageDetector {
    public static func detect(in text: String) -> FDCCodeLanguage?
}
```
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FdcCodeLanguage {
    pub identifier: &'static str,
    pub label: &'static str,
    pub wikidata_qid: &'static str,
}
pub fn detect_code_language(text: &str) -> Option<FdcCodeLanguage>;
```

Both ports are confirmed parity: same 13 definitions, same fenced-hint
priority, same signal-phrase scoring and threshold, same tie-break rule. Swift
field `wikidataQID` / Rust field `wikidata_qid`: idiomatic casing only.

#### `FDC` / `Fdc`

The runtime entry point: load the pinned artifacts once and encode text.

```swift
public enum FDC {
    public static let stopThreshold: Int                      // 1
    public static let classifierVersion: String               // "4.2.0"
    // Standard encode — uses HMM for novel tokens, records to pool cache.
    public static func encode(_ text: String) -> String?
    // Explicit tagger overload — used by cross-runtime conformance tests and
    // estates that pin novel-token classification policy.
    public static func encode(_ text: String, taggerChoice: NovelTokenTaggerChoice) -> String?
    // Standard encodeAnchor — text input, records novel tokens.
    public static func encodeAnchor(_ text: String) -> (code: String?, conceptQID: String?)
    // Non-recording variant: identical result, novel tokens NOT accumulated in
    // the pool cache. Use for user-memory content (GLK capture seam).
    public static func encodeAnchor(_ text: String, recordNovel: Bool) -> (code: String?, conceptQID: String?)
    // Content-aware + non-recording: applies FDC 005 anchor rule for code content.
    public static func encodeAnchor(_ text: String, contentKind: FDCContentKind, recordNovel: Bool) -> (code: String?, conceptQID: String?)
    public static func ancestors(of code: String) -> [String]
    public static func label(for code: String) -> String?
    public static var isAvailable: Bool
    public static var dataVersion: String
    public static var recalculationVersion: String
    public static func semanticCandidates(_ text: String, limit: Int = 8) -> [FDCSemanticCandidate]
    public static func semanticDecision(_ text: String) -> FDCSemanticDecision?
    public static var semanticModelVersion: String
    public static var semanticModelSHA256: String
    // Defined in FDC+LabelSet.swift:12 (see "Label catalog and scorer surface").
    public static func labelSet(depth: Int, language: String) -> LatticeLabelCatalog?
}
```
```rust
pub struct Fdc;
impl Fdc {
    pub const CLASSIFIER_VERSION: &'static str;           // "4.2.0"
    pub fn encode(text: &str) -> Option<String>;
    pub fn encode_anchor(text: &str) -> (Option<String>, Option<String>);
    // Non-recording: identical result, novel tokens NOT accumulated.
    pub fn encode_anchor_no_record(text: &str) -> (Option<String>, Option<String>);
    // Content-aware non-recording: applies FDC 005 anchor rule for code input.
    pub fn encode_anchor_for_content_no_record(text: &str, content_kind: FdcContentKind) -> (Option<String>, Option<String>);
    pub fn ancestors(code: &str) -> Vec<String>;
    pub fn label(code: &str) -> Option<String>;
    pub fn is_available() -> bool;
    pub fn data_version() -> &'static str;
    pub fn recalculation_version() -> String;
    pub fn version() -> &'static str;
    pub fn semantic_candidates(text: &str, limit: usize) -> Vec<FdcSemanticCandidate>;
    pub fn semantic_decision(text: &str) -> Option<FdcSemanticDecision>;
    pub fn semantic_model_version() -> &'static str;
    pub fn semantic_model_sha256() -> &'static str;
}
```

`ancestors(of:)` / `ancestors()` returns the ancestor chain for an FDC code
(root first, excluding the code itself) by delegating to the bundled frame's
`FDCFrame.ancestors(of:)` / `FdcFrame::ancestors`. Returns `[]`/`vec![]` when
the artifacts are unavailable or the code is the root `"000"`. This is the
façade accessor that consumers (e.g. `CorpusKitProviders/FDCProvider`) use to
obtain the ancestor chain without reaching into `FDCFrame`/`FdcFrame` directly;
the decimal hierarchy math lives in LatticeLib only.

`label(for:)` / `label()` resolves a UDC/MDCC decimal code to its human-readable
frame label. Every code resolves to its OWN frame label (never an ancestor's)
so sibling codes listed together (651, 652, 657 …) stay distinguishable; the
frame ships a distinct label per code. Returns `nil`/`None` for unknown codes
or empty input.

#### `QIDClosure` / `qid_closure`

The pinned Q-ID taxonomic-closure surface: a process-global static lookup over
the bundled `QIDClosureEdges.json` direct-edge graph. Loads the edge graph once
per process (Swift `Bundle.module` resource; Rust `include_bytes!` at compile
time, mirroring the FDC runtime's artifact embedding) and exposes the
**transitive** P31/P279 (instance-of / subclass-of) ancestor closure of any
Wikidata Q-ID.

```swift
public enum QIDClosure {
    public static func ancestors(of qid: String) -> [String]
    // Direct parents plus direct children; the queried qid is never a member.
    public static func neighbors(of qid: String) -> Set<String>
    // Integer part of a Q-ID ("Q146" -> 146); 0 when there is none.
    public static func qidInt(_ qid: String) -> UInt64
    public static var isAvailable: Bool
    public static var dataVersion: String
}
```
```rust
pub mod qid_closure {
    pub fn ancestors(qid: &str) -> Vec<String>;
    pub fn neighbors(qid: &str) -> BTreeSet<String>;
    pub fn qid_int(qid: &str) -> u64;
    pub fn is_available() -> bool;
    pub fn data_version() -> &'static str;
}
// The crate root re-exports only ancestors, is_available and data_version, as
// qid_ancestors / qid_closure_is_available / qid_closure_data_version.
// neighbors and qid_int are reached through the module (qid_closure::neighbors).
```

`neighbors(of:)` / `neighbors` is undirected direct adjacency over the same
pinned edges (reverse index built once per process); Swift returns a `Set`,
Rust an ordered `BTreeSet`. Empty, unknown, or unavailable → empty set.

`ancestors(of:)` / `qid_closure::ancestors` returns the full transitive closure
(every ancestor reachable by a BFS walk over the pinned direct edges to the roots)
**excluding the queried qid itself**, sorted **numerically** by the integer
part of the Q-ID (`"Q146" < "Q1084" < "Q25265"`). An empty or unknown qid (or an
unavailable artifact) → `[]`/`vec![]`. Results are memoized per distinct qid for
the life of the process. The two ports are byte-identical: same edges, same BFS,
same numeric sort, same exclusion.

The bundled `QIDClosureEdges.json` is a **pinned Wikidata snapshot** of direct
P31/P279 edges, built offline by the Q-ID closure ETL (EE build tooling) and checked in
alongside the FDC artifacts. **The runtime never re-queries Wikidata**: the
transitive closure is computed locally in the loader. This keeps `ancestors`
pure, deterministic, and conformance-stable. Consumed by LocusKit's
`DrawerFingerprint` to fill the lattice-block `qidClosureHash` slot (the
`FNV.hash16` of the sorted, `"|"`-joined closure).

#### `QIDFacts` / `qid_facts`

A vendored Wikidata property subset (English labels and P17 country) for the
canon Q-ID universe, loaded once per process from the bundled `QIDFacts.json`.
The runtime never queries Wikidata.

```swift
public enum QIDFacts {
    public static func label(for qid: String) -> String?
    public static func countryQID(for qid: String) -> String?     // P17
    public static func countryLabel(for qid: String) -> String?
    // Multi-word English label -> Q-ID; a phrase without a space returns nil;
    // the numerically smallest Q-ID wins a lowercase-label collision.
    public static func qid(forPhrase phrase: String) -> String?
    public static var isAvailable: Bool
    public static var dataVersion: String                        // "0.0.0-unavailable" when absent
}
```
```rust
// pub mod qid_facts; nothing in it is re-exported at the crate root.
pub fn label(qid: &str) -> Option<&'static str>;
pub fn country_qid(qid: &str) -> Option<&'static str>;
pub fn country_label(qid: &str) -> Option<&'static str>;
pub fn qid_for_phrase(phrase: &str) -> Option<&'static str>;
pub fn is_available() -> bool;
pub fn data_version() -> &'static str;
```

An empty Q-ID returns nil/None. Swift returns owned `String`s; Rust borrows
`&'static str` from the process-lifetime table (idiom).

#### `FDCSignatureSources` / `FdcSignatureSources`

Source-owned signature terms for one FDC code, separated from inherited
ancestor terms so that label/title/article evidence can be weighted without
letting broad ancestor recall certify a narrow heading. Passed to
`FDCMatcher.init` as the `sourceSignatures` dictionary; the Rust side receives
source terms pre-bundled inside `FdcSignatures` (the parsed artifact) via
`FdcMatcher::new_with_mode_and_hierarchy` and
`FdcMatcher::new_with_mode_hierarchy_and_semantic`.

```swift
public struct FDCSignatureSources: Sendable {
    public let label:   Set<String>   // label-derived terms for this code
    public let alias:   Set<String>   // alias/redirect-derived terms
    public let title:   Set<String>   // heading/title-derived terms
    public let article: Set<String>   // article body-derived terms
    public init(label: Set<String>, alias: Set<String>,
                title: Set<String>, article: Set<String>)
}
```
```rust
// lattice_lib::fdc_signatures::FdcSignatureSources
// pub struct; module fdc_signatures is pub but FdcSignatureSources is not
// re-exported at the crate root. Rust callers pass &FdcSignatures (which
// bundles source_terms: HashMap<String, FdcSignatureSources>) rather than
// constructing this type directly.
pub struct FdcSignatureSources {
    pub label:   HashSet<String>,
    pub alias:   HashSet<String>,
    pub title:   HashSet<String>,
    pub article: HashSet<String>,
}
```

#### `FDCMatcher` / `FdcMatcher`

Steps 4–5: score the concept bag against code signatures, then descend the
decimal frame to the most specific well-supported code.

```swift
public struct FDCMatcher: Sendable {
    public enum ScoreMode: Sendable { case raw, idf, cosine, idfCosine }
    public let stopThreshold: Int
    public let scoreMode: ScoreMode
    /// When true, production classification ranks source-owned evidence and
    /// returns the deepest supported common ancestor; false reproduces v1/v2
    /// bag/frame-descent behavior. Mirrors Rust `use_hierarchical_resolution`.
    public let useHierarchicalResolution: Bool
    /// Maximum number of codes allowed to share the argmax score before the
    /// result is treated as UNRESOLVED. Set to 4. Mirrors Rust
    /// `MAX_TIED_WINNERS_FOR_CLASSIFICATION`.
    public static let maximumTiedWinnersForClassification: Int = 4
    public init(
        lexicon: CanonicalizationLexicon,
        frame: FDCFrame,
        signatures: [String: Set<String>],
        sourceSignatures: [String: FDCSignatureSources] = [:],
        stopThreshold: Int = 1,
        scoreMode: ScoreMode = .raw,
        useHierarchicalResolution: Bool = false,
        semanticRanker: FDCSemanticRanker? = nil
    )
    public func encode(_ text: String) -> String?
    public func encode(_ text: String, taggerChoice: NovelTokenTaggerChoice) -> String?
    public func encodeAnchor(_ text: String) -> (code: String?, conceptQID: String?)
    public func encodeAnchor(_ text: String, taggerChoice: NovelTokenTaggerChoice) -> (code: String?, conceptQID: String?)
    // Non-recording: identical result, novel tokens NOT accumulated.
    public func encodeAnchor(_ text: String, recordNovel: Bool) -> (code: String?, conceptQID: String?)
}
```
```rust
pub const MAX_TIED_WINNERS_FOR_CLASSIFICATION: usize = 4;   // fdc_matcher.rs
pub enum ScoreMode { Raw, Idf, Cosine, IdfCosine }
pub struct FdcMatcher {
    pub stop_threshold: usize,
    pub score_mode: ScoreMode,
    pub use_hierarchical_resolution: bool,
    // private: semantic_ranker, lexicon, frame, interning tables
}
impl FdcMatcher {
    // Staged constructors (each delegates to the next):
    pub fn new(lexicon, frame, signatures: &FdcSignatures, stop_threshold) -> Self;
    pub fn new_with_mode(lexicon, frame, signatures, stop_threshold, score_mode) -> Self;
    pub fn new_with_mode_and_hierarchy(
        lexicon, frame, signatures, stop_threshold, score_mode,
        use_hierarchical_resolution: bool) -> Self;
    pub fn new_with_mode_hierarchy_and_semantic(
        lexicon, frame, signatures, stop_threshold, score_mode,
        use_hierarchical_resolution: bool,
        semantic_ranker: Option<Arc<FdcSemanticRanker>>) -> Self;
    pub fn encode(&self, text: &str) -> Option<String>;
    pub fn encode_anchor(&self, text: &str) -> (Option<String>, Option<String>);
    // Non-recording: identical result, novel tokens NOT accumulated.
    pub fn encode_anchor_no_record(&self, text: &str) -> (Option<String>, Option<String>);
}
```
`FdcMatcher` has no tagger-choice methods; Rust reaches tagger choice through
`build_bag_with_tagger` / `build_encoder_bag_with_tagger` (§ `ConceptBag`).

#### `FDCSemanticRanker` / `FdcSemanticRanker`: and `FDCSemanticCandidate`, `FDCSemanticDecision`, `FDCSemanticRanker.Metadata`

The portable integer semantic micro-ranker for the FDC hierarchy. Loaded from
two bundled artifacts: a JSON metadata file and a compact binary sparse-matrix
model. Used by the bundled `FDC`/`Fdc` runtime (powering `semanticCandidates` /
`semanticDecision`) and directly by `FDCMatcher` when `semanticRanker` is
supplied. The ranker uses byte-defined ASCII tokenization and FNV-1a hashing so
Swift and Rust produce identical feature IDs, scores, and top-k order without
floating-point inference.

`FDCSemanticCandidate` and `FDCSemanticDecision` are the result types returned by
`rank` and `hierarchyDecision`. `FDCSemanticRanker.Metadata` / `FdcSemanticMetadata`
carries the artifact provenance and dimensional parameters needed to interpret the
model.

```swift
public struct FDCSemanticCandidate: Equatable, Sendable {
    public let code: String
    public let score: Int64            // normalized: raw_score * 1_000_000 / norm
    public let matchedFeatures: Int
    public init(code: String, score: Int64, matchedFeatures: Int)
}
public struct FDCSemanticDecision: Equatable, Sendable {
    public let code: String
    public let mainClass: String       // 3-digit main-class ancestor (e.g. "500")
    public let score: Int64
    public let runnerUpScore: Int64
    public let matchedFeatures: Int
    public init(code: String, mainClass: String, score: Int64,
                runnerUpScore: Int64, matchedFeatures: Int)
}
public struct FDCSemanticRanker: Sendable {
    public struct Metadata: Decodable, Sendable {
        public let version: String
        public let featureSchema: String   // "ascii-word-bigram-affix-fnv1a-v1"
        public let featureCount: Int       // power-of-two hash dimension
        public let codeCount: Int
        public let entryCount: Int
        public let codes: [String]
        public let norms: [Int]
        public let modelSHA256: String
    }
    public let metadata: Metadata
    // Returns nil when metadata/model are invalid or the SHA256 check fails.
    public init?(metadataData: Data, modelData: Data)
    // Score all codes against text; returns up to `limit` candidates ranked
    // by score desc, matchedFeatures desc, code asc. Default limit = 8.
    public func rank(_ text: String, limit: Int = 8) -> [FDCSemanticCandidate]
    // Derive conservative hierarchy evidence from a pre-ranked candidate list.
    // Returns nil when the top candidate has fewer than 8 matched features.
    public func hierarchyDecision(_ text: String, frame: FDCFrame) -> FDCSemanticDecision?
}
```
```rust
// Re-exported at crate root: FdcSemanticCandidate, FdcSemanticDecision, FdcSemanticRanker
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FdcSemanticCandidate {
    pub code: String, pub score: i64, pub matched_features: usize
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FdcSemanticDecision {
    pub code: String, pub main_class: String,
    pub score: i64, pub runner_up_score: i64, pub matched_features: usize
}
#[derive(Debug, Clone, Deserialize)]
pub struct FdcSemanticMetadata {    // Swift: FDCSemanticRanker.Metadata
    pub version: String, pub feature_schema: String,
    pub feature_count: usize, pub code_count: usize, pub entry_count: usize,
    pub codes: Vec<String>, pub norms: Vec<i64>, pub model_sha256: String,
}
pub struct FdcSemanticRanker {
    pub metadata: FdcSemanticMetadata,
    // private: offsets: Vec<u32>, code_indices: Vec<u16>, weights: Vec<u8>
}
impl FdcSemanticRanker {
    pub fn from_artifacts(metadata_json: &[u8], model: &[u8]) -> Option<Self>;
    pub fn rank(&self, text: &str, limit: usize) -> Vec<FdcSemanticCandidate>;
    pub fn hierarchy_decision(&self, text: &str, frame: &FdcFrame)
        -> Option<FdcSemanticDecision>;
}
```

Rust note: the Swift nested `FDCSemanticRanker.Metadata` is a flat `FdcSemanticMetadata`
struct in Rust. Both have the same 8 fields (snake_case / camelCase idiom). `init?` ↔
`from_artifacts`: both return `nil`/`None` on SHA256 mismatch or malformed model.
Parity is byte-identical: same feature schema, same ASCII tokenizer, same FNV-1a
hash, same integer scoring, same hierarchy thresholds.

#### `CanonicalizationLexicon`

The pinned `stem(normalize(token)) -> conceptID` map (Step 2).

```swift
public struct CanonicalizationLexicon: Sendable, Codable, Equatable {
    public let version: String
    public let language: String
    public let entries: [String: String]
    public init(version:language:entries:)
}
```
```rust
pub struct CanonicalizationLexicon {
    pub version: String,
    pub language: String,
    pub entries: HashMap<String, String>,
}
impl CanonicalizationLexicon {
    pub fn from_json(data: &[u8]) -> Option<Self>;
    pub fn lookup(&self, key: &str) -> Option<&str>;
}
```

#### `FDCFrame` / `FDCEntry`

The decimal classification frame and its rows; ancestry derived from the
decimal string (not stored).

```swift
public struct FDCEntry: Codable, Equatable, Sendable {
    public let code: String
    public let label: String
    public init(code: String, label: String)
}
public struct FDCFrame: Codable, Equatable, Sendable {
    public let frameVersion: String                         // JSON key: frame_version
    public let codes: [FDCEntry]
    public init(frameVersion: String, codes: [FDCEntry])
    public func children(of node: String) -> [FDCEntry]
    public func ancestors(of code: String) -> [String]
    // internal: static func decimalParent(of:) -> String?
}
```
```rust
pub struct FdcEntry { pub code: String, pub label: String }
pub struct FdcFrame { pub frame_version: String, pub codes: Vec<FdcEntry> }
impl FdcFrame {
    pub fn from_json(data: &[u8]) -> Option<Self>;
    pub fn decimal_parent(code: &str) -> Option<String>;   // pub here; internal in Swift
    pub fn children(&self, node: &str) -> Vec<&FdcEntry>;
    pub fn ancestors(&self, code: &str) -> Vec<String>;
}
```

#### `WordClass`

The Step-1 word-class label.

```swift
public enum WordClass: String, Equatable, Sendable, Codable { case noun, verb, other }
```
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WordClass { Noun, Verb, Other }
```

#### `WordClassTable` / `WordClassTableCache`: LIVE-SWAPPABLE

The noun/verb fast-path table and its process-wide, **live-swappable**
membership holder. On process start the holder is seeded via
`WordClassTable.loadWithPrecedence()` (Swift) / `seed_global_table()` (Rust),
writable-first (see **Writable-artifact lifecycle** below). After a reduce
merges novel tokens, the running tagger adopts the new table **in-session** via
an atomic swap: no process restart, version-tracked, no torn reads (a reader
copies the whole immutable snapshot out under the lock, then tests membership
outside it). Tagging is deterministic given **(input, table-version)**.

```swift
public struct WordClassTable: Sendable, Codable {
    public let tableVersion, minOSVersion, snapshotDate: String
    public let nouns, verbs: [String]
    public init(tableVersion:minOSVersion:snapshotDate:nouns:verbs:)  // public memberwise
    public static func loadBundled() -> WordClassTable?    // bundled pristine resource only
    public static func loadWritable() -> WordClassTable?   // writable artifact only (nil if absent or if reconcile fails); reconciles table_version first
    public static func loadWithPrecedence() -> WordClassTable?  // writable first (version-checked: a mismatched artifact is quarantined and reseeded), bundled fallback
}
// Process-wide LIVE-SWAPPABLE holder (lock-guarded immutable snapshot + version):
public enum WordClassTableCache {
    public static var version: UInt64 { get }              // 0 = seed; bumped per swap
    public static func swap(_ newTable: WordClassTable?)    // atomic publish + version bump
    public static func reloadFromPrecedence() -> UInt64     // swap from default artifact path
    public static func reload(fromArtifact: URL) -> UInt64  // swap from a specific artifact path
    // internal live accessors: current / table / nounSet / verbSet
}
```
```rust
pub struct WordClassTable {
    pub table_version: String, pub min_os_version: String, pub snapshot_date: String,
    pub nouns: Vec<String>, pub verbs: Vec<String>,
}
#[derive(Clone)]
pub struct WordClassTableCache { pub noun_set: HashSet<String>, pub verb_set: HashSet<String> }
impl WordClassTableCache {
    pub fn from_json(data: &[u8]) -> Option<Self>;
    pub fn word_class(&self, token: &str) -> WordClass;            // table first, HMM fallback, records
    pub fn word_class_no_record(&self, token: &str) -> WordClass;  // same result; pool accumulation suppressed
    pub fn word_class_with_tagger(&self, token: &str, choice: NovelTokenTaggerChoice) -> WordClass;
}
// Writable-artifact helpers:
pub const BUNDLED_TABLE_JSON: &[u8];                      // compile-time bundled bytes
pub fn load_writable_table(artifact_path: &Path) -> Option<WordClassTable>;  // writable only
pub fn load_with_precedence(artifact_path: &Path) -> Option<WordClassTableCache>;  // writable first, bundled fallback; does NOT reconcile table_version (seed_global_table does, first)
// Process-wide LIVE-SWAPPABLE holder (RwLock<Arc<WordClassTableCache>> + AtomicU64 version):
pub fn global_table() -> Arc<WordClassTableCache>;        // brief read-lock, Arc clone, no torn read
pub fn table_version() -> u64;                            // 0 = seed; bumped per swap
pub fn bundled_table_version() -> String;                 // the bundled table's table_version, parsed from BUNDLED_TABLE_JSON ("" on parse failure)
pub fn word_class(token: &str) -> WordClass;              // table-first, reads the live holder
pub fn word_class_no_record(token: &str) -> WordClass;    // same result; pool accumulation suppressed
pub fn seed_global_table(artifact_path: &Path, quarantine_dir: &Path);  // startup seed (no version bump); reconciles the artifact's table_version first (skipped for a relative path); a reconcile error leaves the bundled seed live
pub fn swap_global_table(new_cache: WordClassTableCache); // atomic publish + version bump
pub fn swap_global_table_from_precedence(artifact_path: &Path) -> Option<u64>;  // post-reduce swap
// Re-exported from lib.rs:
pub use word_class_table::{load_with_precedence as table_load_with_precedence,
    load_writable_table, BUNDLED_TABLE_JSON, global_table, table_version, word_class,
    word_class_no_record, swap_global_table, swap_global_table_from_precedence,
    seed_global_table, WordClassTableCache};
// WordClassTable itself is not re-exported: reach it as word_class_table::WordClassTable.
```

#### `PoolEntry` / `PoolSubmission` / `NovelTokenCache` / `Submitter`

The novel-token pool wire-format types and the process-wide accumulation cache
(cookbook §2.2, §2.3, canonical §3 Step 1). When a token is not in the static
word-class table, the word-class path records the result here. The cache drains
to the injected `Submitter` at exactly `POOL_SUBMIT_THRESHOLD` (50) entries
(fire-and-forget). The `SHARED_NOVEL_CACHE` singleton is initialized when the
bundled artifacts are loaded by `fdc_runtime.rs`.

The production path uses the real local-file submitter (`NovelPoolSubmitter.makeDefault(now:)`
/ `novel_pool_submitter::default_submitter(now)`), whose clock is supplied at the composition root. Each drained batch is written as a
dated JSON file in the pool directory (cookbook §2.3 wire format). Each file is written atomically in both ports (Rust: a same-directory temp file renamed into place by the helper shared with the table writes; Swift: `.atomic`). The pool directory
is resolved from `LATTICE_POOL_DIR` env var, or the platform default given in
the default-directory table of the specification, § 7.1. The no-op `submitter: { _ in }` / `Box::new(|_| {})` is the
explicit test / embedded-host fallback.

**Opt-in gate (both ports).** The process-wide cache (`LatticeLib.sharedNovelCache`,
internal, `LatticeLib+NovelCache.swift:23`; `SHARED_NOVEL_CACHE`, initialized by the
crate-internal `init_shared_cache` when `fdc_runtime.rs` loads the artifacts)
installs the real submitter only when `LATTICE_POOL_DIR` is set and non-empty at
initialization. Otherwise it installs the no-op submitter and no pool file is
written. Rust `default_submitter(now)` also returns the no-op when the resolved
directory is not absolute, and both writers refuse a relative directory. The
writer discards a submission while the pool directory already holds 500 or more
entries (Swift `NovelPoolSubmitter.maxPoolFiles`, internal; Rust `MAX_POOL_FILES`,
private). The count includes the reducer's `archive/` and `quarantine/`
subdirectories but excludes dot-prefixed names in both ports, including leftover
atomic-write temp files (`.<dest>.tmp-<pid>-<n>`). On Apple platforms Swift
also skips entries carrying the hidden file flag, which Rust counts; neither port
writes such an entry. Default directories per platform are in the specification, § 7.1:
Swift on Apple and Rust on macOS resolve the same
`<Application Support>/com.mootx01.lattice/pool`; Swift non-Apple builds use
`${XDG_DATA_HOME:-~/.local/share}/mootx01/lattice/pool`; Rust on Linux and
Windows uses `<configuration directory>/lattice/pool`.

```swift
public struct PoolEntry: Equatable, Sendable, Codable {
    public let token: String
    public let tag: String         // uppercase Penn form: "NOUN"/"VERB"/"OTHER"
    public init(token:tag:)
}
public struct PoolSubmission: Equatable, Sendable, Codable {
    public let tableVersion: String    // JSON key: table_version
    public let platform: String
    public let taggerVersion: String   // JSON key: tagger_version
    public let entries: [PoolEntry]
    public init(tableVersion:platform:taggerVersion:entries:)
}
public final class NovelTokenCache: @unchecked Sendable {
    public static let poolSubmitThreshold: Int    // 50
    public typealias Submitter = @Sendable (PoolSubmission) -> Void
    public init(tableVersion:platform:taggerVersion:submitter:)
    public func record(token:wordClass:)
    public var count: Int
    // DEBUG builds only (#if DEBUG); test witnesses with no production caller.
    // watch(token:) registers a token; wasRecorded(token:) reports whether
    // record(token:wordClass:) saw it afterwards, drained or not.
    public func watch(token: String)
    public func wasRecorded(token: String) -> Bool
}
// Extension on WordClass (WordClass+PoolTag.swift:7):
extension WordClass {
    var poolTag: String           // "NOUN" / "VERB" / "OTHER"
}

// Pool submitter factory + path resolution (NovelPoolSubmitter.swift:53;
// make/makeDefault: NovelPoolSubmitter+Make.swift;
// poolDirectory/tableArtifactURL: NovelPoolSubmitter+PoolDirectory.swift):
public enum NovelPoolSubmitter {
    // The clock is injected here; the writer never reads it. Wall clock at the composition root.
    public static func make(poolDirectory: URL, now: @escaping @Sendable () -> Date) -> NovelTokenCache.Submitter
    public static func makeDefault(now: @escaping @Sendable () -> Date) -> NovelTokenCache.Submitter
    // LATTICE_POOL_DIR env var → platform default (SPEC § 7.1 default-directory table)
    public static func poolDirectory() -> URL        // the resolved pool dir (read side)
    public static func tableArtifactURL() -> URL     // writable WordClassTable.json sibling
}
```

```rust
pub struct PoolEntry { pub token: String, pub tag: String }     // PoolEntry::new(token, tag)
pub struct PoolSubmission {
    pub table_version: String, pub platform: String,
    pub tagger_version: String, pub entries: Vec<PoolEntry>
}                                       // PoolSubmission::new(table_version, platform, tagger_version, entries)
pub type Submitter = Box<dyn Fn(PoolSubmission) + Send + Sync>;
pub struct NovelTokenCache { /* private: pending Mutex, stamps, submitter */ }
impl NovelTokenCache {
    pub fn new(table_version, platform, tagger_version, submitter: Submitter) -> Self;
    pub fn new_noop(table_version, platform, tagger_version) -> Self;   // no-op submitter
    pub fn record(&self, token: &str, word_class: WordClass);
    pub fn count(&self) -> usize;
}
pub const POOL_SUBMIT_THRESHOLD: usize = 50;
pub static SHARED_NOVEL_CACHE: OnceLock<NovelTokenCache>;
pub fn pool_tag(wc: WordClass) -> &'static str;  // "NOUN"/"VERB"/"OTHER"

// Pool submitter factory (novel_pool_submitter/local_dir_submitter.rs:22,
// novel_pool_submitter/default_submitter.rs:17):
// The clock is injected at the factory; the writer never reads it. Wall clock at the composition root.
pub fn local_dir_submitter<C: Fn() -> SystemTime + Send + Sync + 'static>(dir: PathBuf, now: C) -> Submitter;
pub fn default_submitter<C: Fn() -> SystemTime + Send + Sync + 'static>(now: C) -> Submitter;  // no-op when the resolved dir is not absolute
pub fn default_pool_dir() -> PathBuf;
// LATTICE_POOL_DIR env var → <Application Support>/com.mootx01.lattice/pool (macOS)
//                          → <configuration directory>/lattice/pool (Linux, Windows)
pub fn default_table_artifact() -> PathBuf;  // writable WordClassTable.json sibling of pool dir
pub const CONFIGURATION_LATTICE_FOLDER: &str = "lattice";
pub const POOL_FOLDER: &str = "pool";
pub fn apple_pool_directory(application_support: &Path) -> PathBuf;          // <base>/com.mootx01.lattice/pool
pub fn configured_pool_directory(configuration_directory: &Path) -> PathBuf; // <base>/lattice/pool
// Swift twins of the last four are internal: configurationLatticeFolder, poolFolder,
// applePoolDirectory(applicationSupport:), configuredPoolDirectory(configurationDirectory:).
```

Idiom: Swift `typealias Submitter` / Rust `type Submitter = Box<dyn Fn...>`, same
fire-and-forget closure concept. Swift `NSLock` / Rust `Mutex`: both protect the
pending list. The reducer that consumes pool files and merges novel tokens into the
WordClassTable artifact (`PoolReducer.reduce` / `pool_reduce`) is driven
**near-realtime** by the resident Autonomic Governor (NeuronKit `AutonomicGovernor` in both
ports; ARIA_MCP_SPEC §17.1): considered every governor tick, gated by the reducer's own
no-op-safe scan. `poolDirectory()`/`default_pool_dir()` (read side) and
`tableArtifactURL()`/`default_table_artifact()` give the governor the same paths
the submitter writes to. After a non-noop reduce the governor **live-swaps** the
running table (`WordClassTableCache.reload(fromArtifact:)` /
`swap_global_table_from_precedence`) so the running tagger learns the merged
tokens **in-session**: no process restart (cookbook §1.3/§2.2).

#### `PoolReducer` / `PoolReduceResult` / `PoolReducerError`

The pool reducer: batch consumer that merges pooled novel-token observations into
the `WordClassTable` artifact (cookbook §10). Includes **lazy-seed** behavior that
ensures the writable artifact exists before merging (see **Writable-artifact
lifecycle** below).

```swift
public enum PoolReducer {
    /// Reduces the pool directory into the table artifact.
    ///
    /// LAZY SEED: if `tableArtifactURL` does not exist (first run), it is
    /// created by copying the bundled pristine WordClassTable resource before
    /// loading. Pre-existing files (containing merged novel tokens from prior
    /// runs) are left untouched when their `table_version` matches the bundled
    /// table, so accumulated learning is preserved. One stamped with another
    /// `table_version` is moved to `poolDirectory/quarantine/` and replaced by a
    /// fresh bundled copy; its learned tokens are not carried over.
    ///
    /// Then: reads all `pool_*.json` files, validates each (version gate, JSON
    /// well-formedness), deduplicates across submissions (first-occurrence wins,
    /// sorted by file name), merges NOUN/VERB tokens not already in the table,
    /// archives consumed files to `poolDirectory/archive/`, quarantines
    /// invalid files to `poolDirectory/quarantine/`. Writes the updated artifact
    /// (sorted nouns/verbs, advanced snapshot_date = now) only when at least one
    /// file was consumed. Idempotent: empty pool → no-op, no artifact write.
    ///
    /// `maxFiles` caps one run at the first `maxFiles` pool files by file name;
    /// a larger backlog drains over successive runs. `Int.max` drains all.
    public static func reduce(
        poolDirectory: URL,
        tableArtifactURL: URL,
        now: Date,
        maxFiles: Int
    ) throws -> PoolReduceResult
}

public struct PoolReduceResult: Equatable, Sendable {
    public let consumed: Int        // files consumed and archived
    public let quarantined: Int     // files quarantined (malformed or version mismatch)
    public let nounsAdded: Int      // novel tokens merged into noun set
    public let verbsAdded: Int      // novel tokens merged into verb set
    public let skipped: Int         // entries skipped (resident, OTHER tag, or dedup)
    public var isNoop: Bool         // true when consumed == 0 && quarantined == 0
    public init(consumed:quarantined:nounsAdded:verbsAdded:skipped:)
}

public enum PoolReducerError: Error, Equatable, Sendable {
    case tableReadFailed(String)
    case tableWriteFailed(String)
    case poolDirectoryUnreadable(String)
}
```

```rust
// pool_reducer/reduce.rs:33 (reduce); pool_reducer/pool_reduce_result.rs:7;
// pool_reducer/pool_reducer_error.rs:7
// LAZY SEED: if `table_artifact` does not exist, it is seeded from
// `BUNDLED_TABLE_JSON` before loading. Same idempotent contract as Swift.
pub fn reduce(
    pool_dir: &Path,
    table_artifact: &Path,
    now: &str,           // ISO 8601 date string "YYYY-MM-DD", injected for determinism
    max_files: usize,    // cap per run, first files by name; usize::MAX drains all
) -> Result<PoolReduceResult, PoolReducerError>;   // re-exported as pool_reduce

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolReduceResult {
    pub consumed: usize,
    pub quarantined: usize,
    pub nouns_added: usize,
    pub verbs_added: usize,
    pub skipped: usize,
}
impl PoolReduceResult {
    pub fn is_noop(&self) -> bool;
}

#[derive(Debug)]
pub enum PoolReducerError {         // impl Display
    TableReadFailed(String),
    TableWriteFailed(String),
    PoolDirectoryUnreadable(String),
}
```

**Trigger host recommendation:** the autonomic governor (NeuronKit
`AutonomicGovernor`) or an operator CLI in `aria-mcp` / `Mootx01-App`. Do not invoke from the
hot `wordClass` path: reduction is a batch operation, not a per-token side effect.
The governor or operator command owns the invocation.

**Merge rules (derived; cookbook §2.3 and §1.3):**
1. Seed-if-absent: create the writable artifact from the bundled table on first run.
2. Version gate: `table_version` mismatch → quarantined.
3. Dedup / conflict resolution: run-global **first-occurrence-wins** per
   lowercased token. Files are processed in **filename-chronological order**
   (lexicographic by file name, which is chronological by the submitter's
   epoch-ms prefix); within a file, entry order decides. The first
   occurrence fixes the token's tag; any later occurrence, even one carrying a
   *different* tag (e.g. the same token tagged NOUN in an earlier file and VERB
   in a later file, or twice within one file), is a skipped duplicate. The
   token is never double-counted and never re-tagged.
4. Table-resident tokens skipped (already classified; no-op). A token already in
   the bundled/seed noun or verb set is **never reclassified** by a submission
   carrying a different tag.
5. Only NOUN and VERB tags expand the table; OTHER does not.
6. Frequency threshold: 1 (any single qualified observation merges).

#### `ConceptBag` / `BagBuilder`

The weighted concept bag (`conceptID|surface -> count`) and its builder
(Steps 1–3).

```swift
public typealias ConceptBag = [String: Int]
public enum BagBuilder {
    // Cross-platform default: HMM for novel tokens, records to pool cache.
    public static func bag(_ text: String, lexicon: CanonicalizationLexicon,
                           keep: Set<WordClass> = [.noun, .verb]) -> ConceptBag

    // Non-recording variant: identical result, novel tokens NOT accumulated in
    // the pool cache. Use for user-memory content at the GLK capture seam.
    // Mirrors Rust `build_bag_no_record` / `build_encoder_bag_no_record`.
    public static func bag(_ text: String, lexicon: CanonicalizationLexicon,
                           keep: Set<WordClass> = [.noun, .verb],
                           recordNovel: Bool) -> ConceptBag

    // Estate-choice overload (Layer-2a): threads tagger choice from EstateConfiguration.
    // Thread `PersistenceKit.EstateConfiguration.novelTokenTagger` (bridged to
    // `LatticeLib.NovelTokenTaggerChoice`) to classify novel tokens consistently
    // with the estate's indexed content.
    public static func bag(_ text: String, lexicon: CanonicalizationLexicon,
                           keep: Set<WordClass> = [.noun, .verb],
                           taggerChoice: NovelTokenTaggerChoice) -> ConceptBag
}
```
```rust
pub type ConceptBag = HashMap<String, usize>;
pub fn build_bag(text, lexicon, table, keep_classes) -> ConceptBag;
pub fn build_encoder_bag(text, lexicon, table) -> ConceptBag;
// Non-recording variants: byte-identical result, pool accumulation suppressed.
// Mirrors Swift `BagBuilder.bag(_:lexicon:keep:recordNovel: false)`.
pub fn build_bag_no_record(text, lexicon, table, keep_classes) -> ConceptBag;
pub fn build_encoder_bag_no_record(text, lexicon, table) -> ConceptBag;
// Layer-2a tagger-choice overloads:
pub fn build_bag_with_tagger(text, lexicon, table, keep_classes, choice: NovelTokenTaggerChoice) -> ConceptBag;
pub fn build_encoder_bag_with_tagger(text, lexicon, table, choice) -> ConceptBag;
// On Rust, both Hmm and NlTagger dispatch to HMM (no NaturalLanguage available).
```

#### `Code` / `code`

The FDC code grammar (pure functions).

```swift
public enum Code {
    public static let maxExtensionDigits: Int                 // 8
    public static func isWellFormed(_ code: String) -> Bool
    public static func integerBase(of code: String) -> Int?
}
```
```rust
pub const MAX_EXTENSION_DIGITS: usize = 8;
pub fn is_well_formed(code: &str) -> bool;
pub fn integer_base(code: &str) -> Option<u32>;  // code module, not a type
```
Conformance: same result for every input (`code_test.rs::*`). Swift `Int?`
maps to Rust `Option<u32>` (idiom: both are 32-bit non-negative under the
three-digit 000..999 range).

#### Text primitives: `Normalizer`, `Tokenizer`, `Stemmer`

```swift
public enum Normalizer { public static func normalize(_ token: String) -> String }
public enum Tokenizer  { public static func tokenize(_ text: String) -> [String] }
public enum Stemmer    {
    public static func stem(_ token: String) -> String
    // The bundled SnowballEnglish.json reference corpus, for conformance tests.
    public static func bundledReferenceCorpus() -> Data?
}
// internal: enum NFKCSubset { static func fold(_ input: String) -> String }
```
```rust
pub fn normalize(token: &str) -> String;     // normalizer
pub fn fold(input: &str) -> String;          // normalizer; pub twin of Swift's internal NFKCSubset.fold
pub fn tokenize(text: &str) -> Vec<String>;  // tokenizer
pub fn stem(token: &str) -> String;          // stemmer
// None of these is re-exported at the crate root; reach them through their modules.
```

## § 3, Build-time / seed surface (Swift-only, NOT in the Rust runtime port)

Present in the Swift package but invoked only at seed/build time, never on
the runtime encode path. The Rust port deliberately excludes them
(`rust/src/lib.rs` DEFERRED note). See § 7 Concordance for per-type status.

- **Lexicon build:** `LexiconBuilder` (with nested `Inputs`): `LexiconBuilder.swift:11`
  (`Inputs` in `LexiconBuilder+Inputs.swift`).
- **Signature assembly:** `SignatureAssembler`, `CodeSignature`,
  `SourceWeights`, `CodeSignature.swift`.
- **Article reduction:** `LexRank` (uses `SubstrateML` + `NaturalLanguage`):
  `LexRank.swift`.

**Note:** `NovelTokenCache`, `PoolEntry`, `PoolSubmission`, and `Submitter`
(`NovelTokenCache.swift`, `PoolEntry.swift`, `PoolSubmission.swift`) are runtime types used in the `wordClass` path
(`LatticeLib+NovelCache.swift::sharedNovelCache`, `:23`). They accumulate novel-token pool
entries at runtime, not at build time. They are runtime types, not build-time
tooling, and are now ported to Rust (`novel_token_cache.rs`). See § 2 and § 7
Concordance.

#### `FdcSignatures` (Rust-only helper)

The Rust port carries a `pub struct FdcSignatures` (`fdc_signatures.rs`)
that parses the compact `FDCSignatures.json` into `code -> term-set`. The
Swift equivalent is a *private* inner struct of `FDC`
(`FDC.SignaturesFile`), not a public type. The two perform the identical
parse; the Rust visibility is broader for crate-internal wiring.

## § 3.5: Writable-artifact lifecycle (novel-token learning)

Novel-token learning is **near-realtime and IN-SESSION** (it also survives a
reload). The loop is:

```
tag / submit content with novel tokens
  → NovelTokenCache accumulates to POOL_SUBMIT_THRESHOLD (50)
  → drain → pool_*.json file written to poolDirectory / default_pool_dir()
    (opt-in: the shared cache's submitter is a no-op unless LATTICE_POOL_DIR
    is set; see the opt-in gate paragraph under PoolEntry / PoolSubmission /
    NovelTokenCache / Submitter in § 2)
  → PoolReducer.reduce / pool_reduce runs NEAR-REALTIME (autonomic governor,
    every tick, no-op-safe scan gate):
      1. LAZY SEED: if tableArtifactURL / table_artifact absent, seed it from
         the bundled pristine table (Bundle.module resource / BUNDLED_TABLE_JSON)
      2. RECONCILE the artifact's table_version against the bundled table's:
         a mismatch moves it to quarantine/ and writes a fresh bundled copy
         (learned tokens not carried over); a match is left untouched
      3. Load the artifact
      4. Merge qualifying novel tokens (NOUN / VERB, not already table-resident)
      5. Write updated artifact (sorted nouns+verbs, advanced snapshot_date)
      6. Archive / quarantine pool files
  → LIVE SWAP (same process, post-reduce safe point):
      WordClassTableCache.reload(fromArtifact:) (Swift) /
      swap_global_table_from_precedence(&artifact_path) (Rust):
        re-resolve writable-first from the just-written artifact and atomically
        publish it into the live holder (version bump, no torn reads)
      → previously-novel token is now table-resident in the RUNNING process
      → the SAME live tagger's wordClass / word_class fast path returns its
        class directly (learned in-session — NO process restart)
  → ALSO on a future PROCESS LOAD: seed_global_table / loadWithPrecedence first
    reconciles the writable artifact's table_version (a mismatch is quarantined
    and the bundled table is seeded), then picks up the same artifact
    (cross-reload learning still holds when the version matches).
```

**Key constraints:**
- Learning is LIVE (in-session): a `PoolReducer.reduce` run writes the artifact,
  and the governor immediately live-swaps the running holder so the tagger learns
  the merged tokens without a restart. The same artifact is also picked up on any
  future process start (cross-reload).
- The swap is a single locked publish of a new immutable snapshot + a monotonic
  version bump; readers copy the whole snapshot out under the lock and test
  membership outside it: no torn reads. Tagging is deterministic given
  **(input, table-version)**.
- The bundled resource (`Resources/WordClassTable.json` / `BUNDLED_TABLE_JSON`) is
  read-only and is never written. The writable artifact lives at
  `NovelPoolSubmitter.tableArtifactURL()` / `default_table_artifact()`.
- `table_version` is pinned from the bundled table. The merged artifact carries the
  same `table_version`: pool submissions with a different version are quarantined.
  Learning does NOT bump `table_version`; it extends the noun/verb sets within the
  same version. (The live-swap *holder* version (`WordClassTableCache.version` /
  `table_version()`) is a separate in-process swap counter, not the table_version.)

**Paths (Swift on Apple and Rust on macOS resolve the same directories; on
Linux and Windows only Rust runs and uses the install's configuration
directory, see the specification § 7.1):**

| Name | Swift | Rust |
|---|---|---|
| Pool dir | `NovelPoolSubmitter.poolDirectory()` | `default_pool_dir()` |
| Writable artifact | `NovelPoolSubmitter.tableArtifactURL()` | `default_table_artifact()` |

Override both with `LATTICE_POOL_DIR` env var (artifact sits beside that dir).

## § 4: Errors

LatticeLib's runtime surface does not throw. `FDC.encode` returns `nil` for
empty input or unavailable artifacts; the runtime matcher runs in hierarchical
mode, so nonempty text the matcher cannot resolve (including too many tied
winners) returns `"000"`. A matcher built with `useHierarchicalResolution: false`
returns `nil` for those UNRESOLVED cases. `PoolReducer.reduce` / `pool_reduce`
throws / returns `PoolReducerError` on filesystem failures. `LexiconBuilder.build(_:)` throws on a
missing/unreadable input file (build-time only); there is no module-owned
`MOOTx01Error` in the current library (the archived `edgeFetchFailed` case
belonged to the removed MDCC Wikidata-fetch path).

## § 5: Conformance test entry points

The two ports agree byte-for-byte over the **same** shared fixture,
`rust/tests/fixtures/fdc_conformance.json`.

Run both from the repository root, through make:

**Swift:**
```
make test-one DIR=packages/libs/LatticeLib
```
Target `LatticeLibTests` (`Tests/LatticeLibTests/`, 32 suite files plus the
helper `LatticeTestEnvironment.swift`, `@Test` count in brackets). The helper
points `LATTICE_POOL_DIR` at a per-process temporary directory before the first
word-class table load; every suite that touches the table calls
`LatticeTestEnvironment.prepare()` from its `init()`, and the Rust test binaries
do the same through `tests/serial/mod.rs` and `#[cfg(test)]` setup in
`fdc_runtime.rs` and `novel_pool_submitter.rs`, so no test writes to the user's real pool. `FDCConformanceTests.swift::allConformanceVectorsMatch` reads the
shared `fdc_conformance.json` fixture; `LatticeLanguageConformanceTests.swift`
reads `normalize_conformance.json` and `tag_conformance.json`;
`WordClassContractTests.swift::wordClassVectorsMatch` and Rust
`word_class_contract_test.rs::word_class_vectors_match` read
`rust/tests/fixtures/word_class_vectors.json`;
`FDCSemanticRankerTests.swift` reads `fdc_semantic_conformance.json`;
`FDCCodeLanguageTests.swift` reads `fdc_code_language_conformance.json`.

- FDC runtime and matcher: `FDCConformanceTests` [3], `FDCRuntimeTests` [18],
  `FDCMatcherTests` [7], `FDCMatcherInternedGoldenTests` [2],
  `WordClassNoTaggerRecordNovelTagIdentityTests` [3],
  `FDCEncodeAnchorNoRecordResultIdentityTests` [3] (both in `FDCNoRecordTests.swift`),
  `FDCSemanticRankerTests` [8],
  `FDCSignaturesArtifactTests` [3], `FDCCodeLanguageTests` [4],
  `ConceptBagTests` [5], `CodeTests` [5].
- Text and word class: `NormalizeConformanceTests` [1] and `TagConformanceTests`
  [1] (both in `LatticeLanguageConformanceTests.swift`), `WordClassSeedTests` [9],
  `WordClassRecordNovelTagIdentityTests` [3] and `WordClassRecordNovelPoolTests` [2]
  (both in `WordClassRecordNovelTests.swift`), `NovelTokenTaggerChoiceTests` [12],
  `TextPrimitivesTests` [9], `WordClassContractTests` [10],
  `LiveTableSwapTests` [4], `WordClassContractLiveTests` [3] (in
  `WordClassContractTests.swift`, nested via an extension of
  `WordClassTableMutationTests`), `WordClassTableMutationTests` [0] (no tests
  of its own: a `.serialized` parent suite that serialises `LiveTableSwapTests`,
  `WordClassSeedTests` and `WordClassContractLiveTests`, so their live-table
  swaps never overlap).
- Novel-token learning: `PoolEntryTests` [3], `PoolSubmissionTests` [2],
  `WordClassPoolTagTests` [3] and `NovelTokenCacheTests` [8] (all in
  `NovelTokenCacheTests.swift`); `NovelPoolSubmitterTests` [7],
  `NovelPoolDirectoryPinTests` [4] and `NovelPoolFileNameTests` [6] (all in
  `NovelPoolSubmitterTests.swift`); `NovelPoolOptInGateTests` [1],
  `PoolReducerTests` [17], `NovelTokenEffectivenessTests` [9].
- Q-ID surfaces: `QIDClosureTests` [13], `QIDFactsTests` [3].
- Scoring: `P10LatticeScoringTests.swift` [2] (top-level tests).
- Build-time surface: `LexiconBuilderTests` [6], `LexRankTests` [5],
  `CodeSignatureTests` [2], `FDCBuildEquivalenceTests` [2], `FDCBuildBenchTests`
  [1] (gated on `FDC_BUILD_BENCH=1`), `FDCMatcherBuildParityTests` [1]. The last
  reads the shared fixture `rust/tests/fixtures/fdc_matcher_build_parity.json`
  and asserts the same term ids, source term ids and own idf as the Rust port.

**Rust:**
```
make test-one DIR=packages/libs/LatticeLib/rust
```
Integration tests in `rust/tests/` (`#[test]` count in brackets).
All of them
build as ONE test program, `tests/main.rs` (`autotests = false`, one
`[[test]] name = "main"`), which declares each file below as a module; a test is
selected by its module path, e.g. `-- live_table_swap_test::`. The files share one
process, so `tests/serial/mod.rs` holds the single lock for the live word-class
table and the shared novel-token cache: a shared mode for recorders and readers,
and an exclusive mode for tests that swap the table, whose guard restores the
entry table on drop, panic included:
`fdc_conformance_test.rs` [12] (`fdc_conformance_all_vectors_match` over the
shared fixture, `fdc_ancestors_facade_direct`, and `stemmer_conformance_snowball_corpus`),
`lattice_conformance_test.rs` [2] (normalize and tag fixtures),
`fdc_semantic_conformance_test.rs` [2], `fdc_code_language_test.rs` [4],
`fdc_artifact_test.rs` [2] (artifact-shape checks),
`fdc_interning_golden_test.rs` [2], `fdc_no_record_test.rs` [5],
`no_record_accumulation_test.rs` [1], `code_test.rs` [9],
`word_class_seed_test.rs` [8], `word_class_table_path_guard_test.rs` [1],
`live_table_swap_test.rs` [4], `novel_token_tagger_choice_test.rs` [7],
`novel_token_effectiveness_test.rs` [6], `pool_reducer_conflict_tests.rs` [6], `pool_file_name_test.rs` [6],
`word_class_version_reconcile_test.rs` [4],
`pool_directory_pin_test.rs` [4], `pool_submitter_path_guard_test.rs` [2],
`p10_lattice_scoring_tests.rs` [2], `text_primitives_test.rs` [1],
`word_class_contract_test.rs` [10]. In-module unit tests: `fdc_frame.rs` [8],
`fdc_matcher_build_tests.rs` [4] (a child module of `fdc_matcher.rs`; the bundle
and edge-case equivalence tests, `fdc_matcher_build_matches_shared_parity_fixture`
over `rust/tests/fixtures/fdc_matcher_build_parity.json`, and the gated
`fdc_build_bench`), `fdc_runtime.rs` [5], `fdc_semantic_ranker.rs` [6], `normalizer.rs` [1],
`novel_pool_submitter.rs` [7], `novel_token_cache.rs` [14], `pool_reducer.rs`
[14], `qid_closure.rs` [12], `qid_facts.rs` [3], `stemmer.rs` [2],
`tokenizer.rs` [6]. cfg-gated tests are counted, so the `cfg(target_os = "windows")` test in `novel_pool_submitter.rs` is in its [7].

## § 6: Example

```swift
import LatticeLib

guard FDC.isAvailable else { /* artifacts missing */ return }
let code = FDC.encode("computer graphics rendering")     // String? (FDC code or nil)
let (c, qid) = FDC.encodeAnchor("computer graphics")     // (code, dominant Q-ID)
let evidence = FDC.semanticDecision("stars and galaxy")  // hierarchy evidence
let ok = Code.isWellFormed("006.6")                      // true
let base = Code.integerBase(of: "006.6")                 // 6
```

## § 7: Swift/Rust Concordance

Neither port leads: Swift and Rust are both implementations of this contract,
and both must agree over the shared fixtures. The Rust port covers the whole
**runtime** surface; only the build-time seed tooling is Swift-only.
Conformance is two-way scalar (`Swift-scalar == Rust-scalar`)
over the shared fixture: there is no vector/matrix dimension, so the
four-way matrix (Metal/BLAS/NEON) does not apply (`rust/src/lib.rs`
CONFORMANCE SCOPE note). Missing-Rust concepts are marked **DRIFT** (not
fabricated), with two sanctioned exceptions called out as **Exempt**: the
Apple `NaturalLanguage` novel-token fallback (platform binding), and the
build-time-only seed surface (the Rust runtime port does not carry seed
tooling; both ports agree on the artifacts it produces). Build-time-only
status is not on its own a platform-binding
waiver: such concepts are recorded explicitly as Exempt with the reason
stated, not silently dropped.

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Module surface / version | `LatticeLib` (`LatticeLib.swift:13`) | (no namespace type; free fns in modules); `Fdc::version()` (`fdc_runtime/fdc_impl.rs:142`) returns the same `"1.0.0"` | Swift public / Rust modules | Swift enum-namespace / Rust free-fn modules: idiom | N/A (structural) | Confirmed |
| Word-class Step-1 entry | `LatticeLib.wordClass` (`WordClassTagger.swift:62`) | `WordClassTableCache::word_class` (`word_class_table/word_class_table_cache_impl.rs:30`); free fn `word_class` (`word_class_table/word_class.rs:11`) reads the live holder | both public | Swift method on `LatticeLib` ext / Rust method on cache and free fn; table fast path identical (verb set before noun set); novel tokens go to the HMM in both ports by default (Swift reaches `NLTagger` only through the explicit `.nlTagger` overload, see Exempt row) | `FDCConformanceTests.swift::allConformanceVectorsMatch` / `fdc_conformance_test.rs::fdc_conformance_all_vectors_match` | Confirmed |
| Runtime encoder entry | `FDC` (`FDCRuntime.swift:15`) | `Fdc` (`fdc_runtime/fdc.rs:5`) | both public | Swift enum statics / Rust unit struct assoc fns: idiom (FDC/Fdc); `encode`/`encodeAnchor`/`ancestors`/`isAvailable`/`dataVersion` identical; `stopThreshold` (`FDCRuntime.swift:22`) is a public Swift static, private const `STOP_THRESHOLD` in Rust; `classifierVersion` (`FDCRuntime.swift:103`) / `Fdc::CLASSIFIER_VERSION` (`fdc_runtime/fdc_impl.rs:9`) = `"4.2.0"`; `semanticModelSHA256` (`FDCRuntime.swift:92`) / `semantic_model_sha256` (`fdc_runtime/fdc_impl.rs:88`); `recalculationVersion` (`FDCRuntime.swift:108`) / `recalculation_version` (`fdc_runtime/fdc_impl.rs:122`) | `FDCRuntimeTests.swift` / `fdc_conformance_test.rs::fdc_conformance_all_vectors_match` | Confirmed |
| Tagger-choice encode | `FDC.encode(_:taggerChoice:)` (`FDCRuntime.swift:33`) | no `Fdc` entry takes a tagger choice. Rust exposes the choice at the bag and tagger layer: `build_bag_with_tagger` (`concept_bag/build_bag_with_tagger.rs:22`), `build_encoder_bag_with_tagger` (`concept_bag/build_encoder_bag_with_tagger.rs:10`), `WordClassTableCache::word_class_with_tagger` (`word_class_table/word_class_table_cache_impl.rs:93`), `hmm_tag_with_choice` (`word_class/hmm_tag_with_choice.rs:16`) | Swift public / Rust public (different layer) | Rust routes `NlTagger` to the HMM, so every Rust path computes the `.hmm` result. `Fdc::encode` gives the code `FDC.encode(_:taggerChoice: .hmm)` gives; the shared fixture pins that equality. Swift `.nlTagger` has no Rust counterpart (Exempt row) | `FDCConformanceTests.swift::allConformanceVectorsMatch` (calls `taggerChoice: .hmm`) / `fdc_conformance_test.rs::fdc_conformance_all_vectors_match` (`fdc_conformance.json`, 77 vectors) | Confirmed for `.hmm`; no Rust façade method |
| Semantic micro-ranker | `FDCSemanticRanker` (`FDCSemanticRanker.swift:12`) / `FDC.semanticCandidates` (`FDCRuntime.swift:81`) / `semanticDecision` (`FDCRuntime.swift:97`) | `FdcSemanticRanker` (`fdc_semantic_ranker.rs:47`) / `Fdc::semantic_candidates` (`fdc_runtime/fdc_impl.rs:68`) / `semantic_decision` (`fdc_runtime/fdc_impl.rs:75`) | both public | Swift `init?(metadataData:modelData:)` / Rust `from_artifacts(metadata_json, model)` (idiom; both return nil on SHA256 or validation failure; `rank(_:limit:)` / `rank(&str, usize)`) identical scoring and sort; `hierarchyDecision(_:frame:)` / `hierarchy_decision`: identical hierarchy thresholds and tie-breaks; `metadata: Metadata` / `metadata: FdcSemanticMetadata` (public stored property); Swift `semanticCandidates` defaults `limit` to 8, Rust takes it explicitly | `FDCSemanticRankerTests.swift` / `fdc_semantic_conformance_test.rs` shared 12-vector fixture | **Confirmed** |
| Semantic candidate | `FDCSemanticCandidate` (`FDCSemanticCandidate.swift:5`) | `FdcSemanticCandidate` (`fdc_semantic_ranker/fdc_semantic_candidate.rs:4`) | both public | Swift `struct` with `code: String`, `score: Int64`, `matchedFeatures: Int` / Rust `struct` with `code`, `score: i64`, `matched_features: usize`: idiom; score is normalized (raw × 1_000_000 / norm) | `FDCSemanticRankerTests.swift` / `fdc_semantic_conformance_test.rs` | **Confirmed** |
| Semantic decision | `FDCSemanticDecision` (`FDCSemanticDecision.swift:8`) | `FdcSemanticDecision` (`fdc_semantic_ranker/fdc_semantic_decision.rs:4`) | both public | Swift `struct` with `code`, `mainClass`, `score`, `runnerUpScore`, `matchedFeatures` / Rust `struct` with `code`, `main_class`, `score`, `runner_up_score`, `matched_features`: idiomatic casing only | `FDCSemanticRankerTests.swift` / `fdc_semantic_conformance_test.rs` | **Confirmed** |
| Semantic ranker metadata | `FDCSemanticRanker.Metadata` (`FDCSemanticRanker+Metadata.swift:8`) | `FdcSemanticMetadata` (`fdc_semantic_ranker/fdc_semantic_metadata.rs:6`) | both public | Swift nested struct (8 public stored properties) / Rust flat pub struct with serde rename attrs; same fields: `version`, `featureSchema`/`feature_schema`, `featureCount`/`feature_count`, `codeCount`/`code_count`, `entryCount`/`entry_count`, `codes`, `norms`, `modelSHA256`/`model_sha256`; accessed via `FDCSemanticRanker.metadata` / `FdcSemanticRanker.metadata` | (structural: covered by semantic conformance tests) | **Confirmed** |
| FDC ancestor façade | `FDC.ancestors(of:)` (`FDCRuntime.swift:127`) | `Fdc::ancestors` (`fdc_runtime/fdc_impl.rs:161`) | both public | Swift static func / Rust associated fn on `Fdc` (idiom; delegates to `FDCFrame.ancestors(of:)` / `FdcFrame::ancestors`; returns `[]`/`vec![]` when artifacts unavailable; consumers use this façade) decimal hierarchy math lives only in `FDCFrame`/`FdcFrame` | Direct tests on identical inputs (`547.7`, `006.6`, `000`, `""`, `UNRESOLVED`, `999`): `FDCConformanceTests.fdcAncestorsFacadeDirect` (`FDCConformanceTests.swift`) / `fdc_ancestors_facade_direct` (`rust/tests/fdc_conformance_test.rs`); the fixture comparison of ancestor chains is `allConformanceVectorsMatch` / `fdc_conformance_all_vectors_match`. The frame method it delegates to is also tested by `fdc_frame.rs::tests::ancestors_006_6` (`fdc_frame.rs:60`) and `ancestors_root_empty` (`fdc_frame.rs:66`) | **Confirmed** |
| Frame label lookup | `FDC.label(for:)` (`FDCRuntime.swift:144`) | `Fdc::label` (`fdc_runtime/fdc_impl.rs:177`) | both public | Swift static func / Rust associated fn on `Fdc`: idiom; returns the human-readable label for a UDC/MDCC code by exact lookup: every code resolves to its own frame label, never an ancestor's (`FDCRuntime.swift:144-146`, `fdc_runtime/fdc_impl.rs:177-184`); `nil`/`None` for empty or unknown input | `FDCRuntimeTests.swift::label*` / `fdc_runtime.rs::tests::label_*` (4 tests) | **Confirmed** |
| Signature matcher | `FDCMatcher` (`FDCMatcher.swift:30`) | `FdcMatcher` (`fdc_matcher.rs:217`) | both public | Swift single `init(lexicon:frame:signatures:sourceSignatures:stopThreshold:scoreMode:useHierarchicalResolution:semanticRanker:)` (all params have defaults) / Rust staged constructors `new` → `new_with_mode` → `new_with_mode_and_hierarchy` → `new_with_mode_hierarchy_and_semantic`: idiom; public stored properties `stop_threshold`/`score_mode`/`use_hierarchical_resolution` (Swift: `stopThreshold`/`scoreMode`/`useHierarchicalResolution`); `MAX_TIED_WINNERS_FOR_CLASSIFICATION` (Rust, `fdc_matcher.rs:106`) / `maximumTiedWinnersForClassification` (Swift, `FDCMatcher.swift:384`) = 4; encode/encodeAnchor identical; non-recording `encodeAnchor(_:recordNovel:)` (`FDCMatcher.swift:555`) / `encode_anchor_no_record` (`fdc_matcher/fdc_matcher_impl.rs:441`); the Swift-only tagger-choice overloads `encode(_:taggerChoice:)` (`FDCMatcher.swift:508`) and `encodeAnchor(_:taggerChoice:)` (`FDCMatcher.swift:530`) have no `FdcMatcher` twin (see Tagger-choice encode row) | `FDCMatcherTests.swift` / `fdc_conformance_test.rs::fdc_conformance_all_vectors_match` | Confirmed |
| Source signature map | `FDCSignatureSources` (`FDCSignatureSources.swift:8`) | `FdcSignatureSources` (`fdc_signatures.rs:29`) | Swift public / Rust pub (module-public; not re-exported at crate root) | Swift 4-property struct (`label`/`alias`/`title`/`article`: `Set<String>`) with public memberwise init / Rust identical shape (`HashSet<String>`); Swift callers construct directly for `FDCMatcher.init` `sourceSignatures` param; Rust callers pass `&FdcSignatures` (which bundles `source_terms: HashMap<String, FdcSignatureSources>`) rather than a separate map | `FDCMatcherTests.swift` (hierarchy paths) | Confirmed |
| Score mode | `FDCMatcher.ScoreMode` (`FDCMatcher+ScoreMode.swift:26`) | `ScoreMode` (`fdc_matcher/score_mode.rs:10`) | both public | Swift nested `FDCMatcher.ScoreMode` / Rust flat `ScoreMode`; cases raw/idf/cosine/idfCosine identical | `fdc_conformance_test.rs::fdc_conformance_all_vectors_match` | Confirmed |
| Canonicalization lexicon | `CanonicalizationLexicon` (`Lexicon.swift:30`) | `CanonicalizationLexicon` (`lexicon.rs:16`) | both public | identical (Codable JSON / `from_json`+`lookup`) | `fdc_conformance_test.rs::fdc_conformance_all_vectors_match` | Confirmed |
| Frame entry | `FDCEntry` (`FDCEntry.swift:8`) | `FdcEntry` (`fdc_frame/fdc_entry.rs:7`) | both public | identical shape; idiom FDCEntry/FdcEntry | `fdc_conformance_test.rs::fdc_conformance_all_vectors_match` | Confirmed |
| Classification frame | `FDCFrame` (`FDCFrame.swift:18`) | `FdcFrame` (`fdc_frame.rs:18`) | both public (Swift `decimalParent` internal, Rust `decimal_parent` pub) | identical; ancestry derived (`children`/`ancestors`/`decimalParent` ⇔ `decimal_parent`); idiom FDCFrame/FdcFrame | `fdc_conformance_test.rs::fdc_conformance_all_vectors_match` / `fdc_frame.rs::tests` (8 tests) | Confirmed |
| Word class | `WordClass` (`WordClass.swift:23`) | `WordClass` (`word_class.rs:30`) | both public | identical 3-case enum (noun/verb/other) | `fdc_conformance_test.rs::fdc_conformance_all_vectors_match` | Confirmed |
| Word-class table model | `WordClassTable` (`WordClassTable.swift:18`) | `WordClassTable` (`word_class_table.rs:79`) | both public (Rust: module path only, not re-exported) | identical JSON schema (table_version/min_os_version/snapshot_date/nouns/verbs) | `fdc_conformance_test.rs::fdc_conformance_all_vectors_match` | Confirmed |
| Word-class membership cache | `WordClassTableCache` (`WordClassTableCache.swift:43`), `public enum` with `version`, `swap(_:)` (`:96`), `reloadFromPrecedence()` (`:109`), `reload(fromArtifact:)` (`:129`); `current` / `table` / `nounSet` / `verbSet` internal | `WordClassTableCache` (`word_class_table/word_class_table_cache.rs:11`), a cloneable membership snapshot; the process-wide holder is the free fns `global_table` (`word_class_table/global_table.rs:9`), `table_version` (`word_class_table/table_version.rs:7`), `seed_global_table` (`word_class_table/seed_global_table.rs:13`), `swap_global_table` (`word_class_table/swap_global_table.rs:10`), `swap_global_table_from_precedence` (`word_class_table/swap_global_table_from_precedence.rs:12`) | both public | Swift enum namespace owning the process-wide live snapshot / Rust snapshot struct plus free-fn holder: idiom; same live-swap contract (locked publish of an immutable snapshot, monotonic version, 0 = seed) | `LiveTableSwapTests.swift` / `live_table_swap_test.rs` | Confirmed |
| Concept bag type | `ConceptBag` (`ConceptBag.swift:25`) | `ConceptBag` (`concept_bag.rs:45`) | both public | Swift `[String:Int]` typealias / Rust `HashMap<String,usize>` type alias: identical (Int/usize idiom) | `ConceptBagTests.swift` / `fdc_conformance_test.rs::fdc_conformance_all_vectors_match` | Confirmed |
| Bag builder | `BagBuilder` (`ConceptBag.swift:27`) | `build_bag` / `build_encoder_bag` (`concept_bag/build_bag.rs:15`, `concept_bag/build_encoder_bag.rs:9`) | both public | Swift enum-namespace `BagBuilder.bag` / Rust free fns: idiom | `ConceptBagTests.swift` / `fdc_conformance_test.rs::fdc_conformance_all_vectors_match` | Confirmed |
| Normalizer | `Normalizer` (`Normalizer.swift:33`) | `normalize` (`normalizer/normalize.rs:7`) | both public | Swift enum-namespace static / Rust free fn: idiom | `LatticeLanguageConformanceTests.swift` / `lattice_conformance_test.rs::normalize_conformance_all_vectors_match` (`normalize_conformance.json`, 31 vectors) | Confirmed |
| NFKC subset fold | `NFKCSubset.fold` (`NFKCSubset+Fold.swift:12`, internal) | `normalizer::fold` (`normalizer/fold.rs:7`) | Swift internal / Rust pub | Swift internal enum static / Rust pub free fn: visibility differs; same fold table, used by `normalize` in both ports | `normalize_conformance.json` (through `normalize`) / `normalizer.rs` tests | Confirmed |
| Tokenizer | `Tokenizer` (`Tokenizer.swift:14`) | `tokenize` (`tokenizer.rs:17`) | both public | Swift enum-namespace static / Rust free fn: idiom | `fdc_conformance_test.rs::fdc_conformance_all_vectors_match` | Confirmed |
| Stemmer (Porter2/Snowball) | `Stemmer` (`Stemmer.swift:49`) | `stem` (`stemmer/stem.rs:18`) | both public | Swift enum-namespace static / Rust free fn: idiom. Swift also exposes `Stemmer.bundledReferenceCorpus()` (`Stemmer+ReferenceCorpus.swift:12`); Rust's test embeds the same `SnowballEnglish.json` directly | `fdc_conformance_test.rs::stemmer_conformance_snowball_corpus` | Confirmed |
| Compact signatures parse | `FDC.SignaturesFile` (private inner, `FDC+SignaturesFile.swift:10`) | `FdcSignatures` (`fdc_signatures.rs:46`) | Swift private / Rust public | Swift private inner struct of `FDC` / Rust pub helper struct; identical parse (compact membership form), visibility differs for crate wiring | `fdc_artifact_test.rs::artifact_carries_source_ownership_with_provenance_header` | Confirmed |
| Code grammar | `Code` (`Code.swift:28`) | `code` module: `is_well_formed` (`code.rs:30`), `integer_base` (`code.rs:68`), `MAX_EXTENSION_DIGITS` (`code.rs:19`) | Swift public enum / Rust free-fn module: idiom; `isWellFormed`/`integerBase`/`maxExtensionDigits` ↔ `is_well_formed`/`integer_base`/`MAX_EXTENSION_DIGITS`; Swift `Int?` ↔ Rust `Option<u32>` (idiom) | `CodeTests.swift` / `code_test.rs::*` (9 tests) | **Confirmed** |
| Source weights (seed) | `SourceWeights` (`CodeSignature.swift:13`) |none:| Swift public / Rust absent | Build-time editorial tooling: §7.1 signature assembly; invoked only when building the pinned `FDCSignatures.json` artifact, never on the runtime encode path. The Rust server loads the bundled artifact; it does not assemble signatures. | `CodeSignatureTests.swift` (Swift only) | **Exempt (build-time editorial tooling: Swift-only by design; Rust server loads bundled canon, does not assemble it)** |
| Code signature (seed) | `CodeSignature` (`CodeSignature.swift:24`) |none:| Swift public / Rust absent | Build-time editorial tooling: §7.1 signature assembly output type; never on the runtime encode path. | `CodeSignatureTests.swift` (Swift only) | **Exempt (build-time editorial tooling: Swift-only by design; Rust server loads bundled canon, does not assemble it)** |
| Signature assembler (seed) | `SignatureAssembler` (`CodeSignature.swift:33`) |none:| Swift public / Rust absent | Build-time editorial tooling: §7.1 merge-and-accumulate pass; never on the runtime encode path. | `CodeSignatureTests.swift` (Swift only) | **Exempt (build-time editorial tooling: Swift-only by design; Rust server loads bundled canon, does not assemble it)** |
| Lexicon builder (seed) | `LexiconBuilder` (`LexiconBuilder.swift:11`) |none:| Swift public / Rust absent | Build-time editorial tooling: constructs `Lexicon.json` from WordNet + Wikidata inputs; never on the runtime encode path. | `LexiconBuilderTests.swift` (Swift only) | **Exempt (build-time editorial tooling: Swift-only by design; Rust server loads bundled canon, does not assemble it)** |
| Article reduction (seed) | `LexRank` (`LexRank.swift:18`) |none:| Swift public / Rust absent | Build-time editorial tooling: §7.2 LexRank article reduction used when building corpus inputs for signature assembly; uses `SubstrateML`+`NaturalLanguage`; never on the runtime encode path. | `LexRankTests.swift` (Swift only) | **Exempt (build-time editorial tooling: Swift-only by design; Rust server loads bundled canon, does not assemble it)** |
| Novel-token cache | `NovelTokenCache` (`NovelTokenCache.swift:33`) | `NovelTokenCache` (`novel_token_cache.rs:74`) | both public | Swift `final class` with `NSLock` / Rust struct with `Mutex`: idiom; `record`/`count`/`poolSubmitThreshold` identical; Rust adds `new_noop`; process-wide singleton `sharedNovelCache` ↔ `SHARED_NOVEL_CACHE` (OnceLock); initialized when bundled artifacts load, with the real submitter only when `LATTICE_POOL_DIR` is set | `NovelTokenCacheTests.swift` (16 `@Test`, across its `PoolEntry`, `PoolSubmission`, `WordClass.poolTag` and `NovelTokenCache` suites) / `novel_token_cache.rs::tests::*` (14 `#[test]`) | **Confirmed (ported + test-bound)** |
| Novel-token record witness | `NovelTokenCache.watch(token:)` (`NovelTokenCache.swift:151`) / `wasRecorded(token:)` (`NovelTokenCache.swift:164`) | none | Swift public, compiled only under `#if DEBUG` / Rust absent | Swift-only test witness: `watch` registers a token, `wasRecorded` reports whether `record` saw it afterwards; no production caller. No Rust API exists for it | `WordClassRecordNovelTests.swift`, `WordClassSeedTests.swift` (Swift only) | **DRIFT (Swift-only, no Rust twin)** |
| Pool entry | `PoolEntry` (`PoolEntry.swift:9`) | `PoolEntry` (`novel_token_cache/pool_entry.rs:11`) | both public | identical shape (token/tag); JSON serialization identical (field names match) | `NovelTokenCacheTests.swift` / `novel_token_cache.rs::tests::*` | **Confirmed (ported + test-bound)** |
| Pool submission | `PoolSubmission` (`PoolSubmission.swift:8`) | `PoolSubmission` (`novel_token_cache/pool_submission.rs:10`) | both public | identical shape; snake_case JSON keys (`table_version`/`tagger_version`) verified in both ports (Swift `CodingKeys`, Rust field names) | `NovelTokenCacheTests.swift` / `novel_token_cache.rs::tests::pool_submission_json_round_trip_uses_snake_case_keys` | **Confirmed (ported + test-bound)** |
| Pool submitter type | `NovelTokenCache.Submitter` (`NovelTokenCache.swift:41`) | `Submitter` (`novel_token_cache/submitter.rs:8`) | both public | Swift `public typealias Submitter = @Sendable (PoolSubmission) -> Void` / Rust `type Submitter = Box<dyn Fn(PoolSubmission) + Send + Sync>`: idiom (fire-and-forget closure) | (structural: covered by `NovelTokenCache` tests) | Confirmed |
| Pool tag accessor | `WordClass.poolTag` (`WordClass+PoolTag.swift:7`) | `pool_tag(WordClass)` (`novel_token_cache/pool_tag.rs:9`) | Swift internal computed var / Rust pub fn | Swift extension var / Rust free fn: idiom; same mapping Noun→"NOUN", Verb→"VERB", Other→"OTHER" | `NovelTokenCacheTests.swift::WordClassPoolTagTests` / `novel_token_cache.rs::tests::pool_tag_*` | Confirmed |
| HMM novel-token tagger | `HMMTagger.tag` (`HMMTagger.swift:153`; `enum HMMTagger` at `HMMTagger.swift:68`) | `hmm_tag` (`word_class/hmm_tag.rs:14`) and `hmm_tag_with_choice` (`word_class/hmm_tag_with_choice.rs:16`) | Swift internal / Rust pub (module `word_class`, not re-exported at the crate root) | identical integer Viterbi over the shared `HMMTaggerModel.json`; tagger version `hmm-viterbi-3` (Swift internal `currentTaggerVersion`, Rust `HMM_VITERBI_VERSION`); `hmm_tag_with_choice` sends both choices to `hmm_tag` | `LatticeLanguageConformanceTests.swift` / `lattice_conformance_test.rs::tag_conformance_all_vectors_match` (`tag_conformance.json`, 28 vectors) | Confirmed |
| Novel-token tagger fallback | Default on every platform, Apple included: `LatticeLib.tagNovelToken(_:)` (`LatticeLib+NovelTokenTagging.swift:50`) → `HMMTagger.tag` (`HMMTagger.swift:153`). Apple `NLTagger`: only through the explicit `.nlTagger` choice, `tagNovelToken(_:tagger:)` (`LatticeLib+NovelTokenTagging.swift:76`) → `appleLexicalClass` (`LatticeLib+NovelTokenTagging.swift:172`). | Rust: `word_class::hmm_tag` called from `WordClassTableCache::word_class` (`word_class_table/word_class_table_cache_impl.rs:30`) for table-miss tokens; result recorded into `SHARED_NOVEL_CACHE`. | Swift Apple `NLTagger` branch: internal, behind `#if canImport(NaturalLanguage)`. HMM path: `HMMTagger.tag` (internal) / `hmm_tag` (pub), shared integer-Viterbi tables. | Cross-port contract: Swift-HMM == Rust-HMM (byte-identical, integer scoring) on every platform. Apple `NLTagger` is a different engine: legitimately diverges from HMM for some novel tokens, Apple-only by design (cookbook §2.2/§8). | `tag_conformance.json` (28 vectors incl. real English novel tokens: cross-port HMM gate). `fdc_conformance.json` (77 vectors; the Swift test encodes all 77 with `taggerChoice: .hmm`, so none is skipped on Apple). | **Confirmed (HMM wired, fixtures split)**; the `NLTagger` path is **Exempt (platform binding)** |
| Pool reducer | `PoolReducer` (`PoolReducer.swift:77`; `reduce(poolDirectory:tableArtifactURL:now:maxFiles:)` at `PoolReducer.swift:104`) | `pool_reducer::reduce` (`pool_reducer/reduce.rs:33`), re-exported as `pool_reduce` | both public | Swift enum namespace static / Rust free fn: idiom; identical merge semantics (lazy seed, version gate, dedup, noun/verb-only expansion, archive/quarantine, `maxFiles` / `max_files` cap on the first files by name); `now` injected for determinism (Swift `Date`, Rust `"YYYY-MM-DD"` string) | Swift: `PoolReducerTests.swift` (17; incl. `tableWriteReplacesArtifactWithoutWritingInPlace`) + `NovelTokenEffectivenessTests.swift` (9). Rust: `pool_reducer.rs::tests` (14; incl. `table_write_replaces_artifact_without_writing_in_place`, `atomic_table_write_failure_leaves_no_temp_file`, `atomic_temp_name_is_never_enumerated_as_a_pool_file` and `atomic_pool_file_write_failure_leaves_no_entry`) + `novel_token_effectiveness_test.rs` (6) + `pool_reducer_conflict_tests.rs` (6) + `word_class_version_reconcile_test.rs` (4) | **Confirmed** |
| Pool reduce result | `PoolReduceResult` (`PoolReduceResult.swift:8`) | `pool_reducer::PoolReduceResult` (`pool_reducer/pool_reduce_result.rs:7`) | both public | identical fields: consumed/quarantined/nouns_added(nounsAdded)/verbs_added(verbsAdded)/skipped + is_noop/isNoop; Swift camelCase / Rust snake_case: idiom | `PoolReducerTests.swift` / `pool_reducer.rs::tests::*` | **Confirmed** |
| Pool reducer error | `PoolReducerError` (`PoolReducerError.swift:8`) | `pool_reducer::PoolReducerError` (`pool_reducer/pool_reducer_error.rs:7`) | both public | identical 3-case error enum: tableReadFailed/TableReadFailed, tableWriteFailed/TableWriteFailed, poolDirectoryUnreadable/PoolDirectoryUnreadable; Swift associated String / Rust tuple variant: idiom | (structural, covered by error-path tests) | **Confirmed** |
| Writable-table load precedence | `WordClassTable.loadWithPrecedence()` (`WordClassTable+Loading.swift:90`), `loadWritable()` (`WordClassTable+Loading.swift:47`) | `load_with_precedence(&Path)` (`word_class_table/load_with_precedence.rs:20`), `load_writable_table(&Path)` (`word_class_table/load_writable_table.rs:9`), `BUNDLED_TABLE_JSON` (`word_class_table.rs:92`) | both public | writable artifact first, bundled fallback: cross-reload learning contract (§3.5); `WordClassTableCache` init uses `loadWithPrecedence` / `load_with_precedence`; the table_version check runs before either port loads the artifact (Swift in `loadWritable`, Rust in `seed_global_table`; Rust `load_with_precedence` itself does not check); `BUNDLED_TABLE_JSON` is compile-time bytes (Rust), `Bundle.module` resource (Swift) | `NovelTokenEffectivenessTests.swift` / `novel_token_effectiveness_test.rs` | **Confirmed** |
| Reduce seed-if-absent | `PoolReducer.seedWritableArtifactIfAbsent` (private, `PoolReducer.swift:323`) | `seed_writable_artifact_if_absent` (private, `pool_reducer/seed_writable_artifact_if_absent.rs:20`) | both internal | seeds writable artifact from bundled table when absent on first run; idempotent (a pre-existing file is then reconciled: left untouched when its table_version matches the bundled table, quarantined and reseeded when not, per the row below) | `NovelTokenEffectivenessTests.swift::seedIfAbsentCreatesArtifact` / `novel_token_effectiveness_test.rs::seed_if_absent_creates_artifact` | **Confirmed** |
| Writable-artifact reconcile | `PoolReducer.reconcileWritableArtifact(at:quarantineDirectory:)` (internal static, `PoolReducer.swift:278`) | `reconcile_writable_artifact(artifact, quarantine_dir)` (crate-internal, `pool_reducer/reconcile_writable_artifact.rs:14`) | both internal | when the writable artifact's `table_version` differs from the bundled table's: moves it into `quarantine/` (same move as merge rule 6) and writes a fresh bundled copy; learned tokens are not carried over (S-25). No-op when the artifact is absent or matches. Called by `loadWritable` (`WordClassTable+Loading.swift:57`) / `seed_global_table` (`word_class_table/seed_global_table.rs:16`) and by the reducer after its lazy seed (`PoolReducer.swift:116`; `pool_reducer/reduce.rs:46`) | Swift: `NovelTokenEffectivenessTests.swift::staleArtifactOnLoadPathIsQuarantinedAndBundledTableGoesLive`, `absentArtifactOnLoadPathWritesNothing`, `NovelTokenEffectivenessTests.swift::staleArtifactInIsolatedPoolIsQuarantinedUnderPoolDir`; `PoolReducerTests.swift::lazySeedQuarantinesStaleArtifactAndMergesIntoBundledCopy`, `gateAdmitsBundledVersionAndQuarantinesStaleSubmission`; `LiveTableSwapTests.swift::bundledTableVersionMatchesBundledBytesAndSurvivesStaleSeed`. Rust: `word_class_version_reconcile_test.rs::stale_artifact_on_load_path_is_quarantined_and_bundled_table_goes_live`, `absent_artifact_on_load_path_writes_nothing`, `bundled_table_version_matches_bundled_bytes_and_survives_stale_seed`, `stale_artifact_in_isolated_pool_is_quarantined_under_pool_dir`; `pool_reducer_conflict_tests.rs::lazy_seed_quarantines_stale_artifact_and_merges_into_bundled_copy`, `gate_admits_bundled_version_and_quarantines_stale_submission` | **Confirmed** |
| Novel-token tagger selector | `NovelTokenTaggerChoice` (`NovelTokenTaggerChoice.swift:23`) | `NovelTokenTaggerChoice` (`word_class/novel_token_tagger_choice.rs:21`) | both public / pub | identical 2-case enum (`hmm`/`Hmm`, `nlTagger`/`NlTagger`); Swift lowerCamel / Rust UpperCamel: idiom. HMM is the default in both ports: Swift has no `Default` member, but every parameterless Swift entry (`wordClass(_:)`, `BagBuilder.bag`, `FDC.encode`) uses `.hmm`; Rust has `impl Default` returning `Hmm` (`word_class/default_for_novel_token_tagger_choice.rs:5`). `NlTagger` case is a no-op in Rust (routes to HMM; Apple NaturalLanguage absent on server): behaviour parity: non-Apple path is identical. PersistenceKit carries an independent mirrored copy (`persistence_kit::NovelTokenTaggerChoice`); consumers bridge via a trivial switch. | `tag_conformance.json` (28 vectors: cross-port HMM gate includes table-miss novel tokens); `fdc_conformance.json` (77 vectors); `NovelTokenTaggerChoiceTests.swift` / `novel_token_tagger_choice_test.rs` | **Confirmed** |
| Production pool submitter | `NovelPoolSubmitter` (`NovelPoolSubmitter.swift:53`) | free functions `local_dir_submitter(dir, now)` (`novel_pool_submitter/local_dir_submitter.rs:22`), `default_submitter(now)` (`novel_pool_submitter/default_submitter.rs:17`), `default_pool_dir` (`novel_pool_submitter/default_pool_dir.rs:27`), `default_table_artifact` (`novel_pool_submitter/default_table_artifact.rs:17`), plus pub `apple_pool_directory` (`novel_pool_submitter/apple_pool_directory.rs:8`), `configured_pool_directory` (`novel_pool_submitter/configured_pool_directory.rs:7`), `CONFIGURATION_LATTICE_FOLDER` (`novel_pool_submitter.rs:71`), `POOL_FOLDER` (`novel_pool_submitter.rs:74`) | Swift public enum-namespace / Rust pub free functions | Swift wraps the operations as a caseless-enum namespace (`make(poolDirectory:now:)`, `makeDefault(now:)`, `poolDirectory()`, `tableArtifactURL()`); its path rules (`applePoolDirectory`, `configuredPoolDirectory`) are internal. The clock is injected at the factory in both ports; the writer never reads it, and the wall clock is supplied at the composition root (Swift `sharedNovelCache` in `LatticeLib+NovelCache.swift:23`, Rust `init_shared_cache` in `novel_token_cache/init_shared_cache.rs:19`). Rust exposes identical functionality as module-level free functions (no namespace type): sanctioned stateless-namespace idiom. Pool-dir resolution: `LATTICE_POOL_DIR` first in both; then Swift on Apple and Rust on macOS resolve the same `<Application Support>/com.mootx01.lattice/pool`; Swift non-Apple builds use `${XDG_DATA_HOME:-~/.local/share}/mootx01/lattice/pool`; Rust on Linux and Windows uses `<configuration directory>/lattice/pool` (SPEC § 7.1 default-directory table). Pool file names are identical in both ports: `pool_<13-digit epoch-ms>_<8 hex>.json` (SPEC § 7.1). Same fire-and-forget write-and-log contract, relative-directory refusal and 500-entry cap. | `NovelPoolSubmitterTests` (7) + `NovelPoolDirectoryPinTests` (4) + `NovelPoolFileNameTests` (6, all in `NovelPoolSubmitterTests.swift`) + `NovelPoolOptInGateTests.swift` (1) / `novel_pool_submitter.rs` tests (7; incl. `local_dir_submitter_writes_pool_file_atomically`) + `pool_file_name_test.rs` (6) + `pool_directory_pin_test.rs` (4) + `pool_submitter_path_guard_test.rs` (2) | **Confirmed (Swift namespace / Rust free-fn idiom)** |
| Content kind discriminant | `FDCContentKind` (`FDCContentKind.swift:5`) | `FdcContentKind` (`fdc_runtime/fdc_content_kind.rs:4`) | both public | Swift enum `.text`/`.code` / Rust enum `::Text`/`::Code`: idiomatic casing only; same two-case discriminant used by content-aware `encodeAnchor` overloads and `encode_anchor_for_content_no_record` | Used in `FDCRuntimeTests.swift` content-kind paths / `fdc_runtime.rs` content-kind dispatch | **Confirmed** |
| Code-language struct | `FDCCodeLanguage` (`FDCCodeLanguage.swift:6`) | `FdcCodeLanguage` (`fdc_code_language.rs:16`) | both public | Swift `struct` with `identifier`, `label`, `wikidataQID` (camelCase) / Rust `struct` with `identifier`, `label`, `wikidata_qid` (snake_case): idiomatic casing; same 13 pinned definitions and Q-IDs | `FDCCodeLanguage.swift` / `fdc_code_language.rs` definitions agree; exercised via `FDCRuntimeTests.swift` code-content paths | **Confirmed** |
| Code-language detector | `FDCCodeLanguageDetector.detect(in:)` (`FDCCodeLanguage.swift:117`) | `detect_code_language(text: &str)` (`fdc_code_language/detect_code_language.rs:5`) | Swift public enum static / Rust pub free fn: idiom | Same logic: fenced-hint priority → signal-phrase scoring → threshold ≥3, no-tie rule; returns `nil`/`None` for ambiguous or unrecognized input; 13 definitions, identical Q-IDs; Rust field `wikidata_qid` / Swift `wikidataQID`: naming only | `FDCCodeLanguageTests.swift` / `fdc_code_language_test.rs` (shared `fdc_code_language_conformance.json`, 15 vectors); also runtime `FDCRuntimeTests.swift` code-anchor paths / `fdc_runtime.rs` tests | **Confirmed** |
| Non-recording encode path | `FDC.encodeAnchor(_:recordNovel:)` (`FDCRuntime.swift:55`) / `FDC.encodeAnchor(_:contentKind:recordNovel:)` (`FDCRuntime.swift:63`) / `FDCMatcher.encodeAnchor(_:recordNovel:)` (`FDCMatcher.swift:555`) / `BagBuilder.bag(_:lexicon:keep:recordNovel:)` (`ConceptBag.swift:85`) / `LatticeLib.wordClass(_:recordNovel:)` (`WordClassTagger.swift:112`) | `Fdc::encode_anchor_no_record` (`fdc_runtime/fdc_impl.rs:40`) / `Fdc::encode_anchor_for_content_no_record` (`fdc_runtime/fdc_impl.rs:47`) / `FdcMatcher::encode_anchor_no_record` (`fdc_matcher/fdc_matcher_impl.rs:441`) / `build_bag_no_record` (`concept_bag/build_bag_no_record.rs:24`) / `build_encoder_bag_no_record` (`concept_bag/build_encoder_bag_no_record.rs:10`) / `word_class_no_record` free fn (`word_class_table/word_class_no_record.rs:11`) / `WordClassTableCache::word_class_no_record` method (`word_class_table/word_class_table_cache_impl.rs:64`) | both public | All no-record variants produce byte-identical results to their recording counterparts; only the `SHARED_NOVEL_CACHE.record` side effect is suppressed for novel tokens. Used by the GLK capture seam (`EncodeIntake`/`capture_with_mode`) to prevent user-memory content from leaking plaintext tokens to the pool pipeline. Table-resident tokens are never recorded regardless of the flag. | `FDCNoRecordTests.swift` / `fdc_no_record_test.rs`, `no_record_accumulation_test.rs` | **Confirmed** |
| Non-recording word-class entry (free fn) | `LatticeLib.wordClass(_:recordNovel:)` (`WordClassTagger.swift:112`) | `word_class_no_record(token: &str)` (`word_class_table/word_class_no_record.rs:11`) and `WordClassTableCache::word_class_no_record` method (`word_class_table/word_class_table_cache_impl.rs:64`) | Swift public / Rust public | Same fast path (verb-before-noun table lookup); novel tokens classified via HMM (Swift) / HMM (Rust) with SHARED_NOVEL_CACHE.record omitted. Result is byte-identical to the recording path. | `WordClassRecordNovelTests.swift` / `fdc_no_record_test.rs`, `no_record_accumulation_test.rs` | **Confirmed** |
| Q-ID taxonomic closure | `QIDClosure` (`QIDClosure.swift:31`): `ancestors(of:)` (`:44`), `neighbors(of:)` (`:83`), `qidInt(_:)` (`QIDClosure+Ordering.swift:25`), `isAvailable` (`QIDClosure.swift:67`), `dataVersion` (`QIDClosure.swift:72`) | `qid_closure` module: `ancestors` (`qid_closure/ancestors.rs:18`), `neighbors` (`qid_closure/neighbors.rs:35`), `qid_int` (`qid_closure/qid_int.rs:6`), `is_available` (`qid_closure/is_available.rs:6`), `data_version` (`qid_closure/data_version.rs:7`) | both public | Swift enum statics / Rust module free fns: idiom. The crate root re-exports only `ancestors`, `is_available` and `data_version` (as `qid_ancestors`, `qid_closure_is_available`, `qid_closure_data_version`); `neighbors` and `qid_int` are reached through the module. Same BFS, exclusion and numeric sort; `neighbors` returns `Set<String>` / `BTreeSet<String>` | `QIDClosureTests.swift` (13) / `qid_closure.rs::tests` (12) | **Confirmed** |
| Q-ID facts | `QIDFacts` (`QIDFacts.swift:17`): `label(for:)` (`:20`), `countryQID(for:)` (`:26`), `countryLabel(for:)` (`:33`), `qid(forPhrase:)` (`:44`), `isAvailable` (`:69`), `dataVersion` (`:72`) | `qid_facts` module: `label` (`qid_facts.rs:36`), `country_qid` (`:44`), `country_label` (`:52`), `qid_for_phrase` (`:84`), `is_available` (`:92`), `data_version` (`:97`) | Swift public / Rust pub module, not re-exported at the crate root | Swift enum statics returning `String?` / Rust free fns returning `Option<&'static str>`: idiom; same artifact, same multi-word phrase index with smallest-Q-ID collision rule | `QIDFactsTests.swift` (3) / `qid_facts.rs::tests` (3) | **Confirmed** |
| Label catalog and scorer | `FDC.labelSet(depth:language:)` (`FDC+LabelSet.swift:12`), `LatticeScoreResult` (`LatticeScoreResult.swift:19`) with `validate` (`:38`), `LatticeScorer` (`LatticeScoring.swift:6`) | `lattice_scoring::label_set` (`lattice_scoring.rs:31`), `LatticeScoreResult` (`lattice_scoring/lattice_score_result.rs:22`) with `validate` (`lattice_scoring/lattice_score_result_impl.rs:10`), `LatticeScorer` (`lattice_scoring/lattice_scorer.rs:6`) | both public (Rust module path, not re-exported) | Swift static on `FDC` extension / Rust module free fn; same catalog, validation, ordering and `fdc-score.v2` wire form (see "Label catalog and scorer surface") | `P10LatticeScoringTests.swift` (2) / `p10_lattice_scoring_tests.rs` (2) | Confirmed |

### Drift summary

One runtime DRIFT row remains: `NovelTokenCache.watch(token:)` /
`wasRecorded(token:)`, a Swift test witness compiled only in DEBUG builds, has
no Rust twin. Every other public Swift runtime concept has a Rust counterpart.
`FDC.encode(_:taggerChoice:)` has no `Fdc` façade twin; Rust offers tagger
choice at the bag and tagger layer, and every Rust path computes the `.hmm`
result the shared fixture pins (Tagger-choice encode row).

Rows added in v1.11.0: Tagger-choice encode, NFKC subset fold, Novel-token record
witness, HMM novel-token tagger, Q-ID taxonomic closure, Q-ID facts, and Label
catalog and scorer. Every file:line anchor was re-derived from the code, and
`WordClassTableCache` is recorded as public in both ports.

Six rows added in v1.3.0: `FDCContentKind`/`FdcContentKind`,
`FDCCodeLanguage`/`FdcCodeLanguage`, `FDCCodeLanguageDetector`/`detect_code_language`,
the non-recording encode path (four Swift overloads / five Rust functions), and
the non-recording `wordClass`/`word_class_no_record` free-fn pair.

Five rows added or updated in v1.4.0: `FDCSignatureSources`/`FdcSignatureSources` (new
row: source-owned signature map); "Signature matcher" row updated to list
`useHierarchicalResolution`/`use_hierarchical_resolution`, all Rust staged constructors,
and `maximumTiedWinnersForClassification`/`MAX_TIED_WINNERS_FOR_CLASSIFICATION`;
`FDCSemanticCandidate`/`FdcSemanticCandidate`, `FDCSemanticDecision`/`FdcSemanticDecision`,
and `FDCSemanticRanker.Metadata`/`FdcSemanticMetadata` added as explicit rows supplementing
the existing "Semantic micro-ranker" row.

`FDC.ancestors(of:)` / `Fdc::ancestors` (ancestor chain façade delegating to
`FDCFrame.ancestors` / `FdcFrame::ancestors`) is present in both ports and
confirmed, with direct tests on identical inputs: `FDCConformanceTests.fdcAncestorsFacadeDirect`
and `fdc_ancestors_facade_direct`. The shared fixture also compares its ancestor chains
in both ports (`allConformanceVectorsMatch` / `fdc_conformance_all_vectors_match`). Added as part of the semantic-fusion contract Decision B FDC provider migration:
consumers use the `FDC`/`Fdc` runtime façade rather than reaching into
`FDCFrame`/`FdcFrame` directly, and the decimal hierarchy math lives only in
LatticeLib (Gate 2).

`FDC.label(for:)` / `Fdc::label` (frame label lookup by code: every code
resolves to its own frame label) is present in both ports and test-bound.

Three rows that were previously marked DRIFT are now Confirmed:
`NovelTokenCache`, `PoolEntry`, and `PoolSubmission`. The Rust port
(`novel_token_cache.rs`) implements all three types with identical behavior:
accumulate-and-submit at exactly 50 entries, snake_case JSON wire format,
and a process-wide shared cache. The Swift `sharedNovelCache` is a lazy
`static let`, initialized on first access (`LatticeLib+NovelCache.swift:23`); the
Rust `SHARED_NOVEL_CACHE` is initialized when `fdc_runtime.rs` loads the
artifacts (`init_shared_cache`). Both ports are test-bound
(`NovelTokenCacheTests.swift`, 16 `@Test` / `novel_token_cache.rs::tests`,
14 `#[test]`).

Two new rows were added for concepts surfaced during the port:
`NovelTokenCache.Submitter` / `Submitter` (the fire-and-forget closure type
alias, Confirmed) and `WordClass.poolTag` / `pool_tag` (the Penn-tag accessor,
Confirmed).

The pool reducer is present in both ports: `PoolReducer` / `pool_reducer::reduce`,
`PoolReduceResult` / `pool_reducer::PoolReduceResult`, and `PoolReducerError` /
`pool_reducer::PoolReducerError`. This completes the novel-token learning loop:
the cookbook "Pool reducer" surface is shipped in both ports. Both ports are
test-bound (Swift 17 + 9 tests; Rust 15 + 6 + 6 + 4 tests, per the Pool reducer row).
The Rust artifact writes (the reconcile reseed, the seed-if-absent write and the
reduced write) and the Rust pool submission write go through one crate-visible
helper, `pool_reducer::write_atomic` (`pub(crate)`), which writes a temp file in the
destination's directory and renames it over the destination, matching Swift's
`.atomic` writes; a failed write removes its temp file.

Five concepts are correctly recorded as Exempt (build-time editorial tooling,
Swift-only by design): `SourceWeights`, `CodeSignature`, `SignatureAssembler`,
`LexiconBuilder`, and `LexRank`. The Rust server loads the bundled artifacts; it
does not assemble them.

One concept remains Exempt for platform-binding reasons: the Apple
`NaturalLanguage` novel-token fallback (platform-divergent by design,
contract-excluded per cookbook §2.2/§8).

## § 8: The providers product

The lattice classifier (SPEC § 11) lives in a second package beside `LatticeLib`:
the Swift package `swift/providers/` with library product and target `LatticeLibProviders`
(`swift/providers/Sources/LatticeLibProviders/`) and the Rust crate `lattice-lib-providers`
(`rust/providers/`, lib `lattice_lib_providers`). Swift depends on `LatticeLib`,
on ModelRuntimeKit and its `ModelRuntimeKitProviders` product (`CoreAIModelLoad`, the
Core AI load), and on Core AI. Rust depends on `model-runtime-kit`,
`model-runtime-kit-providers` and `onnx-runtime-lib`, and on the external crates
`tokenizers`, `ort`, `half`, `serde` and `serde_json`; it
does not depend on `lattice-lib`. Neither depends on any other kit. The `LatticeLib` product
and crate take on none of it. The Swift Core AI types (`LatticeClassifierFactory`,
`LatticeModelLoad`, `LatticeCoreAIModelLoad`, `LatticeClassifierRegistration`)
exist only where Core AI does (`#if os(macOS) && canImport(CoreAI)`).

| Concept | Swift (`LatticeLibProviders`) | Rust (`lattice-lib-providers`) |
|---|---|---|
| Architecture | `LatticeClassifierGraph.fgzArchitecture` = `fdc-lattice-gliclass-fgz-coreai` | `ONNX_LATTICE_CLASSIFIER_ARCHITECTURE` = `fdc-lattice-gliclass-onnx` (task kind `classification`) |
| Load label | `LatticeClassifierGraph.loadLabel` = `gliclass classifier` | `LATTICE_CLASSIFIER_LOAD_LABEL` = `gliclass classifier` |
| Graph | `LatticeClassifierGraph`: entrypoint `main`; `preferredUnit(for:) -> ModelComputeUnit?` (`fgzArchitecture` `.neuralEngine`, any other string nil) | none (no public type) |
| Shape | `LatticeClassifierShape` (`labelCapacity`, `sequenceLength`, `temperature`, `classTokenPooling`); `.pinned`: 14 labels, 1,024 tokens, temperature 1, average | `LatticeClassifierShape::FGZ_CLASSIFIER`: 14 labels, 1,024 tokens, temperature 1, `LatticeClassTokenPooling::Average` |
| Pooling mode | `LatticeClassTokenPooling` (`.first`, `.average`) | `LatticeClassTokenPooling` (`First`, `Average`) |
| Window | `LatticeClassifierWindow` (`ids`, `labelSpans`, `separator`) | `LatticeClassifierWindow` (`ids`, `label_spans`, `separator`) |
| Window scorer | protocol `LatticeWindowScorer` (`logits(for:)`, `unload()`) | trait `LatticeWindowScorer` (`logits(&mut self, &LatticeClassifierWindow, &AtomicBool) -> Result<Vec<f32>, RuntimeFailure>`) |
| Prompt | `LatticePromptEncoder` (`init(tokenizerURL:)`, `ids(labels:text:)`), `LatticePrompt` (`reservedMarkers`, `maximumWindows` = 32, `reservedMarker(in:)`, `windows(ids:specialMask:limit:)`, `window(_:labelCount:)`) | `prompt_ids`, `load_prompt_tokenizer`, `label_window`, `label_pool`, `classification_windows`, `reserved_marker`, `RESERVED_MARKERS` |
| Backend | `actor LatticeClassifierBackend` (`init(encoder:shape:scorer:)`, `maximumTextBytes` = 131,072) | `LatticeClassifierBackend::with_scorer(tokenizer, shape, scorer)` |
| Load step | `LatticeModelLoad` = `@Sendable (URL, ModelComputeUnit, String) async throws -> (model: AIModel, main: InferenceFunction)` | `LatticeModelLoad` = `Arc<dyn Fn(&ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> + Send + Sync>` |
| Factory | `LatticeClassifierFactory(modelURL:tokenizerURL:computeUnit:load:)`: accepts `fgzArchitecture` only; unit is `computeUnit ?? preferredUnit(for:)` | `LatticeClassifierFactory::onnx(LatticeModelLoad)` |
| Ladder load | `LatticeCoreAIModelLoad.onLadder(recordingIn: ModelPlacements = .shared) -> LatticeModelLoad` | none (no public ladder type; the ONNX load walks the ladder from the neural engine) |
| ONNX load | none | `onnx_lattice_factory() -> LatticeClassifierFactory`; `load_onnx_lattice_classifier(descriptor, record)`; `load_onnx_lattice_scorer(model, record)` |
| Host registration | `LatticeClassifierRegistration.fgzRegistration: ModelBackendRegistration` | `onnx_lattice_classifier_registration() -> BackendRegistration` |
| Diagnostics | none | env `MOOT_LATTICE_CLASSIFIER_DIAGNOSTICS`, any value (`var_os(..).is_some()`) |

Both backends serve `classify` only; `generate` is `unsupportedPackage` /
`UnsupportedPackage`.

**Swift ladder load and registration.**

- `LatticeCoreAIModelLoad.onLadder(recordingIn:)` loads through
  `CoreAIModelLoad.load` from the preferred unit down, with the `main` function
  load inside each rung's compile closure, and records each placement in
  `placements`. A model without a `main` function is `unavailableBackend` on that
  rung. A missing asset throws `RuntimeFailure.unavailableBackend` at once, on no
  unit.
- `LatticeClassifierRegistration.fgzRegistration` is named
  `fdc-lattice-gliclass-fgz-coreai` and matches only a descriptor whose architecture
  is `fdc-lattice-gliclass-fgz-coreai`: never `gliclass-coreai` or the Arctic
  members. Its load is `MootAIWire.backendLoader` (the listed assets are hashed
  again), the model and `tokenizer.json` locations taken from the descriptor's
  assets, then `LatticeClassifierFactory` on the ladder from `.neuralEngine`, the placement recorded under
  `gliclass classifier`. It throws `assetMismatch` when
  the model or tokenizer is not listed, then what the factory throws. The
  mootx01 `mootai` host collects it.
- The Swift scorer takes the graph's form (`LatticeWindowForm`) at load, only when
  the loaded `main` function's inputs and its one output match: Float16 `logits`
  `[C]`. Any other or extra output is refused as `assetMismatch` at load, not
  per call.

**Rust registration and load.**

- `onnx_lattice_classifier_registration()` is named `fdc-lattice-gliclass-onnx`
  and matches only classification packages of
  `ONNX_LATTICE_CLASSIFIER_ARCHITECTURE`. It loads through
  `mootai_wire::backend_loader` over `onnx_lattice_factory()`, a
  `LatticeClassifierFactory::onnx` over `load_onnx_lattice_classifier(descriptor,
  record)`, which needs the `.onnx` and `tokenizer.json` assets and reads them
  with `LatticeClassifierShape::FGZ_CLASSIFIER`.
- `load_onnx_lattice_scorer(model, record)` walks the ladder from the neural
  engine (NPU, GPU, then CPU) under the process's engine-refusal rule, and
  records the placement under `gliclass classifier`. NPU and GPU open with the
  default model cache directory and CPU opens without one. When that directory
  cannot be made, or its path is not UTF-8, NPU and GPU are absent
  (unavailable) on that rung with the directory's own error as the reason; CPU
  still loads. During a compile-ahead capture or a pinned walk, each NPU and
  GPU rung reads its compiled entry through
  `model_runtime_kit_providers::onnx_compiled_entry_from_default`: a `Missing`
  entry skips the rung and records it for compile, an `Unreadable` entry is
  tried as before, and the CPU rung has none. It refuses
  as `AssetMismatch` a graph whose input set is not exactly the five Float16
  inputs, or whose outputs are not exactly one Float16 `logits` of `[1, W]`
  with `W >= 14`.
- Each load writes one stderr line: its placement, `gliclass classifier:
  requested <unit>, loaded on <unit>` (with ` (fallback: <reason>)` when it fell
  back), or `gliclass classifier: every unit from neural-engine failed:
  <reason>` (the refusal, the failed rung's text, or the reasons no rung ran).

**Error order, Swift factory.** `unsupportedPackage` (not a classification
package of the architecture), then `assetMismatch` (model or tokenizer not
listed, or the tokenizer cannot be read), then what the load throws.

**Error order, Rust factory.** `UnsupportedPackage` (architecture or task kind),
then `validate_assets`, then the load: `AssetMismatch` (a missing or ambiguous
asset, a bad tokenizer, a graph ONNX Runtime refuses as missing or invalid, or
a graph that does not match the signature), `ResourceDenied` (the engine
refused under the engine-refusal rule), `UnavailableBackend` (every other rung
open failure, no rung to run, or ONNX Runtime cannot initialize).

**Error order, Swift `classify`.** `resourceDenied` (no labels, more than 14,
limit 0, more labels than the limit), `resourceDenied` (text over 131,072
bytes), `reservedMarker`, `resourceDenied` (no room beside the label block,
checked before the one-window case, or more than 32 windows),
`unavailableBackend` after unload, then per window task cancellation and
`inferenceFailed` for a bad logit row.

**Error order, Rust `classify`.** `Cancelled`, then `DeadlineExceeded`;
`ResourceDenied` (no labels, more than 14, limit 0, more labels than the limit);
`ResourceDenied` (text over 131,072 bytes); `ReservedMarker`; `ResourceDenied`
(no room beside the label block, checked before the one-window case, or more
than 32 windows); `UnavailableBackend` after unload; per window `Cancelled` and
`DeadlineExceeded`, and `InferenceFailed` for a bad logit row.

## Known divergences between this document and the code

Each open item below is text in this document that describes behaviour the
code does not have. The text stays, because it states the intended contract;
the code is what is open. File references are to `Sources/LatticeLib/`
(Swift) and `rust/src/` (Rust) in the LatticeLib package. BUG numbers are
shared with the specification's list; numbers that do not apply to this
document are absent. All items were found on 2026-10-14.

No divergence is open in this document. The specification's list carries the
one open item (BUG 10, the snapshot-date purge, which this package does not build).

---

*End of LatticeLib Interface.*
