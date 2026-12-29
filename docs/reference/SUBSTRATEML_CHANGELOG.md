# SUBSTRATEML changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from SUBSTRATEML_INTERFACE.md on 2026-11-11

### 4.0.0 -- 2026-11-09

- 2026-11-09 — agent-a987ceb00654e7c0a (S-441, R-335, R-338, K-866, K-867): lands the change of agent-a93a663733135ba14, re-merged onto integration. The SubstrateML ports reach parity on three points:
  - On a malformed incidence matrix, Swift `buildPMIGraph` returns a graph with no matrix and no components, as Rust does.
  - Swift `applyDPToContribution` zeroes the distance breakdown, as Rust does.
  - `sharedFamilyKey` is lowercase hex of the peer UUID's first 4 bytes in both ports.

  Each point has twin tests, and SPEC/INTERFACE are 4.0.0. The order also carries:
  - agent-a543e390d6e29cdb8's R-335 test work and owner tests;
  - comment corrections in both ports;
  - removal of the duplicate SubstrateMLTests smoke suite;
  - the AGENTS.md test-file count corrected to 63.

Changed: let sharedFamilyKey (packages/libs/SubstrateML/Sources/SubstrateML/PairingHandshake.swift).

### 3.0.3 (2026-11-09)

Clarified shared family key casing, the DP distance breakdown, and malformed
incidence matrix handling in both ports (S-441).

### 3.0.2 (2026-11-08)

Test coverage references match the current Swift and Rust suites; the SPEC and
INTERFACE share version 3.0.2.

### 3.0.1 (2026-10-28)

No API surface change. The version is aligned with SUBSTRATEML_SPEC 3.0.1, one number
for the SPEC and INTERFACE pair (VERSIONING.md § 5 rule 6).

### 3.0.0 (2026-10-25)

- MAJOR: removed the Swift `MatrixDecay.applyExponentialDecay(to:halfLifeDays:atHLC:)`
  overloads over `MatrixF`, `MatrixO` and `MatrixC` (`MatrixDecay` section above). Each
  body discarded its arguments, and no Rust counterpart existed, so no behavior changed.
  `MatrixDecay.apply`, `decayFactor` and `decayAndAdd` and the Rust `decay` functions are
  unchanged.

### 2.0.1 (2026-10-25)

- Correction only; no API surface change. The `ShingleSimilarity` section now states the
  current delegation: NeuronKit's `HybridRecallEngine` rerank term and GeniusLocusKit's
  `RecallDirector` unionBest dedup term call this namespace in both ports. The earlier
  wording described that delegation as a pending rewire. Same-container and source-mask
  shortcuts in those callers still bypass the similarity term for their pairs.
- The version is aligned with SUBSTRATEML_SPEC 2.0.1.

### 2.0.0 (2026-10-24)

- `DistillationPipeline.run`: Swift `renderText: Bool = true` becomes
  `renderLimits: ReferenceExpansionLimits?` (no default; nil skips rendering). Rust `run`
  takes `render_limits: ReferenceExpansionLimits` and `run_with_rendering` takes
  `Option<ReferenceExpansionLimits>` in place of `render_text: bool`. The limits are the
  caller's, passed to `CompleteContentReducer.distill` (ContextDistillLib 3.0.0).
- MAJOR: the `run` signature change breaks callers (VERSIONING § 1.1); NeuronKit
  and GeniusLocusKit callers migrate in the same set.
- The version is aligned with SUBSTRATEML_SPEC 2.0.0.

### 1.16.9 (2026-10-20)

- No API surface change. The DPORReduction source header cites SUBSTRATEML_SPEC § 5.16
  instead of a private paper path.
- The version is aligned with SUBSTRATEML_SPEC 1.16.9.

### 1.16.8 (2026-10-19)

- No API surface change. Code comments in both ports cite SUBSTRATEML_SPEC § 5.30 and
  § 5.24.4 instead of naming the private distillation-storage specification.
- The version is aligned with SUBSTRATEML_SPEC 1.16.8.

### 1.16.7 (2026-10-19)

- No API surface change. Code comments in both ports now cite SUBSTRATEML_SPEC
  § 5.24.1 to § 5.24.4 instead of naming the private distillation-math and design
  notes by filename.
- The version is aligned with SUBSTRATEML_SPEC 1.16.7.

### 1.16.6 (2026-10-19)

- Rust `SplitMix64`: the 1.16.4 rename `next_u64` is reverted. The method is
  `next(&mut self) -> u64` again, and the CorpusKit `random_indexing.rs` and
  validation harness `sampling.rs` callers are restored with it (ruling K-68 under
  R-114: the rename fixes no defect and is not 1.1 work). The Swift `next()` is
  unchanged. The rename is written up for the 1.2 roadmap.
- The version is aligned with SUBSTRATEML_SPEC 1.16.6.

