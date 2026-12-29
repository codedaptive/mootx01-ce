---
title: LatticeLib Specification
version: 5.1.8
status: active
date: 2026-12-29
description: "Behavioral specification for LatticeLib: the FDC encoder, QID closure, and novel-token learning loop."
spec_type: lib
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/LATTICELIB_INTERFACE.md
  - docs/reference/FDC_ENCODER_CANONICAL.md
  - docs/engineering/FDC_ENCODER_COOKBOOK.md
purpose: |
  LatticeLib is the FDC (Frame-Directed Classification) encoder library.
  It turns a block of text or source code into an FDC decimal code via a
  pure string/bag pipeline, exposes the Q-ID taxonomic closure used by
  DrawerFingerprint, and drives a novel-token learning loop that improves
  the word-class table across the life of an estate process. This document
  defines the behavioral invariants, pipeline semantics, privacy boundary,
  and conformance contract the two ports (Swift and Rust) must uphold. API
  signatures are in LATTICELIB_INTERFACE.md.
---

# LatticeLib Specification

## Learned filing review contracts

Deterministic FDC capture and the existing encoder/lookup signatures remain
unchanged. LatticeLib adds a pure label catalog and injected scorer contract for
reviewing an existing filing. The `LatticeLib` product neither owns an estate nor
loads model weights or applies a classification change; the model that scores a
filing is the lattice classifier in LatticeLib's providers product (§ 11).

`FDC.labelSet(depth:language:)` and Rust `lattice_scoring::label_set` derive the
same ordered catalog from the pinned `FDCFrame.json` bytes. The implemented
language is `en` and supported integer-head depths are 1, 2 and 3; unsupported
inputs return nil/None. Three-digit ASCII codes exclude `000`; depth 1 keeps
heads ending `00`, depth 2 keeps heads ending `0`, and depth 3 keeps all eligible
heads. Label IDs are `fdc:<code>`, hierarchy paths include the code, and the
catalog identity includes frame version, depth, language and SHA-256 digest of
the pinned frame. Construction orders labels by label ID.

`LatticeScoreResult.validate` checks nonblank input, positive keep/work budget,
nonempty bounded score rows, unique known codes, finite scores and declared
label coverage. Sigmoid scores must be in [0,1]; logits must be finite. Invalid
output abstains with no returned scores. Valid output is scored only when all
catalog labels are covered and input is not truncated; otherwise it is partial.
Scores sort descending, with ties broken by label ID, and `keep` limits the
returned list. Coverage retains requested-label count, covered label IDs and
whether input was truncated. It does not claim evaluated source-span offsets.

A score result serializes to the same bytes in both ports (the `fdc-score.v2`
artifact): the keys are the Swift property names, so the
id fields are `packageID`, `providerRecipeID`, `catalogID`, `policyProfileID` and
`coverage.coveredLabelIDs`, and Rust renames its snake_case fields to them. Each
`rawScore` is in Swift `JSONEncoder`'s number form (`1`, `1e-05`, `1e-07`), which
GeniusLocusKit's Rust artifact encoder writes too; plain serde_json would print
`1.0`, `0.00001`, `1e-7`. So one score has one byte form and one digest in both
ports (shared fixture `P10-fdc-score-numbers.json`).
The `fdc-score.v1` kind is no longer accepted: a stored v1 result is re-scored.

Package, recipe, catalog and policy-profile identity travel with the result.
A score in [0,1] is not by itself calibrated, and thresholds belong to a named
filing profile. GLK's `RuntimeLatticeScorer` scores through the lattice
classifier (§ 11), which shares no engine, type or file with fact extraction.
GLK `reviewLatticeScores` reads current accepted suggestions;
`applyLatticeScores` validates current source/profile and performs an explicit
audited write. ARIA's review/apply consumer does not make a suggestion the stored
FDC code merely by displaying it.

It does not qualify general filing accuracy or transfer thresholds between profiles/languages.


## § 1: What this package is

LatticeLib is the classification engine at the base of the MOOTx01
substrate. Its primary output is an FDC (Frame-Directed Classification)
decimal code: a hierarchical UDC-based address that places a block of
text (or source code) into a named subject region of the bundled FDC
frame. Classification is a **pure local computation**: the library reads
pinned artifact files checked into the package bundle at build time and
never contacts any external service at runtime.

LatticeLib also ships:

- **QID closure**: the transitive P31/P279 (instance-of / subclass-of)
  ancestor closure of any Wikidata Q-ID, computed over a pinned offline
  snapshot of direct edges. Used by LocusKit's `DrawerFingerprint` to fill
  the `qidClosureHash` lattice-block slot.
- **Novel-token learning**: a fire-and-forget pool/reduce loop that
  accumulates tokens the static word-class table does not know, merges
  them into a writable artifact, and **live-swaps** the running tagger
  in-session without a process restart.
- **Code-language detection**: a rule-based detector that identifies the
  programming language of a fenced-code block or source snippet, returning
  a pinned Wikidata Q-ID to refine the FDC `005` anchor.

LatticeLib is a **Lib** (not a Kit): it owns no persistent connections,
no database state, and no lifecycle management. Its only durable output is
the writable word-class artifact it shares with the novel-token pool
reducer.

**Depends on** (no dependency on storage or network layers):

- Swift target `LatticeLib`: `MootProductIdentity`, `SubstrateKernel` and
  `SubstrateML`, all three library dependencies of the shipped target.
  - `SubstrateKernel` supplies the SHA-256 that `FDCSemanticRanker` checks
    its pinned model bytes against.
  - `MootProductIdentity` supplies the logging subsystem and the pool
    folder names (`NovelPoolSubmitter`, `PoolReducer`).
  - `SubstrateML` is used only by `LexRank` (`EigenvalueCentrality`).
    `LexRank` is public in the shipped target, so this is a library
    dependency, not a build-time-only one.
  - `LexRank` also imports Apple's `NaturalLanguage`, as does the opt-in
    `NLTagger` novel-token path; the label-catalog digest uses Apple's
    `CryptoKit`. Both are system frameworks.
- Rust crate `lattice-lib`: `substrate-kernel` (SHA-256 for the semantic
  ranker and the label-catalog digest) and `moot-product-identity` (pool
  folder names and base directories), plus the external crates `serde`,
  `serde_json` and `unicode-segmentation`. It carries no `SubstrateML`
  counterpart, because `LexRank` is not ported (the interface document's
  § 3, build-time surface).
