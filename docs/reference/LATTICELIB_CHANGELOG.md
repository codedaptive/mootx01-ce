# LATTICELIB changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from LATTICELIB_INTERFACE.md on 2026-11-13

### 2.0.5 -- 2026-11-09

agent-aa4bad238dbad6208 (LatticeLib)

### 2.0.4 — 2026-11-08

PATCH, kept in step with the specification (2.0.4). Section 5 test counts were recounted after removing tests that tested nothing or duplicated a stronger test: FDCRuntime 19→18, FDCMatcher 9→7, NovelTokenTaggerChoice 13→12, NovelPoolSubmitter file 17→15, and NovelPoolOptInGate 2→1. The pool submitter concordance counts were updated. No public-surface change.

### 2.0.3 — 2026-10-24

PATCH, kept in step with the specification (2.0.3). The Rust pool submission
write (`pool_*.json`, `novel_pool_submitter.rs` `write_submission`) is atomic,
matching Swift's `.atomic` (`NovelPoolSubmitter.swift`): it writes through
`pool_reducer::write_atomic`, the same `pub(crate)` helper the table writes use.
The temp name is `.<dest file name>.tmp-<pid>-<n>`, which never matches the
reducer's `pool_*.json` filter. Rust `move_file`'s cross-device fallback now logs
a read failure, matching Swift `PoolReducer.swift`'s logged move failures. No
public-surface change. R-14: no Swift twin test. Swift's atomicity is Foundation's
`.atomic` with a Foundation-owned temp whose name the Swift reducer's
`pool_*.json` filter (PoolReducer.swift:452) excludes, already asserted one file
per drain (`NovelPoolSubmitterTests.swift`). The new Rust
tests are `atomic_temp_name_is_never_enumerated_as_a_pool_file`,
`atomic_pool_file_write_failure_leaves_no_entry` and
`local_dir_submitter_writes_pool_file_atomically`. The § 5 inventory is recounted:
`novel_pool_submitter.rs` 6 to 7 and `pool_reducer.rs` 13 to 15.

### 2.0.2 — 2026-10-24

PATCH, kept in step with the specification (2.0.2). The Rust writes of the
writable table artifact (reconcile reseed, seed-if-absent, reduced write) are
atomic: a same-directory temp file renamed over the artifact, matching Swift's
`.atomic` (K-561). The § 5 inventory is recounted against the code in both ports
(K-562): the Swift target holds 30 suite files; `WordClassTableMutationTests` is
listed with no tests of its own (a `.serialized` parent suite); `pool_file_name_test.rs`
and `word_class_version_reconcile_test.rs` are listed; corrected counts for
`LiveTableSwapTests`, `NovelPoolSubmitterTests`, `NovelTokenEffectivenessTests`,
`PoolReducerTests`, `fdc_semantic_ranker.rs`, `pool_reducer_conflict_tests.rs` and
`pool_reducer.rs`; `pool_reducer.rs` anchors moved. New test pairs:
`table_write_replaces_artifact_without_writing_in_place` /
`tableWriteReplacesArtifactWithoutWritingInPlace`,
`stale_artifact_in_isolated_pool_is_quarantined_under_pool_dir` /
`staleArtifactInIsolatedPoolIsQuarantinedUnderPoolDir`, and the Rust-only
`atomic_table_write_failure_leaves_no_temp_file`. No public-surface change.

### 2.0.1 — 2026-10-24

PATCH, kept in step with the specification (2.0.1). § 5 test inventory: the Swift
target holds 29 suite files plus the `LatticeTestEnvironment.swift` helper, and
the paragraph names the per-process `LATTICE_POOL_DIR` isolation both ports
apply. No public-surface change.

### 2.0.0 — 2026-10-24