### 1.16.5 (2026-10-19)

No API surface change. The version is aligned with SUBSTRATEML_SPEC 1.16.5, whose
§ 5.10 now points the provider-wiring gap at R-151.

### 1.16.4 (2026-10-19)

- Rust `SplitMix64`: `next(&mut self) -> u64` is renamed `next_u64(&mut self) -> u64`.
  Every in-repo caller changed with it: SubstrateML (`float_simhash`, `nmf`,
  `dp_or_reduce`, `formal_concept_analysis`, `random_walks`), CorpusKit
  `random_indexing.rs`, and the substrate_math_performance harness `sampling.rs`.
  The Swift `SplitMix64.next()` is unchanged.
- The version is aligned with SUBSTRATEML_SPEC 1.16.4.

### 1.16.3 (2026-10-19)

No API surface change. The 1.15.0 changelog entry cites the R-113 decision as
"ruling R-113", the form the citation rule prescribes. The version is aligned with
SUBSTRATEML_SPEC 1.16.3.

### 1.16.2 (2026-10-19)

No API surface change. The Rust `float_simhash` doc comments for `project_batch`
and the dispatch kernel state that another crate in the same build can enable
`substrate-kernel/simd-nightly`. The version is aligned with SUBSTRATEML_SPEC 1.16.2.

### 1.16.1 (2026-10-19)

No API surface change. The `DeltaType`, `DeltaAnalysis` and `DeltaFeatureExtractor`
comments state the R-113 rules that SUBSTRATEML_SPEC 1.16.1 § 5.24.2 now spells out,
and the Rust block states the same rules. The distillation citations point to SPEC
§ 5.24 sections instead of the distillation-math notes. The shared conformance table
is listed in § 5. The version is aligned with SUBSTRATEML_SPEC 1.16.1, one number for
the kit (VERSIONING.md § 5 rule 6).

- `DeltaType`, `DeltaAnalysis`, `DeltaFeatureExtractor` section: the `oscillating`
  comment covers numerical sequences (strict sign alternation, any M ≥ 3). The
  `terminalValue`, `convergenceScore` and `confidence` comments give the per-class
  values, including the empty-sequence `terminalValue`s and the numerical
  `Double.description` form.
- `DeltaFeatureExtractor` section, Stage 2.5 description: names CONVERGENT
  features only. The earlier text that also named MONOTONE was stale.
- The numerical `terminalValue` tie rule (even last digit on an exact tie between
  two shortest candidates) is stated in SPEC § 5.24.2 and checked by the `term`
  rows of the shared table.
- `TypedDecayWeighting` section, `DistillationScorer` section and
  `DistillationPipeline` section: the citations now name SPEC § 5.24.1, § 5.24.3 and
  § 5.24.4.
- § 5 conformance: `DeltaFeatureSharedVectorTests.swift` and
  `delta_feature_shared_vectors.rs` are listed, both reading
  `Tests/SharedVectors/delta_feature_shared_vectors.tsv`.

### 1.16.0 (2026-10-19)

- `FloatSimHash` section: added `projectBatch(vectors:seed:)` (Swift) and
  `project_batch(vectors, seed)` (Rust `float_simhash` module). Each returns one
  fingerprint per input, in input order; element i equals `project` bit for bit.
- Test listings: `FloatSimHashBatchTests.swift` (Swift) and
  `tests/float_simhash_batch.rs` (Rust) are added. The Float SimHash namespace
  row in the symbol table names both new symbols and both new test files.
- The version is aligned with SUBSTRATEML_SPEC 1.16.0.

### 1.15.1 (2026-10-19)

- `DistillationScorer` section, `compute_structural_scores`: the Rust parameter
  is `&mut [ExtractedFeature]` (was `&mut Vec<ExtractedFeature>`). Source
  compatible: a `&mut Vec` coerces to a slice. The Swift
  `computeStructuralScores(features: inout [ExtractedFeature])` is unchanged.

### 1.15.0 (2026-10-18)

No API surface change. The `convergenceScore` comment names categorical
DIVERGENT (ruling R-113), and the version is aligned with SUBSTRATEML_SPEC
1.15.0.

### 1.14.0 (2026-10-18)

No API surface change. The version is aligned with SUBSTRATEML_SPEC 1.14.0,
one number for the kit (VERSIONING.md § 5 rule 6).

- `AnomalyDetection` section, `rollingModifiedZScore` / `rolling_modified_z_score`:
  the allocation wording is corrected. The function sorts copies of the window
  (one for the median, one of absolute deviations from it for the MAD); the
  caller's window is not modified. The earlier "in-place" wording was not
  accurate. The even-length convention (upper middle element, index n/2, for
  both median and MAD) is SPEC § 5.26. The signatures are unchanged.