- The providers (§ 11): the Swift package `LatticeLibProviders` takes
  `LatticeLib`, ModelRuntimeKit with its `ModelRuntimeKitProviders` product,
  and Core AI; the Rust crate `lattice-lib-providers` takes ModelRuntimeKit
  with its providers crate, OnnxRuntimeLib and the external crates its
  runtimes need, and not `lattice-lib`. They are kit-layer code kept in this package's folder, each
  a package of its own, so the `LatticeLib` package and crate depend on no
  kit. ModelRuntimeKit depends on no kit, so nothing cycles. Only a user who
  adds the providers takes on a model runtime.

**Consumed by:**

- Swift: EideticLib (FDC anchor encode), CorpusKit (FDC provider and
  ancestor chain), AriaMcpKit (`FDC.dataVersion` and
  `FDC.recalculationVersion` for FDC reclassification and estate
  diagnostics), NeuronKit (Autonomic Governor pool reduction), LocusKit
  (`DrawerFingerprint` Q-ID closure), GeniusLocusKit (capture seam, filing
  review, `QIDClosure` parent lookup in `EnrichmentStage`), and the apps and tools moot-mgr, mootx01,
  moot-math-speedtest (swift-bench) and seed-generator.
- Rust: EideticLib, CorpusKit providers, LocusKit, GeniusLocusKit (the
  runtime crate and the migrations crate), AriaMcpKit (`Fdc::data_version`,
  `Fdc::recalculation_version`, `FdcContentKind` and
  `lattice_scoring::label_set`), NeuronKit, moot-mgr
  and moot-math-speedtest (rust-bench).

## § 2: Scope

This specification defines:

- The five-step FDC encode pipeline and its properties (determinism,
  purity, artifact pinning).
- The content-aware classification path (FDC `005` anchor rule for code
  input; code-language refinement).
- The no-record privacy boundary for user-memory content.
- The novel-token learning loop: pool accumulation, pool file wire format,
  pool reduction semantics, live-swap contract.
- The writable-artifact lifecycle (lazy seed, merge rules, version pinning).
- The QID closure contract (BFS, numeric sort, exclusion, memoization).
- The code-language detector contract (threshold, tie-break, pinned Q-IDs).
- Error behavior (nil returns, no throwing on the runtime path).
- The cross-port conformance contract (Swift == Rust scalar).
- The lattice classifier, the providers product's one model (§ 11).

This specification does NOT define:

- API signatures: those live in `LATTICELIB_INTERFACE.md`.
- The FDC frame structure or UDC hierarchy: the bundled `FDCFrame.json`
  artifact is the authoritative frame; its editorial rules live in
  `FDC_ENCODER_CANONICAL.md`.
- The FDC signatures build process (how `FDCSignatures.json` is assembled):
  `FDC_ENCODER_COOKBOOK.md` covers it.
- The Autonomic Governor that drives pool reduction: NeuronKit's spec
  owns that scheduling surface.
- Any storage or network layer: LatticeLib is stateless except for the
  pool-directory / writable-artifact filesystem pair.

## § 3: Position in the substrate

```
(Wikidata / WordNet / MASC corpus — build-time ETL only)
   ↓
 Bundled pinned artifacts (Lexicon.json, FDCFrame.json,
 FDCSignatures.json, WordClassTable.json, QIDClosureEdges.json,
 QIDFacts.json, FDCSemanticRanker.json/.bin, HMMTaggerModel.json)
   ↓
LatticeLib                 ← this package
   ↑
   ├── LatticeLibProviders  (the lattice classifier, § 11; kit layer, its
   │                         own package, also on ModelRuntimeKit; runs in
   │                         the mootai child)
   ├── EideticLib           (FDC.encode / encodeAnchor — FDC code + Q-ID anchor)
   ├── CorpusKitProviders   (FDCProvider — ancestor chain via FDC.ancestors)
   ├── LocusKit             (DrawerFingerprint qidClosureHash via QIDClosure)
   ├── GeniusLocusKit       (capture seam via the no-record encode, filing
   │                         review label catalog, QIDClosure parent lookup
   │                         in EnrichmentStage)
   ├── NeuronKit            (Autonomic Governor: PoolReducer.reduce + live swap)
   ├── AriaMcpKit           (FDC data and recalculation versions for
   │                         reclassification and estate diagnostics; Rust
   │                         also FdcContentKind and the filing-review label
   │                         catalog)
   └── apps and tools       (moot-mgr, mootx01, moot-math-speedtest,
                             seed-generator)
```

## § 4: Invariants

**I-1 (pure local classification):** every call to `FDC.encode`,
`FDC.encodeAnchor`, `QIDClosure.ancestors`, and `FDCCodeLanguageDetector.detect`
is a pure local computation over the bundled pinned artifacts. No network
call, no database I/O, no filesystem read beyond the writable word-class
artifact (and only then on the novel-token fast path). Classification is
synchronous, deterministic, and safe to call from any thread.

**I-2 (artifact pinning):** the bundled JSON and binary resources
(`Lexicon.json`, `FDCFrame.json`, `FDCSignatures.json`, `WordClassTable.json`,
`QIDClosureEdges.json`, `QIDFacts.json`, `FDCSemanticRanker.json/.bin`,
`HMMTaggerModel.json`; the Swift bundle also carries `SnowballEnglish.json`,
the stemmer reference corpus) are checked in alongside the source and embedded at build time (Swift:
`Bundle.module`; Rust: `include_bytes!`). The runtime never fetches or
updates these artifacts; they change only when a new version of LatticeLib
ships. This ensures classification is reproducible across any machine with
the same build.

**I-3 (conformance contract: scalar equality):** the two ports are
conformance-bound: for every input in the shared fixture
`rust/tests/fixtures/fdc_conformance.json`, Swift-scalar and Rust-scalar
produce identical codes, ancestor chains, frame labels, and semantic
decisions. Conformance is enforced by both test suites reading the SAME
fixture file. The four-way Metal/BLAS/NEON matrix does not apply: FDC is
a pure string/bag computation with no vector dimension.
Each `fdc_conformance.json` vector carries an `input` and its expected
`code`, plus `concept_qid` (the anchor Q-ID, absent when nil), `ancestors`
(always an array) and `label` (the frame label, absent when nil). Both
ports compare all four fields (`code`, `concept_qid`, `ancestors`, `label`)
for every vector. Semantic candidates and decisions are pinned by the separate
shared fixture `fdc_semantic_conformance.json` (12 vectors), and the
code-language detector by `fdc_code_language_conformance.json` (15 vectors).