MAJOR, kept in step with the specification (2.0.0); the heaviest item sets the shared kit version (S-48).
- Public Swift factories change from `NovelPoolSubmitter.makeDefault()` to `NovelPoolSubmitter.makeDefault(now:)` and from `NovelPoolSubmitter.make(poolDirectory:)` to `NovelPoolSubmitter.make(poolDirectory:now:)`; both return `NovelTokenCache.Submitter`.
- Public Rust factories change from `default_submitter()` to `default_submitter(now)` and from `local_dir_submitter(dir)` to `local_dir_submitter(dir, now)`; `seed_global_table(artifact_path)` becomes `seed_global_table(artifact_path, quarantine_dir)`. Every existing call site for these changed Swift and Rust signatures stops compiling; no caller exists outside LatticeLib (checked when the signatures changed).
- SPEC § 7.1 redefines the pool file name from `pool_<epoch-ms>_<uuid>.json` to `pool_<13-digit epoch-ms>_<8 hex>.json`, with epoch-ms floored and clamped to [0, 9999999999999].
- INTERFACE merge rule 3 drops the ISO8601 prefix alternative; the epoch-ms prefix orders submissions.
- The S-25 quarantine (booked PATCH by S-25) and fixture-parity change (`concept_qid`, `ancestors`, `label`) ride in the same 2.0.0 release.
- Twelve Swift/Rust test pairs now share snake-cased names (R-14/K-546): six pool-file-name vectors, five version-gate/reconcile tests and the direct FDC ancestor façade test; interface citations follow the renamed tests.

### 1.12.4 — 2026-10-24

PATCH, kept in step with the specification (1.12.4).
- `NovelPoolSubmitter.make(poolDirectory:now:)` / `makeDefault(now:)` and `local_dir_submitter(dir, now)` / `default_submitter(now)` take the clock; pool files are named `pool_<13-digit epoch-ms>_<8 hex>.json`.
- `seed_global_table(artifact_path, quarantine_dir)` gains the quarantine directory; the Swift load path and both reducers quarantine and reseed a writable artifact whose `table_version` differs from the bundled one; `makeNovelCache(submitter:)` stamps the bundled version.
- The fixture comparison and direct `ancestors` tests are cited by name; the BUG 2, 4, 5, 7 and 9 divergence rows and the BUG 7 note are removed.

### 1.12.3 — 2026-10-24

Performance PATCH: Swift semantic-ranker bulk little-endian decode; public contract unchanged; § 5 counts 8 `FDCSemanticRankerTests` tests, including real-bundle equivalence, little-endian layout, and malformed-layout rejection.

### 1.12.2 — 2026-10-24

The § 5 Rust test inventory describes the single `main` test program and the
`tests/serial` lock, and counts 4 tests in `live_table_swap_test.rs`.
No change to the public surface.

### 1.12.1 — 2026-10-20

The supersedes note no longer names the archived LatticeKit interface file.
No change to the public surface.

### 1.12.0 — 2026-10-16

The interface and the specification share one kit version, 1.12.0.
- § 5 test-file inventory: the Swift `LatticeLibTests` target holds 29 files,
  not 26. The build-time surface now names `FDCBuildEquivalenceTests` [2],
  `FDCBuildBenchTests` [1] and the new `FDCMatcherBuildParityTests` [1], which
  reads the shared `rust/tests/fixtures/fdc_matcher_build_parity.json`. The Rust
  in-module list names `fdc_matcher_build_tests.rs` [4], which holds the same
  fixture's parity test.
- No public-surface change. The FDCMatcher build tables change in the Swift port
  only: it no longer interns source-signature terms that no signature carries,
  as the SPEC 1.12.0 § 5 Step 4 subsection states.

### 1.11.0 — 2026-10-14

The interface and the specification now share one kit version, 1.11.0.
Brought up to date with the code in both ports:
- Front matter: `spec_type` is `lib`; the purpose states that Rust carries
  the whole runtime surface.
- § 1 lists all 27 Swift source files, the 11 bundled resources and the 20
  Rust modules.
- § 2 corrects `PoolReducer.reduce` / `pool_reduce` to four parameters
  (`maxFiles` / `max_files`). It adds:
  - `QIDClosure.neighbors(of:)` / `qidInt(_:)` (Rust `neighbors` / `qid_int`,
    module path only) and a `QIDFacts` / `qid_facts` entry;
  - the HMM tagger (`HMMTagger.tag`, internal; `hmm_tag`,
    `hmm_tag_with_choice`, `HMM_VITERBI_VERSION`);
  - `FDCMatcher`'s tagger-choice and `recordNovel` overloads, and Rust
    `FdcMatcher::encode_anchor_no_record`;
  - `FDC.labelSet`, the `semanticCandidates` default limit, the full
    `taggerEnabled` signature, `FDCFrame`/`FDCEntry` initializers and the
    Rust `FdcFrame`, `CanonicalizationLexicon`, `WordClassTable`,
    `WordClassTableCache` and `NovelTokenCache` members;
  - the Rust pool-path rules and constants, `word_class_no_record` in the
    re-export list, `Stemmer.bundledReferenceCorpus()` and Rust
    `normalizer::fold`;
  - the DEBUG-only `NovelTokenCache.watch(token:)` /
    `wasRecorded(token:)`, and the opt-in `LATTICE_POOL_DIR` gate and
    500-file pool cap.