- `DeltaType`, `DeltaAnalysis`, `DeltaFeatureExtractor` section: the Swift
  `DeltaFeatureExtractor` now leaves `slope` nil for STATIC, OSCILLATING and
  DIVERGENT, so it is non-nil for MONOTONE only (the rule stated at the
  `DeltaAnalysis` signature, and SPEC § 5.24.2). The Rust port already did this.
  No signature change.

### 1.13.0 (2026-10-14)

Brought in line with both ports; the version now matches the SPEC (one number
for the package). Where this document named a symbol the code does not have,
the text stays and an "As built" note beside it records the code.

- Front matter and § 1: 45 Swift files; dependencies include
  `ContextDistillLib` and `IntellectusLib` in both ports; the Rust crate
  marker `VERSION` documented.
- § 2 new sections: ConflictProjection (`TypedConflictValue`,
  `TemporalBasis`, `ConflictClaimStatus`, `ConflictSignature`,
  `ConflictReason`, `ConflictCardinality`, `ConflictRule`,
  `ConflictRuleRegistry`, `ConflictNormalize`, `ConflictOutcomeKind`,
  `ConflictOutcome`, `ConflictEvaluator`; Rust `UNKNOWN_RULE_ID`,
  `sha256_hex`, `pair_id`, `normalize`, `evaluate`), MeetingDecisionExtractor
  (`DecisionRejectReason`, `ExtractedDecision`, `RejectedDecisionLine`,
  `MeetingDecisionExtraction`, `extract`, the extractor id) and
  TokenCompaction.
- § 2 signatures corrected to the code: AuditLogFold (Rust `RowId`),
  DecayingMatrix and MatrixDecay (full parameter lists; Rust `new`, `get`,
  `set`, `add`, `decay_and_add`; `Double.ln2`), BradleyTerryEstimator,
  NMFAlternatingLeastSquares (Rust unit-struct namespace, telemetry
  parameters, `reconstructionError`), FFT and RhythmAnalysis (Rust `Complex`
  methods, `analyze_fingerprints`), EigenvalueCentrality, RandomWalks,
  ShingleSimilarity (set overload), CohesionRoster, LatticeDistance (Rust
  surface), CompositeDistance, the ambient extractors (Rust discriminants,
  `lattice_udc`, `encode_payload`), FloatSimHash (`planes`), MomentSummary,
  PartialStateRecall, PairingHandshake, TierContributionFingerprint,
  TierAscendingQuery and PrivacyLedger, ActionOutcomeMatrix, DPORReduction,
  LLMCalibrationCurve, InformationTheory (Rust associated functions),
  TemporalCompression, CommunityDetection (`detectFull`),
  RowAttributeView (Rust block), AprioriRule, FormalConcept,
  TemporalCausalityFold (`weightedDeltas`, Rust `i32` lags,
  `fold_with_decay`), JacobiSVD (cancellable entry points),
  TypedDecayWeighting, DistillationPipeline (`renderText`,
  `run_with_rendering`), ConflictCue (`wordExclusion`, `contradictionTier`).
- "As built" notes beside symbols the code does not have: Rust
  `LatticeDistance::distance_hashed`, Rust
  `TierAscendingQueryProtocol::compute_local`, `DistilledHeader` in both
  ports, the `drawerContent` field, `fft::inverse`,
  `PairingHandshake.validate`, the crate-root Rust re-exports used by § 6,
  `NMFTests.swift`, and the Rust test modules that § 7.1 binds but that do
  not exist.
- § 3 lists every top-level free function and constant; § 4 lists the real
  preconditions and the typed-error surfaces; § 5 lists the remaining Swift
  suites and the Rust integration tests.
- § 7.1 gains rows for PPMI, CohesionRoster, ContentFingerprint,
  JacobiSVDCancelled, `Double.ln2`, `VERSION`, `encode_payload`, every
  ConflictProjection and MeetingDecisionExtractor type, and TokenCompaction;
  § 7.2 records the remaining namespace, identifier and visibility
  asymmetries; § 8's telemetry table states which Swift parameters default.
- § 2 and § 8: the documented Swift defaults `estate: String = ""`,
  `ts: Double = 0` for `CommunityDetection.detect` and
  `EigenvalueCentrality.compute` are kept, each with an "As built: no default"
  note; `CommunityDetection.detectFull` has the same documented defaults
  restored, with the same "As built: no default" note, like `detect`.
- § 2: `contradictionTier` is shown in an `extension ConflictCueKind` block,
  where the code declares it (ConflictCue.swift:80-98).
- Changelog: entries sorted newest first with their text unchanged. The 1.6.0
  to 1.3.0 entries, recorded without headings, get their own heading so they
  are not read as part of 1.7.0.

### 1.10.2 -- 2026-10-08

`FloatSimHash.project` / `float_simhash::project` reuse the ±1 plane set per (seed, dimension) instead of regenerating it (256 x dim SplitMix64 draws) on every call; the planes are a pure function of (seed, dim), so output is bit-identical. At most 8 (seed, dim) sets are cached. No signature changes.

