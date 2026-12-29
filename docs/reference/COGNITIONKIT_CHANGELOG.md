# COGNITIONKIT changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from COGNITIONKIT_INTERFACE.md on 2026-11-13

### 6.2.0 -- 2026-11-06

MINOR (cognition-s325-read-seam; public surface added): Swift `AnchorNotInRecalledSetError`
conforms to `CustomStringConvertible`; its `description` is the Rust `Display` text,
`AnchorNotInRecalledSetError: anchor drawer '<id>' not in recalled set`. Rust aligns to Swift
on three texts: the `formal_concepts` and `distilled_recall` catalog descriptors now match the
Swift descriptors byte for byte (I-5, C-8), and the temporal-recall tight-mode refusal's
`SubstrateError.detail` carries the Swift `TemporalRecallError.description`, including its
`temporal_recall: ` prefix, as the explicit-bound refusal already did. The recipe-contract row
cites `RecipeCatalogTests.swift` in place of a test file that no longer exists. Each text is
pinned in both ports (`RecipeCatalogTests`, `RecipeErrorTests`, `TemporalRecallErrorTests`;
`catalog.rs`, `error.rs`, `temporal_recall.rs` tests). No other behaviour changed.

### 6.1.0 -- 2026-11-05

MINOR (cognition-glk-locus-now; behaviour change, no public CognitionKit signature change):
Swift `MigrationBenchmark.run` forwards `Input.now` unchanged to NeuronKit
`deriveBranch(name:from:in:now:)` and GeniusLocusKit `BranchHandle.capture(_:now:)`.
Derived snapshot and migrated rows are filed at `Input.now`, with snapshot copies
preserving their source `eventTime`. Rust already forwards its caller's epoch milliseconds
unchanged. The migration clock gap is closed; K-5 remains for Swift clockless GLK
`recall` and `querySignal` paths. Confirmation instants, guards, outcomes and telemetry
units are unchanged.

### 6.0.0 -- 2026-11-03

MAJOR (cognition-glk-write-instant; public signature change, VERSIONING.md § 1.1): both
Swift `MigrationBenchmark.confirmPromotion` overloads take a required trailing `now: Date`,
so the by-name form is `confirmPromotion(winnerPlanName:output:estate:kit:now:)` and the by-id
form is `confirmPromotion(winnerBranchID:discardBranchIDs:estate:kit:now:)`. Each forwards
`now` unchanged to NeuronKit `promoteBranch(_:replacing:in:now:)`, with no default and no
wall-clock read. The confirmation is a separate caller operation and does not read the run's
`Input.now`. Rust `confirm_migration_promotion` and `confirm_migration_promotion_by_id` already
take `now` as epoch milliseconds and forward it unchanged to `branch_ops::promote_branch`, so
no Rust signature changed. Changed: the parity row (Promotion confirm step) and the Known gap
(R-139, K-5) state the caller instant; the guards, refusal order, outcomes and time units are
unchanged. The stored filing time of promoted rows remains the open NeuronKit clock limit
(S-282, K-811).

### 5.1.1 -- 2026-10-29

PATCH (cognition-k18-doc-close): documentation only, no signature or behaviour change in
CognitionKit. Grounded synthesis Tuning: NeuronKit 3.1.6 `hybridRecall` propagates the
provisioned recall-tuning read error and the `chest_recall_diversity` preference read error,
so Swift `GroundedSynthesis` rethrows GeniusLocusKit's error and returns no output. The Known
gap there (SPEC § 10.1 K-18) is narrowed to the GeniusLocusKit tuning verb, owned by the
GeniusLocusKit lane: a refused or failed manifest read yields the default manifest in both
ports, and the ports differ on which mount states raise.

### 5.1.0 -- 2026-10-28

MINOR (s197-declared-reads; S-197, PersistenceKit refuses undeclared reads): behaviour
change, no public signature change. ConnectedRecall: a failed walk-only hydration is the
recipe's error in both ports (Swift rethrows GeniusLocusKit's error, where it used to become an
empty hydration; Rust returns `RecipeRunError::Substrate` with operation
`get_drawers_matching_frame`, where it used to be ignored). Rust hydrates through
`EstateCoordinator::get_drawers_matching_frame` instead of a direct LocusKit estate call and
drops a filter-excluded walk-only id, which it used to emit with empty content. PreciseRecall:
the tuning read is stated; a read error now propagates in both ports (Rust operation
`provisioned_recall_tuning`) where it used to fall back to the default. Grounded synthesis: the
tuning precedence is stated; Rust now returns a tuning read error as `RecipeRunError::Substrate`
with operation `provisioned_recall_tuning` where it used to keep the caller's tuning; Known gap added for Swift, where NeuronKit `hybridRecall` absorbs that error (SPEC § 10.1
K-18). Assisted recall is unchanged: signal-read failures are absorbed into the `unavailable`
receipt by contract.

### 5.0.0 -- 2026-10-25

MAJOR (cdl-limits): public signature change. Swift `DistilledRecall.Input.init` requires
`referenceExpansionLimits: ReferenceExpansionLimits` and `now: Date`; it gains
`compressionWorkLimit` (default 16384, clamped to 1...16384) and its `preservationPolicy`
default is `.bounded`. Rust `DistilledRecallInput` gains `compression_work_limit`.
`run_distilled_recall` and `run_distilled_recall_with_compression` gain
`limits: ReferenceExpansionLimits`; `now` is epoch milliseconds in both signatures. The
`Recipe.run(input:estate:kit:)` protocol entry is unchanged. The interface documents the
signatures and defaults only; the clock and limit routes are stated in SPEC § 4.5. The limits are forwarded to `ContextDistiller` and bind only its complete-form dispatch, which the retained v23 converter does not reach.

### 4.0.7 -- 2026-10-23

PATCH (R-265, K-433). 4.0.6 is superseded as a forward fix. Every callee on the Rust live
migration path takes `now` as epoch milliseconds, the unit LocusKit stores in `filed_at`
and `event_time`, so `now` reaches branch derivation, the branch capture, promote and
discard unchanged, as it did in 4.0.5; only the recipe-run telemetry `ts` is `now / 1000`.
4.0.6 sent `now / 1000` into those callees and filed derived, captured and promoted rows
in 1970. The statement of seconds in GeniusLocusKit and NeuronKit comments was stale text.
No public signature changed.

### 4.0.6 -- 2026-10-23

PATCH (R-263, K-433). The Rust live migration path keeps `now` in epoch milliseconds
at its public entry points and passes `now / 1000` (epoch seconds) to branch
derivation, the branch capture, promotion and discard, because GeniusLocusKit stores
seconds in `filed_at` and `event_time`; the benchmark recall and `evaluated_at` keep
milliseconds. Before, a millisecond `now` stamped promoted rows 1000 times too large.
Swift is unaffected (`now: Date`, no number reaches a branch verb). No public signature
changed.

### 4.0.5 -- 2026-10-23

PATCH, documentation only. The Rust live migration benchmark and its confirmed promotion
reach the COW branch verbs through NeuronKit `branch_ops` (`derive_branch`,
`promote_branch`) instead of calling the GLK verbs directly; `now` is forwarded
unchanged. No public signature or requirement changed.

### 4.0.4 -- 2026-10-21

PATCH, documentation only. The pair is on one version again (R-2); the INTERFACE was
at 4.0.1 and the SPEC at 4.0.3. The Swift migration benchmark telemetry gate is
renamed `migrationBenchmarkRecipeRunTsIsCallerNowInSeconds`, the twin of Rust
`migration_benchmark_recipe_run_ts_is_caller_now_in_seconds`; the Rust SQLite gate
is marked Rust only. No public signature changed.

### 4.0.1 -- 2026-10-20

PATCH, documentation only. The Swift grounded-synthesis and bias telemetry
gates are renamed to match their Rust twins:
`groundedSynthesisRecipeRunTsIsCallerNowInSeconds` (twin
`grounded_synthesis_recipe_run_ts_is_caller_now_in_seconds`) and
`runBiasBtUpdateTsIsCallerNowInSeconds` (twin
`run_bias_bt_update_ts_is_caller_now_in_seconds`). The Rust bias gate now checks
every `bt_update` sample, as the Swift gate does. The grounded-synthesis
conformance row names the new Swift gate, and the old grounded-synthesis name is replaced in the 3.0.1
changelog entry as well, so no cite names a test that no longer exists. No public
signature changed.

### 4.0.0 -- 2026-10-20

MAJOR, because public signatures changed so that their callers must change; no
documented requirement was removed. Rust `run_migration_benchmark` takes a required
`now: i64` (epoch milliseconds) and stamps its recipe-run start and complete telemetry
with `ts = now as f64 / 1000.0`; it no longer reads `SystemTime`. Swift
`MigrationBenchmark.Input` gains `public let now: Date` and its initializer is
`init(origin:plans:now:)` with no default; `run` reads no `Date()`: the recipe-run `ts`
is `input.now.timeIntervalSince1970` and each benchmark's `evaluatedAt` is `input.now`.
Swift `GroundedSynthesis.run` stamps its recipe-run telemetry with
`input.now.timeIntervalSince1970` (no signature change). Rust
`run_migration_benchmark_sqlite` keeps its signature; its `now` is documented as epoch
milliseconds (not seconds) and is forwarded to `run_migration_benchmark`. Callers of the
changed signatures outside this lane are a REQUEST to the owning lanes. Matches SPEC
4.0.0. Changed: the GroundedSynthesis clock note (no longer a known gap), the
MigrationBenchmark `Input` and Rust signature blocks, its clock known gap (now the
clockless NeuronKit `deriveBranch` and GLK `glkDeriveBranch` and `BranchHandle.capture`
verbs, K-5, with the owed change named in both the GeniusLocusKit and NeuronKit lanes),
the ShapedRecall `Input.now`
note and the assisted-recall port notes (per-port routing of `now`; Swift GLK `recall`
and `querySignal` take no clock, Rust `recall_scored` uses it and `query_signal`
discards it), the shaped, assisted and live-migration concordance rows, the telemetry
timestamp paragraph and a new recipe-run `ts` concordance row.

### 3.2.0 -- 2026-10-20

MINOR: behaviour change, no public signature change. The room rule (SPEC § 4.10)
now holds for every recall recipe in both ports. Swift `ShapedRecall` (preset and
`session_hybrid` paths, `runAssisted`, and the `matches` projection of the
stored-signal path), `SimilarRecall`, `TranscriptRecall` and `ScopedRecall` resolve
the room display name internally with GeniusLocusKit `resolveNodeNames`, so Swift
`WalkRecall` Stage 1 rows match Stage 2. Rust `scoped_recall::run_scoped_recall`
resolves `ScopedMatch.room` with `EstateCoordinator::resolve_drawer_node_names`;
Rust `shaped_recall::run_signal` uses its `node_names` for the projected matches
(`""` when absent). Signal result items keep the raw parent node id. A recipe that
resolves the map drops nil and `""` ids, deduplicates and sorts them, and skips the
resolver when none remain (one internal helper per port). The K-16 known gap under
PreciseRecall is removed (closes SPEC § 10.1 K-16); the ShapedRecall Rust note,
the ScopedRecall section and the similar, shaped, scoped and transcript
concordance rows state the room.