- § 3.5 states where the two ports' pool paths agree (macOS) and where only
  Rust runs. § 4 states that the runtime returns `"000"`, not `nil`, for
  unresolvable nonempty text.
- § 5 runs both suites through `make test-one` and lists every test file
  with its count.
- § 7: neither port leads; every file:line anchor is re-derived;
  `WordClassTableCache` is public in both ports; test counts recounted
  (NovelTokenCache Swift 16 / Rust 14; PoolReducer Swift 14 + 6, Rust
  11 + 6 + 4); rows added for tagger-choice encode, NFKC fold, the record
  witness (DRIFT), the HMM tagger, `QIDClosure`, `QIDFacts` and the label
  catalog. The drift summary no longer says the Rust port mirrors a Swift
  non-Apple `.other` stub: both ports use the HMM.
- § 7 frame label row: the lookup is exact, every code resolving to its own
  frame label (the row said integer codes walk to a 3-digit parent). The
  FDC ancestor façade row cites the `FdcFrame::ancestors` tests that exist
  and states the façade has no direct test. The tagger-selector row states
  that Swift has no `Default` member and its parameterless entries use HMM,
  while Rust has `impl Default`. The drift summary states when each port
  initializes its shared novel-token cache.
- § 3.5 loop diagram marks the pool-submission leg as opt-in.
- Changelog: the 1.0.0 and 1.7.0 entries are on separate lines.

Text describing behaviour the code does not have is kept and listed, with
what each port does, under "Known divergences between this document and the
code" (BUG 2, 4 and 9; BUG 7 is a citation corrected here).

### 1.10.2 — 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.10.1 — 2026-10-05

The number form states the tie rule (even
last digit) and the fixture count (27, four ties). No symbol changed.

### 1.10.0 — 2026-10-05

The `fdc-score.v2` kind and
its number form are documented: Rust writes Swift `JSONEncoder`'s number form, so the
float split stated in 1.9.1 is closed. No LatticeLib symbol changed.

### 1.9.1 — 2026-10-05

The wire-keys note states
the open float-encoding split between the two ports' JSON encoders. No symbol
changed.

### 1.9.0 — 2026-10-05

The `fdc-score.v1` wire keys are
stated: Rust's `LatticeScoreResult` and `LatticeScoreCoverage` rename
`package_id`, `provider_recipe_id`, `catalog_id`, `policy_profile_id` and
`covered_label_ids` to Swift's `packageID`, `providerRecipeID`, `catalogID`,
`policyProfileID` and `coveredLabelIDs`. Before this, neither port decoded the
other's artifact. No Swift change; no Rust symbol changed.

### 1.8.1 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 1.8.0 — 2026-09-23

Filing-score contracts with consumer boundaries. Existing APIs preserved.


### 1.7.1 -- 2026-08-26

Hedging-vocabulary sweep (Bob ruling 2026-08-25): normative prose now states facts as facts. No contract change.

### 1.4.0 -- 2026-07-16
Closed five critical API gaps identified in a second verification pass.
Added `FDCSignatureSources` / `FdcSignatureSources` (§ 2 type entry + concordance row):
the source-owned signature map type passed to `FDCMatcher.init` as `sourceSignatures`.
Fixed `FDCMatcher` § 2 block to show the complete eight-parameter `init` signature
(previously showed five: `sourceSignatures`, `useHierarchicalResolution`, and
`semanticRanker` were absent) and added `public let useHierarchicalResolution: Bool`
and `public static let maximumTiedWinnersForClassification: Int = 4` to the stored
members. Rust `FdcMatcher` block updated with all four staged constructors and the
public `use_hierarchical_resolution: bool` field; `MAX_TIED_WINNERS_FOR_CLASSIFICATION`
constant added. Added `FDCSemanticRanker` / `FdcSemanticRanker` as a full § 2 type
entry documenting `init?` / `from_artifacts`, `rank`, `hierarchyDecision`, and the
public `metadata` property; added `FDCSemanticCandidate`, `FDCSemanticDecision`, and
the nested `FDCSemanticRanker.Metadata` / `FdcSemanticMetadata` struct in the same
entry. Added concordance rows for all newly documented types. No existing API removed;
no version in any source file changed.