### 1.10.1 (2026-09-28)

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 1.10.0 — 2026-09-23

Publish the implemented PPMI value types, errors, sparse calculation and encoding signatures.

### 1.9.0 (2026-09-18)

- `CohesionRoster` and `ContentFingerprint` (ADR-026): the sweep's integer
  roster and the chest placement key input, both ports.

### 1.8.0 (2026-09-15)

Updated the security repair contract and cross-port API guarantees above.

### 1.7.0 -- 2026-09-02

- `DistillationPipelineVersion` (Swift) and `DISTILLATION_PIPELINE_VERSION`
  (Rust `token_compaction`) are removed. Readers take the converter ID from
  `GeniusLocusKit.distillationConverterID` / `genius_locus_kit::distillation_converter_id()`
  (GENIUSLOCUSKIT_INTERFACE 2.11.0).

### 1.6.0 to 1.3.0 (entries recorded without a heading)

- **1.6.0 (2026-08-20)**: fold(...decayNowMs:decayHalfLifeSeconds:) + FoldResult.weightedDeltas (Rust: fold_with_decay, FoldResult.weighted_deltas).

- **1.5.0 (2026-08-20)**: `DistillationPipelineVersion.current` = "p2.2-det".

- **1.4.0 (2026-08-20)**: `DistillationPipelineVersion.current` = "p2.1-det".

- **v1.3.0 (2026-08-20)**: `DistillationPipelineVersion.current` = "p2-det" (Rust `DISTILLATION_PIPELINE_VERSION`).

### 1.2.0 -- 2026-08-06

- `ShingleSimilarity.similarity(_:_:)` gains a `Set<String>` overload
  (Rust: `similarity_sets`); the string overload delegates to it.

### 1.1.2 -- 2026-07-16
Additive (audit): closed two CRITICAL gaps left after the 1.1.1 pass.
(1) `AnomalyDetection`: expanded the placeholder `{ /* … */ }` stub to all five
public methods (`zScore`, `rollingZScore`, `modifiedZScore`, `rollingModifiedZScore`,
`isAnomalous`) in both Swift and Rust; updated SPEC cross-reference to § 5.26.
(2) `TemporalCausalityFold`: added the three public constants
(`lagBuckets`/`defaultWindowMinutes`/`maxWindowOccupancy` in Swift;
`LAG_BUCKETS`/`DEFAULT_WINDOW_MINUTES` as associated consts + `MAX_WINDOW_OCCUPANCY`
as module-level pub const in Rust) to the existing signature block.

### 1.1.1 -- 2026-07-16
Additive (audit): documented six previously-undocumented Swift source files and
their Rust counterparts, all present in the shipped package but missing from the
interface doc. Updated file count (29 → 39) and purpose paragraph. Added § 2
sections for: `SVDResult`/`JacobiSVD` (Jacobi SVD for LSA);
`DistillationFeatureType`/`TypedDecayWeighting` (Ds2 type-specific decay);
`DeltaType`/`DeltaAnalysis`/`DeltaFeatureExtractor` (Ds1 Stage 2.5 trajectory
analysis); `ExtractedFeature`/`DistillationSNR`/`FeatureGraph`/`DistillationScorer`
(Ds3 scoring); `DistillationInput`/`DistillationOutput`/`DistilledHeader`/
`DistillationPipeline` (Ds4 five-stage pipeline); `ConflictCueKind`/
`ConflictCueResult`/`ConflictCue` (pairwise text-conflict screen). Added 21
concordance rows to § 7.1, three asymmetry notes to § 7.2, and 8 test file
references to § 5.

### 1.1.0 -- 2026-06-17
Additive (A-2 exploratory-recall): added `RandomWalks.walkWithRestart` in both ports,
a RowId-space walk (A-2, cookbook § 19.1) consumed by CognitionKit's
`recall_exploratory` recipe. Swift signature: `walkWithRestart(seed:steps:restartProbability:rngSeed:adjacency:) -> [RowId:Int]`
(adjacency `[RowId:[RowId]]`, visit counts `Int`). Rust signature:
`walk_with_restart(seed, steps, restart_probability, rng_seed, adjacency) -> HashMap<RowId,u64>`
(adjacency `HashMap<RowId,Vec<RowId>>`, visit counts `u64`). Both use the same
SplitMix64 PRNG and restart logic; the PRNG seed is derived by the caller via FNV
hash64. Updated the signature block for `RandomWalks` in the API section and added
a concordance row. The existing indexed `walk(adjacency:start:length:...)` is unchanged.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## Earlier entries, moved from SUBSTRATEML_SPEC.md on 2026-11-11

### 4.0.0 -- 2026-11-09