### 3.1.0 -- 2026-10-20

MINOR: behaviour change, no public signature change. The PreciseRecall section states
the room rule (SPEC § 4.10): `room` is the room display name from a node-name map
keyed by the parent node id, `""` when unknown, never the raw id. Swift
`PreciseRecall.run`, `TemporalRecall.run` and `ConnectedRecall.run` build the map
internally with GeniusLocusKit `resolveNodeNames` and pass it to NeuronKit
`ReductionCandidate.from(hit:coarseRank:nodeNames:)`; Rust precise and temporal
recall keep the caller's `node_names`; Rust `run_connected_recall` resolves it with
`EstateCoordinator::resolve_drawer_node_names`. `ConnectedMatch.room` is the display
name on anchor and walk-only rows in both ports. The TemporalRecall and
ConnectedRecall sections and the precise, temporal and connected concordance rows
say so; the connected-recall "no test" known gap is removed and the row names its
tests. New known gap K-16 under PreciseRecall: Swift shaped, similar and transcript
recall still emit the raw parent node id.

### 3.0.2 -- 2026-10-20

PATCH: documentation only, no signature change. The two `display` comments in the
`DistilledSavings` measure signatures (Swift and Rust) cite the shared vector
`distilled_savings_vectors.json` and SPEC § 4.5 for the display grammar, in place of a
private contract file.

### 3.0.1 -- 2026-10-19

PATCH: behaviour fix, no signature change. Rust `run_grounded_synthesis*` stamps the
`cognitionkit.recipe.run` `ts` in epoch seconds (the caller's `now`, epoch
milliseconds, divided by 1000), as SPEC § 11.1 requires. The signature block states
the unit of `now`; the grounded-synthesis known gap, the telemetry timestamp note and
the conformance row name the gates: Rust
`grounded_synthesis_recipe_run_ts_is_caller_now_in_seconds`, Swift
`groundedSynthesisRecipeRunTsIsCallerNowInSeconds`.

### 3.0.0 -- 2026-10-19

MAJOR, because a required `now` parameter was added to Swift recipe signatures, so their
callers must change; no documented requirement was removed. Swift `Bias.run(kit:handle:reference:now:)`,
`GroundedSynthesis.Input`, both `ShapedRecall.Input` initializers and
`ShapedRecall.runAssisted` each take `now: Date` with no default. The Swift signatures
are source-breaking for Swift callers outside this lane; those callers are a REQUEST to
the owning lane and are not changed here. Rust `run_bias` keeps its signature; its
`now: i64` is epoch milliseconds, divided by 1000 for the Bradley-Terry telemetry,
which NeuronKit now stamps from a caller parameter (a NeuronKit change).
Matches SPEC 3.0.0. Changed: the Bias, ShapedRecall, assisted-recall and WalkRecall
doc blocks state the `now` parameter and what it reaches; the Rust `run_bias`
signature block states the millisecond unit. The routing of `now` to recall calls is
stated per port in the blocks (SPEC §§ 4.7, 4.11, 4.15) and is no longer a known gap.
The SPEC § 10.1 K-5 cites stay, with K-5 narrowed to the recipe-level telemetry reads.

### 2.18.0 -- 2026-10-19

MINOR, because a documented requirement was added to the Swift and Rust by-name
promotion and no requirement was removed or weakened. The by-name promotion
(`confirmPromotion(winnerPlanName:output:estate:kit:)` and
`confirm_migration_promotion`) now refuses a `won` or `merged` branch of another
plan with `userConfirmationRequired`, action `discard branch <id> in terminal
status <status>`, the by-id text, before anything is promoted or discarded (R-135,
on R-115 and R-131). Matches SPEC 2.18.0. Changed: the Swift and Rust by-name doc
blocks state the loser guard, and name the Rust-only winner-id parse refusal and
the `promote unknown branch <id>` arm, which both have no Swift form; the by-id
doc blocks state that the by-name form refuses the same loser status; the Promotion
confirm step row of the port-parity table says the same. No signature changed.

### 2.17.0 -- 2026-10-19

MINOR, because documented requirements were added to the Swift by-name form and
no requirement was removed or weakened. Matches SPEC 2.17.0. The Swift by-name
`confirmPromotion(winnerPlanName:output:estate:kit:)` now refuses a discarded
winner with `silentConceptLoss` and a `won` or `merged` winner with
`userConfirmationRequired`, with the Rust by-name texts (R-131). The Swift and
Rust by-name comments state the refusal order of SPEC § 4.1, and the Promotion
confirm step row of the port-parity table records the Swift by-name form as
matching Rust, apart from the sanctioned Rust-only `promote unknown branch <id>`
arm. No signature changed.

### 2.16.0 -- 2026-10-19

MINOR, because one documented rule changed and no requirement was removed or
weakened. The by-id promotion (`confirmPromotion(winnerBranchID:discardBranchIDs:estate:kit:)`
and `confirm_migration_promotion_by_id`) still discards named active losers,
disqualified or not, and now refuses the whole call before anything changes
when a named branch is `won` or `merged` (R-115). This replaces the 2.15.0
§ 4.1 text that let the by-id list discard any named branch, a terminal one
included. The Swift and Rust signature comments, the outcome and discard-step
notes, and the Promotion and Confirmed discard rows of the port-parity table now
state the guard order of SPEC § 4.1. Changed: the refusal texts of the by-id
form, `confirmDiscard` / `confirm_migration_discard` and the Rust by-name
`confirm_migration_promotion` use lowercase branch ids and lowercase statuses;
the discard list is validated in sorted order in both ports, and the first
refused id in that order is named. `failed` stays declared. No signature changed.

### 2.15.0 -- 2026-10-18

MINOR, because documented surface was added and one documented gap closed;
no requirement was removed or weakened. Matches SPEC 2.15.0. The migration
benchmark no longer discards disqualified branches. Each disqualified plan's
branch stays active and is marked with the reason text `silentConceptLoss:
lost <N> concept(s): <ids>`, byte-identical in both ports. Added:
`MigrationOrchestration.disqualificationReason(lostConcepts:)` /
`disqualification_reason`; `DisqualifiedPlan.reason` (Swift) and
`DisqualifiedCore.reason` (both ports), both computed; the seam method
`disqualifyBranch(branchID:reason:)` / `disqualify_branch`;
`MigrationBenchmark.confirmDiscard(branchIDs:kit:)` and Rust
`confirm_migration_discard`, the discard-only confirmed step; Rust
`MigrationDiscardStatus` and `MigrationDiscardOutcome`, twins of the Swift
types (the Swift `MigrationDiscardStatus` is unchanged). Changed: Rust
`confirm_migration_promotion_by_id` returns `Result<Vec<MigrationDiscardOutcome>,
RecipeRunError>`, one outcome per id, matching Swift (closes SPEC § 10.1 K-9);
promotion refuses a disqualified winner through the GeniusLocusKit guard in both
ports. Removed: Rust `discard_disqualified_branches` (no bridge), and the
automatic discard in Swift `MigrationBenchmark.run` and in
`run_migration_benchmark_sqlite` (closes SPEC § 10.1 K-1; the Known gap under
B-3 and I-4 is gone).

### 2.14.0 -- 2026-10-14

Interface synced to the code in both ports. MINOR, because documented
surface was added; no requirement was removed or weakened, and where the
code does not meet a stated requirement the requirement stays and the gap is
marked "Known gap"; SPEC § 10.1 (K-1 to K-15) collects the same gaps,
except the two body-less lens descriptors, which SPEC § 4.2 and C-7 record,
and the missing ConnectedRecall tests, recorded here only. The recall and
dataset headings cite the SPEC 2.14.0 sections § 4.10 to § 4.17. Added: Rust `NeuronKitCapability::ALL` and
`shipped_capabilities`; the recipe-specific error types per port
(`AnchorNotInRecalledSetError`, `TemporalRecallError`,
`DistilledRecallCompressionError`, `TranscriptRecall.Error`) and a return
type list by entry point; the full `GroundedSynthesis.Input`
(`cueTerms`, `cap`, `query`, `excludeProvenanceSensitive`,
`scoredLaneScoring`), `groundingPoolBound` / `GROUNDING_POOL_BOUND` and the
Rust `_with_provenance_gate` / `_with_provenance_gate_and_scoring` entry
points; the migration live surface (`MigrationPlan`, `BranchRanking`,
`DisqualifiedPlan`, `MigrationComparisonReport`, `MigrationDiscardStatus`,
`MigrationDiscardOutcome`, both `confirmPromotion` overloads,
`maxPlanConcurrency`, Rust `run_migration_benchmark_sqlite`,
`discard_disqualified_branches`, both Rust confirm functions); Swift lens
entry points; Rust `run_rhythm_from_estate`; an Analytics section with
`associationExemplarCap` / `ASSOCIATION_EXEMPLAR_CAP` and the Rust-only
`FormalConceptsReceipt` / `run_formal_concepts_receipt`; § 6a sections for
assisted recall, PreciseRecall, TranscriptRecall (with its catalog
exemption), TemporalRecall, ConnectedRecall and the SessionHybridFusion
helpers, with concordance rows; the four shared fixtures. Corrected: Rust
`verify_capabilities` takes a slice and `raw_value` takes `self`; the
keystones, constellation, trust and estate-divergence Rust signatures; Rust
`run_moment` takes coordinator + handle, while `run_rhythm` /
`run_precedence` take slices and return no `Result`; `cohesion` is
implemented, so two catalog entries (`node_motion`, `lens_contradiction`)
have no body, not three, and 18 of the 20 lens descriptors are implemented
per port; the catalog listing now follows catalog order (30 entries, walk
recall is entry 29); `PreciseMatch` has five fields including the event
time; the shaped and precise recall Rust signatures; formal-concepts field
parity; crate-root re-export claims for scoped, composed and connected
recall (module paths); the precise-recall test file is
`PreciseRecallTests.swift`; the dataset-utilities concordance heading no
longer cites a SPEC section that does not exist; `CognitionKitMetrics` is
public; grounded-synthesis `step_count` is the post-cap count in both
ports; emit-site placements; Swift `classifyDistilledDiscrimination` is
file-private. Concordance line anchors replaced by file and symbol names.
Known gaps recorded: auto-discard against B-3 / I-4; the Rust SQLite
migration entry point opening its own estate (I-2); capability gate and
declaration gaps (I-3, SPEC K-3: Rust migration benchmark alone skips the
gate, and Swift `ShapedRecall` leaves `hybridRecall` undeclared; § 3 now
lists the six Rust gate callers); the Rust capability-gate error shape
(C-7, SPEC K-15, § 4); migration ranking not sequenced through the
tournament (I-1); wall-clock reads in Swift grounded synthesis and both
migration ports; the two body-less lens descriptors; walk-recall and
formal-concepts result-shape differences (C-7); ConnectedRecall untested.