### 1.3.0 -- 2026-07-16
Added the non-recording encode path surface that landed with the secfix/fdc-pool
privacy fix: `FDC.encodeAnchor(_:recordNovel:)`, `FDC.encodeAnchor(_:contentKind:recordNovel:)`,
`FDC.encode(_:taggerChoice:)` (Swift); `Fdc::encode_anchor_no_record`,
`Fdc::encode_anchor_for_content_no_record` (Rust). Added `BagBuilder.bag(_:lexicon:keep:recordNovel:)`
(Swift) and `build_bag_no_record`/`build_encoder_bag_no_record` (Rust).
Added `LatticeLib.wordClass(_:recordNovel:)`, `LatticeLib.wordClass(_:tagger:recordNovel:)` (Swift)
and `word_class_no_record` free fn + `WordClassTableCache::word_class_no_record` method (Rust).
Added `FDCContentKind`/`FdcContentKind` (content-kind discriminant, used by content-aware encode overloads).
Added `FDCCodeLanguage`/`FdcCodeLanguage` and `FDCCodeLanguageDetector`/`detect_code_language`
(programming-language detector for FDC 005 refinement). Corrected the `wordClass(_:)` description:
the parameterless overload always uses HMM on all platforms (including Apple); the previous wording
incorrectly stated "Apple: NLTagger". Corrected `LatticeLib.version` to `"1.0.0"`.
Added full Rust `Fdc` impl listing including `CLASSIFIER_VERSION`, `recalculation_version`,
and `version`. Added six concordance rows and updated the drift summary. No existing API removed.

### 1.2.1 -- 2026-06-17
Replaced the hand-specified HMM priors in `HMMTagger` / `hmm_tag` with weights
trained on the MASC 3.0.0 Penn Treebank constituency corpus (CC BY 3.0 US, ANC).
Because the HMM only ever tags NOVEL (out-of-vocabulary) tokens at runtime
(known/closed-class words are served by the fast-path `WordClassTable`) the
model is estimated only from the corpus's RARE words (hapax legomena, ~5,230
tokens), the standard unknown-word proxy. This yields the correct content-noun-
dominant prior (a no-suffix unknown such as "religion" tags as noun); estimating
from the full corpus instead lets frequent function words wrongly dominate the
no-suffix bucket. The weights are frozen as a checked-in resource
`Resources/HMMTaggerModel.json`, produced by the HMM-training ETL (EE build
tooling; Laplace add-1 smoothing, integer log-weight scale 1000). Both ports read
the SAME JSON artifact (Swift via `Bundle.module`, Rust via `include_bytes!`)
ensuring byte-identity. `HMM_VITERBI_VERSION` / `currentTaggerVersion` bumped to
`hmm-viterbi-3`. The shared conformance fixtures `tag_conformance.json` and
`fdc_conformance.json` regenerated to the trained-model output. Attribution:
`Resources/HMMTaggerModel.NOTICE.md`. API shape unchanged; the public
`HMMTagger.tag` / `hmm_tag` signatures are identical. No new public symbols added.

### 1.2.0 -- 2026-06-17
Added the `QIDClosure` / `qid_closure` surface: a process-global
static lookup over the pinned `QIDClosureEdges.json` direct-edge graph exposing
`ancestors(of:)`, the transitive P31/P279 ancestor closure of a Wikidata Q-ID
(BFS over the pinned edges, excluding the queried qid, sorted numerically),
plus `isAvailable` / `dataVersion`. The artifact is a pinned offline Wikidata
snapshot (38,761 nodes) built by the Q-ID closure ETL (EE build tooling); the runtime
never re-queries Wikidata: the closure is computed locally. Byte-identical
across the Swift and Rust ports (same edges, BFS, numeric sort). Consumed by
LocusKit's `DrawerFingerprint` to fill the lattice-block `qidClosureHash` slot.
Additive; no existing surface changed.