- 2026-11-09 — agent-a987ceb00654e7c0a (S-441, R-335, R-338, K-866, K-867): lands the change of agent-a93a663733135ba14, re-merged onto integration. The SubstrateML ports reach parity on three points:
  - On a malformed incidence matrix, Swift `buildPMIGraph` returns a graph with no matrix and no components, as Rust does.
  - Swift `applyDPToContribution` zeroes the distance breakdown, as Rust does.
  - `sharedFamilyKey` is lowercase hex of the peer UUID's first 4 bytes in both ports.

  Each point has twin tests, and SPEC/INTERFACE are 4.0.0. The order also carries:
  - agent-a543e390d6e29cdb8's R-335 test work and owner tests;
  - comment corrections in both ports;
  - removal of the duplicate SubstrateMLTests smoke suite;
  - the AGENTS.md test-file count corrected to 63.

Changed: let sharedFamilyKey (packages/libs/SubstrateML/Sources/SubstrateML/PairingHandshake.swift).

### 3.0.3 (2026-11-09)

Clarified shared family key casing, the DP distance breakdown, and malformed
incidence matrix handling in both ports (S-441).

### 3.0.2 (2026-11-08)

Test coverage references match the current Swift and Rust suites; the SPEC and
INTERFACE share version 3.0.2.

### 3.0.1 (2026-10-28)

Removed a review-round label from the 1.12.3 entry; no behaviour change.

### 3.0.0 (2026-10-25)

MAJOR: the Swift `MatrixDecay.applyExponentialDecay(to:halfLifeDays:atHLC:)`
overloads over `MatrixF`, `MatrixO` and `MatrixC` are removed (VERSIONING § 1.1).
Each body discarded its arguments, so no behavior changed. Matrix decay is
unchanged: `MatrixDecay.apply` and `decayAndAdd` over `DecayingMatrix` in both
ports, and the Rust `decay` functions.

### 2.0.1 (2026-10-25)

Correction only; no behavior, API, or conformance change. The § 2 scope catalog entry for
Shingle similarity and the § 5.5b ShingleSimilarity section now
state the current delegation: NeuronKit's `HybridRecallEngine` rerank term and
GeniusLocusKit's `RecallDirector` unionBest dedup term call `ShingleSimilarity` in
both ports. The earlier wording described that delegation as a pending rewire.
Same-container and source-mask shortcuts in those callers still bypass the
similarity term for their pairs.

### 2.0.0 (2026-10-24)

Distillation pipeline rendering takes the caller's reference-expansion limits
(`renderLimits` in place of `renderText`, § 5.24.4), following ContextDistillLib
3.0.0. Structural results and fingerprints are unchanged.

MAJOR: the public `DistillationPipeline.run` signature changed (`renderText` removed in
both ports), which breaks every caller (VERSIONING § 1.1).

### 1.16.9 (2026-10-20)

The DPORReduction source header cites § 5.16 of this document instead of a private
paper path. No requirement, formula or signature changed.

### 1.16.8 (2026-10-19)

Code comments in the TokenCompaction and DistillationPipeline sources and tests of
both ports cite § 5.30 and § 5.24.4 of this document instead of naming the private
distillation-storage specification. No requirement, formula or signature changed.

Version aligned with SUBSTRATEML_INTERFACE 1.16.8 (the two share one number).

### 1.16.7 (2026-10-19)

Code comments in `DistillationScorer`, `DistillationPipeline` and the Rust `lib.rs`
module headers cite § 5.24.1 to § 5.24.4 of this document instead of naming the
private distillation-math and design notes by filename. No requirement, formula or
signature changed.

Version aligned with SUBSTRATEML_INTERFACE 1.16.7 (the two share one number).

### 1.16.6 (2026-10-19)

The 1.16.4 rename of the Rust `SplitMix64` step method to `next_u64` is reverted;
the method is `next` again, as in Swift. The output sequence never changed. The
rename fixes no defect and is not 1.1 work (ruling K-68 under R-114).

Version aligned with SUBSTRATEML_INTERFACE 1.16.6 (the two share one number).

### 1.16.5 (2026-10-19)

§ 5.10 ends the no-provider-caller gap sentence with the R-151 pointer: wiring the
CorpusKit and SynapseKit providers to the batch projection is measured 1.2 work.
No requirement changed.

Version aligned with SUBSTRATEML_INTERFACE 1.16.5 (the two share one number).

### 1.16.4 (2026-10-19)

The Rust `SplitMix64` step method is named `next_u64` (the `RngCore` convention)
instead of `next`, which clippy reserves for `Iterator::next`. The generator's
output sequence is unchanged, and the Swift `next()` keeps its name.

Version aligned with SUBSTRATEML_INTERFACE 1.16.4 (the two share one number).

### 1.16.3 (2026-10-19)

The 1.15.0 changelog entry cites the R-113 decision as "ruling R-113", the form the
citation rule prescribes. No specification text changed.