**I-4 (HMM is the cross-port baseline for novel tokens):** the
parameterless `LatticeLib.wordClass(_:)` and all Rust `word_class`
functions always use the deterministic HMM/Viterbi tagger for tokens absent
from the static table, on ALL platforms including Apple. Apple's
`NLTagger` is opt-in only, activated exclusively by the
`wordClass(_:tagger: .nlTagger)` overload when the estate is explicitly
configured for it. Only the HMM novel-token path is cross-port bound;
the NLTagger path is Apple-only and is explicitly excluded from the
conformance contract (cookbook §2.2/§8).

**I-5 (nothing records unless asked by name):** no LatticeLib entry point
records a novel token unless the caller asks for it by name. In Swift each
function that can record takes `recordNovel: Bool = false` (`FDC.encodeAnchor`,
`FDCMatcher.encodeAnchor`, `BagBuilder.bag`, `LatticeLib.wordClass` and its
tagger overload); `FDC.encode`, `FDCMatcher.encode` and `bag(taggerChoice:)`
never record and take no flag. In Rust the plain name is the one
non-recording implementation, no `_no_record` name exists, and a
`_recording_novel` form exists only where a caller or a test records
(`Fdc::encode_anchor_recording_novel`, called by EideticLib's
`lookup_recording_novel`). Every Swift function that some caller or test calls
with `recordNovel: true` has a Rust `_recording_novel` twin, and no other
function has one. The tag result is byte-identical with or without recording;
only the pool accumulation side effect differs. So plaintext tokens from user
memory content reach the pool pipeline or the writable artifact only through a
caller that named the recording form (ADR 0263).

**I-6 (word-class table version is pinned):** the `table_version` field
in `WordClassTable.json` is the bundled table's version. Pool submissions
carrying a different version are quarantined by the pool reducer. The
merged (writable) artifact carries the SAME `table_version` as the bundled
table: learning extends the noun/verb sets, it does not bump the version.
The in-process `WordClassTableCache.version` / `table_version()` swap
counter is a separate monotonic per-process counter, not `table_version`.

**I-7 (no data corruption on empty pool):** `PoolReducer.reduce` /
`pool_reduce` is idempotent. An empty pool directory → zero files
consumed → no artifact write → `isNoop == true`. Safe to call on every
governor tick. The one write an empty pool can cause is the lazy seed
(§ 7.2): on the first call, when the writable artifact does not exist yet,
the reducer creates it from the bundled table before it scans the pool.

## § 5: The FDC encode pipeline

Classification proceeds in five deterministic steps for text input. Code
input is short-circuited before Step 1 (§ 5.6).

### Step 1: Word-class tagging

Each token produced by the tokenizer is classified as `.noun`, `.verb`, or
`.other`. Two paths:

1. **Fast path (table-resident tokens):** the LIVE process-global
   `WordClassTableCache` snapshot is checked, verb set first then noun set.
   Constant time, no tagger invoked. A token in both sets resolves to
   `.verb` (the ordering guarantee).

2. **Novel-token path (table miss):** the deterministic HMM/Viterbi tagger
   (`HMMTagger.tag` / `hmm_tag`) classifies the lowercased token. Weights
   are trained on hapax legomena from the MASC 3.0.0 Penn Treebank
   (cookbook §2.2, §8). Only when the caller asked to record
   (`recordNovel: true` in Swift, a `_recording_novel` form in Rust; I-5) is the
   result accumulated into `NovelTokenCache` toward eventual pool
   submission.

The word-class table is LIVE-SWAPPABLE in-process (§ 7 Novel-token
learning). A post-reduce live swap makes previously-novel tokens table-
resident without a process restart.

### Step 2: Normalization and stemming

Each token is Unicode-case-folded (`Normalizer.normalize`) and then
Porter2/Snowball-stemmed (`Stemmer.stem`). The stemmed form is the lookup
key for the canonicalization lexicon.

### Step 3: Lexicon canonicalization

The stemmed key is looked up in the `CanonicalizationLexicon`
(`stem(normalize(token)) -> conceptID`). A **hit** returns the concept's
Wikidata Q-ID or WordNet identifier (the bag key). A **miss** keeps the
stemmed surface form as the bag key. Concept keys are Q-ID strings
(starting with `"Q"`); surface keys are bare stemmed tokens.

**Q-ID relaxation (cookbook §3.2):** tokens that resolve to a Q-ID concept
are retained in the bag even if the word-class tagger returns `.other`.
This recovers named entities the POS tagger mislabels or drops, using only
the pinned lexicon: deterministic across platforms.

### Step 4: Bag scoring

The concept bag (`conceptID | surfaceForm -> count`) is scored against each
FDC code's signature (`FDCSignatures.json`). Scoring mode is IDF at
runtime (`FDCMatcher` initialized with `.idf`): IDF-weighted overlap
penalizes terms common across many signatures and rewards distinctive ones.
The `stopThreshold` (1) gates frame descent: any code with at least one
matching term is a candidate.

#### Build-time term ids and source-signature terms

`FDCMatcher` interns signature (recall-set) terms only, in both ports. A
source-signature term (label, alias, title or article) that no code's
signature carries gets no term id. It is dropped from the source-owned tables
and from the own-idf document frequency, and it gives no source or alias
evidence. The shipped loaders fold every source term into the signature set
(`FDC.flattenSignatures` in Swift, `FdcSignatures::flatten` in Rust), so the
shipped runtime is unaffected. The rule matters only to a direct
`FDCMatcher.init` caller that passes a source term its signatures do not carry.

Input terms MUST be NFC in both ports. Term ids are assigned in ascending
order: Rust compares the UTF-8 bytes and Swift compares `String` values. The
two orders agree only for NFC terms. Swift `String` equality follows canonical
equivalence while Rust compares bytes, so a canonically equivalent but
byte-different term matches in Swift and misses in Rust. Nothing normalises
terms at build time; the requirement falls on the caller. The shared fixture
`rust/tests/fixtures/fdc_matcher_build_parity.json` gates the build tables in
both ports (see § 10).