### 1.1.0 -- 2026-06-16
Added `FDC.ancestors(of:)` (Swift) and `Fdc::ancestors` (Rust) to the public
FDC/Fdc runtime façade. Both delegate to the already-public
`FDCFrame.ancestors(of:)` / `FdcFrame::ancestors`; the decimal hierarchy math
lives in LatticeLib only. Added to support the semantic-fusion contract Decision B: the FDC provider
in CorpusKitProviders now calls `FDC.ancestors(of:)` / `Fdc::ancestors` rather
than reimplementing the ancestor walk inline (Gate 2 compliance). Added the new
façade row to the concordance table. Drift summary updated.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

- **1.7.0 (2026-08-20)**: QIDClosure.neighbors(of:) -> Set<String> (both ports; Rust returns BTreeSet) and QIDClosure.qidInt(_:) -> UInt64 now public (Rust qid_closure::qid_int).

- **1.6.0 (2026-08-20)**: `QIDFacts.qid(forPhrase:)` (Rust `qid_for_phrase`): multi-word-label → Q-ID index, smallest Q-ID wins on collisions; single-word phrases return nil by design.

- **1.5.0 (2026-08-20)**: `QIDFacts.label(for:)`, `countryQID(for:)`, `countryLabel(for:)`, `isAvailable`, `dataVersion` (Rust qid_facts::label/country_qid/country_label/is_available/data_version).

## Earlier entries, moved from LATTICELIB_SPEC.md on 2026-11-13

### 2.0.5 -- 2026-11-09

agent-aa4bad238dbad6208 (LatticeLib)

### 2.0.4 — 2026-11-08

PATCH, kept in step with the interface (2.0.4); no change to this document's requirements.

### 2.0.3 — 2026-10-24

PATCH, kept in step with the interface (2.0.3). The Rust pool submission write
(`pool_*.json`) is atomic, matching Swift's `.atomic`, through the same helper
as the table writes (K-561 follow-up). The temp name cannot match the reducer's
`pool_*.json` filter. No specified behaviour changes beyond the write atomicity.

### 2.0.2 — 2026-10-24

PATCH, kept in step with the interface (2.0.2). The Rust writes of the writable
table artifact (reconcile reseed, seed-if-absent, reduced write) are atomic,
matching Swift's `.atomic` (K-561). The interface's § 5 test inventory is recounted
(K-562) and gains the new test pairs and the Swift parent suite. No specified
behaviour changes beyond the write atomicity.

### 2.0.1 — 2026-10-24

PATCH, kept in step with the interface (2.0.1). No behavioural change; the
latticelib-test-pool-dir request isolates the tests' pool directory and changes
no specified behaviour.

### 2.0.0 — 2026-10-24

MAJOR, public signature and pool-file-name contract changes; the heaviest item sets the shared kit version (S-48).
- Public Swift factories change from `NovelPoolSubmitter.makeDefault()` to `NovelPoolSubmitter.makeDefault(now:)` and from `NovelPoolSubmitter.make(poolDirectory:)` to `NovelPoolSubmitter.make(poolDirectory:now:)`; both return `NovelTokenCache.Submitter`.
- Public Rust factories change from `default_submitter()` to `default_submitter(now)` and from `local_dir_submitter(dir)` to `local_dir_submitter(dir, now)`; `seed_global_table(artifact_path)` becomes `seed_global_table(artifact_path, quarantine_dir)`. Every existing call site for these changed Swift and Rust signatures stops compiling; no caller exists outside LatticeLib (checked when the signatures changed).
- SPEC § 7.1 redefines the pool file name from `pool_<epoch-ms>_<uuid>.json` to `pool_<13-digit epoch-ms>_<8 hex>.json`, with epoch-ms floored and clamped to [0, 9999999999999].
- INTERFACE merge rule 3 drops the ISO8601 prefix alternative; the epoch-ms prefix orders submissions.
- The S-25 quarantine (booked PATCH by S-25) and fixture-parity change (`concept_qid`, `ancestors`, `label`) ride in the same 2.0.0 release.
- Twelve Swift/Rust test pairs now share snake-cased names (R-14/K-546): six pool-file-name vectors, five version-gate/reconcile tests and the direct FDC ancestor façade test; interface citations follow the renamed tests.

### 1.12.4 — 2026-10-24