Version aligned with SUBSTRATEML_INTERFACE 1.16.3 (the two share one number).

### 1.16.2 (2026-10-19)

§ 5.10 Rust: states that another crate in the same build can enable
`substrate-kernel/simd-nightly`, as the speedtest bench does, so the platform
kernel can be `SimdKernel` for SubstrateML on aarch64. No requirement changed.

Version aligned with SUBSTRATEML_INTERFACE 1.16.2 (the two share one number).

### 1.16.1 (2026-10-19)

§ 5.24.2 states the as-built facts that the R-113 ruling settled, and the
shared conformance table that checks them is named in § 5.24.5 (ruling R-113).
The § 2 and § 5.24.1 citations to the distillation-math notes now point to
§ 5.24 instead. No formula or signature changes.

- § 5.24.2 numerical OSCILLATING and DIVERGENT, and categorical OSCILLATING,
  carry `convergenceScore` 0.0 and `confidence` 0.0. Categorical DIVERGENT
  carries `convergenceScore` k/M and `confidence` 0.0.
- § 5.24.2 empty sequences: numerical is STATIC with `terminalValue` "0.0";
  categorical is STATIC with `terminalValue` "".
- § 5.24.2 numerical `terminalValue` is specified in full: the decimal and
  exponent boundaries (2^53 inclusive in decimal), `-0.0`, `nan`, `inf`, `-inf`,
  and the even-digit rule for an exact tie between two shortest candidates.
- § 5.24.2 a zero difference breaks numerical alternation.
- `DistillationPipeline` entry (Stage 2.5): the rescue covers CONVERGENT features
  only. The earlier text that also named MONOTONE was stale.
- § 5.24.5 names the shared table `Tests/SharedVectors/delta_feature_shared_vectors.tsv`,
  read by `DeltaFeatureSharedVectorTests.swift` and by the Rust integration test.

Version aligned with SUBSTRATEML_INTERFACE 1.16.1 (the two share one number).

### 1.16.0 (2026-10-19)

§ 5.10 gains the batch projection, `FloatSimHash.projectBatch(vectors:seed:)`
and Rust `float_simhash::project_batch`. Each element equals `project` bit for
bit. The batch op routes through the platform kernel; no existing requirement
changed. The rust/tests conformance list names `float_simhash_batch.rs`.

Version aligned with SUBSTRATEML_INTERFACE 1.16.0 (the two share one number).

### 1.15.1 (2026-10-19)

Version aligned with SUBSTRATEML_INTERFACE 1.15.1 (the two share one number).
No specification text changed.

### 1.15.0 (2026-10-18)

§ 5.24.2 settled where the ports differed (ruling R-113).

- Numerical OSCILLATING: step 4 applies for any M ≥ 3, across all steps.
- Numerical STATIC confidence is 1.0.
- Categorical DIVERGENT `convergenceScore` is k/M.
- Numerical `terminalValue` uses Swift's `Double.description` form.

### 1.14.0 (2026-10-18)

Clarification of § 5.26 to match the code, and the Swift DeltaFeatureExtractor
brought into line with § 5.24.2.

- § 5.26 `rollingModifiedZScore`: the allocation wording is corrected. The code
  makes one sorted copy of the window and a separate deviations buffer, also
  sorted; the caller's window is not modified. The earlier "in-place" wording
  was not accurate.
- § 5.26 `rollingModifiedZScore`: the even-length convention is stated. The
  median and MAD take the upper middle element (index n/2, zero-based) of their
  sorted buffer, not the average of the two middle elements. Worked example:
  window `[4, 1, 3, 2]`, current 5 gives median 3, MAD 1, score 1.349.
- § 5.24.2 numerical slope rule (non-nil for MONOTONE only) is unchanged. The
  Swift DeltaFeatureExtractor now conforms to it: slope is nil for STATIC,
  OSCILLATING and DIVERGENT, as the Rust port already has it.

### 1.13.0 (2026-10-14)

Brought in line with both ports. SubstrateML's SPEC and INTERFACE now share
one version number. Where this document described a symbol or behaviour the
code does not have, the text stays as written and an "As built" statement
beside it records what the code does.

- § 3: dependencies corrected to `SubstrateTypes`, `SubstrateKernel`,
  `ContextDistillLib` and `IntellectusLib`. The consumer lists are now
  complete for both ports (Swift: SubstrateLib, LatticeLib, LocusKit,
  SynapseKit, CorpusKit, CognitionKit, NeuronKit, GeniusLocusKit, AriaMcpKit;
  Rust: substrate-lib, locus-kit, synapse-kit, corpus-kit and its providers
  crate, cognition-kit, neuron-kit, genius-locus-kit, aria-mcp-kit). The
  diagram is redrawn to match.
- § 2: scope lists ConflictProjection, MeetingDecisionExtractor,
  TokenCompaction and the fourth ConflictCue cue.