### Step 5: Frame descent

Starting from the highest-scoring region, the matcher descends the decimal
frame to the most specific code with supported evidence (score ≥
`stopThreshold`). The decimal hierarchy is purely structural: ancestry is
derived from the decimal string, not stored. `FDCFrame.ancestors(of:)` /
`FdcFrame::ancestors` walk the prefix chain. Descent terminates at the
most-specific code whose score meets the threshold.

The semantic micro-ranker (`FDCSemanticRanker`) provides confidence-gated
hierarchy evidence (`FDCSemanticDecision`) that classifier v4.2 uses
together with the bag score to resolve ambiguous within-region placements.

### 5.6: Code-content anchor rule

When `contentKind == .code` (or when the bag encoder produces `005` from
text and the code-language detector recognizes the input), classification
short-circuits: the FDC code is always `"005"` and the conceptQID is the
pinned Wikidata Q-ID of the detected programming language (or `nil` if the
language is unrecognized). The bag/signature pipeline is not invoked for
code content.

## § 6: Code-language detection

`FDCCodeLanguageDetector.detect(in:)` / `detect_code_language(text)` is a
two-phase local detector:

1. **Fenced-hint phase:** the first fenced-code-block marker in `text`
   (opening `` ``` `` or `~~~` line) is parsed. If the fence token matches
   a known alias (e.g. `"rust"`, `"python"`, `"swift"`), the associated
   language is returned immediately. If the token is a known operational
   alias (`"bash"`, `"sh"`, `"console"`, etc.) `nil` is returned without
   proceeding to the signal phase. Unknown or absent fence → proceed.

2. **Signal-phrase phase:** each of 13 language definitions is scored by
   counting how many of its signal phrases appear (case-insensitively) in
   `text`, weighted by phrase weight. A language is returned only when:
   (a) the maximum score is ≥ 3, AND (b) exactly one language achieves the
   maximum (no tie). Otherwise `nil` is returned.

The 13 recognized languages and their pinned Q-IDs are: Objective-C
(Q188531), TypeScript (Q978185), JavaScript (Q2005), Swift (Q17118377),
Rust (Q575650), Python (Q28865), Kotlin (Q3816639), Go (Q37227), Ruby
(Q161053), C# (Q2370), C++ (Q2407), C (Q15777), Java (Q251).

The detector is byte-identical across both ports. It is a pure function:
no state, no caching, deterministic given the same input.

## § 7: Novel-token learning loop

The novel-token learning loop is designed for **near-realtime, in-session**
learning: a token first seen at runtime can become table-resident in the
running process without a restart.

### 7.1: Pool accumulation

When the HMM classifies a novel token on a call that asked to record (I-5),
`NovelTokenCache.record(token:wordClass:)` / `SHARED_NOVEL_CACHE.record` is
called. The cache accumulates up to `POOL_SUBMIT_THRESHOLD` (50) entries.
When the threshold is reached the cache drains via the injected `Submitter`
closure (fire-and-forget): a `PoolSubmission` is serialized to a dated JSON
file in the pool directory using the wire format (cookbook §2.3):

- File name: `pool_<13-digit epoch-ms>_<8 hex>.json`. The epoch-ms part is
  the write time, floored and zero-padded to 13 digits (pre-epoch clamps to
  0; ceiling 9999999999999); the 8 hex digits are lowercase random, drawn per
  write. Lexicographic order = chronological order to the millisecond, in
  both ports. The writer never reads the clock; the wall clock is supplied
  at the composition root. Swift files named under the earlier ISO8601 form
  (`pool_2026-...`) sort after every epoch-named file; this affects only
  un-reduced legacy files on a host that opted in to pool submission
  (`LATTICE_POOL_DIR`), which are archived once reduced.
- Fields: `table_version`, `platform`, `tagger_version`,
  `entries: [{token, tag}]`. Tag values are uppercase Penn form:
  `"NOUN"`, `"VERB"`, `"OTHER"`.

The production submitter (`NovelPoolSubmitter.makeDefault(now:)` /
`default_submitter(now)`) writes to the pool directory resolved from
`LATTICE_POOL_DIR` env var, or the platform default given in the table
below. Each pool file is written atomically in both ports: Swift with
`.atomic`, Rust by renaming a same-directory temp file into place through the
helper shared with the table writes. A reader never sees a partial submission.

The platform defaults, per port (`NovelPoolSubmitter.poolDirectory()` /
`default_pool_dir()`; a non-empty `LATTICE_POOL_DIR` overrides all of them):

| Platform | Swift | Rust |
|---|---|---|
| Apple (Swift) / macOS (Rust) | `<Application Support>/com.mootx01.lattice/pool` | the same directory |
| Swift non-Apple build | `${XDG_DATA_HOME:-~/.local/share}/mootx01/lattice/pool` | — |
| Linux, Windows | — (no Swift target) | `<configuration directory>/lattice/pool`, where the configuration directory is the product identity's (`${XDG_DATA_HOME:-~/.local/share}/mootx01` on Linux, `%LOCALAPPDATA%\com.mootx01.ce` on Windows) |

`com.mootx01.lattice` is the product identity's lattice folder
(`MootProductIdentity.Storage.latticeFolder` / `storage::LATTICE_FOLDER`).
The two ports resolve the same pool on a Mac, so both reduce into one
writable `WordClassTable.json`. The writable artifact is `WordClassTable.json`
in the pool directory's parent.

**Pool submission is opt-in, in both ports.** The process-wide cache
(Swift `LatticeLib.sharedNovelCache`, Rust `SHARED_NOVEL_CACHE`) installs the
real file-writing submitter only when `LATTICE_POOL_DIR` is set to a non-empty
path when the cache is first initialized. When it is unset, the shared cache
uses a no-op submitter: drained batches are discarded and no pool file is
written, so plaintext tokens never land in the platform default directory
unconfigured. Because the gate requires `LATTICE_POOL_DIR`, the shared cache
in practice writes only to that directory; the platform defaults above are
what `poolDirectory()` / `default_pool_dir()` and
`tableArtifactURL()` / `default_table_artifact()` return to the reducer's
trigger host, and what a caller of `makeDefault(now:)` /
`default_submitter(now)` gets. Rust `default_submitter(now)` also returns
the no-op submitter when the resolved directory is not absolute: either the
home lookup failed, or `LATTICE_POOL_DIR` is set to a relative path, which
`default_pool_dir()` returns as given. Both ports' writers refuse a
relative pool directory.

**Pool cap.** The writer counts the entries already in the pool directory and,
at 500 or more, discards the new submission with a log line until the reducer
drains the pool (Swift `NovelPoolSubmitter.maxPoolFiles`, Rust
`MAX_POOL_FILES`). The count includes the reducer's `archive/` and
`quarantine/` subdirectories. Entries whose names
start with `.` (such as a leftover atomic-write temp file
`.<dest>.tmp-<pid>-<n>`) do not count in either port. On Apple platforms,
Swift also skips entries carrying the hidden file flag, which Rust counts;
neither port writes such an entry. Submission stays fire-and-forget: no retry,
no error surfaced.

### 7.2: Pool reduction

`PoolReducer.reduce(poolDirectory:tableArtifactURL:now:maxFiles:)` /
`pool_reduce(pool_dir, table_artifact, now, max_files)` consumes the
`pool_*.json` files in `poolDirectory` and merges qualifying novel tokens
into the writable word-class artifact. The reducer is **idempotent** and
**no-op-safe** (empty pool → no merge write).

**Bounded drain:** one run consumes at most `maxFiles` / `max_files` files,
the first by file name (the ordering of merge rule 2 below). A larger backlog drains over
successive runs, which keeps a governor tick bounded. Pass `Int.max` /
`usize::MAX` to drain the whole pool in one pass. `now` is injected for
determinism: Swift takes a `Date` and writes it as a `YYYY-MM-DD`
`snapshot_date`; Rust takes that `YYYY-MM-DD` string directly.

**Lazy seed:** if the writable artifact does not exist (first run), it is
created by copying the bundled pristine `WordClassTable.json` before any
merging occurs. A pre-existing writable artifact stamped with the bundled
table's `table_version` (it carries prior merged tokens) is left untouched.
A pre-existing artifact stamped with another `table_version` is reconciled
first, after the seed step: it is moved to `poolDirectory/quarantine/` (as
merge rule 6 does for an invalid file) and replaced by a fresh copy of the
bundled table. Its learned tokens are not carried over: they were accepted
under the old version, and they are purged per FDC_ENCODER_CANONICAL § 2 and
relearned on next encounter. A freshly seeded artifact carries the bundled
version, so it is never quarantined.

**Merge rules:**

1. Version gate: pool file `table_version` must equal the bundled table's
   version (never the writable artifact's). Mismatch → quarantined to
   `poolDirectory/quarantine/`.
2. Dedup / conflict resolution: run-global **first-occurrence-wins** per
   lowercased token. Files are processed in lexicographic (= chronological,
   by the epoch-ms prefix) order by file name; entries within a file are processed in declaration
   order. The first occurrence fixes the tag; any later occurrence of the
   same token (even with a different tag) is skipped.
3. Table-resident tokens skipped: a token already in the noun or verb set
   (bundled or previously merged) is never reclassified.
4. Only `NOUN` and `VERB` tags extend the table; `OTHER` entries are
   skipped.
5. Frequency threshold: 1, any single qualified observation merges.
6. Consumed files are archived to `poolDirectory/archive/`. Invalid files
   (malformed JSON or version mismatch) are quarantined.

### 7.3: Live swap

After a non-noop reduce, the process **live-swaps** the running word-class
table holder. The swap is a single locked publish of a new immutable
`WordClassTableCache` snapshot plus a monotonic version-counter bump.
Readers copy the whole snapshot out under the lock and test membership
outside it: no torn reads. The previously-novel token is table-resident
in the RUNNING process on the very next `wordClass` call, without a restart.

**Lifecycle on process start:** `seed_global_table` / `loadWithPrecedence`
checks the writable artifact path first. Before the artifact is loaded, its
`table_version` is checked against the bundled table's, the same check the
reducer's lazy seed makes (§ 7.2). An artifact stamped with another version is
moved to the pool's `quarantine/` directory and replaced by a fresh copy of the
bundled table; its learned tokens are not carried over. Swift runs this inside
`loadWritable`, with the configured pool directory's `quarantine/`. Rust
`seed_global_table(artifact_path, quarantine_dir)` is called by the runtime with
the default artifact and the default pool directory's `quarantine/`. A matching
artifact is loaded in place of the bundled table (cross-reload learning). The
`table_version` value is taken from the bundled table and used to gate future
pool submissions regardless of which artifact was loaded: both ports stamp
submissions with the bundled table's version.

**Post-reduce swap:** `WordClassTableCache.reload(fromArtifact:)` (Swift) and
`swap_global_table_from_precedence` (Rust) add no version check of their own.
The reducer has already reconciled that artifact before the swap reads it.
Swift's `reloadFromPrecedence` goes through `loadWritable`, so it is checked too.

## § 8: QID closure

`QIDClosure.ancestors(of:)` / `qid_closure::ancestors` returns the **full
transitive** P31/P279 ancestor closure of a Wikidata Q-ID, over the pinned
`QIDClosureEdges.json` direct-edge graph (38,761 nodes, built offline by
the Q-ID closure ETL). The runtime never re-queries Wikidata.

**Properties:**
- The queried Q-ID itself is EXCLUDED from the result.
- Results are sorted numerically by the integer part of the Q-ID
  (`"Q146" < "Q1084" < "Q25265"`).
- Results are memoized per distinct Q-ID for the life of the process.
- An empty, unknown, or unavailable Q-ID returns `[]`/`vec![]`.
- BFS over direct edges; the closure is computed locally on load.

Both ports produce byte-identical results for every Q-ID. Consumed by
LocusKit's `DrawerFingerprint` to fill the `qidClosureHash` slot (the
`FNV.hash16` of the sorted, `"|"`-joined closure string).

**Direct adjacency:** `QIDClosure.neighbors(of:)` / `qid_closure::neighbors`
returns the DIRECT neighbours of a Q-ID over the same pinned edges in both
directions: its direct P31/P279 parents plus every Q-ID that lists it as a
direct parent (its children, from a reverse index built once per process).
The queried Q-ID is never in its own set; an empty, unknown, or unavailable
Q-ID returns the empty set. Swift returns `Set<String>`, Rust an ordered
`BTreeSet<String>`. `QIDClosure.qidInt(_:)` / `qid_closure::qid_int` returns
the integer part of a Q-ID (`"Q146"` → 146), or 0 when there is none. These
back SubstrateML's Wikidata adjacency provider for lattice distance.

### 8.1: QID facts

`QIDFacts` / `qid_facts` is a vendored, read-only Wikidata property subset for
the canon Q-ID universe, loaded once per process from the bundled
`QIDFacts.json` (fetched offline; the runtime never queries Wikidata):

- `label(for:)` / `label`: the English label, or nil/None.
- `countryQID(for:)` / `country_qid`: the P17 (country) Q-ID, or nil/None.
- `countryLabel(for:)` / `country_label`: the country's English label.
- `qid(forPhrase:)` / `qid_for_phrase`: the Q-ID whose MULTI-WORD English
  label equals the lowercase, single-space-joined phrase. A phrase without a
  space returns nil/None by design. When two Q-IDs share a lowercase label,
  the numerically smallest wins.
- `isAvailable` / `is_available`, `dataVersion` / `data_version`
  (`"0.0.0-unavailable"` when the artifact did not load).

An empty Q-ID returns nil/None. Both ports read the same artifact.

## § 9: Error behavior

The FDC runtime surface does not throw. Instead:

- `FDC.encode` returns `nil` for empty input or unavailable artifacts.
  Nonempty text without defensible subject evidence returns `"000"`.
- `FDC.encodeAnchor` returns `(nil, nil)` if artifacts are unavailable, and
  for empty or whitespace-only input.
- `FDC.ancestors(of:)` / `QIDClosure.ancestors(of:)` return `[]`/`vec![]`
  for unknown input or unavailable artifacts.
- `FDC.label(for:)` returns `nil` for unknown codes, empty input, or
  unavailable artifacts.
- `FDCCodeLanguageDetector.detect` returns `nil` when the language is
  unrecognized, ambiguous, or the input is an operational fence
  (`bash`, `sh`, etc.).

The pool reducer (`PoolReducer.reduce` / `pool_reduce`) throws /
returns `Result<_, PoolReducerError>` on filesystem errors
(`tableReadFailed`, `tableWriteFailed`, `poolDirectoryUnreadable`).
Build-time tooling (`LexiconBuilder.build`) throws on missing/unreadable
input: build-time-only.

## § 10: Conformance

Both ports (Swift and Rust) read the same shared fixture file:
`packages/libs/LatticeLib/rust/tests/fixtures/fdc_conformance.json`
(77 vectors). For every vector, the two ports must produce:

- Identical FDC code from `FDC.encode` / `Fdc::encode`.
- Identical `(code, conceptQID)` pair from `FDC.encodeAnchor` /
  `Fdc::encode_anchor`.
- Identical ancestor chain from `FDC.ancestors(of:)` / `Fdc::ancestors`.
- Identical semantic candidates and decisions.

The fixture is generated from, and checked against, the HMM novel-token
path. For every one of the 77 vectors on every platform, Apple included,
the Swift test (`FDCConformanceTests.allConformanceVectorsMatch`) compares
`FDC.encode(_:taggerChoice: .hmm)` with the fixture's `code`. It separately
calls `FDC.encodeAnchor(_:recordNovel: false)` and compares both the
returned code and anchor Q-ID with `code` and `concept_qid`, then derives
the ancestor chain through `FDC.ancestors(of:)` and frame label through
`FDC.label(for:)` from that anchor code and compares them with `ancestors`
and `label`. The Rust test `fdc_conformance_all_vectors_match` likewise
compares `Fdc::encode` with `code`, compares the code/Q-ID pair from
`Fdc::encode_anchor_no_record` with `code` and `concept_qid`, and compares
the ancestor chain and frame label derived from that code through
`Fdc::ancestors` and `Fdc::label`. No vector is skipped; the novel-token
path is always the HMM in both ports. The shared
`tag_conformance.json` fixture (28 vectors) gates the cross-port HMM tagger
(`HMMTagger.tag` == `hmm_tag`) independently, and `normalize_conformance.json`
(31 vectors) gates the normalizer.

The shared `rust/tests/fixtures/fdc_matcher_build_parity.json` fixture gates the
FDCMatcher build tables in both ports: `term_to_id`, `source_term_ids`, `own_df`
and the own idf, with Rust semantics as the contract. The Swift test is
`FDCMatcherBuildParityTests.buildMatchesFixture`; the Rust test is
`fdc_matcher_build_matches_shared_parity_fixture` in
`rust/src/fdc_matcher_build_tests.rs`.

The Snowball/Porter2 stemmer conformance is gated by
`rust/tests/fdc_conformance_test.rs::stemmer_conformance_snowball_corpus`.

## § 11: The lattice classifier

The lattice classifier is the model behind the learned filing review above: a
GLiClass classifier that scores a text against the filing catalog's labels. It
is one model with one purpose and one use. It shares no type, no file and no
loaded engine with any other model, FactExtractionKit's GLiClass finder members
included. It lives here, with the rest of the FDC code, so that anyone using
LatticeLib or LocusKit can score a filing without GeniusLocusKit or
FactExtractionKit (Bob, 2026-11-29; ADR 0002, the FDC classifier leaves FactExtractionKit).

**Where the code lives.** In this package's folder, as two packages of their
own: the Swift package `LatticeLibProviders` (`swift/providers/`; its library
product and target keep the name `LatticeLibProviders`, and its tests go with
it) and the Rust crate `lattice-lib-providers` (`rust/providers/`). The Swift
package depends on `LatticeLib`, on ModelRuntimeKit and its
`ModelRuntimeKitProviders` product (the Core AI compute ladder), and on Core AI.
The Rust crate depends on ModelRuntimeKit and its providers crate, on
OnnxRuntimeLib and on the external crates its runtimes need; it takes nothing
from `lattice-lib`. Neither depends on any other kit. That puts them at the kit layer: nothing at the library layer
depends on them, and the `LatticeLib` package and crate declare no kit, so a
user of LatticeLib alone takes on no model runtime (ADR 0010). They hold the
classifier's inference (loading its graph or encoder, its shape, scoring, and
the maximum across windows), its loader for the mootai child, and its
placement record. Both ports run one model, GLiClass Instruct Edge v1 (FGZ;
ADR 0033): Swift as a compiled Core AI graph, Rust as an ONNX graph on ONNX
Runtime (initialized through OnnxRuntimeLib). Neither port carries encoder code
of its own.

**Where it runs.** In the process's mootai child, as every model does
(MODELRUNTIMEKIT_SPEC § The mootai child). The providers supply the child's
host the loader for the lattice package. The product builds the lattice
package's descriptor (its identity, below) and registers this loader in the
mootai host with the other kits' loaders. A caller reaches the model through ModelRuntimeKit's
manager as a `ModelRuntimeBackend` that serves `classify` only. GeniusLocusKit's
`latticeScore` duty is the caller (GENIUSLOCUSKIT_SPEC), with its own batches
and its 14-label chunks (`RuntimeLatticeScorer`).

**Its identity.** The lattice package's descriptor names its own architecture:
`fdc-lattice-gliclass-fgz-coreai` in Swift, `fdc-lattice-gliclass-onnx` in Rust.
The architecture fixes the form and so the unit the load prefers, before the
graph is read: the Swift FGZ graph prefers the Neural Engine. The host routes
that architecture to this loader alone, and this loader loads nothing else. Its load label, the name its placement and its log line carry, is
`gliclass classifier`. The provider recipe is `gliclass-instruct-edge-fdc-filing-v1`
in both ports. Because the model is new, the derived package id changes once, so
the duty scores each drawer again (score reuse is keyed by package id; ADR-032
item 4, Drift).

**What the ports run.**

| | Swift | Rust |
|---|---|---|
| Model | FGZ, Core AI form (`FGZ-instruct-edge-fp16-coreai`) | FGZ, ONNX form (`FGZ-instruct-edge-fp16-onnx`) |
| Graph inputs | Float16 `input_hi`, `input_lo`, `attention_mask`, `segment_ids` [1, L] and `label_pool` [1, C, L] | Float16 `input_high`, `input_mid`, `input_low`, `attention_mask` [1, L] and `label_pool` [1, C, L] |
| Token id split | `id = hi * 256 + lo` (`TokenIDSplit.hiLo`) | `id = (high * 64 + mid) * 64 + low`, base 64 |
| Output | Float16 `logits` [C] | Float16 `logits` [1, W], W at least C |
| Labels per call (C) | 14 | 14 |
| Tokens (L) | 1,024 | 1,024 |
| Pooling, temperature | average class-token pooling, 1 | average class-token pooling, 1 |
| Compute unit | the Neural Engine preferred | the neural engine (NPU) preferred |
| Provider recipe | `gliclass-instruct-edge-fdc-filing-v1` | `gliclass-instruct-edge-fdc-filing-v1` |
| Label text sent | the catalog's `descriptiveText` | the catalog's `descriptiveText` |
| Across windows | maximum score | maximum score |

The ports differ only in how a token id reaches the graph and in the unit, which
each port's runtime decides; the model, labels, tokens, prompt and scores are
the same.

**How it scores.** Both ports follow these rules. Rust also checks cancellation
and the request deadline around every window; Swift leaves the deadline to the
manager and checks task cancellation per window.

- **Shape.** 14 labels over 1,024 tokens at temperature 1, with `average`
  pooling, in both ports. The graph carries its scorer and its text features
  inside it, so neither port reads a pooling, scorer or text-features field from
  a `config.json`.
- **Graph.** On load each port reads the graph's inputs and outputs and takes the
  form only when they are exactly the set in the table, at those types and
  shapes, with `logits` the only output. Any other set, an extra output, or Rust
  `logits` narrower than 14 columns, fails the load as `assetMismatch`. Rust reads the first C columns of `logits` and none
  after them.
- **Refusals.** No labels, more labels than the capacity or the request limit,
  or text over 131,072 UTF-8 bytes is `resourceDenied`. Source or label text
  holding exactly `<<LABEL>>`, `<<SEP>>`, `[CLS]` or `[SEP]` is `reservedMarker`,
  compared on Unicode scalars (bytes in Rust); plain `<<` is ordinary text. An
  unloaded backend is `unavailableBackend`, checked after the request is
  validated and windowed.
- **Prompt.** `[CLS]<<LABEL>>t1…<<LABEL>>tN<<SEP>>text[SEP]`, tokenized as the
  HF `tokenizer.json` does: special added tokens are split out of the raw text
  first, leftmost and then longest; `lstrip` / `rstrip` absorb the adjacent
  whitespace; then the NFC normalizer, the normalized added tokens and byte-level
  BPE. Swift reproduces the reference ids of `gliclass_prompt_ids_v1.json`
  against the tokenizer fixture `gliclass_tokenizer_v1.json`; Rust encodes with
  the `tokenizers` crate over the same file. LatticeLib carries its own copies.
- **Long input.** A prompt longer than the window limit is windowed. The limit is
  the sequence length. The label block and specials go into every window. The
  source ids are cut into slices of `capacity = length − overhead`, overlapping by
  `min(32, capacity / 4)`. More than 32 windows, or no room beside the label
  block, is `resourceDenied`. No room beside the label block includes a prompt
  with no source text whose label block and specials take the whole limit; it is
  checked before the one-window case.
- **Pooling.** A label's span is `[start, end)`: `start` is its `<<LABEL>>`
  position and `end` the next label's. The last label's `end` is the window's end
  and the text features come from position 0, inside the graph. A label's pool
  row weighs 1/(end − start) at every position of its span and 0 elsewhere; each
  port builds the rows and feeds them to the graph as `label_pool`.
- **Scores.** Each window's logit becomes `sigmoid(logit / temperature)`, and
  each label keeps its maximum over windows.

**Where it loads.** A load only moves down. Swift prefers the Neural Engine,
then the GPU, then the CPU, through ModelRuntimeKit's `CoreAIModelLoad`: the
engine rung runs under the process's engine guard, the graph's function load
inside the rung, and in a process whose engine refusal rule is wait an engine
refusal ends the load and a GPU rung after one is barred (MODELRUNTIMEKIT_SPEC
§ The compute ladder). Rust builds its ONNX Runtime session through
ModelRuntimeKit's walk (`walk_under_rule`) from the same preferred unit, through the NPU,
the GPU and the CPU, each rung registering OnnxRuntimeLib's provider lists for
its unit (MODELRUNTIMEKIT_SPEC § The compute ladder, **Rust ONNX sessions**).
During a compile-ahead capture or a pinned walk, each Rust NPU and GPU rung
reads its compiled entry through ModelRuntimeKit's `onnx_compiled_entry_from_default`: a
`Missing` entry skips the rung and records it for compile, an `Unreadable`
entry is tried as before, and the CPU rung has none.
In a process whose engine refusal rule is wait, an engine refusal ends the Rust
load as `ResourceDenied` and a GPU rung after one is barred, as in Swift.
Each fallback is recorded in ModelRuntimeKit's placement record and logged
once, as `gliclass classifier: requested <unit>, loaded on <unit>`, with
` (fallback: <reason>)` when it fell back.

**Its charge.** The classifier is charged the measured peak in the receipt
beside its model asset, `<asset file name>.export-receipt.json`, bound to the
asset by its location only (MODELRUNTIMEKIT_SPEC § Admission and lifetime). Swift
reads it beside the asset configured as `fact_extraction.classifier_coreai_asset`,
Rust beside `fact_extraction.classifier_onnx_asset`. A missing receipt is
`assetMismatch`; an invalid one, or a peak below the installed bytes,
`unsupportedPackage`; a peak past the process budget `resourceDenied`. The
classifier then stays off. `mootx01 models install` and `mootx01 upgrade`
install the port's FGZ form and set its key; Rust reads no
`classifier_safetensors` key. The Rust form installs as four files in one
folder, as an ONNX finder member does:

- the graph as `model.onnx`, the file the key names;
- its external weights file under the name the graph records, unchanged (for
  the handed FGZ form,
  `FGZ-instruct-edge-onnx-fp16-digits-c14-l1024-omega-0b4efe01-r5.weights`).
  ONNX Runtime finds the weights by that recorded name, so the weights file is
  never renamed, and the graph is never saved again to rename it, which would
  change its SHA-256 from the handed record's;
- the HF `tokenizer.json` the prompt is encoded over (Prompt, above), read from
  the folder of the file the key names; no other key names it;
- the receipt as `model.onnx.export-receipt.json`.

**Failures.** A failure at inference reaches the caller as the manager's
`RuntimeFailure.inferenceFailed`. That includes a window whose `logits` come
back with fewer values than the window's labels: each port counts them at every
call, beside the exact output check at load, so a short buffer fails the call
and never traps. A failed load keeps its typed reason: the
manager rethrows the `RuntimeFailure` the loader threw, unchanged.

**Proof.** The tests of the pinned path are here, with their vectors
unchanged. The Rust proofs, in the `lattice-lib-providers` crate:
`fdc_pools_maximum_probability_across_windows` (the window pooling; Swift twin
`LatticeClassifierBackendTests.fdcPoolsMaximumProbabilityAcrossWindows`),
`probability_is_sigmoid_of_max_window_logit_over_temperature`,
`onnx_factory_answers_only_the_onnx_architecture` (Swift twin
`LatticeClassifierFactoryTests.descriptorCheck`; a missing asset fails before any
rung is tried and records no placement), `windows_match_the_shared_vector`,
`prompt_ids_equal_the_hf_reference`, `fgz_classifier_shape_is_kept` (Swift twin
`LatticeClassifierBackendTests.pinnedShape`),
`lattice_load_line_logs_the_placement_or_the_failure` (the load line, above) and
`onnx_registration_serves_only_the_onnx_architecture` (Swift twin
`LatticeClassifierRegistrationTests.fgzRegistration`). Swift also proves that a
missing asset fails at once on no unit
(`LatticeCoreAIModelLoadTests.missingAssetFailsAtOnce`, integration group).
Each port proves the graph check (the exact input set and the one output,
`assetMismatch` otherwise) as a unit test, and runs its FGZ form on the shared prompt vector
`gliclass_prompt_ids_v1.json` against the lab's reference for that form: every
case gives the reference's decisions, and the largest gap is reported, not
gated (Swift `LatticeFGZCoreAILiveTests` on the Neural Engine and the GPU; Rust
`fgz_onnx_matches_reference` on the unit its ladder loaded, which also checks
that the load recorded that placement; integration group, skipped where the asset is absent, and
the Rust twin also where `ORT_DYLIB_PATH` is unset or empty). After their checks both FGZ live tests hold for
`MOOT_RECEIPT_HOLD_SECONDS`, re-scoring the reference windows so the lab's RAM sampler sees the loaded model; Swift
holds once per compute unit, Rust once after the reference loop. They read the variable through ModelRuntimeKit's
one parse (MODELRUNTIMEKIT_SPEC § Receipts beside a model asset, The hold: decimal seconds above 0 and at most 600; unset, empty, unparsable,
zero or above 600 is no hold). Both live tests sit in the providers packages, which already depend on
ModelRuntimeKit. In Swift, the `LatticeLibProvidersIntegrationTests` target adds the `ModelRuntimeKitTestSupport`
product of that package (`ReceiptHold.duration`); no library target gains a dependency. In Rust,
`lattice-lib-providers` enables ModelRuntimeKit's `test-seams` feature from its dev-dependencies
(`receipt_hold::duration`). The LatticeLib package itself depends on no kit, in either port. The
refusal codes are unchanged; the scores are FGZ's.

## Known divergences between this document and the code

Each item below is text in this document that describes behaviour the code
does not have. The text stays, because it states the intended contract; the
code is what is open. File references are to `Sources/LatticeLib/` (Swift) and
`rust/src/` (Rust) in the LatticeLib package. All items were found on
2026-10-14.

| # | Claim (§) | Swift | Rust |
|---|---|---|---|
| BUG 10 | `FDC_ENCODER_CANONICAL.md` § 2 (`:59`, `:63`): on a table update the device purges local accumulation that predates the new table's `snapshot_date`, and EideticLib purges on download. | No snapshot-date purge is built in this package. The in-process novel cache starts empty in every new process; a writable artifact stamped with another `table_version` is quarantined and reseeded (§ 7.3). | Same: no snapshot-date purge is built here. EideticLib owns the table download and has its own purge. |

BUG numbers are shared with the interface document's list; numbers that do
not apply to this document are absent from this table.

---

*End of LatticeLib Specification.*