PATCH, four code requests in both ports.
- § 7.1: pool files are named `pool_<13-digit epoch-ms>_<8 hex>.json` in both ports (Swift no longer writes ISO8601 names); the submitter takes its clock from the caller at the factories.
- § 7.2 and § 7.3: the reducer gates on the bundled table's `table_version`, submissions are stamped with it, and a writable artifact stamped with another version is moved to `quarantine/` and reseeded from the bundled table, its learned tokens not carried (S-25).
- I-3 and § 10: the conformance fixture carries `concept_qid`, `ancestors` and `label`, and both ports compare them.
- Known divergences: BUG 1 to 5 and 9 are closed; BUG 10 records the unbuilt snapshot-date purge. § 2 names NeuronKit, not AriaMcpKit, as the governor's owner.

### 1.12.3 — 2026-10-24

Performance PATCH: Swift semantic-ranker bulk little-endian decode; public contract unchanged; the interface test inventory counts 8 `FDCSemanticRankerTests` tests.

### 1.12.2 — 2026-10-24

Version kept in step with the interface (1.12.2), whose § 5 test inventory now
describes the single Rust test program. No contract change.

### 1.12.1 — 2026-10-19

The 0.2 history entry no longer cites the path of the EE-only Wikidata fetch tool;
it says maintainer tooling builds the subset. No contract change.

### 1.12.0 — 2026-10-16

FDCMatcher build: the term-id table interns signature (recall-set) terms
only, as the Rust `intern_terms` already did. The Swift port no longer
interns source-signature terms that no signature carries. Rust is the
contract for this build.
- § 5 Step 4 adds the subsection on build-time term ids: a source term that no
  signature carries gets no id and gives no source or alias evidence. Term
  input MUST be NFC in both ports, with no normalisation at build.
- § 10 names `fdc_matcher_build_parity.json` as the shared fixture that gates
  the build tables in both ports.

No change to the shipped runtime: the loaders fold every source term into the
signatures, so the term-id table and the scores it produces are the same.

### 1.11.0 — 2026-10-14

The SPEC jumps from 0.6.1 to 1.11.0, the shared LatticeLib kit version: the
specification and the interface document now carry one number. Content
brought up to date with the code:
- § 1 lists the real dependencies of each port (Swift: MootProductIdentity,
  SubstrateKernel, SubstrateML; Rust: substrate-kernel,
  moot-product-identity) and every Swift and Rust consumer; § 3 diagram
  adds `QIDFacts.json`, LocusKit, NeuronKit and the apps and tools.
- I-2 adds `QIDFacts.json` and the Swift-only `SnowballEnglish.json`; I-3
  names what each shared fixture pins; I-7 notes the lazy seed is the one
  write an empty pool can cause.
- § 7.1 adds the per-port default pool directories, the opt-in
  `LATTICE_POOL_DIR` gate on the shared cache, and the 500-file pool cap.
- § 7.2 shows the four-parameter `reduce(...maxFiles:)` and the bounded
  drain.
- § 8 adds `neighbors` and `qidInt`; new § 8.1 specifies `QIDFacts`.
- § 9 adds the empty-input `(nil, nil)` case; § 10 states that the Swift
  conformance test encodes all 65 vectors with the HMM and skips none.

- § 3 diagram and § 1 consumer list name what each consumer uses:
  GeniusLocusKit the capture seam, filing review and `QIDClosure` in
  `EnrichmentStage`; AriaMcpKit the FDC data and recalculation versions
  (Rust also `FdcContentKind` and the label catalog). § 1 adds the Rust
  crate's external dependencies (`serde`, `serde_json`,
  `unicode-segmentation`). § 7.1 adds that Rust `default_submitter()` is
  also a no-op when `LATTICE_POOL_DIR` is a relative path.

Text describing behaviour the code does not have is kept and listed, with
what each port does, under "Known divergences between this document and the
code" (BUG 1 to 5 and BUG 9).

### 0.6.1 — 2026-10-13

Changelog wording: process references removed. No contract change.

### 0.6.0 — 2026-10-05

The score artifact is
`fdc-score.v2`: every `rawScore` in Swift `JSONEncoder`'s number form in both ports,
so the float-encoding split stated in 0.5.1 is closed. A v1 artifact is re-scored.

### 0.5.1 — 2026-10-05

States the open float-encoding split:
- Swift `JSONEncoder` writes 1.0 as `1` and 1e-7 as `1e-07`.
- serde_json writes them as `1.0` and `1e-7`.

A canonical re-encoding therefore matches the other port's bytes only for some
scores.

### 0.5.0 — 2026-10-05

A score result's JSON keys are the
Swift property names in both ports (`packageID`, `providerRecipeID`, `catalogID`,
`policyProfileID`, `coveredLabelIDs`). Before this, Rust wrote the `...Id` spelling and
neither port decoded the other's `fdc-score.v1` artifact.