- § 5.30 (new) TokenCompaction: the compaction transform and the integer
  token estimator, restated in full, with the Rust/Swift visibility asymmetry
  of the two helper functions.
- "As built" statements added to § 5.1, § 5.2, § 5.3, § 5.5, § 5.6, § 5.8,
  § 5.9, § 5.10, § 5.11, § 5.12, § 5.13, § 5.14, § 5.16, § 5.17, § 5.18,
  § 5.19, § 5.20a, § 5.24.4 (`DistilledHeader`, the `[DIST|` header and
  `drawerContent` do not exist; `distilledText` and the `renderText` switch
  do), § 5.25 (the `wordExclusion` cue and `contradictionTier`), § 5.26,
  § 5.27 (the exact identity digest strings) and § 7 (Rust test coverage).
- § 6: the FFT line kept, with an "As built" refinement beside it (a positive
  power-of-two length, Swift precondition / Rust `assert!`, and a positive
  bucket duration for `analyze`); the
  real Bradley-Terry preconditions stated beside the weight claim; the absence
  of `PairingHandshake.validate` stated; the remaining entry preconditions and
  the two typed-error surfaces (PPMI, cancellable Jacobi SVD) listed.
- § 5.12: `k ≥ 0` is a Swift precondition only; Rust `k` is `usize` with no
  check. § 6's precondition list says the same.
- § 5.30: the stated use is GeniusLocusKit hydration (the tokenized-on-read
  content and distilled variants); rule 1 states that cores are
  ASCII-lowercased before lookup, so a capitalized stopword is dropped and only
  digit-bearing cores are guaranteed to survive.
- Changelog: entries sorted newest first with their text unchanged. Version
  1.12.2 appears twice, once per development line, as the 1.12.4 entry
  explains; both are kept, in date order. The 1.7.0 to 1.3.0 entries, recorded
  without headings, get their own heading so they are not read as part of
  1.7.1.

### 1.12.5 (2026-10-13)

Changelog wording: process references removed. No contract change.

### 1.12.4 (2026-10-12)

Combines the entries of two development lines (one to 1.12.3, the other to 1.12.2). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first.

### 1.12.2 -- 2026-10-08

`FloatSimHash.project` / `float_simhash::project` reuse the ±1 plane set per (seed, dimension) instead of regenerating it (256 x dim SplitMix64 draws) on every call; the planes are a pure function of (seed, dim), so output is bit-identical. At most 8 (seed, dim) sets are cached. No signature changes.

### 1.12.3 (2026-10-05)

§ 5.9 states that the thermal state is `Int` in Swift and `i32` in Rust; the ports agree over the `i32` range.

### 1.12.2 (2026-10-05)

§ 5.9 states the narrowing semantics of the ambient feature extractors.
Both ports follow Rust's `as` cast:
- finite in-range values truncate;
- NaN gives 0;
- out-of-range values saturate;
- signed integers reinterpret their bits.

Swift no longer traps on a NaN, infinite or out-of-range field. Stored
fingerprints are unchanged.

### 1.12.1 (2026-09-28)

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 1.12.0 — 2026-09-23

Promote the bounded directed PPMI kernel and numeric encoding; identify caller-owned cancellation and publication.

### 1.11.0 (2026-09-18)

- § 5.5c `CohesionRoster`: the integer roster behind the incremental
  per-chest anomaly sweep (ADR-026).
- § 5.5d `ContentFingerprint`: the feature SimHash of a text's shingles,
  the chest placement key input (ADR-026 D2).

### 1.10.0 (2026-09-15)

Updated the security repair contract and cross-port API guarantees above.

### 1.9.1 -- 2026-09-06

Corrected consumers of the mathematical distillation pipeline. Identified
the optional record-vector caller of Jacobi SVD.

### 1.9.0 -- 2026-09-04

- Cross-reference updated: VECTORKIT_SPEC.md and VECTORKIT_INTERFACE.md renamed to SYNAPSEKIT_SPEC.md and SYNAPSEKIT_INTERFACE.md; VectorKit renamed to SynapseKit throughout. No behavioral changes.

### 1.8.0 -- 2026-09-02

`DistillationPipelineVersion` is removed. The identity of the stored
distilled representation is the ContextDistillLib converter ID, owned by
GeniusLocusKit (`distillationConverterID`); SubstrateML no longer names a
rendering contract. The intra-item pipeline and the token estimator are
unchanged.

### 1.7.1 -- 2026-08-26

Hedging-vocabulary sweep (Bob ruling 2026-08-25): normative prose now states facts as facts. No contract change.

### 1.7.0 to 1.3.0 (entries recorded without a heading)