### 2.13.2 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 2.13.1 -- 2026-10-12

Combines the entries of two development lines (one to 2.12.0, the other to 2.13.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first.

### 2.13.0 -- 2026-10-10

§ 6a: `ComposedRecall` (`recall_composed`) in both ports: `ComposedRecallConfig` and its slot types (Codable / serde, the same JSON), `ComposedRecallRequest`, `ComposedRecallResult`, `ComposedRecallTrace`, Swift `ComposedRecall: Recipe` and Rust `run_composed_recall` / `validate` (SPEC 2.13.0 § 4.9). § 4: `RecipeError` gains `invalidConfiguration(parameter:reason:)` / `InvalidConfiguration { parameter, reason }` and the listing names the existing `invalidCap` / `InvalidCap` (10 cases). § 6a: the body entry for `ScopedRecall` (SPEC § 4.8). § 7 and the concordance: `recall_composed` registered in both catalogs (30 entries); scoped and composed recall rows.

### 2.12.0 -- 2026-10-10

`ScopedRecall.tunnelCap` / Rust `SCOPED_TUNNEL_CAP` change from 512 to 65,536, a denial-of-service guard equal to the recall pool ceiling (SPEC 2.12.0). Signatures unchanged, both ports.

### 2.12.0 -- 2026-10-01

Combines the entries of two development lines (one to 2.11.0, the other to 2.11.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first.

### 2.11.0 -- 2026-10-01

Combines the entries of two development lines (one to 2.7.1, the other to 2.10.0). The two lines numbered some versions independently, so a version number can appear twice below.

### 2.11.0 -- 2026-09-30

Recall requests name their door (SPEC 2.11.0): every recipe request sets `GLKRecallRequest.door`; Rust `balanced_union_best_request(query, filter, limit, frontier_k, rerank_directive, door)` gains the `door` parameter; shaped recall's `ScoredLane` carries `door: "recall_shaped"` and grounded synthesis's `"synthesize"` (NeuronKit INTERFACE 1.30.0).

### 2.10.0 -- 2026-09-28

Combines the event-time line's entries (to 2.9.0) with the derived-signals line's entries (to 2.7.2). The two lines numbered some versions independently, so a version number can appear twice below; the event-time line's entries come first.

### 2.9.0 -- 2026-09-28

- `PreciseMatch.eventTime: Date?` / `PreciseMatch.event_time: Option<i64>`:
  the drawer's event time on every match the precise, shaped, similar and
  transcript recipes return (`nil` only when the hit carried no drawer;
  never substituted). Both ports.

### 2.8.0 -- 2026-09-28

- `ScopedRecall.run(kit:handle:cue:query:filter:wing:limit:scopeHits:seedFacts:factMatches:)`:
  `seedFacts` (default `ScopedRecall.defaultSeedFacts`, 10) and
  `factMatches` (default `ScopedRecall.defaultFactMatches`, 10), each
  clamped to at least 1. `ScopedMatch.source` is `hit|fact|fact-match|tunnel`:
  `fact` marks the source memory of a seed fact, `fact-match` a memory that
  states one. Rust twin `run_scoped_recall` gains `seed_facts` and
  `fact_matches` after `scope_hits`, with `SCOPED_DEFAULT_SEED_FACTS` and
  `SCOPED_DEFAULT_FACT_MATCHES`.

### 2.7.0 -- 2026-09-27

- `ScopedMatch.source` is `hit|fact|tunnel`: `fact` marks the source memory
  of a fact whose subject carries the cue. Signatures unchanged, both ports.

### 2.7.2 -- 2026-09-28

Combines the entries of two development lines (one to 2.6.0, the other to 2.7.1). The two lines numbered some versions independently, so a version number can appear twice below.

### 2.6.0 -- 2026-09-27

- `ScopedRecall.run(kit:handle:cue:query:filter:wing:limit:scopeHits:)` →
  `[ScopedMatch]` (id, room, content, score, source hit|tunnel; `fact` added in 2.7.0);
  `ScopedRecall.defaultScopeHits` (20), `ScopedRecall.tunnelCap` (512). Rust:
  `run_scoped_recall(coord, handle, cue, query, wing, filter, limit,
  scope_hits, now)` → `Vec<ScopedMatch>`, `SCOPED_DEFAULT_SCOPE_HITS`,
  `SCOPED_TUNNEL_CAP`.

### 2.7.1 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 2.7.0 — 2026-09-23

Document the actual DistilledRecall compression inputs, scorer injection and result receipts in Swift and Rust; retain the deterministic entry point and defaults.

### 2.6.0 — 2026-09-22

Add selected ShapedRecall input/output and Rust run_signal mapping.


### 2.5.0 -- 2026-09-14

Added the `SimilarRecall` recipe (`similar_recall` `1.0.0`) to § 6a and the
concordance: Swift `SimilarRecall` with nested `Input` / `Output`, Rust
`run_similar_recall` + `SimilarRecallOutput`; both wrap the GeniusLocusKit
paraphrase door and project `PreciseMatch` rows.

### 2.4.0 (2026-09-13)

Add the text-pair savings display helper with an internal enable check and optional skim accounting.

### 2.2.0 -- 2026-09-09

Correction: `DistilledMatch` gains `originalTokenCount: Int64` (Swift) / `original_token_count: i64` (Rust) after `tokenCount`/`token_count`. `DistilledRecall.Output` loses `savings: DistilledSavings` and its init parameter; the two-field init is restored. `DistilledRecallOutput` loses `pub savings: DistilledSavings`. `DistilledSavings`, `DistilledSkim`, `ESTIMATOR_NAME`, and `measure_distilled_savings` remain. §4.5 table: Match row updated to name both token counts; Savings row notes the measurement is applied by the ARIA v2 surface over emitted rows.

### 2.1.0 -- 2026-09-09

Added `DistilledSavings` and `DistilledSkim` types in both Swift and Rust. `DistilledRecall.Output` gains `savings: DistilledSavings` (and updated `init`). `DistilledRecallOutput` gains `pub savings: DistilledSavings`. Swift: `DistilledSavings` is `Sendable, Equatable, Codable` with static `estimatorName` and `measure` factory. Rust: `DistilledSavings` is `serde(rename_all = "camelCase")`, `DistilledSkim` likewise; `ESTIMATOR_NAME` constant and `measure_distilled_savings` free function added. §4.5 table gains a Savings row referencing the shared vector file.

### 2.0.1 -- 2026-09-06

Catalog entry number corrected from 30 to 29 in body text and 1.14.0 changelog entry (walk_recall is the 29th entry; the stale label predated the retirement of Redistill).

### 2.0.0 -- 2026-09-06

Removed Consolidate and Recollect contracts plus the Redistill API. Updated DistilledRecall fields and defaults from both ports. Corrected the catalog description.

### 1.19.0 -- 2026-09-06

Redistill section and concordance rows removed. `Redistill.swift`,
`redistill.rs`, and the catalog descriptor were deleted (not merely
unwired from the MCP surface). The §6a Redistill subsection, the three
concordance rows (recipe, input, output), and the stale 1.18.0/1.17.0/1.16.0
changelog claims that "redistill retained as substrate" are removed.
Catalog count corrected to 29.

### 1.18.0 -- 2026-09-05

`moot_distill` and `moot_redistill` MCP surfaces retired.
AriaMcpKit returns `methodNotFound` for both tools. Swift tool count
drops from 82 to 80 (with vault).

### 1.15.0 -- 2026-08-25

- `GroundedSynthesis.Output` gains `rankedIDs: [String]` (Rust
  `GroundedOutput.ranked_ids: Vec<String>`): the ranked, capped,
  provenance-gated pool's drawer IDs in rank order, exposed so the ARIA
  candidate section renders the recipe's own two-lane ranking
  (ARIA_MCP_SPEC 2.0.0 § 8.7) instead of re-deriving an order. Swift
  `Output.init` gains the parameter (source-breaking for direct
  constructors; the recipe is the only in-repo constructor).

### 1.14.0 -- 2026-08-21

- `WalkRecall` static enum namespace (D10): `WalkStage`, `WalkMatch`,
  `WalkRecallOutcome` types added. `WalkRecall.run(kit:handle:query:filter:limit:now:)`
  → `WalkRecallOutcome`. Rust: `walk_recall::run(...)` → `WalkRecallOutcome`
  (shares `PreciseMatch`). Constants: `stage1Preset = "session_hybrid"`,
  `stage1Pool = 20`, `stage2Composition = "hamming+text"`,
  `stopThreshold = 0.25`. Helper: `isConfident(_:)` / `is_confident(scores)`.
  Both ports registered in catalog as entry 29. MCP surface: `moot_recall_walk`.

### 1.13.0 -- 2026-08-20

- M4 single-derivation: PreciseRecall and TemporalRecall no longer call
  `QueryLatticeAnchor.derive(from:)` / `query_anchor()`. The §8.3 lattice
  anchor now comes from `GLKRecallResult.queryLatticeAnchor` /
  `query_lattice_anchor`. No changes to the public recipe signatures
  (`PreciseRecall.run` / `run_precise_recall`, `TemporalRecall.run` /
  `run_temporal_recall`) or their return types.

### 1.8.0 -- 2026-08-06

- `ConnectedRecall.run(kit:handle:query:wing:filter:limit:seeds:steps:
  restartProbability:)` → `[ConnectedMatch]` (id, room, content,
  source anchor|walk|both). Rust: `run_connected_recall(...)`.

### 1.7.0 -- 2026-08-06

- `GroundedSynthesis.Input` gains `query: String? = nil` (raw text for
  the scored lane); `groundingPoolBound` published on the recipe type.

### 1.6.0 -- 2026-08-06
`GroundedSynthesis.Input` extended with `cueTerms: [String] = []` and `cap: Int? = nil`.
Both Swift and Rust `run_grounded_synthesis` signatures updated accordingly.

### 1.5.0 -- 2026-07-16
Closed two missing RecipeError cases in both ports (verifier gap):

- § 4 Swift `RecipeError`: added `tooManyPlans(count: Int, maximum: Int)` and
  `tooManyOriginEntries(count: Int, maximum: Int)` (cases 7 and 8); both were
  present in `RecipeError.swift:63,69` but absent from the doc.
- § 4 Rust `RecipeError`: added `TooManyPlans { count: usize, maximum: usize }` and
  `TooManyOriginEntries { count: usize, maximum: usize }` (cases 7 and 8); added
  public constants `MAX_MIGRATION_PLANS = 20` and `MAX_MIGRATION_ORIGIN_ENTRIES = 5000`
  (`error.rs:65-66`).
- § 4 prose note: updated case count reference from 6 to 8.
- § 5 migration benchmark throws description: added `tooManyPlans` and
  `tooManyOriginEntries` guards (DoS bounds) to the guard sequence, placed before
  `duplicatePlanName` to match the enforcement order in `migration_orchestration.rs`.
- Concordance table "Recipe error" row: updated "6 cases" to "8 cases" and named the
  two new DoS-guard cases.

### 1.4.0 -- 2026-07-16
Additive audit (MX-TAB dataset series + distillation-family + new lenses):

- § 6 header updated: "eighteen" → "twenty" reasoning-lens recipes.
- § 6 Surprise: updated `contradiction` entry to reflect catalog rename to
  `cohesion`; added `lens_contradiction` and `node_motion` as catalog-only
  lens entries (descriptor registered, implementing recipe forthcoming in both
  ports).
- Added § 6a: Distillation-family recipes: full Swift/Rust signatures for
  `Consolidate`, `DistilledRecall` (with `DistilledDiscriminationLevel` and
  `DistilledMatch`), and `Recollect` (with `ExpandedSource` and
  `RecollectError`). Notes the `VerbDispatchError` vs `RecipeRunError`
  difference in `run_consolidate`, and the extra `VerbDispatch` arm in
  Rust's `RecollectError`.
- Added § 6b: Dataset analysis utilities: full Swift/Rust signatures for
  `DatasetAssociations`, `DatasetCohesion` (with `DatasetColumnValue`,
  `RowAnomalyScore`, `DatasetCohesionOutput`), and `DatasetComplexity`
  (with `ColumnEntropyOutput`). Noted as non-catalog, non-Recipe utilities.
- § 7 catalog count updated: 25 → 30; full catalog listing updated.
  Added catalog-only lens note.
- Concordance tables: updated `contradiction` row (catalog name now `cohesion`);
  added rows for `cohesion`, `lens_contradiction`, and `node_motion` catalog
  entries; added distillation-family concordance section (7 new rows);
  added dataset analysis utilities concordance section (7 new rows).

### 1.3.0 -- 2026-06-21
the node-integrity contract native node ID migration: renamed `DismissalRate.room` →
`DismissalRate.nodeId` (Swift struct field, `Bias.swift:9`). The field now
carries the parentNodeId UUID (room node in the containment tree) rather than
a display room name. Updated concordance row for DismissalRate (§ 5, row 589).
Rust port uses inline tuple `(String, f64)`: unaffected by field rename.

### 1.2.0 -- 2026-06-17
Additive (A-2 exploratory-recall): added `exploratoryRecall` to the capability enum
(§ 3, 8→9 cases) in both ports. Added the `recall_exploratory` recipe (both ports):
Swift `ExploratoryRecall: Recipe` with nested `Input`/`Output` + `ExploratoryResult`;
Rust `run_exploratory_recall` + `ExploratoryRecallOutput` + `ExploratoryResult`. Both
build a RowId adjacency from the tunnel graph and delegate to
`RandomWalks.walkWithRestart`/`walk_with_restart`; RNG seed derived via FNV hash64.
Added concordance rows for the recipe and its result type. Updated catalog count
(24→25) and added `recall_exploratory` to the catalog prose.

### 1.1.0 -- 2026-06-17
Additive: new `ShapedRecall` recipe (both ports): a
single parameterized recall recipe driven by a named GLK `RecallShape` preset
(`shaped_recall` in the catalog). Swift `ShapedRecall: Recipe` with nested
`Input` (query/preset/filter/limit) and `Output` (matches/appliedPreset); Rust
`run_shaped_recall` returning `ShapedRecallOutput`. Resolves the preset to its
signed-weight shape via `RecallShape.preset` and runs `.unionBest`/`.matrixAware`
recall with it; `"balanced"` (and any unknown name) runs unsteered, byte-identical
to today's `.unionBest`. Reuses `PreciseMatch` as the per-match result. The catalog
gains one entry (`shaped_recall`), shifting the count to 24. Conformance:
`ShapedRecallTests.swift` / `shaped_recall.rs #[cfg(test)]` + the catalog parity
tests.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

### 1.8.1 -- 2026-08-06
Added `session_hybrid` as a named preset supported by `ShapedRecall.run()` in
both Swift and Rust. The preset name routes through the hybridRecall scoredLane
seam (Swift) / shaped recall + inline fusion (Rust) and applies
`SessionHybridFusion` temporal-window + speaker-aware boosts post-processing.
New types: `SessionHybridFusion` (Swift `enum`, Rust `session_hybrid_fusion` module).
No change to `ShapedRecall.Input`/`Output` signatures or the `RecallShape` API,
`session_hybrid` is a new name in `RecallShape.presetNames` only.- **1.12.0 (2026-08-20)**, PreciseRecall/TemporalRecall reduction queries now carry udcCode+qid from QueryLatticeAnchor (both ports); no tool-surface changes.

- **v1.11.0 (2026-08-20)**: TemporalRecallOutcome.windowSource gains the value "date-seeking" (windows remain empty in that mode). No signature changes.

- **v1.10.0 (2026-08-19)**: TemporalRecall.run gains `grab: TemporalGrab = .pool`; new `TemporalGrab` (pool|dated), `maxPadDays` (10), `rerankCap` (200); `TemporalMatch.padDays: Int?`; `TemporalRecallOutcome.grab`/`appliedPad`. Rust: `TemporalGrab`, `TEMPORAL_MAX_PAD_DAYS`, `TEMPORAL_RERANK_CAP`, `iso_to_epoch_ms`, run(...) gains the grab parameter.

- **v1.9.0 (2026-08-19)**: TemporalRecall surface: `TemporalRecall.run(kit:handle:query:filter:limit:pool:mode:from:to:) -> TemporalRecallOutcome`, `TemporalWindowMode` (loose|tight), `TemporalMatch`, `TemporalRecallError`; Rust `cognition_kit::run_temporal_recall` (+ TEMPORAL_DEFAULT_POOL, epoch_ms_to_iso).

## Earlier entries, moved from COGNITIONKIT_SPEC.md on 2026-11-13

### 6.2.0 -- 2026-11-06

MINOR (cognition-s325-read-seam; matches INTERFACE 6.2.0): the shipped ports now meet the
text parity this specification states. The `formal_concepts` and `distilled_recall` catalog
descriptors match byte for byte in both ports (I-5, C-8; Rust takes the Swift text). Swift
`AnchorNotInRecalledSetError` gains a `description` equal to the Rust `Display` text, and the
Rust temporal-recall tight-mode refusal carries the Swift message text (§ 6, § 4.12). No rule
text changed, and no § 10.1 entry closes: K-12 records the error type shape, which is unchanged.
§ 10.1 K-8 adds that the shared `formal_concepts` descriptor names cover deltas and the
Duquenne–Guigues implication basis, which the Rust recipe does not yet return.

### 6.1.0 -- 2026-11-05

MINOR (cognition-glk-locus-now; behaviour change, no public CognitionKit signature change):
Swift `MigrationBenchmark` forwards `Input.now` unchanged to NeuronKit
`deriveBranch(name:from:in:now:)` and GeniusLocusKit `BranchHandle.capture(_:now:)`.
Branch snapshot and migrated rows are filed at `Input.now`; snapshot copies keep their
source `eventTime`. Rust already forwards its caller's epoch milliseconds unchanged.
§ 4.1 states the branch-row clock, and § 9 and § 10.1 K-5 narrow the remaining gap to
Swift clockless GLK `recall` and `querySignal` paths. Confirmation instants, guard order,
outcomes and telemetry units are unchanged.

### 6.0.0 -- 2026-11-03

MAJOR (cognition-glk-write-instant; public signature change, VERSIONING.md § 1.1): both
Swift `MigrationBenchmark.confirmPromotion` overloads take a required trailing `now: Date`
(`confirmPromotion(winnerPlanName:output:estate:kit:now:)` and
`confirmPromotion(winnerBranchID:discardBranchIDs:estate:kit:now:)`). Each forwards it
unchanged to NeuronKit `promoteBranch(_:replacing:in:now:)`, with no default and no
wall-clock read. The confirmation is a separate caller operation: the run's `Input.now` is
not used for it. Rust takes `now` (epoch milliseconds) on its confirm functions already,
so the Rust ports are unchanged. Changed: § 4.1 *The confirmation instant* (new, under the
caller's `now` paragraph) states the forward and the open stored-row time limit (S-282,
K-811, NeuronKit and LocusKit lanes); the by-id, by-name and error-text paragraphs name the
new Swift signatures. No guard, refusal order, outcome or time unit changed. § 10.1 K-5 is
unchanged: it lists no confirmation step.

### 5.1.1 -- 2026-10-29

PATCH (cognition-k18-doc-close): documentation only, no behaviour or signature change in
CognitionKit. NeuronKit 3.1.6 makes `hybridRecall` propagate the provisioned recall-tuning
read error and the `chest_recall_diversity` preference read error, so Swift
`GroundedSynthesis` and the `session_hybrid` path of `ShapedRecall` rethrow GeniusLocusKit's
error and return no output. § 4.1 Tuning states this. § 10.1 K-18 keeps its number,
narrowed and retitled to the GeniusLocusKit residue (the tuning verb turns a refused or
failed manifest read into the default manifest, and the ports differ on which mount states
raise; GeniusLocusKit lane), and records that Rust grounded synthesis reads no
`chest_recall_diversity` preference (K-17). No requirement was removed.

### 5.1.0 -- 2026-10-28

MINOR (s197-declared-reads; S-197, PersistenceKit refuses undeclared reads): behaviour
change, no public signature change. Connected recall (§ 4.13 step 5): a failed walk-only
hydration is the recipe's error in both ports (Swift rethrows GeniusLocusKit's error, where
it used to become an empty hydration; Rust returns `RecipeRunError::Substrate` with operation
`get_drawers_matching_frame`, where it used to be ignored) and never yields a partial result.
Rust hydrates through the GeniusLocusKit verb `EstateCoordinator::get_drawers_matching_frame`
instead of a direct LocusKit estate call, and drops a walk-only id the caller filter excludes,
which it used to emit with empty content. Precise recall (§ 4.10): the recipe reads the
estate's provisioned recall tuning to apply a tuned `mmr_lambda`; an absent manifest is the
default, and a read error now propagates in both ports (Rust operation
`provisioned_recall_tuning`) where it used to fall back to the default. Grounded synthesis
(§ 4.1): the tuning precedence is stated; Rust now returns a tuning read error as
`RecipeRunError::Substrate` with operation `provisioned_recall_tuning` where it used to keep
the caller's tuning. § 10.1 adds K-18:
Swift grounded synthesis reads the manifest through NeuronKit `hybridRecall`, which absorbs
the error, and the GeniusLocusKit verb in both ports turns a failed manifest read into the
default. Assisted recall (§ 4.15) is unchanged: it absorbs signal-read failures into its
`unavailable` receipt by contract.

### 5.0.0 -- 2026-10-25

MAJOR (cdl-limits): public signature change. Swift `DistilledRecall.Input` requires
`referenceExpansionLimits: ReferenceExpansionLimits` and `now: Date`, and gains
`compressionWorkLimit` (default 16384). Rust `run_distilled_recall` and
`run_distilled_recall_with_compression` require `limits: ReferenceExpansionLimits`; their
`now` is `i64` epoch milliseconds. `DistilledRecallInput` gains `compression_work_limit`.
The limits construct `ContextDistiller` in both ports. The learned-compression scorer
deadline is the caller's `now` plus 30 seconds (Swift) or 30000 ms (Rust). The preservation
default is `bounded` in both ports; the earlier text named `completeSourceOnFailure` as the
default, which was a documentation error (the code already defaulted to `bounded`). The limits are
forwarded and bind only complete-form dispatch, which the retained v23 converter does not
reach, so no rendered output is claimed to change. The
`Recipe.run(input:estate:kit:)` protocol entry is unchanged. K-5 stays open: Swift recall
takes no clock.

### 4.0.7 -- 2026-10-23

PATCH (R-265, K-433). 4.0.6 is superseded as a forward fix. Every callee on the Rust live
migration path takes `now` as epoch milliseconds, the unit LocusKit stores in `filed_at`
and `event_time`, so `now` reaches branch derivation, the branch capture, promote and
discard unchanged, as it did in 4.0.5; only the recipe-run telemetry `ts` is `now / 1000`.
4.0.6 sent `now / 1000` into those callees and filed derived, captured and promoted rows
in 1970. The statement of seconds in GeniusLocusKit and NeuronKit comments was stale text.
No public signature changed.

### 4.0.6 -- 2026-10-23

PATCH (R-263, K-433). The Rust live migration path keeps `now` in epoch milliseconds
at its public entry points and passes `now / 1000` (epoch seconds) to branch
derivation, the branch capture, promotion and discard, because GeniusLocusKit stores
seconds in `filed_at` and `event_time`; the benchmark recall and `evaluated_at` keep
milliseconds. Before, a millisecond `now` stamped promoted rows 1000 times too large.
Swift is unaffected (`now: Date`, no number reaches a branch verb). No public signature
changed.

### 4.0.5 -- 2026-10-23

PATCH, documentation only. The Rust live migration benchmark and its confirmed promotion
reach the COW branch verbs through NeuronKit `branch_ops` (`derive_branch`,
`promote_branch`) instead of calling the GLK verbs directly; `now` is forwarded
unchanged. No public signature or requirement changed.

### 4.0.4 -- 2026-10-21

PATCH, documentation only. The pair is on one version again (R-2); the SPEC was
at 4.0.3 and the INTERFACE at 4.0.1. The Swift migration benchmark telemetry gate
is renamed `migrationBenchmarkRecipeRunTsIsCallerNowInSeconds`, the twin of Rust
`migration_benchmark_recipe_run_ts_is_caller_now_in_seconds`, and the Rust SQLite
gate `migration_benchmark_sqlite_recipe_run_ts_is_caller_now_in_seconds` carries a
note that it is Rust only, because Swift has no SQLite entry point. No public
signature or requirement changed.

### 4.0.3 -- 2026-10-20

PATCH, documentation only. BUG K-155 is recorded beside the § 4.7 `session_hybrid`
and § 4.11 Stage 1 notes and K-3(a), and § 10.1 adds K-17: Rust grounded synthesis
and `session_hybrid` call GeniusLocusKit recall instead of NeuronKit hybrid recall,
so no Rust recall telemetry carries the caller's `now` and two Swift gates
(`groundedSynthesisStampsCallerNow`, `shapedRecallSessionHybridStampsCallerNow`) have
no Rust twin. The port difference was already in force; no requirement was removed
or weakened. The 4.0.2 entry no longer cites a review identifier that this
document does not define.

### 4.0.2 -- 2026-10-20

PATCH, documentation only. The Swift grounded-synthesis and bias telemetry
gates are renamed to match their Rust twins:
`groundedSynthesisRecipeRunTsIsCallerNowInSeconds` (twin
`grounded_synthesis_recipe_run_ts_is_caller_now_in_seconds`) and
`runBiasBtUpdateTsIsCallerNowInSeconds` (twin
`run_bias_bt_update_ts_is_caller_now_in_seconds`). The Rust bias gate now checks
every `bt_update` sample, as the Swift gate does. The old Swift grounded-synthesis name is replaced in
the 3.0.1 changelog entry as well, so no cite names a test that no longer exists. No
requirement was removed or weakened.

### 4.0.1 -- 2026-10-20

PATCH, documentation only. The recall room rule (§ 4.10) now states the
Rust/Swift divergence in room-name resolution as `BUG K-104`: the Rust
GeniusLocusKit resolver names a chest-filed drawer's chest as its room and
swallows storage errors, where Swift throws. No requirement was removed or
weakened.

### 4.0.0 -- 2026-10-20

MAJOR, because a public signature changed so that its callers must change. No
requirement was removed or weakened. Rust `run_migration_benchmark` takes a
required `now: i64` (epoch milliseconds) and stamps its recipe-run start and
complete telemetry with `ts = now / 1000`; it no longer reads `SystemTime`. Swift
`MigrationBenchmark.Input` gains a required `now: Date`
(`init(origin:plans:now:)`): the recipe-run `ts` is `now.timeIntervalSince1970` and
each benchmark's `evaluatedAt` is `now`, where `run` read `Date()`. Swift
`GroundedSynthesis.run` stamps its recipe-run telemetry with
`input.now.timeIntervalSince1970` (no signature change), so both ports stamp the
caller's `now` in seconds. Rust `run_migration_benchmark_sqlite` keeps its
signature; its `now` is stated as epoch milliseconds and is forwarded to
`run_migration_benchmark`. § 4.1 states the caller's `now`; § 4.7 and § 4.15
state, per port, which call receives the shaped and assisted recall `now`; § 9
and § 11.1 state that no recipe body reads the wall clock. § 10.1 K-5 is
retitled: what remains is Swift recipes unable to forward `now` into the clockless
GLK `recall`, `querySignal`, branch derivation and capture verbs, with the owed
change named in both lanes that hold it: GeniusLocusKit (`recall`, `querySignal`,
`glkDeriveBranch`, `BranchHandle.capture`, each taking `now: Date`) and NeuronKit
(`deriveBranch(name:from:in:now:)`, forwarding it). § 4.1 names the same two lanes.

### 3.2.0 -- 2026-10-20

MINOR: behaviour change, no public signature change. The § 4.10 room rule now
holds for every recall recipe in both ports. Swift `ShapedRecall` (preset and
`session_hybrid` paths, so `runAssisted`, and the `matches` projection of the
stored-signal path), `SimilarRecall`, `TranscriptRecall` and `ScopedRecall`
emit the room display name, the empty string for an unknown parent node id,
resolving the map through GeniusLocusKit `resolveNodeNames`; Swift walk recall's
Stage 1 rows now match Stage 2. Rust `scoped_recall::run_scoped_recall` resolves
`ScopedMatch.room` through `EstateCoordinator::resolve_drawer_node_names`, and
Rust `shaped_recall::run_signal` uses its `node_names` argument for the projected
matches. The stored-signal result items keep the raw parent node id. § 4.10
states the resolver input rule (nil and empty ids dropped, deduplicated, sorted,
no call when none remain) and its one helper per port; §§ 4.6, 4.7, 4.8, 4.11
and 4.14 cite the rule. Removed from § 10.1: K-16 (Swift raw node id rooms,
closed by this change).

### 3.1.0 -- 2026-10-20

MINOR: behaviour change, no public signature change. § 4.10 states the room rule:
a precise-recall match's `room` is the room display name from a node-name map
keyed by the drawer's parent node id, the empty string when the id is unknown,
never the raw id. Swift `PreciseRecall`, `TemporalRecall` and `ConnectedRecall`
resolve the map inside the recipe through GeniusLocusKit `resolveNodeNames` and
pass it to NeuronKit `ReductionCandidate.from(hit:coarseRank:nodeNames:)`; Rust
precise and temporal recall keep taking it as the caller's `node_names`, and Rust
`run_connected_recall` resolves it through
`EstateCoordinator::resolve_drawer_node_names`. Connected-recall rows, anchor and
walk-only, carry the display name in both ports (§ 4.13), where Swift walk rows and
every Rust row carried the raw parent node id. § 4.12 and § 4.13 cite the rule;
§ 4.13 names the new connected-recall gates. § 10.1 adds K-16: Swift shaped,
similar and transcript recall still emit the raw parent node id, so Swift walk
recall's Stage 1 and Stage 2 rows differ.

### 3.0.1 -- 2026-10-19

PATCH: behaviour fix, no signature change. Rust grounded synthesis stamps the
`cognitionkit.recipe.run` `ts` in epoch seconds, as § 11.1 requires: the caller's
`now` (epoch milliseconds, the recall clock's unit) divided by 1000. Both ports are
pinned by tests: Rust `grounded_synthesis_recipe_run_ts_is_caller_now_in_seconds`
(`rust/tests/cognitionkit_telemetry_tests.rs`), Swift `groundedSynthesisRecipeRunTsIsCallerNowInSeconds`
(`CognitionKitTelemetryTests.swift`). § 10.1 K-5 and § 11.1 state the unit.

### 3.0.0 -- 2026-10-19

MAJOR, because public Swift signatures changed so that their callers must change. No
requirement was removed or weakened. The Swift signature additions below
are source-breaking for Swift callers: the new `now: Date` parameters are required,
with no default, on Swift `Bias.run`, `GroundedSynthesis.Input`, `ShapedRecall.Input`
(the preset and explicit-signal initializers) and `ShapedRecall.runAssisted`. The
callers of those signatures live outside this lane (§ 1.2, Boundary) and must be
migrated by their owning lanes; this document does not migrate them.

The change itself is that every recipe that stamps telemetry from a time takes that
time from the caller. A NeuronKit change made the Bradley-Terry telemetry
timestamp a caller parameter (`learnedPreference(records:now:)`, Rust
`learned_preference(records, now_epoch_secs)`); before it, NeuronKit supplied the time
itself. Rust `run_bias` takes `now` as epoch milliseconds, the recall clock's unit,
and converts it to seconds at that call. Swift `Bias.run` passes its new `now` to
`NeuronKit.learnedPreference(records:now:)`.
Swift `GroundedSynthesis.Input.now` and `ShapedRecall.Input.now` reach the hybrid
recall telemetry through `hybridRecall(now:)`; `ShapedRecall.Input.now` reaches that
call only on the `session_hybrid` path. `WalkRecall.run` forwards its `now` into Stage 1
instead of discarding it. Section 9 states the clock rule once. Section 10.1 K-5 is
narrowed to the recipe-level telemetry timestamps that still read the wall clock. Sections
4.7, 4.11 and 4.15 state, per port, which recall call receives `now`.

### 2.18.0 -- 2026-10-19

MINOR, because a documented requirement was added to the by-name promotion and no
requirement was removed or weakened. The by-name form
(`confirmPromotion(winnerPlanName:output:estate:kit:)` and `confirm_migration_promotion`)
now refuses the whole call, before anything is promoted or discarded, when another
plan's branch is `won` or `merged`, with `userConfirmationRequired`, action
`discard branch <id> in terminal status <status>`, the same text as the by-id form
(R-135, on R-115 and R-131). Added: § 4.1 by-name item 7, the loser guard, and the
*Order note* under *By-name promotion*, which states how a report-disqualified winner
is ordered against the loser guard in each form. Changed: the § 4.1 by-name list
places the Rust-only winner-id parse refusal and the `promote unknown branch <id>`
arm at their real positions, marked Rust-only, and the error-text paragraph names the
by-name discard guard. No signature changed.

### 2.17.0 -- 2026-10-19

MINOR, because documented requirements were added to the Swift by-name form and
no requirement was removed or weakened. The by-name promotion
(`confirmPromotion(winnerPlanName:output:estate:kit:)`) now refuses a discarded
winner with `silentConceptLoss` and a `won` or `merged` winner with
`userConfirmationRequired`, with the same texts as the Rust by-name
`confirm_migration_promotion` (R-131). Added: § 4.1 *By-name promotion*, which
states the refusal order of both ports and the one sanctioned difference, Rust's
`promote unknown branch <id>` arm. Changed: the § 4.1 two-forms paragraph now
names the by-id and by-name guard orders separately, and the error-text
paragraph names the Swift by-name form. No signature changed.

### 2.16.0 -- 2026-10-19

MINOR, because one documented rule changed and no requirement was removed or
weakened. The by-id promotion (`confirmPromotion(winnerBranchID:discardBranchIDs:estate:kit:)`
and `confirm_migration_promotion_by_id`) still discards named active losers,
disqualified or not, and now refuses the whole call before anything changes
when a named branch is `won` or `merged` (R-115). This replaces the 2.15.0
§ 4.1 text that let the by-id list discard any named branch, a terminal one
included. Changed: the refusal texts of the by-id form, `confirmDiscard` /
`confirm_migration_discard` and the Rust by-name `confirm_migration_promotion`
use lowercase branch ids and lowercase statuses; the discard list is validated
in sorted order in both ports, and the first refused id in that order is named.
Guard order is stated in § 4.1. `failed` stays declared. No signature changed.

### 2.15.0 -- 2026-10-18

MINOR, because documented surface was added and one documented gap closed;
no requirement was removed or weakened. The migration benchmark no longer
discards disqualified branches. Each disqualified plan keeps its branch
`active` and carries a disqualification reason, the text `silentConceptLoss:
lost <N> concept(s): <ids>`, byte-identical in both ports. A marked branch counts toward the 64-branch
active limit until a confirmed discard. Promotion refuses a marked winner
(C-5). Added: § 4.1 the discard-only confirmed step (`confirmDiscard(branchIDs:kit:)`
in Swift, `confirm_migration_discard` in Rust), with the per-id outcome rules
and the all-or-nothing validation pass; the Rust by-id promotion
(`confirm_migration_promotion_by_id`) returns one outcome per named loser,
matching Swift. Removed from § 10.1: K-1 (auto-discard, closed by the
no-discard run) and K-9 (migration confirmation, closed by the per-id
outcome). The remaining K-numbers are unchanged. Rust
`discard_disqualified_branches` is removed. The § 4.1 confirmation-step text
was corrected in the same change: a discarded branch releases its copied rows
(its status stays in the registry), an unresolved by-id id reports `unknown`
instead of being skipped, and duplicate by-id ids collapse to one outcome.

### 2.14.0 -- 2026-10-14

Synced to the shipped code in both ports. MINOR, because documented surface
was added; no requirement was removed or weakened. Added: § 4.7 base
contract for shaped recall (presets, the `session_hybrid` path and how the
ports reach it), with the stored-signal text kept as § 4.7.1; § 4.10
precise recall; § 4.11 walk recall; § 4.12 temporal recall; § 4.13
connected recall; § 4.14 transcript recall with its catalog exemption;
§ 4.15 assisted recall; § 4.16 session hybrid-fusion helpers; § 4.17
dataset utilities; in § 4.1 the grounded-synthesis lanes, `cap`, provenance
gate and Rust provenance-gate entry points, and the migration confirmation
step with both ports' discard surface; in § 4.3 Rust
`run_formal_concepts_receipt`; in § 3 the kit's other imports; in § 6 the
recipe-specific errors outside the closed guard set; § 10.1 known
nonconformance in the shipped ports (K-1 to K-15: rule departures,
including the Rust migration benchmark's missing capability gate under
K-3, C-7 parity gaps, and the Rust capability-gate error shape as K-15; the
rules themselves unchanged). Corrected: the § 1 family list
(five families: foundational, reasoning lenses, analytics, recall recipes,
dataset utilities; the catalog as a separate registry of thirty entries)
and its section numbers; § 1.1 placed under § 1, with § 1.2 for the
consumer paragraph; § 4.2 states eighteen lenses implemented per port plus
the catalog-only `node_motion` and `lens_contradiction`, and gives the
catalog names `trust_grounded_synthesis` and `partial_cue_recall`; the
analytics recipe bodies moved from § 4.5 to § 4.3; the § 8 and C-7 family
lists now include `shaped_recall` and `walk_recall` and § 8 gives the
thirty-entry order; C-7 replaces "the three distillation-family recipes"
with inline distilled recall alone: `Consolidate`, `Recollect` and
`Redistill` were removed from both catalogs, and the retirement ledger
records the retirement of the stored-distillation technique they
implemented; § 4.2 states that `trust_grounded_synthesis` declares and
gates `synthesize` in both ports and the other lens descriptors declare
none; § 11 telemetry step count
(drawers after `cap`), metric value, visibility, guard list and the
per-port `ts` source.

### 2.13.2 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 2.13.1 -- 2026-10-12

Combines the entries of two development lines (one to 2.13.0, the other to 2.13.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, newest date first.

### 2.13.0 -- 2026-10-10

§ 4.9: new recipe ComposedRecall (`recall_composed`), the composable recall executor: gather (recall-door searches and GLK chain walks, combined by union, intersection or feed), sequence, select and return slots filled by the caller's configuration, every computation GeniusLocusKit's; `ComposedRecallConfig` decodes from the same JSON in both ports; registered in the catalog in both ports (30 entries). § 6: the recipe-guard set gains `invalidConfiguration` (parameter path and reason) and lists `invalidCap`. § 4.8: the body entry for ScopedRecall, whose tunnel stage reads its anchors' tunnels in one batched read (LocusKit `activeTunnels(kinds:touching:direction:)`). Gates: `ComposedRecallTests.swift` ↔ `rust/tests/composed_recall.rs`.

### 2.12.0 -- 2026-10-10

ScopedRecall's tunnel stage is bounded only by a denial-of-service guard: the far-end ceiling rises from 512 to 65,536, the recall pool's ceiling (GeniusLocusKit `recallPoolCeiling`). A cue that names a person reaches their profile, and every memory tunnelled to that profile (a whole history, over a thousand memories in a benchmark life) must join the scope; at 512 only a store-order prefix of it did. Gate: `ScopedRecallTests` "a person's whole tunnelled history joins the scope" ↔ Rust `a_persons_whole_tunnelled_history_joins_the_scope`, 600 children of one profile.

### 2.13.0 -- 2026-10-07

Free association matches the seed and the tunnel endpoints
up to letter case and reports each node's smallest stored spelling, both ports; the hash input is the seed text as
given (ARIA passes it lowercase in both ports); CK-FA-4 pins the recipe output in both ports.

### 2.12.0 -- 2026-10-01

Combines the entries of two development lines (one to 2.11.0, the other to 2.11.0). The two lines numbered some versions independently, so a version can appear once per line below; both entries are kept, the first-named line's first.

### 2.11.0 -- 2026-10-01

Combines the entries of two development lines (one to 2.7.1, the other to 2.10.0). The two lines numbered some versions independently, so a version number can appear twice below.

### 2.11.0 -- 2026-09-30

Every recall a recipe issues names its door on the request (`GLKRecallRequest.door`, § 4): precise, shaped (and its session_hybrid scored lane), temporal (both grabs), connected, distilled (both recalls), scoped (cue and search), transcript (`memory_recall_transcript`) and grounded synthesis (`synthesize`), both ports. The door names the trace row and the door-prefixed developer signal log file (GeniusLocusKit SPEC 4.36.0).

### 2.10.0 -- 2026-09-28

Combines the event-time line's entries (to 2.9.0) with the derived-signals line's entries (to 2.7.2). The two lines numbered some versions independently, so a version number can appear twice below; the event-time line's entries come first.

### 2.9.0 -- 2026-09-28

- ScopedRecall stage 1a'' (fact match) calls GLK `memoriesForFacts(seedFacts,
  factMatches)` / `memories_for_facts` once for all seed facts instead of
  `memoriesForFact` once per seed fact, so one drawer scan serves the whole
  stage. Seed facts are still walked in the same order and each fact's
  matches are the single read's, so the scope and its tags are unchanged.
  Both ports.

### 2.8.0 -- 2026-09-28

- ScopedRecall seeds facts from the GLK fact reads instead of the subject
  substring (the contract is DECISION_FACT_ANCHORED_CANDIDATE_RECALL_2026-09-28
  Decision 1). Stages, in order through one `seen` set:
  1a cue hits (unchanged); 1a' seed facts: `factsNearest(.text(cue),
  seedFacts)` in its order, then `factsMatchingText(cue, seedFacts)` in its
  order, deduplicated by fact id (first occurrence wins); each seed fact's
  non-empty `sourceDrawerID`, in that order, joins tagged `fact`; 1a'' fact
  match: for each seed fact in the same order,
  `memoriesForFact(fact, factMatches)`, each unseen drawer joins tagged
  `fact-match`; 1b tunnel far-ends of hits and fact sources only (not of
  fact-match drawers), cap 512. Precedence is insertion order: hit, fact,
  fact-match, tunnel. Empty when hits, fact sources and fact matches are all
  empty. No score floor. With no active span encoder `factsNearest` is empty
  and the BM25 read seeds alone; a fact with an empty search projection is
  then matched on its body half only. Defaults `seedFacts` 10,
  `factMatches` 10. Both ports; the gate test builds a memory reachable only
  through `memoriesForFact` and expects it tagged `fact-match`.

### 2.7.0 -- 2026-09-27

- ScopedRecall: the scope gains the source memory of every active fact whose
  subject carries the cue (case-insensitive substring, the fact verb's own
  selector, unbounded: the subject confines the set to one name), read
  through the ceilinged active-fact read; tunnel far-ends are taken from
  the cue hits and the fact sources alike. Matches carry
  `source: hit|fact|tunnel`. A cue with neither a hit nor a fact is an empty
  scope. Measured reason: on the MemBench ThirdAgent family the facts see
  the gold card in 24 of 25 items while the corpus-hit scope sees none.
  Both ports; the gate tests file a fact and expect its source tagged.

### 2.7.2 -- 2026-09-28

Combines the entries of two development lines (one to 2.6.0, the other to 2.7.1). The two lines numbered some versions independently, so a version number can appear twice below.

### 2.6.0 -- 2026-09-27

- New recipe ScopedRecall (`recall_scoped`): two inputs, two stages. A short
  `cue` is searched through the corpus lanes only (BM25 + vector, raw order,
  pool 20); every drawer an active tunnel links to a cue hit joins the hits
  (far-ends capped at 512, store order); that set is the scope. The full
  `query` is then searched inside the scope alone (a frame carrying
  `Filter.idIn(scope)` beside the caller's filter and wing; unionBest,
  matrixAware, full hydration), so membership comes from the cue and rank
  from the question. Matches carry `source: hit|tunnel`. An empty cue result
  is an empty scope, never the estate. Rust twin
  `scoped_recall::run_scoped_recall`. Gate: `ScopedRecallTests.swift` /
  `rust/tests/scoped_recall.rs`.

### 2.7.1 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 2.7.0 — 2026-09-23

Govern the opt-in DistilledRecall compression consumer, provider refusal/fallback and scoped-signal delegation.

### 2.6.0 — 2026-09-22

Add explicit stored-signal shaped recall while preserving preset behavior.


### 2.5.0 -- 2026-09-14

Added § 4.6: the `similar_recall` recipe (`1.0.0`), the paraphrase door over
the whole-record LSA lane wrapping `GeniusLocusKit.similarRecall` /
`EstateCoordinator::similar_recall`; nearest-first, no fusion, no rerank,
raw-cosine scores, both ports.

### 2.4.0 (2026-09-13)

Add the text-pair savings display helper with an internal enable check and optional skim accounting.

### 2.3.0 -- 2026-09-09

§ 4.5: the cross-port identity of the savings measurement is stated over identical inputs, with the Swift 50-row recall cap named as the reason the ARIA surfaces can feed different inputs.

### 2.2.0 -- 2026-09-09

§ 4.5 corrected: the recipe carries per-match `originalTokenCount` and `tokenCount`, not a summed `savings` field. The kit defines `DistilledSavings` and the display grammar as pure functions; the ARIA surface sums over the rows it actually emits. Withheld bodies never count on either side.

### 2.1.0 -- 2026-09-09

§ 4.5 extended: the `DistilledRecall` recipe output carries a `savings: DistilledSavings` field computed from the returned matches. Documents the measurement: original from `content`, returned from distilled text, same estimator (`ContextDistillLib.estimateTokens / TokenCompaction v1`) in both ports, estimates marked, growth reported as an increase, skim field defined but absent until applied, cross-port identical for identical estates, returned-records only.

### 2.0.0 -- 2026-09-06

Removed stored-factoid recipe contracts and documented inline recall over
original records.

### 1.14.0 -- 2026-08-21

- New recipe WalkRecall (`walk_recall`, D10): escalation-ladder recall that runs
  cheap Stage 1 (ShapedRecall / `session_hybrid` preset, pool 20) first and
  stops when the top-gap is confident (≥ 0.25). Stage 2 (PreciseRecall /
  `hamming+text` composition) fires only when Stage 1 is insufficient. The stop
  criterion mirrors `RecallDiscrimination.HIGH_MARGIN`. Both Swift and Rust ports
  ship; `is_confident` helper is testable in both ports. Registered as entry 30
  in `RecipeCatalog`/`catalog.rs`. The MCP surface is `moot_recall_walk`
  (AriaMcpKit both ports).

### 1.13.0 -- 2026-08-20

- M4 single-derivation: PreciseRecall and TemporalRecall no longer call
  `QueryLatticeAnchor.derive(from:)` / `query_anchor()`. Both recipes
  read the §8.3 lattice anchor from `GLKRecallResult.queryLatticeAnchor` /
  `query_lattice_anchor`: derived exactly once inside the GLK recall
  director. The `reductionQuery(for:)` private helper in Swift
  TemporalRecall (which called `derive()`) is removed and replaced with
  inline anchor construction from the result. Functional parity is exact:
  both ports produce the same `udcCode`/`udc_code` and `qid` values for any
  given query text.

### 1.8.0 -- 2026-08-06

- New recipe ConnectedRecall (`recall_connected`): scored anchor grab →
  multi-seed walk-with-restart (FNV-seeded, deterministic) over
  tunnels ∪ associations (both directions, drawer-endpoint edges) →
  RRF fusion → late hydration. Degrades to plain scored recall on a
  structureless estate, never below it. Rust twin
  `connected_recall::run_connected_recall`.

### 1.7.0 -- 2026-08-06

- GroundedSynthesis grounding pool: the recipe OWNS both lanes. Lane A =
  base frame + OR of contentMatches cue predicates; lane B = scored
  search over the raw query (`Input.query`), both bounded by
  `groundingPoolBound` (200). Lane weighting moved into hybridRecall
  (the recency-shall-not-dominate invariant); the recipe passes caller
  tuning through. Degraded contract: on an estate whose scored lane
  yields no scoring-evidence hits, hybrid grounding behaves exactly like
  lexical-only grounding.

### 1.6.0 -- 2026-08-06

- GroundedSynthesis keyInsights bound: cue-grounded runs excerpt EVERY
  capped survivor (maxKeyInsights = post-cap drawer count); digest runs
  keep the historical 3-row bound. Trial 3 measured 30/35 misses with
  the answer ranked into the capped set but invisible behind the 3-row
  excerpt.

### 1.5.0 -- 2026-08-06
`GroundedSynthesis.Input` gains `cueTerms: [String] = []` and `cap: Int? = nil`.
When `cueTerms` is non-empty, recall is passed through `HybridRecallEngine.rerank`
with the cue terms so the lexical lane is genuinely independent of the recency lane,
and the recipe OWNS the lane weights: it overrides the tuning's lane split to
lexical-dominant (1.0/0.0: recency strictly a tie-break, which the lexical
sort's input-order tie-break provides), because any blended weighting lets the
recency lane's pool-size-scaled rank spread override a one-step relevance
difference on large estates. The caller's `rrfK`, `mmrLambda`, and `pageSize`
still apply. `cap` is applied after rerank so only the top-N ranked drawers feed
synthesis: preventing a wide frame from overwhelming the synthesizer while still
surfacing the most relevant drawer regardless of filing date. Rust port mirrors
Swift.

### 1.4.0 -- 2026-07-16
Closed missing DoS-bound invariants (verifier gap):

- § 4.1 migration benchmark: added DoS-bound description (`tooManyPlans` at
  MAX_MIGRATION_PLANS = 20, `tooManyOriginEntries` at MAX_MIGRATION_ORIGIN_ENTRIES
  = 5000) with rationale (O(plans × entries) work) and the guard evaluation order.
  Both constants are enforced in `migration_orchestration.rs` before any branch
  derivation begins.
- § 6 error model: added `tooManyPlans` and `tooManyOriginEntries` to the closed
  recipe-guard set with their triggering conditions, guard-order placement, and
  the note that their Display/description messages match byte-for-byte across ports.

### 1.3.0 -- 2026-07-16
Additive audit (MX-TAB dataset series + distillation-family): updated § 1
purpose to cite twenty reasoning-lens recipes and add the distillation-family
recipe family. Updated § 4.2 header (18→20) and Surprise sub-section:
renamed `Contradiction` lens entry to `Cohesion` (`cohesion` in the catalog,
reflecting the catalog rename from `contradiction`); added `lens_contradiction`
(catalog-only, explicit KG contradiction detection) and a new "Diffusion node
layer" sub-section for `node_motion` (catalog-only). Added § 4.5
Distillation-family recipes (Consolidate, DistilledRecall, Recollect).
Updated § 8 catalog count (25→30) and C-7 recipe surface count. Updated
catalog-only lens entry clause in C-7.

### 1.2.0 -- 2026-06-17
Additive (A-2 exploratory-recall): added § 4.4 (exploratory-recall recipe family,
`recall_exploratory`) and the `exploratoryRecall` capability. The recipe delegates
entirely to `SubstrateML.RandomWalks.walkWithRestart` (B-1); gates on the new
capability (B-5); derives its RNG seed from the seed drawer id via FNV hash64
(B-6/I-6). Registered in the catalog (count → 25). Updated § 1 purpose summary,
§ 8 graduation roster, C-7, and C-8.

### 1.1.0 -- 2026-06-17
Additive: added the `shaped_recall` recipe, a single
parameterized recall recipe over the GLK named `RecallShape` preset roster. It
SEQUENCES one estate recall verb (`.unionBest`/`.matrixAware`) with a preset-
resolved signed-weight shape applied; it owns no math and no substrate state
(B-1/B-2), and `"balanced"` (or an unknown preset) runs unsteered. Registered in
the catalog as a parity anchor (catalog count → 24). The four ARIA filtering
adjectives compose ORTHOGONALLY with the preset (the preset ranks; the filter
filters). Conformance: `ShapedRecallTests.swift` / `shaped_recall.rs`.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

### 1.8.1 -- 2026-08-06
Added `session_hybrid` named preset support to `ShapedRecall`. When
`input.preset == "session_hybrid"`, `run()` routes through `runSessionHybrid()`,
which drives `hybridRecall` via the `scoredLane` seam and then applies
`SessionHybridFusion` temporal-window + speaker-aware boosts as a secondary sort
key. Three conformance invariants: (1) scoredLane enforces RECENCY-SHALL-NOT-DOMINATE;
(2) max combined boost 0.006 < cross-group evidence gap at rank >= 36 (evidence gate);
(3) no Date() inside boost math (determinism). Rust port uses an equivalent inline
fusion path (no scored_lane on Rust hybrid_recall). New: SessionHybridFusion.swift,
SessionHybridTests.swift (12 tests), session_hybrid_fusion.rs (9 tests).- **1.12.0 (2026-08-20)**: The precise and temporal doors derive the query's §8.3 lattice anchor (GLK QueryLatticeAnchor) and stamp it on ReductionQuery, so lattice-bearing reduction compositions (lattice, lattice+hamming, weighted-all, composite) score real anchor distance at recall. The default text composition does not read the anchor: default door behavior is unchanged.

- **v1.11.0 (2026-08-20)**, TemporalRecall date-seeking fork (Gap 3): when the query asks for a date but states none, loose mode ranks REAL-dated memories (eventTime != filedAt) first, the date is the answer and is read from the rows' event_time; windowSource reports "date-seeking". Tight semantics unchanged (still requires a window).

- **v1.10.0 (2026-08-19)**, TemporalRecall v2 (rulings Q1–Q3, 2026-08-19): (1) TemporalGrab arm, pool (lexical grab only) or dated (grab unioned with a date-indexed EventAfter/EventBefore store fetch over the max-padded windows); (2) sliding-window expansion, the window widens ±1 day at a time while members < limit, hard cap ±10, each member carrying its padDays distance; (3) deterministic within-window re-rank, members are affinity-folded by the PreciseRecall composition machinery and ordered pad-first (date proximity primary, affinity secondary), bounded by rerankCap 200 with coarse-order overflow. Outcome gains grab and appliedPad; matches gain padDays.

- **v1.9.0 (2026-08-19)**: Added TemporalRecall recipe: window resolution (explicit from/to wins over the query parse; tight without a window fails loud), wide body-free coarse grab (default pool 120), loose (membership-first stable re-rank, nothing dropped) and tight (filter) modes, late hydration of survivors. Decision record DECISION_SEARCH_STRATEGY_RECIPES_2026-08-19 item 4.

## 6.3.0 -- 2026-11-13

- 2026-11-13 — agent-af6948fb59d78ff39 (S-510, S-511): recipe matches carry the recall hit's span hit in both ports (Swift spanHit, Rust span_hit); Rust ConnectedMatch drops Eq and keeps PartialEq; Rust and Swift temporal recall fill a pool hit that has no span from the dated grab; the SPEC and INTERFACE name the field.

## 6.4.0 -- 2026-11-16

- 2026-11-16 — agent-ac2f1f1b351f1fd27 (K-104): connected and scoped recall refuse with a substrate error naming try_resolve_drawer_node_names when a room's node cannot be read, as Swift does, where they returned rows with empty room names.

## 6.5.0 -- 2026-11-16

- 2026-11-16 — agent-a42acc42503ef27ee (no K or R id): CognitionKit Rust try_run_estate_divergence resolves room names itself, as Swift EstateDivergenceLens does; a drawer whose node is unresolved is keyed by its parent node id; recall and resolver failures surface as SubstrateError; run_estate_divergence keeps its behaviour and signature; INTERFACE and AGENTS.md name the new form.

## 6.6.0 -- 2026-11-16

- 2026-11-16 — ck-divergence-spec (D438, no K or R id): COGNITIONKIT_SPEC § 4.2 estate divergence states that each estate's room names resolve on its own handle, an unresolved node keys by its parent node id, an empty estate gives zero before any name read, and recall or name-resolution failures propagate; no code change.

## 7.0.0 -- 2026-11-17

- 2026-11-17 — agent-a86b47ae32dee7c8e (no K or R id): CognitionKit Rust drops run_estate_divergence; try_run_estate_divergence is the single estate-divergence form, as Swift EstateDivergenceLens.run is. The ck_ed1 and ck_ed2 tests move from the unit module to rust/tests/integration/estate_divergence_minds.rs with their assertions unchanged, labelled CK-ED-1 and CK-ED-2 as their Swift twins; try_run_estate_divergence gains a shared-parents case in its unit tests. The public Rust function is removed; INTERFACE (both twins) and AGENTS.md name only the try form.

## 7.0.1 -- 2026-11-21

- 2026-11-20 — ck-k19-spec (S-683): The cognition specification states the refusal shape of the apriori rules mine when the estate is quiesced or draining, in both ports: an error that carries the estate's refusal, never an empty rule set. The two named twin tests are not yet in the tree; the lane that writes them adds them.

## 7.0.2 -- 2026-11-28

- rqzlvlvyurtosoytsrmxslypsswnptrp: CognitionKit: COGNITIONKIT_SPEC names try_resolve_drawer_node_names for Rust room resolution (connected, scoped recall and the estate divergence lens) and closes K-104

## 7.0.3 -- 2026-12-09

- tmqxtylztwutyozomkypskoolntorykm: land tmqxtylztwutyozomkypskoolntorykm (zone/CognitionKit)
- zkxuxszlxoxttxxwtkvkptvtrutxyttm: land zkxuxszlxoxttxxwtkvkptvtrutxyttm (zone/CognitionKit)
- xqonnyloolssvusqrxsktuqxykumwusr: land xqonnyloolssvusqrxsktuqxykumwusr (CognitionKit)

## 7.0.4 -- 2026-12-09

- wptoyunrwmkquwsrlolsvmttsyvqzkyq: land wptoyunrwmkquwsrlolsvmttsyvqzkyq (orc)

## 8.0.0 -- 2026-12-10

- xouoswynvmpulzmvrpsrmnlkqtzrmkzk: CognitionKit: Rust distilled recall returns its own DistilledRecallError; tests pass an explicit now to LocusKit

## 8.0.1 -- 2026-12-10

- mllnvpupurtzvrylrmvtzmukrnrxqozv: orc: zone SPEC text follows published code. GENIUSLOCUSKIT_SPEC names the Swift files after GeniusLocusKit's small-files split (dataset signature preimage in DatasetSignatureComputer.swift and its preimage extensions; recall routes in recallRoutes.swift and applyRecallRoutes.swift). COGNITIONKIT_SPEC section 6: Rust inline distilled recall with learned_required and an Unavailable receipt is DistilledRecallError::LearnedProviderUnavailable with Swift's reason text, and a GeniusLocusKit recall failure passes through as DistilledRecallError::Recall. Public twins regenerated. Doc-Level: patch

## 8.0.2 -- 2026-12-10

- srxmwnzzqwvxvlkmouurrrmqryrsyzkz: orc: COGNITIONKIT_INTERFACE and COGNITIONKIT_SPEC document confirmDiscard(branchIDs:kit:now:): the caller's instant reaches each branch's discard(now:), already-discarded ids are accepted, and confirmPromotion passes now to the losers' discards. Public twins regenerated.

## 8.0.3 -- 2026-12-10

- kruqmqprysrumkqlnystwwssmwxvqsol: CognitionKit scoped recall: the cue recall fails closed, so an estate with no Corpus seeds the scope from facts, their sources and tunnels, never the newest rows (both ports, twin tests). Docs: INTERFACE scoped recall no-Corpus sentence and twin rows; scoped-recall comments made true; AGENTS.md names confirmDiscard with now. Doc-Level: minor
- tkxnyryrmytkywtpqrumumzoqpklstvp: land tkxnyryrmytkywtpqrumumzoqpklstvp (orc)

## 8.0.4 -- 2026-12-10

- mnowzytrkzmouytyuvkopxqumxnyvnru: ck-zit-moves-1210: live-estate CognitionKit tests move to the integration group, bodies verbatim. Swift: new gated target Tests/Integration/CognitionKitIntegrationTests (declared only when GROUP is integration) holds ScopedRecallTests factMatchIsItsOwnRoute, ScopedRecallTests+NoCorpus, PreciseRecallTraceTests, MigrationConfirmationInstantTests and SentRequests, with verbatim copies of RecipeEstateReadsFake and its four extensions, FakeUnscripted, withSharedCognitionLock, CognitionTestMutex and branchSetupNow; the two read-fake ScopedRecall tests stay in unit. Rust: scoped_recall and scoped_frame become modules of rust/tests/integration/main.rs. Doc pass ck-docs-1210c: AGENTS.md and COGNITIONKIT_INTERFACE name the new locations; test comments corrected. No public surface change. FIX-FORWARD: Tests/Integration/CognitionKitIntegrationTests holds nine verbatim copies of unit test helpers that can drift; replace with one shared non-test support target (sev 3, CognitionKit). FIX-FORWARD: packages/kits/AriaMcpKit/rust/tests/aria_v2_scoped_recall_tests.rs:4 cites rust/tests/scoped_recall.rs, now rust/tests/integration/scoped_recall.rs (low, AriaMcpKit). FIX-FORWARD: docs/reference/COGNITIONKIT_SPEC.md:934 gives the old scoped_recall test paths (low, Orc-Moot doc; draft sent). FIX-FORWARD: zit CognitionKit runs no Swift integration check, so CognitionKitIntegrationTests first runs at landing (process, raised to Orc-Moot for creator).

## 8.0.5 -- 2026-12-10

- ssyqkoqzurlmyypuklplokxvxsusssoz: land ssyqkoqzurlmyypuklplokxvxsusssoz (orc)

## 8.0.6 -- 2026-12-10

- pkynqytrqwwlzsplvysnztqxlqluzunl: docs: COGNITIONKIT_SPEC/INTERFACE: MigrationBenchmark.confirmDiscard takes a required now in Swift (no default); SPEC 11.3 names Tests/CognitionKitTestSupport as the home of CognitionTestMutex and its cognitionTestMutex instance

## 8.0.7 -- 2026-12-11

- zowsltwyptvxqwxutxrvmmnxwxyysptq: ck-glk-now-stage2: CognitionKit passes its own instant to GeniusLocusKit's staged-now reads (I-8 stage 2, step 1). Swift: ScopedRecall.run(kit:handle:cue:query:filter:wing:limit:scopeHits:seedFacts:factMatches:now:) with now required (R-139), threaded to a new RecipeEstateReads requirement memoriesForFacts(_:factIDs:limit:now:); the clockless run and the clockless requirement stay unchanged beside them for one landing, until AriaMcpKit AriaV2GeniusLocusRecallLensAuthority+Execute.swift:53-55 passes now (Orc #61570), with no clock read in CognitionKit. Every zone caller passes its fixture instant. Rust: run_scoped_recall calls memories_for_facts_at with its now; tests call memories_for_fact_at and mutate_at. Docs: COGNITIONKIT_SPEC and COGNITIONKIT_INTERFACE name the new overload beside the clockless one; comments say now decides which drawers the fact-match read sees. Doc-Level: minor

## 8.0.8 -- 2026-12-11

- lxmkpxoqlxxzqwqyluwozptpxlltyyqq: squash zone/orc

## 8.0.9 -- 2026-12-11

- usxtkxuxvvlttlwsswsmytoruslxqmvq: land usxtkxuxvvlttlwsswsmytoruslxqmvq (CognitionKit)

## 9.0.0 -- 2026-12-11

- nooususnzzozyzzluplvwolpzqrvvlsx: CognitionKit: ck-glk-now-step3. CognitionKit reads no clock and calls no clockless GeniusLocusKit form: the staged clockless recipe entries, their inits and the clockless RecipeEstateReads recall forms are removed; every recipe input's now is required; ComposedRecall gathers and scores facts at the request's now; Moment and Rhythm pass now to the GeniusLocusKit fingerprint reads; the branch test fakes implement compareToParent(over:now:) and lose their unused clockless recall; the recording instant has one source and an unknown recipe throws instead of falling back. Doc-Level: none.