### 0.4.1 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 0.4.0 — 2026-09-23

Add the filing-score contracts with Swift/Rust symbols and consumer boundaries.


- **v0.3 (2026-08-20)**, QIDClosure gains undirected direct adjacency: `neighbors(of:)` returns direct P31/P279 parents plus children over the pinned edge artifact (reverse index built once per process), and `qidInt(_:)` is now public, together they back SubstrateML's WikidataAdjacencyProvider for LatticeDistance §8.3 (W2.5 Track S activation).

- **v0.2 (2026-08-20)**, QIDFacts: vendored Wikidata property subset (en labels + P17 country) for the canon QID universe (38,503 entries / 3,595 with country; built once by maintainer tooling, the runtime never queries Wikidata). Loaded once per process from the shared bundled artifact, twin ports, Paris/France cross-port pins.

## 2.0.6 -- 2026-11-13

- 2026-11-13 — ce-prep-shas-round2 (no K or R id named): EE commit ids in the CE-bound decision, reference, concept and validation documents are reworded in words or dropped, and the public twins are regenerated; no version, date or changelog entry is added, removed or reordered.

## 3.0.0 -- 2026-11-22

- 2026-11-22 — agent-a6f8934836055828b (no K or R id recorded): LatticeLib's Swift and Rust sources over 150 lines are split into one symbol per file, covering the FDC matcher and semantic ranker, the word-class table and tagger, the stemmer, the lexicon builder, the pool reducer and submitter, and the novel-token cache. The novel-token tagging and tagger-choice paths and the pool submit path move into their own files. Moves only: the Swift public declarations and the Rust public paths are unchanged, and no behaviour changes in either port. The Swift stemmer's header comment is corrected: `stem` is public.

## 3.0.1 -- 2026-11-28