- **1.7.0 (2026-08-20)**: TemporalCausalityFold gains the §8.13 decayed projection (W2.5 S4 Option C, Bob's ruling): FoldResult.weightedDeltas accumulates exp(−age·ln2/τ) per pair (age from the pair's NEWER entry to the decay clock, clamped ≥0) when a decay clock is passed; counts stay the canonical output. Swift: additive decayNowMs/decayHalfLifeSeconds params; Rust: fold_with_decay beside fold. Half-life default = §6.8 temporal-causality 30d.

- **1.6.0 (2026-08-20)**: DistillationPipelineVersion.current → p2.3-det (coref stage A lands in the GLK distillation contract; the version constant lives here).

- **1.5.0 (2026-08-20)**: DistillationPipelineVersion.current: "p2.1-det" → "p2.2-det" (multi-word entity anchoring).

- **1.4.0 (2026-08-20)**: DistillationPipelineVersion.current: "p2-det" → "p2.1-det" (Wikidata-subset fact upgrade in the GLK categorizer).

- **v1.3.0 (2026-08-20)**: DistillationPipelineVersion.current: "p1" → "p2-det" (rendering contract now includes the GLK categorizer trailer; the constant lives here, the stage lives in GeniusLocusKit). Version-mismatch sweeps re-distill all estates lazily.

### 1.2.0 -- 2026-08-06

- § 5.5b: set overload for `ShingleSimilarity` (Swift set-typed
  `similarity`, Rust `similarity_sets`): identical math over
  pre-computed shingle sets; string form delegates to it. Motivated by
  NeuronKit's MMR rerank rebuilding both sets per pairwise call
  (measured 181 s over a 250-drawer pool).

### 1.1.0 -- 2026-08-04
Additive: promoted the Deterministic Contradiction Projection (DCP) v0.1 locked
contract into this spec, so SHARED code stops citing a maintainer-only path for
its normative behavior. New sections: § 5.27 ConflictProjection (v0.1 dimension
registry, canonical serialization and identity bytes, reason codes, time
semantics, outcome precedence); § 5.28 MeetingDecisionExtractor (the
controlled-decision grammar and its rejection set); § 5.29 DCP fixture ledger
(cases F01-F22 with their test homes, so a test can cite a case ID that a reader
can resolve).

### 1.0.2 -- 2026-07-16
Additive (audit): closed AnomalyDetection behavioral contract gap. Added § 5.26
covering all five methods (`zScore`, `rollingZScore`, `modifiedZScore`,
`rollingModifiedZScore`, `isAnomalous`): formula, zero-guard behavior, 0.6745
normalization rationale, VizGraph emit contract, threshold default asymmetry
between Swift (3.0 default) and Rust (caller-supplied), and conformance note.

### 1.0.1 -- 2026-07-16
Additive (audit): added behavioral contracts for six algorithm groups that
shipped in the package but were absent from the spec. § 2 scope updated to
list JacobiSVD, the distillation subsystem, and ConflictCue. New sections:
§ 5.23 JacobiSVD (tournament schedule, sign convention, bit-identity contract);
§ 5.24 Distillation Pipeline (§§ 5.24.1–5.24.5 covering TypedDecayWeighting,
DeltaFeatureExtractor, DistillationScorer, DistillationPipeline, conformance);
§ 5.25 ConflictCue (tokenizer contract, three-cue taxonomy, thresholds,
conformance). § 6 error model extended with JacobiSVD preconditions.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## 4.0.1 -- 2026-11-11

- 2026-11-11 — agent-a396f7ff3cbb99465 (no K or R id): SubstrateML's SPEC and INTERFACE 4.0.0 changelog entry names 4.0.0 (it said 3.0.3), and the buildPMIGraph code-block comment in the INTERFACE is reworded; docs only, public twins regenerated.

## 4.0.2 -- 2026-11-11

- 2026-11-11 — agent-a31671c309d7dcbb9 (R-14, WR-5): the walk-with-restart canonical fixture pins the exact visit map (386, 333, 281) in both ports, replacing a total and presence checks; the INTERFACE row names RandomWalksTests.swift.

## 5.0.0 -- 2026-11-22

- 2026-11-22 — substrateml-small-files (R-349 as cited by its commit): SubstrateML's Swift and Rust sources are split so each symbol sits in its own file, with the Rust module roots kept over folders of parts; the load-sensitive JacobiSVD parallel-rounds test moves from the unit group to a new integration group in Swift. Moves only: no public name, import path or behaviour changes, and no test is added, removed or weakened.

## 5.0.1 -- 2026-11-28

- yxotptyumullzluskzrvqrsqutrmnlvv: SubstrateML: small-files reason headers say why; Rust impls split to mirror the Swift extension files (pure move); AGENTS and RandomWalks comment fixes; INTERFACE citations corrected

## 5.0.2 -- 2026-12-23

- qqryvuskrlvxwxwmvyvpupkzsrvmwtmt: land qqryvuskrlvxwxwmvyvpupkzsrvmwtmt (orc)