- qtuyurusqyowqpvxplvkttsxttxxpzly: LatticeLib INTERFACE: re-pin code citations after the small-files split; public twin in step
- nvnxuuwptvmysyvtoxvwxnykmxmwmtwy: orc: lane SPEC text (R-369) and public twins: MOOTFOUNDATIONMODELSKIT B-4 and the MOOTINTENTKIT capture row (grant-floor's contract), OBSERVERSINK SPEC (one-transaction migration, close waits for admitted calls), public twins of GENIUSLOCUSKIT_INTERFACE, LOCUSKIT_INTERFACE, OBSERVERSINK_INTERFACE and PERSISTENCEKIT_SPEC regenerated from their sources; R-376 and R-377; MODEL_ENGINE_TARGETS model-preparation and licensing sections move to a private engineering note

## 4.0.0 -- 2026-12-09

- kyztukzluwnywxprvypszppoquypynym: land kyztukzluwnywxprvypszppoquypynym (zone/LatticeLib)
- qltuytrmkltqrmsnowmtquzlrykvxxus: land qltuytrmkltqrmsnowmtquzlrykvxxus (zone/orc)
- wktrnkuqqozwtmymlzprqzvksmzouzrq: land wktrnkuqqozwtmymlzprqzvksmzouzrq (zone/LatticeLib)
- oozpvvvurproxvyklzklprxlsqypoumm: land oozpvvvurproxvyklzklprxlsqypoumm (zone/LatticeLib)
- skspkoqonmpxnoypsszquxstntolxxql: land skspkoqonmpxnoypsszquxstntolxxql (zone/orc)

## 5.0.0 -- 2026-12-14

- tylwwqxzoukrwtyuoqptvnszmusymlpq: Specs: M8 lattice FGZ in both ports, Bonsai retired in Swift (LATTICELIB § 11 incl. Swift architecture fdc-lattice-gliclass-fgz-coreai, MODELRUNTIMEKIT receipt key, MODEL_ENGINE_TARGETS, ADR 0033); M5 ServingLib (ADR 0038, SERVINGLIB_SPEC and INTERFACE, LoopbackHTTP Rust port, ARIA_MCP serve-through, PersistenceKit Python surface). jin.toml: checks dir-PersistenceKit-python-zone and lattice-lib-providers-integration. Doc-Level: major
- swpyyqtpnrtxksqqtzmnwssovtulxsyq: land swpyyqtpnrtxksqqtzmnwssovtulxsyq (orc)
- oumssxwvkwlnsqmsslmzsslvpwmwoxmm: LatticeLib: the lattice classifier runs FGZ (GLiClass Instruct Edge) in both ports
- lkpysmxmsutmkuqktqsqmzqtmkrrxwxr: land lkpysmxmsutmkuqktqsqmzqtmkrrxwxr (orc)
- vpsommrunymtptkmlskzxpzqwxpkmmko: LatticeLib: FGZ load checks the exact output set in both ports; every lattice load prints the bare § 11 line
- zyzkputvzxkynrwwzossvnmnqtkzuvqr: land zyzkputvzxkynrwwzossvnmnqtkzuvqr (orc)
- zokxzquzkqxnowmnqqwtxpyktxylrlou: land zokxzquzkqxnowmnqqwtxpyktxylrlou (LatticeLib)
- rulvnlwrtysuunwzrszlspwmlqysvyzz: orc: M8 lattice spec text, jin.toml drops MOOT_LATTICE_FP32_COREAI_ASSET and adds the four ServingLib checks, ADR 0040 plugin-repo policy files, M6 one catalog source spec (ADR 0041), the Rust ONNX standalone Arctic selector spec (ADR 0042), and SERVINGLIB_SPEC for the Swift package (sections 3, 4, 5, 7, 11)
- zpmymxlouunpzwqzszsvxoyytmrrvvqk: squash zone/orc

## 5.1.0 -- 2026-12-15

- rkmllopxqzslklwywvywxkpsoyuxpvuk: land rkmllopxqzslklwywvywxkpsoyuxpvuk (LatticeLib)
- tqsslunkrmxwvyqoywpklovxyvkvuxpo: land tqsslunkrmxwvyqoywpklovxyvkvuxpo (orc)

## 5.1.1 -- 2026-12-16

- kystpnlntpmzspylumzvwrxzmpskuymu: land kystpnlntpmzspylumzvwrxzmpskuymu (LatticeLib)

## 5.1.2 -- 2026-12-16

- nmzvpyxtklnqylppqqoxmolmnsonsvxn: land nmzvpyxtklnqylppqqoxmolmnsonsvxn (LatticeLib)

## 5.1.3 -- 2026-12-16

- nsokmropruuzrxxyktqztqvnptrtttxy: LatticeLib: the Rust lattice loader reads each rung's compiled entry through MRK onnx_compiled_entry instead of a constant None, so compile-ahead captures and pinned walks see a missing NPU or GPU entry (Orc #77025, #77038; MODELRUNTIMEKIT_SPEC :395-398). open_lattice_rung's test gives its opener per row and covers the opener's own failure; test_support.rs keeps only absent and error (nmzvpyxt#1, #2). LATTICELIB_INTERFACE, LATTICELIB_SPEC and AGENTS.md say the same; the SPEC's Rust compute unit is the neural engine preferred. The Swift lattice loader already reads a Core AI entry (CoreAIModelLoad.swift:82).

## 5.1.4 -- 2026-12-16

- yxykkytyvrrkovmkqzwrquxlzsqnlnzw: LatticeLib: load_onnx_lattice_scorer builds each rung's compiled entry with ModelRuntimeKit's onnx_compiled_entry_from_default instead of its own copy of that glue (Orc #77444, house design rule 1); behaviour unchanged. LATTICELIB_SPEC and LATTICELIB_INTERFACE name the new call.

## 5.1.5 -- 2026-12-23

- qqryvuskrlvxwxwmvyvpupkzsrvmwtmt: land qqryvuskrlvxwxwmvyvpupkzsrvmwtmt (orc)

## 5.1.6 -- 2026-12-23

- nxntrknwklklosqqylopuonzzkpnlrrt: docs(orc): reapply the designer's spec work held back for the recovery batch: ADRs 0206-0230 with their spec and interface lines, public twins and jin.toml (the reverse of the recovery back-out; ConvergenceKit spec lines already on develop)

## 5.1.7 -- 2026-12-28

- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)

## 5.1.8 -- 2026-12-29

- quwqqkxtqlrmvtrnwozoswswupkrpynk: orc: provider-home repair (Bob, creator #105880/#105903; set rust-providers-home): root Cargo.toml workspace members and jin.toml follow the provider crates to <kit>/rust/providers and LatticeLib's Swift providers to swift/providers; LatticeLib spec and interface paths, ADR 0334, public twins.
