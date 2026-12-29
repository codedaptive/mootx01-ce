---
title: CognitionKit Interface
version: 9.0.0
status: active
date: 2026-12-11
description: "Interface contract for COGNITIONKIT."
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - COGNITIONKIT_SPEC.md
  - NEURONKIT_INTERFACE.md
---

# CognitionKit Interface

Signatures only; behavior is cited to `COGNITIONKIT_SPEC.md`. Where the
Swift and Rust versions diverge in surface shape, both are shown. A recipe
realized in one version and not yet the other is marked: the SPEC requires
both (C-7), so an unmatched signature is a visible gap, not a contract.

Symbols are anchored by file and symbol name, not by line number. Where
this document states a requirement the code does not yet meet, the
requirement stands and the gap is marked **Known gap** with the code
location; the requirement is not withdrawn to match the code.

## § 1: Package layout

**Swift:** `packages/kits/CognitionKit/`
- `Sources/CognitionKit/`: public API + implementation
- `Tests/CognitionKitTests/`: conformance tests (swift-testing), one file per recipe
- `Tests/CognitionKitTests/Fixtures/`: the four shared JSON fixtures (see the
  concordance "Shared-vector conformance artifacts" for which port reads each) (`cognition_vectors.json`, `dataset_vectors.json`,
  `distilled_savings_vectors.json`, `composed_recall_cases.json`)
- `Package.swift`: manifest

**Rust:** `packages/kits/CognitionKit/rust/`
- `src/`: public API + implementation, conformance tests in a `tests` submodule per module (`<module>/tests.rs`)
- `tests/`: integration tests (`cognition_conformance`,
  `cognitionkit_telemetry_tests`, `composed_recall`,
  `distilled_savings_conformance`, `distilled_savings_text`,
  `signal_only_shaped_recall_tests`; `scoped_recall` is in `rust/tests/integration/`)
- `Cargo.toml`: manifest

## § 2: The Recipe contract (SPEC § 4)

**Swift**: a protocol; each recipe is a conforming type.

```swift
public protocol Recipe: Sendable {
    associatedtype Input: Sendable
    associatedtype Output: Sendable

    var name: String { get }
    var version: String { get }
    var description: String { get }
    var requiredCapabilities: [NeuronKitCapability] { get }

    func run(
        input: Input,
        estate: EstateHandle,
        kit: GeniusLocusKit
    ) async throws -> Output
}
```

**Rust**: each recipe is a free `run_*` function returning a typed
`Result`; the descriptor metadata lives in the catalog (§ 7). There is no
`Recipe` trait; the function signature is the contract.

## § 3: Capabilities (SPEC § 4, B-5)

**Swift**

```swift
public enum NeuronKitCapability: String, Sendable, Hashable, CaseIterable, Codable {
    case hybridRecall
    case synthesize
    case deriveBranch
    case promoteBranch
    case benchmark
    case runTournament
    case associationRuleMining
    case formalConceptAnalysis
    case exploratoryRecall      // gates RandomWalks.walkWithRestart (ExploratoryRecall.swift)
}

public let shippedNeuronKitCapabilities: Set<NeuronKitCapability>

public func verifyCapabilities(
    required: [NeuronKitCapability],
    available: Set<NeuronKitCapability> = shippedNeuronKitCapabilities
) throws
```

**Rust**

```rust
pub enum NeuronKitCapability {
    HybridRecall, Synthesize, DeriveBranch, PromoteBranch, Benchmark, RunTournament,
    AssociationRuleMining, FormalConceptAnalysis, ExploratoryRecall,
}
impl NeuronKitCapability {
    /// Declaration order; MUST match the Swift `allCases` order (9 entries).
    pub const ALL: [NeuronKitCapability; 9];
    /// The stable string identifier; identical to the Swift `rawValue` and
    /// to the serde rename.
    pub fn raw_value(self) -> &'static str;
}

/// Equal to `NeuronKitCapability::ALL` as a `Vec`. Twin of Swift
/// `shippedNeuronKitCapabilities`.
pub fn shipped_capabilities() -> Vec<NeuronKitCapability>;

pub fn verify_capabilities(
    required: &[NeuronKitCapability],
    available: &[NeuronKitCapability],
) -> Result<(), RecipeError>;
```

`verifyCapabilities` / `verify_capabilities` walks the stable
`CaseIterable` / `NeuronKitCapability::ALL` order and throws
`missingCapability` naming the first absent requirement (deterministic;
SPEC § 4, B-5). Swift takes the available set as a `Set` defaulting to
`shippedNeuronKitCapabilities`; Rust takes a slice and has no default (callers
pass `&shipped_capabilities()`).

Which recipes call the gate today. Swift: `GroundedSynthesis`,
`MigrationBenchmark`, `TrustLens`, `AssociationRules`, `AprioriRules`,
`FormalConcepts`, `ExploratoryRecall`, `ShapedRecall`, `SimilarRecall`,
`TranscriptRecall`. Rust: `run_grounded_synthesis*`
(`grounded_synthesis/run_grounded_synthesis_impl.rs`), `run_trust_grounded_synthesis`
(`trust_lens_recipe/run_trust_grounded_synthesis.rs`), `run_association_rules` and `run_apriori_rules`
(`association_rules_recipe/run_association_rules.rs`,
`association_rules_recipe/run_apriori_rules.rs`), `run_formal_concepts` /
`run_formal_concepts_receipt` (`formal_concepts_recipe/run_formal_concepts_receipt.rs`),
`run_exploratory_recall` (`exploratory_recall_recipe/run_exploratory_recall.rs`).

**Known gap (SPEC I-3, C-2, B-5; SPEC § 10.1 K-3).** The rule is that
every recipe declaring a capability calls the gate first and declares every
NeuronKit call it makes. The code departs from it in two ways:

- Rust migration benchmark never calls `verify_capabilities`: neither
  `run_migration_benchmark` (`migration_orchestration/run_migration_benchmark.rs`) nor anything in
  `migration_live/` (including `run_migration_benchmark_sqlite`) checks
  the `deriveBranch`, `benchmark` and `promoteBranch` capabilities the
  `migration_benchmark` descriptor declares. Swift `MigrationBenchmark.run`
  does. It is the only Rust recipe declaring a capability that skips the
  gate.
- Swift `ShapedRecall` calls NeuronKit `hybridRecall` on its
  `session_hybrid` path (`ShapedRecall.runSessionHybrid`) while declaring
  `requiredCapabilities = []`, and both catalogs carry `[]` for
  `shaped_recall`. Rust shaped recall does not call hybrid recall on that
  path (it uses the GLK shaped preset plus `session_hybrid_fusion::boost`),
  so the two ports also take different paths.

## § 4: Error model (SPEC § 6)

Both ports expose the same three shared error types (`RecipeError`,
`SubstrateError`, `RecipeRunError`). Both ports expose `SubstrateError` and
`RecipeRunError` as explicit typed wrapper types on their public surface.
Recipe-specific error types are listed after the shared ones.

**Swift**

```swift
public enum RecipeError: Error, Sendable, Equatable, CustomStringConvertible {
    case missingCapability(NeuronKitCapability)
    case insufficientBranches(minimum: Int, provided: Int)
    case duplicatePlanName(String)
    case silentConceptLoss(branchID: BranchID, lostConcepts: [String])
    case tournamentNoWinner(disqualifiedCount: Int)
    case userConfirmationRequired(action: String)
    /// More plans than the recipe admits (maximum: 20). Each plan derives a
    /// COW branch and runs concurrent heavy work, so an unbounded count is a
    /// resource-exhaustion vector. Raised before any branch is derived.
    case tooManyPlans(count: Int, maximum: Int)
    /// More origin entries than the recipe admits (maximum: 5000). Each entry
    /// is captured into every branch, making unbounded input O(plans × entries)
    /// work. Raised before any branch is derived.
    case tooManyOriginEntries(count: Int, maximum: Int)
    /// A non-positive `cap` (GroundedSynthesis).
    case invalidCap(value: Int)
    /// A configuration the recipe cannot run as written: `parameter` is the
    /// configuration path, `reason` what is wrong. Description:
    /// "RecipeError.invalidConfiguration: {parameter} {reason}." (ComposedRecall).
    case invalidConfiguration(parameter: String, reason: String)

    public var description: String { get }
    public var asRunError: RecipeRunError { get }
}

public struct SubstrateError: Error, Sendable, Equatable, CustomStringConvertible {
    public let operation: String
    public let detail: String
    public init(operation: String, detail: String)
    public var description: String { get }   // "SubstrateError.{operation}: {detail}"
}

public enum RecipeRunError: Error, Sendable, Equatable, CustomStringConvertible {
    case recipe(RecipeError)
    case substrate(SubstrateError)
    public init(_ e: RecipeError)
    public init(_ e: SubstrateError)
    public var recipeError: RecipeError? { get }
    public var substrateError: SubstrateError? { get }
    public var description: String { get }
}
```

**Rust**

```rust
pub enum RecipeError {
    MissingCapability(NeuronKitCapability),
    InsufficientBranches { minimum: i64, provided: i64 },
    DuplicatePlanName(String),
    SilentConceptLoss { branch_id: String, lost_concepts: Vec<String> },
    TournamentNoWinner { disqualified_count: i64 },
    UserConfirmationRequired { action: String },
    /// DoS bound: plans.len() > MAX_MIGRATION_PLANS (20). Raised before any
    /// branch is derived. Mirrors Swift `RecipeError.tooManyPlans`.
    TooManyPlans { count: usize, maximum: usize },
    /// DoS bound: origin.len() > MAX_MIGRATION_ORIGIN_ENTRIES (5000). Raised
    /// before any branch is derived. Mirrors Swift `RecipeError.tooManyOriginEntries`.
    TooManyOriginEntries { count: usize, maximum: usize },
    /// A zero `cap` (grounded synthesis). Mirrors Swift `RecipeError.invalidCap`.
    InvalidCap { value: usize },
    /// A configuration the recipe cannot run as written. Display:
    /// "RecipeError.invalidConfiguration: {parameter} {reason}." Mirrors Swift
    /// `RecipeError.invalidConfiguration`.
    InvalidConfiguration { parameter: String, reason: String },
}

/// DoS bounds on attacker-influenceable migration input.
pub const MAX_MIGRATION_PLANS: usize = 20;
pub const MAX_MIGRATION_ORIGIN_ENTRIES: usize = 5000;

pub struct SubstrateError { pub operation: String, pub detail: String }
impl SubstrateError { pub fn new(operation: impl Into<String>, detail: impl Into<String>) -> Self; }

pub enum RecipeRunError {
    Recipe(RecipeError),
    Substrate(SubstrateError),
}
impl From<RecipeError> for RecipeRunError;
impl From<SubstrateError> for RecipeRunError;
```

The `RecipeError` cases (10 total) and their `Display`/`description` strings match
across versions byte-for-byte (SPEC § 6). The `SubstrateError` description
format `"SubstrateError.{operation}: {detail}"` matches across versions.
The `RecipeRunError` description delegates to the inner type unchanged.
`MAX_MIGRATION_PLANS` and `MAX_MIGRATION_ORIGIN_ENTRIES` live in the `error`
module and are not re-exported at the crate root; the Swift twins are
`MigrationBenchmark.maxPlans` and `MigrationBenchmark.maxOriginEntries`.

**Recipe-specific error types**

| Error | Swift | Rust | Raised by |
|---|---|---|---|
| Anchor not in recalled set | `public struct AnchorNotInRecalledSetError: Error, Equatable, CustomStringConvertible { public let anchorID: String; public var description: String }` (`AnchorNotInRecalledSetError.swift`), thrown directly; `description` is the Rust `Display` text byte for byte | `pub struct AnchorNotInRecalledSetError { pub anchor_id: String }` + `new`, `Display`, `std::error::Error` (`error/anchor_not_in_recalled_set_error.rs`, re-exported); returned wrapped in `RecipeRunError::Substrate`, `Display` text `"AnchorNotInRecalledSetError: anchor drawer '{anchor_id}' not in recalled set"` | partial-cue recall |
| Temporal recall | `public enum TemporalRecallError: Error, CustomStringConvertible { case tightModeRequiresWindow; case invalidExplicitWindow(String) }` (`TemporalRecallError.swift`) | none: the same two conditions return `RecipeRunError::Substrate` with operation `temporal_recall` and the Swift `description` as `detail`, byte for byte | temporal recall |
| Learned compression unavailable | `public enum DistilledRecallCompressionError: Error, Sendable { case learnedProviderUnavailable(String) }` (`DistilledRecallCompressionError.swift`) | `pub enum DistilledRecallError { LearnedProviderUnavailable(String), Recall(VerbDispatchError) }` (`error/distilled_recall_error.rs`, re-exported) + `Display`, `std::error::Error`, `From<VerbDispatchError>`. `Display` is `"DistilledRecallError.learnedProviderUnavailable: {reason}"`, or GLK's own text for `Recall`. | distilled recall, learned strategy |
| Transcript strict stage missing | `TranscriptRecall.Error.missingStrictOutcome` (nested `public enum Error: Swift.Error, Sendable`) | none: `RecipeRunError::Substrate` with operation `recall_transcript` | transcript recall |

**Return types by entry point.** The foundational recipes, the catalog lens
recipes that read the estate, and the recall recipes return
`Result<_, RecipeRunError>` in Rust and `throw` in Swift. The exceptions in
Rust:

- `run_rhythm` and `run_precedence` take pre-fetched slices and return their
  output directly (no `Result`).
- `run_rhythm_from_estate` returns
  `Result<_, genius_locus_kit::coordinator::VerbDispatchError>`; `run_distilled_recall`
  and `run_distilled_recall_with_compression` return `Result<_, DistilledRecallError>`.
- `run_dataset_associations`, `run_dataset_cohesion` and
  `run_dataset_column_entropy` (§ 6b) are pure and return no `Result`.

Swift lens and recall entry points are `async throws`; they rethrow the
errors of the GeniusLocusKit and NeuronKit calls they sequence, plus the
recipe-specific errors above.

**Known gap (SPEC C-7 error parity, § 6, B-5; SPEC § 10.1 K-15).** A
failed capability gate is `RecipeError.missingCapability` in Swift. Rust
`run_grounded_synthesis*` and `run_trust_grounded_synthesis` propagate it
unchanged as `RecipeRunError::Recipe(RecipeError::MissingCapability(_))`.
Rust `run_association_rules`, `run_apriori_rules`, `run_formal_concepts` /
`run_formal_concepts_receipt` and `run_exploratory_recall` map it to
`RecipeRunError::Substrate(SubstrateError)` with operation
`capability_gate` and the `RecipeError` debug text as detail, so the
`MissingCapability` case cannot be matched there. Unreachable today: the
Rust callers pass `shipped_capabilities()`, which returns every capability,
so the gate cannot fail.

## § 5: Foundational recipes (SPEC § 4.1)

### Grounded synthesis

**Swift**

```swift
public struct GroundedSynthesis: Recipe {
    public struct Input: Sendable {
        public let frame: RecallFrame
        public let now: Date                      // caller clock; required, no default; forwarded to hybridRecall(now:)
        public let tuning: RecallFrameTuning      // default .default
        public let cueTerms: [String]             // lexical RRF lane; [] = recency lane only
        public let cap: Int?                      // drawers fed to synthesis, applied after rerank; nil = no cap
        public let query: String?                 // raw text for the scored second lane (BM25 + vector); nil = lexical only
        public let excludeProvenanceSensitive: Bool  // drop provenance-sensitive rows before synthesis
        public let scoredLaneScoring: GLKRecallScoring  // scoring of the query lane
        public init(frame: RecallFrame, now: Date, tuning: RecallFrameTuning = .default,
                    cueTerms: [String] = [], cap: Int? = nil, query: String? = nil,
                    excludeProvenanceSensitive: Bool = false,
                    scoredLaneScoring: GLKRecallScoring = .raw)
    }
    public struct Output: Sendable {
        public let context: ContextDocument
        public let drawerCount: Int
        // Drawer IDs of the ranked, capped, provenance-gated pool that fed
        // the synthesis, in rank order. The ARIA candidate section renders
        // this pool (ARIA_MCP_SPEC 2.0.0 § 8.7).
        public let rankedIDs: [String]
        public init(context: ContextDocument, drawerCount: Int, rankedIDs: [String])
    }
    /// Bound on each grounding lane's candidate pool (200).
    public static let groundingPoolBound = 200
    public init()
    public let name = "grounded_synthesis"
    public let version = "1.0.0"
    public let description: String
    public let requiredCapabilities: [NeuronKitCapability]  // [.hybridRecall, .synthesize]

    public func run(input: Input, estate: EstateHandle, kit: GeniusLocusKit) async throws -> Output
}
```

`run` throws `RecipeError.invalidCap` for `cap <= 0` before any work.

**Rust** (`grounded_synthesis.rs`): three entry points instead of the Swift
`excludeProvenanceSensitive` / `scoredLaneScoring` input fields.

```rust
/// Twin of Swift `GroundedSynthesis.groundingPoolBound`. Module path only
/// (`grounded_synthesis::GROUNDING_POOL_BOUND`); not re-exported at the crate root.
pub const GROUNDING_POOL_BOUND: usize = 200;

pub struct GroundedOutput {
    pub context: ContextDocument,
    pub drawer_count: usize,
    pub ranked_ids: Vec<String>,   // twin of Swift `rankedIDs`
}

/// Raw query-lane scoring, no provenance gate
/// (Swift: excludeProvenanceSensitive = false, scoredLaneScoring = .raw).
pub fn run_grounded_synthesis(
    coord: &EstateCoordinator, handle: &EstateHandle,
    frame: RecallFrame, tuning: RecallFrameTuning,
    now: i64,   // epoch MILLISECONDS (the recall clock's unit); the recall uses it as-is, and it is divided by 1000 for the recipe-run telemetry ts, which is epoch seconds
    node_names: &HashMap<String, (String, String)>,
    cue_terms: &[String], cap: Option<usize>, query: Option<&str>,
) -> Result<GroundedOutput, RecipeRunError>;

/// Raw query-lane scoring, provenance gate on
/// (Swift: excludeProvenanceSensitive = true, scoredLaneScoring = .raw).
pub fn run_grounded_synthesis_with_provenance_gate(
    /* same parameters as run_grounded_synthesis */
) -> Result<GroundedOutput, RecipeRunError>;

/// Caller-chosen query-lane scoring, provenance gate on
/// (Swift: excludeProvenanceSensitive = true, scoredLaneScoring = scoring).
pub fn run_grounded_synthesis_with_provenance_gate_and_scoring(
    /* same parameters as run_grounded_synthesis */, scoring: GLKRecallScoring,
) -> Result<GroundedOutput, RecipeRunError>;
```

All three return `RecipeError::InvalidCap` for `cap == Some(0)`. The Swift
input has no Rust counterpart for "provenance gate off, non-raw scoring". The
descriptor (name/version/description/capabilities) matches the Swift values
byte-for-byte (§ 7).

**Tuning (SPEC § 4.1).** Precedence is the caller's explicit `tuning`, then the
estate's provisioned recall-tuning manifest, then the spec constant; a caller
passing the default tuning gets the provisioned manifest in its place. Rust reads
the manifest with `EstateCoordinator::provisioned_recall_tuning`; an error from
that read is returned as `RecipeRunError::Substrate` with operation
`provisioned_recall_tuning`. Swift reaches the manifest through NeuronKit
`hybridRecall`, which propagates the error of that read and of its
`chest_recall_diversity` preference read (NeuronKit 3.1.6); `GroundedSynthesis`
rethrows GeniusLocusKit's error and returns no output. Rust grounded synthesis
does not read the `chest_recall_diversity` preference (SPEC § 10.1 K-17).

**Known gap (SPEC C-7 error parity, § 6; SPEC § 10.1 K-18; GeniusLocusKit
lane).** The GeniusLocusKit tuning verb (Swift `provisionedRecallTuning(for:)`,
Rust `provisioned_recall_tuning`) turns a refused or failed manifest read, or an
undecodable manifest, into the default manifest, so such a read error never
reaches the recipe in either port. The ports also differ on which mount states
the verb raises for: Swift raises `estateNotOpen` only for a handle that names no
open estate; Rust raises `EstateQuiesced` for a quiesced or draining estate before
`EstateNotOpen`. On a quiesced estate Swift fails later, at `recall`, with
`estateQuiesced`, so the recipe errors in both ports and only the raising verb
differs.

**Clock (house rule R-139; SPEC § 9, § 11.1).** Neither port reads the wall
clock. Swift stamps the recipe-run telemetry with `input.now.timeIntervalSince1970`
(4.0.0) and passes `Input.now` to its recall telemetry (3.0.0). Rust stamps it with
the caller's `now` (epoch milliseconds) divided by 1000 (3.0.1). Both ports stamp
the same instant in epoch seconds for the same input.

### Migration benchmark

**Swift**: the orchestration core, estate-agnostic over a
`RecipeSubstrate` seam:

```swift
public enum MigrationOrchestration {
    public struct OriginEntry: Sendable, Equatable { public let id: String; public let content: String }
    public struct PlanInput: Sendable, Equatable {
        public let name: String
        public let room: String
        public let latticeCode: String
        public let embeddingModelID: String
        public let sensitivity: Int
    }
    public struct CorpusEntry: Sendable, Equatable { public let id: String; public let content: String }
    public struct BenchmarkOutcome: Sendable, Equatable {
        public let recallOverlap: Float
        public let meanReciprocalRank: Float
        public let notFound: [String]
    }
    public struct PlanResultCore: Sendable, Equatable {
        public let name: String
        public let branchID: String
        public let recallOverlap: Float
        public let meanReciprocalRank: Float
        public let lost: [String]
    }
    public struct CoreReport: Sendable, Equatable {
        public let planResults: [PlanResultCore]
        public let rankings: [MigrationRanking.RankedPlan]
        public let disqualified: [MigrationRanking.DisqualifiedCore]
        public let winner: String?
    }

    public static func run(
        substrate: RecipeSubstrate,
        plans: [PlanInput],
        origin: [OriginEntry]
    ) throws -> CoreReport

    /// Reason text recorded on a disqualified branch. Byte-identical in both
    /// ports: `silentConceptLoss: lost <N> concept(s): <ids joined by ", ">`.
    public static func disqualificationReason(lostConcepts: [String]) -> String
}
```

Throws `insufficientBranches` (empty plans), `tooManyPlans` (plans count
exceeds MAX_MIGRATION_PLANS = 20), or `tooManyOriginEntries` (origin entries
exceed MAX_MIGRATION_ORIGIN_ENTRIES = 5000) before deriving any branch:
these are DoS bounds that protect every caller; throws `duplicatePlanName`
(two plans share a name) after the bounds check; the zero-silent-loss gate
(SPEC C-5) disqualifies a branch whose recall lost an origin concept.

After ranking, `MigrationOrchestration.run` calls the seam method
`disqualifyBranch(branchID:reason:)` once per disqualified plan, in the order
of the `disqualified` list, passing `disqualificationReason(lostConcepts:)` as
the reason. The seam method does not throw. The core marks disqualified
branches and never discards them; survivors are never marked.

**Swift**: the live recipe over `GeniusLocusKit` (`MigrationBenchmark.swift`):

```swift
public struct MigrationPlan: Sendable, Equatable, Codable {
    public init(name: String, room: String, latticeCode: String,
                embeddingModelID: String, sensitivity: AdjectiveSensitivity = .normal)
}
public struct BranchRanking: Sendable, Equatable, Codable {
    public init(branchID: BranchID, planName: String, recallOverlap: Float,
                meanReciprocalRank: Float, combinedScore: Float)
}
public struct DisqualifiedPlan: Sendable, Equatable, Codable {
    public init(branchID: BranchID, planName: String, lostConcepts: [String])
    /// Computed from `lostConcepts` by `MigrationOrchestration.disqualificationReason`.
    /// Not stored and not a `Codable` key. `MigrationRanking.DisqualifiedCore`
    /// carries the same computed `reason`.
    public var reason: String { get }
}
public struct MigrationComparisonReport: Sendable, Equatable, Codable {
    public init(winnerBranchID: BranchID?, winnerPlanName: String?,
                rankings: [BranchRanking], disqualified: [DisqualifiedPlan])
}
/// Per-branch status from the confirm steps: the by-id promotion and `confirmDiscard`.
public enum MigrationDiscardStatus: String, Sendable, Equatable {
    case discarded, alreadyDiscarded = "already_discarded",
         winnerSkipped = "winner_skipped", unknown, failed
}
public struct MigrationDiscardOutcome: Sendable, Equatable {
    public let branchID: BranchID
    public let status: MigrationDiscardStatus
    public init(branchID: BranchID, status: MigrationDiscardStatus)
}

public struct MigrationBenchmark: Recipe {
    public struct Input: Sendable {
        public let origin: ExternalCorpus
        public let plans: [MigrationPlan]
        /// Caller clock (required, 4.0.0): the recipe-run telemetry `ts` is
        /// `now.timeIntervalSince1970` and each benchmark's `evaluatedAt` is `now`
        /// (passed to NeuronKit `benchmark(now:)`). It also files branch snapshot
        /// and migrated rows; snapshot copies keep their source `eventTime`.
        /// `run` reads no `Date()`.
        public let now: Date
        public init(origin: ExternalCorpus, plans: [MigrationPlan], now: Date)
    }
    // Confirmation takes its own `now` (6.0.0, below); it does not read `Input.now`.
    public struct Output: Sendable {
        public let benchmarkReports: [BenchmarkReport]
        public let comparisonReport: MigrationComparisonReport
        public let branchesByPlan: [String: any BranchHandle]
    }
    public static let maxPlans = 20
    public static let maxOriginEntries = 5000
    /// Sliding-window bound on concurrent per-plan tasks (4).
    public static let maxPlanConcurrency = 4
    public let name = "migration_benchmark"
    public let version = "1.0.0"
    public let requiredCapabilities: [NeuronKitCapability]  // [.deriveBranch, .benchmark, .promoteBranch]
    public init()
    public func run(input: Input, estate: EstateHandle, kit: GeniusLocusKit) async throws -> Output

    /// In-process confirm: promote the winner by plan name, discard the others.
    /// Refuses, in order, before anything changes (SPEC § 4.1, R-131, R-135): a
    /// plan the report marks disqualified, with `silentConceptLoss` (its branch id
    /// and lost concepts); a plan name the output does not name, with
    /// `userConfirmationRequired`, action `promote unknown plan '<name>'`; a
    /// discarded winner, with `silentConceptLoss` and an empty lost-concept list;
    /// a `won` or `merged` winner, with `userConfirmationRequired`, action
    /// `promote branch <id> in terminal status <status>` (`<id>` is a lowercase
    /// UUID); a `won` or `merged` branch of another plan, checked in sorted id
    /// order, with `userConfirmationRequired`, action `discard branch <id> in
    /// terminal status <status>` (the by-id text). Nothing is promoted or
    /// discarded on refusal. The GeniusLocusKit promote guard then refuses a
    /// branch still marked disqualified with `silentConceptLoss`. Rust's winner-id
    /// parse refusal and its `promote unknown branch <id>` arm have no Swift form;
    /// the output holds the live branch handle, and these differences are
    /// sanctioned. `now` is the caller's confirmation instant (required, 6.0.0):
    /// forwarded unchanged to NeuronKit `promoteBranch(_:replacing:in:now:)` and to
    /// each losing branch's `discard(now:)`, with no default and no wall-clock
    /// read. It is not `Input.now` (SPEC § 4.1).
    public func confirmPromotion(winnerPlanName: String, output: Output,
                                 estate: EstateHandle, kit: GeniusLocusKit,
                                 now: Date) async throws
    /// Stateless confirm by branch id (the ARIA two-call pattern). Applies the
    /// five guards of SPEC § 4.1 in order (R-115). An unknown or `won`/`merged`
    /// winner is refused with `userConfirmationRequired`; a discarded winner
    /// with `silentConceptLoss`; a `won`/`merged` named loser refuses the whole
    /// call before anything changes. Discards named active losers, disqualified
    /// or not. Returns one outcome per distinct id, sorted by branch id text.
    /// The by-name form (`confirmPromotion(winnerPlanName:...)`) applies the same
    /// refusal to a `won`/`merged` branch of another plan, before anything changes
    /// (R-135), so the two forms refuse the same loser status. `now` is the
    /// caller's confirmation instant (required, 6.0.0), forwarded unchanged to
    /// NeuronKit `promoteBranch(_:replacing:in:now:)` and to each discarded
    /// loser's `discard(now:)`; no default, no wall-clock read, and not
    /// `Input.now`.
    public func confirmPromotion(winnerBranchID: BranchID, discardBranchIDs: [BranchID],
                                 estate: EstateHandle, kit: GeniusLocusKit,
                                 now: Date) async throws
        -> [MigrationDiscardOutcome]
    /// Discard-only confirmed step. Discards the named branches, each of which
    /// must be disqualified or already discarded (an already-discarded id
    /// reports `alreadyDiscarded`). If any id is refused, nothing is discarded,
    /// and the error names the first refused id in sorted order (SPEC § 4.1).
    /// Returns one outcome per distinct id, sorted by branch id text. `now` is
    /// the caller's instant, passed unchanged to each branch's `discard(now:)`.
    public func confirmDiscard(branchIDs: [BranchID], kit: GeniusLocusKit,
                               now: Date) async throws
        -> [MigrationDiscardOutcome]
}
```

**Rust**: `migration_orchestration.rs` (core), `migration_ranking.rs`
(ranking), `migration_live.rs` (live binding).

```rust
pub trait RecipeSubstrate {
    /* derive, capture, benchmark seam */
    /// Marks `branch_id` disqualified with `reason`. The branch stays active
    /// and is not discarded. A seam error propagates as `RecipeRunError::Substrate`.
    fn disqualify_branch(&mut self, branch_id: &str, reason: &str) -> Result<(), SubstrateError>;
}
/// Reason text recorded on a disqualified branch. Byte-identical with the Swift
/// `MigrationOrchestration.disqualificationReason(lostConcepts:)`. Defined in
/// `migration_orchestration/disqualification_reason.rs`, re-exported at the crate root.
pub fn disqualification_reason(lost_concepts: &[String]) -> String;
/// Computed reason on a disqualified core plan: `disqualification_reason` over
/// the plan's lost concepts. Defined in `migration_orchestration/disqualified_core_impl.rs`.
impl DisqualifiedCore { pub fn reason(&self) -> String }
/// `now` is epoch milliseconds (required, 4.0.0): the recipe-run start and
/// complete telemetry share `ts = now as f64 / 1000.0` (epoch seconds, SPEC § 11.1).
/// No `SystemTime` read. Pass the same instant given to `LiveRecipeSubstrate::new`.
pub fn run_migration_benchmark<S: RecipeSubstrate>(
    substrate: &mut S, plans: &[PlanInput], origin: &[OriginEntry], now: i64,
) -> Result<CoreReport, RecipeRunError>;

pub struct LiveRecipeSubstrate<'a> { /* over &mut EstateCoordinator */ }

/// Opens a WAL-mode SqliteDrawerStore at `db_path`, opens an
/// EstateCoordinator over it, and runs the benchmark. A branch the C-13 gate
/// disqualifies is marked, not discarded; discarding needs `confirm_migration_discard`.
/// `now` is epoch milliseconds: the origin capture event time, branch derivation,
/// each benchmark's evaluation time, and the `now` forwarded to
/// `run_migration_benchmark`. Every callee takes it unchanged as milliseconds, the
/// unit LocusKit stores in `filed_at` and `event_time`; only the recipe-run
/// telemetry `ts` is `now / 1000` (R-265). It reads no wall clock.
pub fn run_migration_benchmark_sqlite(
    db_path: &str, owner_id: &str, now: i64,
    plans: &[PlanInput], origin: &[OriginEntry],
) -> Result<(CoreReport, EstateCoordinator, EstateHandle), RecipeRunError>;

/// By-name promotion (SPEC § 4.1, R-131, R-135). Refuses, in order, before
/// anything changes: a plan the report marks disqualified, with `SilentConceptLoss`
/// (its branch id and lost concepts); a plan name the report does not name, with
/// `UserConfirmationRequired`, action `promote unknown plan '<name>'`; a winner
/// branch id that does not parse, with `SubstrateError` (op `promote_branch`, text
/// `bad branch id '<s>': <parse error>`); a discarded winner, with
/// `SilentConceptLoss` and an empty lost-concept list; a `Won` or `Merged` winner,
/// with `UserConfirmationRequired`, action `promote branch <id> in terminal status
/// <status>`; a winner branch the coordinator does not hold, with
/// `promote unknown branch <id>`; then a `Won` or `Merged` branch of another plan,
/// checked in sorted id order over each id that parses, with
/// `UserConfirmationRequired`, action `discard branch <id> in terminal status
/// <status>` (the by-id text). The winner-id parse refusal and the
/// `promote unknown branch <id>` arm have no Swift form; the Swift output holds the
/// live branch handle, and both differences are sanctioned. Ids and statuses in
/// the action texts are lowercase. The GeniusLocusKit promote guard then refuses a
/// branch still marked disqualified with `SilentConceptLoss`.
pub fn confirm_migration_promotion(
    coord: &mut EstateCoordinator, report: &CoreReport, winner_plan_name: &str,
    handle: &EstateHandle, now: i64,
) -> Result<(), RecipeRunError>;

/// By-id promotion (SPEC § 4.1, R-115). Guards run in order; guards 1 to 3
/// change nothing. Refusals are `UserConfirmationRequired` with action
/// `promote unknown branch <id>`, `promote branch <id> in terminal status <status>`,
/// or `discard branch <id> in terminal status <status>` (the first `won`/`merged`
/// discard id in sorted order). A discarded winner is `SilentConceptLoss`.
/// Active losers are discarded whether or not disqualified. Ids and statuses
/// in the action texts are lowercase. The by-name form, `confirm_migration_promotion`,
/// applies the same refusal to a `Won` or `Merged` branch of another plan before
/// anything changes (R-135), so the two forms refuse the same loser status.
pub fn confirm_migration_promotion_by_id(
    coord: &mut EstateCoordinator, winner_branch_id: BranchId,
    discard_branch_ids: &[BranchId], handle: &EstateHandle, now: i64,
) -> Result<Vec<MigrationDiscardOutcome>, RecipeRunError>;

/// `now` is epoch milliseconds on all three confirm functions; the promote and
/// discard verbs take it unchanged (R-265).
///
/// Discard-only confirmed step (SPEC § 4.1). Validates ids in sorted order and
/// refuses the whole call with `UserConfirmationRequired` before anything is
/// discarded, naming the first refused id: `discard unknown branch <id>`,
/// `discard branch <id> that is not disqualified`, or
/// `discard branch <id> in terminal status <status>`.
pub fn confirm_migration_discard(
    coord: &mut EstateCoordinator, branch_ids: &[BranchId], now: i64,
) -> Result<Vec<MigrationDiscardOutcome>, RecipeRunError>;

/// Per-id status, the Rust twin of the Swift `MigrationDiscardStatus`.
/// Derives Debug, Clone, Copy, PartialEq, Eq.
pub enum MigrationDiscardStatus { Discarded, AlreadyDiscarded, WinnerSkipped, Unknown, Failed }

/// Per-id outcome, the Rust twin of the Swift `MigrationDiscardOutcome`.
/// Derives Debug, Clone, PartialEq, Eq.
pub struct MigrationDiscardOutcome { pub branch_id: BranchId, pub status: MigrationDiscardStatus }
```

The Rust core has no `maxPlanConcurrency` twin: it runs plans serially. The
catalog descriptor matches the Swift values (§ 7).

**Marking and confirm steps.** Swift `MigrationBenchmark.run` marks each
disqualified plan's branch with `BranchHandle.disqualify(reason:)` and the same
reason text; the Rust live path marks through the seam.

The by-id confirm applies the five guards of SPEC § 4.1 in order (R-115). Guards
1 to 3 change nothing. An unknown winner and a `won` or `merged` winner are
refused with `userConfirmationRequired`. A discarded winner is refused with
`silentConceptLoss`, with an empty lost-concept list. If any named loser is `won`
or `merged`, the whole call is refused, in sorted id-text order, before anything is
promoted or discarded. Otherwise promotion refuses a disqualified winner with
`silentConceptLoss` in both ports (the GeniusLocusKit promote guard, C-5); the
winner's branch then stays active and marked, and no loser is discarded. Once
promotion succeeds, the by-id confirm discards each named active loser, disqualified
or not. `confirmDiscard` and `confirm_migration_discard` each return one
`MigrationDiscardOutcome` per distinct id, sorted by branch id text, as does the
by-id confirm. The by-id confirm reports `winnerSkipped` for the winner id, `unknown`
for an id that does not resolve, `alreadyDiscarded` for an id already discarded,
`discarded` when the discard succeeds and the branch is now discarded, and `failed`
otherwise.

**Discard step (SPEC B-3, I-4).** `confirmDiscard(branchIDs:kit:now:)` and
`confirm_migration_discard` discard marked branches and nothing else, each with
`discard(now:)` (Rust `glk_discard_branch(bid, now)`) at the caller's `now`. They run
in two passes: every distinct id is validated first, in sorted id-text order, and
if any id is refused the whole call fails with `userConfirmationRequired` before
anything is discarded. The error names the first refused id in that order. An id
is refused when it is unknown (`discard unknown branch <id>`), when it names a
branch that is active and not disqualified (`discard branch <id> that is not
disqualified`), or when it names a branch in a terminal status, `won` or `merged`
(`discard branch <id> in terminal status <status>`). Ids and statuses in these
texts are lowercase. A repeated id collapses to one outcome, and an empty list
returns no outcomes. Rust refuses with `RecipeRunError::Recipe(RecipeError::UserConfirmationRequired
{ action })`.

**Known gap (SPEC § 9 I-2, § 10 C-1: a recipe opens no estate).**
`run_migration_benchmark_sqlite` constructs its own `SqliteDrawerStore` and
`EstateCoordinator`; Swift `MigrationBenchmark.run` uses the handle and kit it
is given.

**Known gap (SPEC § 4.1, I-1: recipes sequence NeuronKit reasoning).** Both
ports rank with `MigrationRanking.rank` / `migration_ranking::rank`
(recall overlap × mean reciprocal rank) instead of sequencing NeuronKit
`runTournament`, so the recipe owns the ranking math.

**The caller's instant (house rule R-139; SPEC § 4.1).** Neither port reads the wall
clock in the run. Swift `MigrationBenchmark.run` forwards `Input.now` unchanged to
NeuronKit `deriveBranch(name:from:in:now:)` (which forwards it to GeniusLocusKit
`glkDeriveBranch(name:from:now:)`) and `BranchHandle.capture(_:now:)`. Derived snapshot
rows are filed at `Input.now` and keep their source `eventTime`; migrated entries are
filed at `Input.now` and use it as their event time. Rust passes `now` unchanged as epoch
milliseconds to NeuronKit `branch_ops::derive_branch` (which forwards to
`glk_derive_branch`) and the capture. Each Swift confirm overload takes its own
`now: Date` (6.0.0), not `Input.now`, and forwards it to NeuronKit
`promoteBranch(_:replacing:in:now:)`. The stored filing time of promoted rows is a
separate open limit (NeuronKit clock limit, S-282, K-811). K-5 remains open for the
Swift `querySignal` paths in DistilledRecall and ShapedRecall (SPEC § 10.1).

## § 6: Reasoning-lens recipes (SPEC § 4.2)

The catalog registers twenty lens descriptors (§ 7). **Eighteen are
implemented in both ports** (SPEC C-7): the Rust functions ship in
`packages/kits/CognitionKit/rust/src/*_recipe/` and the Swift versions
ship as caseless-`enum` namespaces with a `public static func run` in
`Sources/CognitionKit/*.swift` (each `…Lens` or bare-name enum; see the
concordance below for the per-lens symbol and test binding). The other two,
`node_motion` and `lens_contradiction`, are catalog descriptors with no
implementing body in either port.

**Known gap (SPEC § 4.2: twenty lenses).** The SPEC requires twenty lens
recipes; `node_motion` and `lens_contradiction` have no body in either port.

The Rust signatures are reproduced below by category; the Swift entry
points follow in one block. Rust lens functions that read the estate take
the coordinator and handle first and return `Result<_, RecipeRunError>`
(read-only; SPEC § 5, I-6). Not every lens takes a `now`: keystones and
constellation take a telemetry timestamp `ts: f64`; free association and
tunnel successor take none. The time lenses differ: Rust
`run_moment` reads the estate, while `run_rhythm` and `run_precedence` take
pre-fetched slices and return no `Result` (Rust `run_rhythm_from_estate` is
the estate-reading rhythm entry point, see the Time section).

**Swift entry points** (all `async throws`):

```swift
Keystones.run(kit:handle:wing:topK:now:) -> [Keystone]
ConstellationLens.run(kit:handle:wing:now:) -> Constellation
FreeAssociationLens.run(kit:handle:wing:seedDrawerID:walkLength:k:) -> [Association]
LatentThemesLens.run(kit:handle:frame:k:now:) -> LatentThemes
ThemeWeather.run(kit:handle:frame:halfLifeSeconds:now:) -> [CategoryMomentum]
Bias.run(kit:handle:reference: [(label: String, mass: Double)], now: Date) -> BiasReport
Drift.run(kit:handle:frame:splitAt: Date, now:) -> DriftOutput
Contradiction.run(kit:handle:frame:threshold: Float, now:) -> ContradictionOutput
TrustLens.run(kit:handle:frame:modelID: String = "", now:) -> TrustGroundedOutput
PartialCueRecall.run(kit:handle:frame:anchorID:mode:k:now:) -> [CueMatch]
Anticipate.run(kit:handle:frame:targetOutcome: UInt8, k:minObservations: UInt32, now:) -> [ActionPrediction]
TunnelSuccessor.run(kit:handle:wing:anchorID:k:) -> [Successor]
MindOverlapLens.run(kit:handleA:handleB:frame:now:) -> MindOverlap
EstateDivergenceLens.run(kit:handleA:handleB:frame:now:) -> EstateDivergence
Moment.run(kit:handle:window: ClosedRange<Date>, comparisonWindows: [ClosedRange<Date>], now:) -> MomentOutput
Rhythm.run(kit:handle:bit:bucketSeconds:bucketCount:endingAt: Date, topK:now:) -> RhythmOutput
Precedence.run(kit:handle:window: ClosedRange<Date>, target: TemporalFieldCoord, k:now:) -> PrecedenceOutput
Complexity.run(kit:handle:frame:fieldA:fieldB: String? = nil, now:) -> ComplexityOutput
```

Each `run` above that ends in `now:` takes a required caller `now: Date`, and every
GLK recall it makes runs at `now`. The forms without `now` (the `run` overloads and the
`Input` and `ComposedRecallRequest` inits without `now`) exist only until AriaMcpKit
passes `now` at their call sites; the next CognitionKit change removes them with the
clockless `RecipeEstateReads` recall requirements.

Parameter differences between the ports, beyond the async/sync and
`now: Date` / `now: i64` idioms: Swift `Bias.run` takes `now: Date` and Rust
`run_bias` takes `now: i64` (epoch milliseconds), and both forward it to the
Bradley-Terry telemetry stamp (3.0.0). Swift `Drift` / `Contradiction` /
`LatentThemesLens` / `PartialCueRecall` / `Anticipate` / `TrustLens` /
`MindOverlapLens` / `EstateDivergenceLens` take `now: Date`, Rust `now: i64`; Swift `Keystones` / `ConstellationLens` take `now`, Rust
takes `ts`; Swift `TrustLens` takes a `modelID` and no
calibration curve, Rust takes an optional `MatrixCalibrationCurve` and the
room-name map; Swift federated lenses take one `frame`, Rust takes a
`make_frame` factory; Rust `try_run_estate_divergence` takes no map and
resolves room names itself, as Swift `EstateDivergenceLens` does.

### Structure (category 1)

```rust
pub fn run_keystones(
    coord: &EstateCoordinator, handle: &EstateHandle,
    wing: &str, top_k: usize, ts: f64,          // ts: caller timestamp for the VizGraph telemetry row
) -> Result<Vec<Keystone>, RecipeRunError>;          // Keystone from neuron_kit

pub fn run_constellation(
    coord: &EstateCoordinator, handle: &EstateHandle, wing: &str, ts: f64,
) -> Result<Constellation, RecipeRunError>;          // Constellation from neuron_kit

pub struct Association { pub drawer_id: String, pub activation: f64 }
pub fn run_free_association(
    coord: &EstateCoordinator, handle: &EstateHandle,
    wing: &str, seed_drawer_id: &str, walk_length: usize, k: usize,
) -> Result<Vec<Association>, RecipeRunError>;
```

### Topics (category 2)

```rust
pub fn run_latent_themes(
    coord: &EstateCoordinator, handle: &EstateHandle,
    frame: RecallFrame, k: usize, now: i64,
) -> Result<LatentThemes, RecipeRunError>;            // LatentThemes from neuron_kit

pub fn run_theme_weather(
    coord: &EstateCoordinator, handle: &EstateHandle,
    frame: RecallFrame, half_life_seconds: f64, now: i64,
) -> Result<Vec<CategoryMomentum>, RecipeRunError>;   // CategoryMomentum from neuron_kit
```

### Preference (category 4)

```rust
pub struct BiasReport {
    pub biased_for: Vec<CategoryBias>,        // bias > 0, most-favored first
    pub biased_against: Vec<CategoryBias>,    // bias < 0, most-avoided last
    pub dismissal: Vec<(String, f64)>,        // per-parentNodeId withdrawal rate, most-dismissed first
    pub learned: Vec<PreferenceStrength>,     // Bradley-Terry, re-centered on neutral, strongest first
}
pub fn run_bias(
    coord: &EstateCoordinator, handle: &EstateHandle,
    reference: &[(String, f64)],
    now: i64,   // epoch MILLISECONDS (the recall clock's unit); the recalls use it as-is, and it is divided by 1000 for the Bradley-Terry telemetry, which is epoch seconds
) -> Result<BiasReport, RecipeRunError>;
```

### Surprise (category 5)

```rust
pub struct DriftOutput { pub drift: DriftScore, pub before_count: usize, pub after_count: usize }
pub fn run_drift(
    coord: &EstateCoordinator, handle: &EstateHandle,
    frame: RecallFrame, split_at: i64, now: i64,
) -> Result<DriftOutput, RecipeRunError>;

// Catalog name: "cohesion" (statistical content-cohesion anomaly detection;
// distinct from the explicit KG contradiction lens `lens_contradiction` below).
pub struct ContradictionOutput { pub outliers: Vec<String>, pub considered: usize }
pub fn run_contradiction(
    coord: &EstateCoordinator, handle: &EstateHandle,
    frame: RecallFrame, threshold: f32, now: i64,
) -> Result<ContradictionOutput, RecipeRunError>;
```

`cohesion` is implemented: Swift `Contradiction` / Rust `run_contradiction`
is its body ("flag the recalled memories whose content cohesion with their
peers is anomalously low: the odd-ones-out").

**Catalog-only lens entry** (descriptor registered in both ports; no
implementing body in either port):

- `lens_contradiction` ("surface genuine contradictions: drawer pairs linked by a `contradicts` tunnel and KG facts with conflicting objects for the same subject+predicate key").

### Diffusion node layer

**Catalog-only lens entry** (descriptor registered in both ports; no
implementing body in either port):

- `node_motion` ("how a single memory has MOVED over time) its mutation volatility (decay-weighted recent-churn mass), its topic trajectory (the UDC anchors it has occupied), whether it reanchored, and a write-time anomaly verdict (churning / reanchored / stable). Reads the memory's fresh audit history."

### Grounding / trust (category 6)

```rust
pub struct TrustGroundedOutput {
    pub context: ContextDocument,
    pub ranked_ids: Vec<String>,                              // most-trusted first
    pub high_trust_count: usize,                             // Canonical or User source type
    pub calibrated_confidences: Option<Vec<CalibratedValue>>, // v1.1.0: present only when curve supplied
}
// v1.1.0: calibration_curve = None → v1.0.0 behaviour (no calibrated confidences).
pub fn run_trust_grounded_synthesis(
    coord: &EstateCoordinator, handle: &EstateHandle,
    frame: RecallFrame, calibration_curve: Option<&MatrixCalibrationCurve>, now: i64,
    node_names: &HashMap<String, (String, String)>,
) -> Result<TrustGroundedOutput, RecipeRunError>;
```

### Associative (category 7)

```rust
pub enum CueMode { FeelsLike, AboutThis, FromThen }
pub struct CueMatch { pub id: String, pub score: f64 }
pub fn run_partial_cue_recall(
    coord: &EstateCoordinator, handle: &EstateHandle,
    frame: RecallFrame, anchor_id: &str, mode: CueMode, k: usize, now: i64,
) -> Result<Vec<CueMatch>, RecipeRunError>;
```

### Prediction (category 8)

```rust
pub fn run_anticipate(
    coord: &EstateCoordinator, handle: &EstateHandle,
    frame: RecallFrame, target_outcome: u8, k: usize, min_observations: u32, now: i64,
) -> Result<Vec<ActionPrediction>, RecipeRunError>;   // ActionPrediction from neuron_kit

pub struct Successor { pub id: String, pub weight: usize }
pub fn run_tunnel_successor(
    coord: &EstateCoordinator, handle: &EstateHandle,
    wing: &str, anchor_id: &str, k: usize,
) -> Result<Vec<Successor>, RecipeRunError>;
```

### Time (category 3): temporal fingerprint and periodicity

```rust
pub struct MomentOutput {
    pub result: MomentSignatureResult, // from neuron_kit
    pub window_count: usize,
    pub comparison_counts: Vec<usize>,
}
// Reads the estate: window bounds are (start, end) epoch pairs.
pub fn run_moment(
    coord: &EstateCoordinator, handle: &EstateHandle,
    window: (i64, i64), comparison_windows: &[(i64, i64)], now: i64,
) -> Result<MomentOutput, RecipeRunError>;

pub struct RhythmOutput {
    pub periods: Vec<DominantPeriod>, // from neuron_kit
    pub bucket_count: usize,
}
// Pure function — accepts pre-fetched buckets (Rust GLK dormant surface gap).
pub fn run_rhythm(
    buckets: &[bool], bucket_duration_seconds: f64, top_k: usize,
) -> RhythmOutput;

// Reads the estate's fingerprint bit series, then runs `run_rhythm`.
// Module path only (`rhythm_recipe::run_rhythm_from_estate`); not re-exported.
pub fn run_rhythm_from_estate(
    coord: &EstateCoordinator, handle: &EstateHandle,
    bit: usize, bucket_seconds: i64, bucket_count: usize, ending_at: i64, top_k: usize,
) -> Result<RhythmOutput, VerbDispatchError>;

pub struct PrecedenceOutput {
    pub antecedents: Vec<AntecedentRank>, // from neuron_kit
    pub entry_count: usize,
}
// Pure function — accepts pre-fetched TemporalAuditEntry slice.
pub fn run_precedence(
    entries: &[TemporalAuditEntry], target: &TemporalFieldCoord,
    k: usize, window_minutes: i32,
) -> PrecedenceOutput;
```

Port shapes for the time lenses. The Swift recipes for moment, rhythm, and
precedence all read their inputs through GeniusLocusKit
(`glkFingerprintsCaptured`, `glkFingerprintBitSeries`, `glkEventLagPairs`).
In Rust, `run_moment` reads the estate through the coordinator; rhythm has
two entry points, `run_rhythm` over pre-fetched buckets and
`run_rhythm_from_estate` over the coordinator; `run_precedence` accepts only
a pre-fetched `TemporalAuditEntry` slice and has no estate-reading entry
point. Rust `run_rhythm_from_estate` returns `VerbDispatchError` rather than
`RecipeRunError`.

### Information-theoretic (category 2 extension)

```rust
pub struct ComplexityOutput {
    pub result: ComplexityResult,  // from neuron_kit: entropy_a, entropy_b?, mutual_information?
    pub total_count: usize,
}
// Recalls via frame; supported field names: "room", "wing", "addedBy", "embeddingModelID".
pub fn run_complexity(
    coord: &EstateCoordinator, handle: &EstateHandle,
    frame: RecallFrame, field_a: &str, field_b: Option<&str>, now: i64,
) -> Result<ComplexityOutput, RecipeRunError>;
```

### Federated (category 9)

```rust
pub struct MindOverlap { pub overlap: f64, pub a_sufficient: bool, pub b_sufficient: bool }
pub fn run_mind_overlap<F: Fn() -> RecallFrame>(
    coord: &EstateCoordinator, handle_a: &EstateHandle, handle_b: &EstateHandle,
    make_frame: F, now: i64,
) -> Result<MindOverlap, RecipeRunError>;

pub struct EstateDivergence { pub divergence: DriftScore, pub a_count: usize, pub b_count: usize }
// Errors: RecipeRunError::Substrate, operation "recall" or "try_resolve_drawer_node_names";
// an unresolved node keys its room by the drawer's parent_node_id.
pub fn try_run_estate_divergence<F: Fn() -> RecallFrame>(
    coord: &EstateCoordinator, handle_a: &EstateHandle, handle_b: &EstateHandle,
    make_frame: F, now: i64,
) -> Result<EstateDivergence, RecipeRunError>;
```

### Analytics (SPEC § 4.3)

Three catalog recipes: `association_rules`, `formal_concepts`,
`apriori_rules`. Swift ships them as `Recipe` structs; Rust as free
functions.

**Swift** (`AssociationRules.swift`, `AprioriRules.swift`, `FormalConcepts.swift`)

```swift
/// Cap on exemplar drawer ids carried per association rule (5).
public let associationExemplarCap = 5

public struct AssociationRuleResult: Sendable, Equatable {
    public let antecedent: String, consequent: String
    public let support: Double, confidence: Double, lift: Double
    public let conviction: Double, leverage: Double
    /// Up to `associationExemplarCap` drawer ids satisfying both sides, in
    /// recall-frame order; empty for dataset-mode rules.
    public let exemplarDrawerIDs: [String]
}
public struct AssociationRules: Recipe {          // "association_rules" 1.0.0, [.associationRuleMining]
    public struct Input {
        public let frame: RecallFrame; public let thresholds: MiningThresholds
        public let now: Date?                    // nil only from the staged init without `now`
        // init(frame:thresholds:now:) — every GLK recall runs at `now`
    }
    public struct Output { public let rules: [AssociationRuleResult]; public let drawerCount: Int; public let labelOverflow: Bool }
}
public struct AprioriRules: Recipe {              // "apriori_rules" 1.0.0, [.associationRuleMining]
    public struct Input { public let thresholds: AprioriThresholds }
    public struct Output { public let rules: [AprioriRule] }
}
public struct FormalConceptResult: Sendable, Equatable {
    public let intent: [String]
    public let extentDrawerIDs: [String]
    public let support: Int
    public let stability: Double?               // nil unless the miner's stabilityBudget > 0
}
public struct FormalConcepts: Recipe {            // "formal_concepts" 1.0.0, [.formalConceptAnalysis]
    public struct Input {
        public let frame: RecallFrame
        public let miner: BoundedConceptMiner
        public let maxImplications: Int          // default 200
        public let maxPremiseSize: Int           // default 4
        public let now: Date?                    // caller instant the GLK recall runs at; nil only from the staged init without `now`
        // init(frame:miner:maxImplications:maxPremiseSize:now:) — every GLK recall runs at `now`
    }
    public struct Output {
        public let concepts: [FormalConceptResult]
        public let drawerCount: Int
        public let coverDeltas: ConceptCoverDeltas
        public let implications: ConceptImplications
    }
}
```

**Rust** (`association_rules_recipe.rs`, `formal_concepts_recipe.rs`)

```rust
/// Twin of Swift `associationExemplarCap`.
pub const ASSOCIATION_EXEMPLAR_CAP: usize = 5;

pub struct AssociationRuleResult {
    pub antecedent: String, pub consequent: String,
    pub support: f64, pub confidence: f64, pub lift: f64, pub conviction: f64, pub leverage: f64,
    pub exemplar_drawer_ids: Vec<String>,
}
pub struct AssociationRulesOutput { pub rules: Vec<AssociationRuleResult>, pub drawer_count: usize, pub label_overflow: bool }
pub fn run_association_rules(
    coord: &EstateCoordinator, handle: &EstateHandle,
    frame: RecallFrame, thresholds: MiningThresholds, now: i64,
) -> Result<AssociationRulesOutput, RecipeRunError>;

pub struct AprioriRulesOutput { pub rules: Vec<AprioriRule> }
pub fn run_apriori_rules(
    coord: &EstateCoordinator, handle: &EstateHandle, thresholds: AprioriThresholds,
) -> Result<AprioriRulesOutput, RecipeRunError>;

pub struct FormalConceptResult { pub intent: Vec<String>, pub extent_drawer_ids: Vec<String>, pub support: usize }
pub struct FormalConceptsOutput { pub concepts: Vec<FormalConceptResult>, pub drawer_count: usize }
pub fn run_formal_concepts(
    coord: &EstateCoordinator, handle: &EstateHandle,
    frame: RecallFrame, miner: BoundedConceptMiner, now: i64,
) -> Result<FormalConceptsOutput, RecipeRunError>;

/// Rust only: the same gated recall and mining, returning the engine-native
/// context and concepts (consumed by the ARIA structural lens lowering).
pub struct FormalConceptsReceipt {
    pub raw_concepts: Vec<FormalConcept>,
    pub context: FormalContext,
    pub drawer_ids: Vec<String>,
}
pub fn run_formal_concepts_receipt(
    coord: &EstateCoordinator, handle: &EstateHandle,
    frame: RecallFrame, miner: BoundedConceptMiner, now: i64,
) -> Result<FormalConceptsReceipt, RecipeRunError>;
```

**Known gap (SPEC C-7: both ports, same result shapes).** Formal concepts
differ between the ports: Swift `FormalConceptResult` carries `stability`
and Swift `FormalConcepts.Output` carries `coverDeltas` and `implications`
(with `maxImplications` / `maxPremiseSize` inputs); the Rust result and
output carry none of these. `FormalConceptsReceipt` /
`run_formal_concepts_receipt` exist in Rust only.

## § 6a: Recall recipes (SPEC § 4.4 to § 4.16)

Distilled recall searches original records and renders their content inline.
The stored-representation recipes are retired. Walk recall retains its
separate graph traversal contract.

Every recall request a recipe builds carries `door` (Swift
`GLKRecallRequest(door:)`, Rust `door: Some(…)` / `.with_door(…)`): the
recipe's tool name without `moot_`. Rust `balanced_union_best_request`
takes the door as its last parameter (`"recall_shaped"` from shaped
recall, `"memory_recall_transcript"` from transcript recall); Swift
`ShapedRecall.balancedRequest` and `balancedTranscriptRequest` set the
same two.

### ShapedRecall — explicit stored signal (SPEC § 4.7)

Catalog name `shaped_recall`, `requiredCapabilities = []` in both catalogs
(see the § 3 known gap: the Swift `session_hybrid` path calls NeuronKit
`hybridRecall`). The preset initializer and the explicit-signal initializer
are both public:

```swift
public init(query: String, preset: String, filter: LocusKit.Filter,
            limit: Int, now: Date, frontierK: Int? = nil)
public init(query: String, signal: SignalSelector, mode: String,
            filter: LocusKit.Filter, limit: Int, now: Date, frontierK: Int? = nil)
```

The preset and explicit-signal initializers each take a required caller `now: Date`
(3.0.0). Swift `Input.now` reaches only the `session_hybrid` path, where it is forwarded
to NeuronKit `hybridRecall(now:)` and stamps the recall telemetry. The preset path and
`runAssisted`'s balanced recall run at `now` through GLK `recall(_:_:now:)`; only the
explicit-signal path (GLK `querySignal`) and `runAssisted`'s `querySignal` reads cannot
consume it, because Swift `querySignal` takes no clock (known gap, SPEC § 10.1 K-5). Rust `run` passes its `now: i64` to the GLK scored recall
(`recall_scored`), which uses it for the cross-encoder idle release, lane dispatch and
the fetch-cache window; `run_signal` passes it to GLK `query_signal`, which discards it.

`ShapedRecall().run(input:estate:kit:)` selects `GLK.querySignal` when this
initializer is used. The output adds optional `selectedSignalResult` and
`readReceipt`; they are nil for legacy preset calls. In the selected branch,
`matches` projects its source items and `appliedPreset` is the empty string.
The selected result and receipt are authoritative; no other lane supplies or
rescores candidates.

Rust has the preset entry point `shaped_recall::run` (re-exported as
`run_shaped_recall`) and the explicit-signal entry point `run_signal`
(module path only):

```rust
pub fn run(
    coord: &EstateCoordinator, handle: &EstateHandle, query: &str, preset: &str,
    filter: Filter, limit: usize, now: i64,
    node_names: &HashMap<String, (String, String)>, frontier_k: Option<usize>,
) -> Result<ShapedRecallOutput, RecipeRunError>;

pub fn run_signal(
    coord: &EstateCoordinator, handle: &EstateHandle, request: SignalReadRequest,
    now: i64, node_names: &HashMap<String, (String, String)>,
) -> Result<ShapedRecallOutput, RecipeRunError>;
```

`ShapedRecallOutput` adds `selected_signal_result: Option<SignalReadResult>` and
`read_receipt: Option<SignalReadReceipt>`. The `node_names` argument follows the
existing recipe convention: `run_signal` uses it for the room display name of the
projected `matches` (`""` when the parent node id is absent from the map), while
the signal result items keep the raw parent node id. Swift resolves the same
names internally (the PreciseRecall room rule below). The selected branch gets
source evidence from GLK.
Only estate RI FP32 is supported. `frontierK` maps to the selected request's
candidate budget; malformed mode/budget/limit fail without legacy fallback.
The legacy unknown-preset behavior remains unchanged at recipe level.


### Assisted recall (shaped-recall extension, SPEC § 4.15)

Three named assisted presets over the balanced shaped recall: `routed`
(centroid signal, model `arctic`), `topic_routed` (topic signal, model
`nmf`) and `lexicon_expanded` (lexicon signal, model `ppmi`, query
expansion by at most 8 added terms within 256 bytes). When the selected
signal reports `available`, the routed presets fuse the base ranking with
the signal's top three items (`1/(61+rank) + 0.35/(61+signalRank)`, ties on
id); otherwise the base balanced recall is returned and the receipt says
`fallback = "balanced"`. Signal-read failures are absorbed into the
`unavailable` receipt in both ports. Not a catalog entry.

**Swift** (`AssistedRecallReceipt.swift`, `ShapedRecall+Assisted.swift`)

```swift
public struct AssistedRecallReceipt: Codable, Sendable {
    public let preset: String
    public let status: String      // "applied" | "unavailable"
    public let fallback: String    // "none" | "balanced"
    public let readReceipt: SignalReadReceipt?
}
extension ShapedRecall {
    public static let assistedPresetNames: Set<String>  // ["routed", "topic_routed", "lexicon_expanded"]
    public func runAssisted(query: String, preset: String, scope: SignalScope,
                            filter: LocusKit.Filter, limit: Int, frontierK: Int? = nil,
                            now: Date,   // caller clock; the balanced base recall runs at it, the `querySignal` reads cannot consume it
                            estate: EstateHandle, kit: GeniusLocusKit) async throws
        -> (output: Output, receipt: AssistedRecallReceipt)
}
```

**Rust** (`shaped_recall.rs`, module path only)

```rust
#[derive(Serialize)] #[serde(rename_all = "camelCase")]
pub struct AssistedRecallReceipt {
    pub preset: String, pub status: String, pub fallback: String,
    pub read_receipt: Option<SignalReadReceipt>,   // omitted from JSON when None
}
pub const ASSISTED_PRESET_NAMES: &[&str] = &["routed", "topic_routed", "lexicon_expanded"];
pub fn run_assisted(
    coord: &EstateCoordinator, handle: &EstateHandle, query: &str, preset: &str,
    scope: SignalScope, filter: Filter, limit: usize, now: i64,
    node_names: &HashMap<String, (String, String)>, frontier_k: Option<usize>,
) -> Result<(ShapedRecallOutput, AssistedRecallReceipt), RecipeRunError>;
```

Port differences: Swift exposes the preset names as a `Set`, Rust as an
ordered slice; Swift rebuilds re-scored matches with `eventTime: nil`, Rust
keeps each match's `event_time`; the Swift receipt encodes a null
`readReceipt`, the Rust receipt omits it. Neither entry point rejects a
preset outside the three names; the ARIA surface validates at the boundary.
Both take the caller's `now`. Swift's `balanced` base recall runs at it
(GLK `recall(_:_:now:)`); its `querySignal` reads take no caller clock
(SPEC § 10.1 K-5). Rust passes it to the base recall's `recall_scored`, which
uses it, and to the `query_signal` reads, which discard it (SPEC § 4.15).

### PreciseRecall (SPEC § 4.10)

The composition re-rank recipe. Not a catalog entry (its consumer is
`moot_recall_precise`).

```swift
public struct PreciseMatch: Sendable, Equatable, Codable {
    public let id: String
    public let room: String
    public let content: String
    public let score: Double
    public let eventTime: Date?    // nil only for a hit that carried no drawer
    public let spanHit: SpanRerankHit?   // GLK span hit of the source recall hit; encoded only when non-nil
    public init(id: String, room: String, content: String, score: Double, eventTime: Date?,
                spanHit: SpanRerankHit? = nil)
}
public enum PreciseRecall {
    public static let defaultPool = 30
    public static func run(kit: GeniusLocusKit, handle: EstateHandle, query: String,
                           filter: LocusKit.Filter, limit: Int, pool: Int = defaultPool,
                           composition: String? = nil, now: Date) async throws -> [PreciseMatch]   // every GLK recall runs at `now`
}
```

```rust
pub struct PreciseMatch {
    pub id: String, pub room: String, pub content: String, pub score: f64,
    pub event_time: Option<i64>,   // epoch millis
    pub span_hit: Option<genius_locus_kit::span_rerank::SpanRerankHit>,
}
pub const DEFAULT_POOL: usize = 30;   // re-exported as PRECISE_DEFAULT_POOL
pub fn run(                            // re-exported as run_precise_recall
    coord: &EstateCoordinator, handle: &EstateHandle, query: &str, filter: Filter,
    limit: usize, pool: usize, composition: Option<&str>, now: i64,
    node_names: &HashMap<String, (String, String)>,
) -> Result<Vec<PreciseMatch>, RecipeRunError>;
```

`PreciseMatch` is the shared row type of the precise, shaped, similar,
transcript and (Rust) walk recipes.

**Span hit (SPEC § 4.10; S-510, S-511).** Swift `PreciseMatch`, `TemporalMatch`,
`ScopedMatch`, `DistilledMatch`, `WalkMatch` and `ConnectedMatch` carry
`spanHit: SpanRerankHit?` as their last property and last init parameter,
defaulting to nil; every conformance is kept, and a Codable match encodes the
`spanHit` key only when it is non-nil. Rust `PreciseMatch`, `TemporalMatch`,
`ConnectedMatch`, `ScopedMatch` and `DistilledMatch` carry
`span_hit: Option<genius_locus_kit::span_rerank::SpanRerankHit>` as their last
field; a struct literal of these types must name it. Rust has no `WalkMatch`: its
walk returns `PreciseMatch` rows, which carry the field. `SpanRerankHit` is
GeniusLocusKit's type. The value is the GLK span hit of the recall hit the row came
from, matched by id. It is nil / `None` when the row has no recall hit
(selected-signal rows of shaped recall's stored-signal path, connected walk-only
rows), when the hit was withheld (no drawer), and when the hit had none; whether a
hit has a span is GLK's span stage's call, and no recipe changes its recall request
(S-510). Swift `session_hybrid` rows read the span from NeuronKit
`RecallStream.Page.spanHit(for:)`. `GroundedSynthesis` passes the drained pages'
span hits into its synthesis page; its `Output` is unchanged. `CueMatch` takes no
span hit: it is built from the LocusKit frame recall's drawers, not from recall hits.

**Tuning (SPEC § 4.10).** Both ports read the estate's provisioned recall tuning
(Swift `provisionedRecallTuning(for:)`, Rust
`EstateCoordinator::provisioned_recall_tuning`) and build the named composition
with it, so a tuned `mmr_lambda` applies. An estate with no manifest yields the
default manifest, which leaves the composition unchanged. A read error
propagates: Swift rethrows GeniusLocusKit's error, Rust returns
`RecipeRunError::Substrate` with operation `provisioned_recall_tuning`. No
signature changed.

**Room (SPEC § 4.10).** `room` is the room display name looked up by the
drawer's parent node id in a node-name map, `""` when the hit has no drawer
or the id is unknown; never the raw parent node id. Swift `PreciseRecall.run`
builds the map itself with GeniusLocusKit `resolveNodeNames(handle,
parentNodeIds:)` over the pooled hits and passes it to NeuronKit
`ReductionCandidate.from(hit:coarseRank:nodeNames:)`; a resolution error is
thrown to the caller. The Swift signature is unchanged. Rust takes the map as
`node_names` and passes it to `ReductionCandidate::from_hit`.

The same rule holds for every `PreciseMatch` producer in both ports, and for
`ScopedMatch`, `TemporalMatch` and `ConnectedMatch`. Swift `ShapedRecall`
(preset and `session_hybrid` paths, `runAssisted`, which keeps the rooms of the
rows it boosts, and the `matches` projection of the stored-signal path),
`SimilarRecall`, `TranscriptRecall` and `ScopedRecall` resolve the map inside the
recipe through `resolveNodeNames`, so Swift `WalkRecall` rows of both stages
carry display names. Rust shaped (`run` and `run_signal`), similar, transcript,
temporal and precise recall take the caller's `node_names`; Rust connected and
scoped recall resolve it with `EstateCoordinator::try_resolve_drawer_node_names`.
The stored-signal result items keep the raw parent node id as their `room`.
A recipe that resolves the map itself drops nil and `""` parent node ids,
deduplicates and sorts the rest, and skips the resolver call when none remain
(one internal helper per port). No public signature changed.

### DistilledRecall

**Swift**

```swift
public enum DistilledDiscriminationLevel: Sendable, Equatable {
    case single    // fewer than two results
    case high      // topGap >= 0.25
    case medium    // partial separation
    case low       // effectively unranked
}

public struct DistilledMatch: Sendable, Equatable, Codable {
    public let id: String
    public let text: String
    public let tokenCount: Int64
    public let originalTokenCount: Int64
    public let score: Double
    public let parentNodeId: String
    public let spanHit: SpanRerankHit?
    public init(id: String, text: String, tokenCount: Int64,
                originalTokenCount: Int64, score: Double, parentNodeId: String,
                spanHit: SpanRerankHit? = nil)
}

public struct DistilledRecall: Recipe {
    public struct Input: Sendable {
        public let query: String
        public let referenceExpansionLimits: ReferenceExpansionLimits  // required; forwarded to ContextDistiller, binds only complete-form dispatch
        public let now: Date                 // required; the instant the GLK recall runs at (`recall(_:_:now:)`) and the learned-compression scorer deadline base
        public let filter: LocusKit.Filter   // default .currentlyBelieve
        public let limit: Int                // default 20
        public let compressionStrategy: CompressionStrategy
        public let targetTokens: Int?
        public let compressionWorkLimit: Int // default 16384; clamped to 1...16384 at init
        public let preservationPolicy: PreservationPolicy  // default .bounded
        public init(query: String, referenceExpansionLimits: ReferenceExpansionLimits, now: Date,
                    filter: LocusKit.Filter = .currentlyBelieve,
                    limit: Int = 20, compressionStrategy: CompressionStrategy = .deterministic,
                    targetTokens: Int? = nil,
                    preservationPolicy: PreservationPolicy = .bounded,
                    compressionWorkLimit: Int = 16384)
    }
    public struct Output: Sendable {
        public let matches: [DistilledMatch]
        public let discrimination: DistilledDiscriminationLevel
        public let compressionResults: [CompressionResult]
        public init(matches: [DistilledMatch], discrimination: DistilledDiscriminationLevel,
                    compressionResults: [CompressionResult] = [])
    }
    public let name = "distilled_recall"
    public let version = "2.0.0"
    public let description: String
    public let requiredCapabilities: [NeuronKitCapability]  // []
    public init()
    public func run(input: Input, estate: EstateHandle, kit: GeniusLocusKit) async throws -> Output
    public func run(input: Input, estate: EstateHandle, kit: GeniusLocusKit,
                    scorer: (any TokenScorer)?) async throws -> Output
}

public enum DistilledRecallCompressionError: Error, Sendable {
    case learnedProviderUnavailable(String)
}

public struct DistilledSavings: Sendable, Equatable, Codable {
    public let returnedTokens: Int64
    public let originalTokens: Int64
    public let savedTokens: Int64       // negative means growth
    public let savedPercent: Int64      // 0 when originalTokens is 0
    public let estimated: Bool
    public let estimator: String
    public let skim: DistilledSkim?     // absent when skim was not applied
    public let display: String
    public static let estimatorName = "ContextDistillLib.estimateTokens (TokenCompaction v1)"
    // Compute savedTokens = originalTokens - distilledTokens - (skimOmittedTokens ?? 0).
    // savedPercent = savedTokens * 100 / originalTokens, half-away-from-zero; 0 when originalTokens is 0.
    // display follows the grammar pinned by the shared vector distilled_savings_vectors.json (SPEC § 4.5).
    public static func measure(originalTokens: Int64, distilledTokens: Int64,
                               skimOmittedTokens: Int64?) -> DistilledSavings
}

public struct DistilledSkim: Sendable, Equatable, Codable {
    public let omittedTokens: Int64
}

private func classifyDistilledDiscrimination(_ scores: [Double]) -> DistilledDiscriminationLevel
// file-private in Swift; public (and re-exported) in Rust
```

**Rust**

```rust
pub enum DistilledDiscriminationLevel { Single, High, Medium, Low }

pub struct DistilledMatch {
    pub id: String, pub text: String, pub token_count: i64,
    pub original_token_count: i64, pub score: f64, pub parent_node_id: String,
    pub span_hit: Option<genius_locus_kit::span_rerank::SpanRerankHit>,
}

pub struct DistilledRecallInput {
    pub query: String, pub limit: usize, pub filter: Filter,
    pub compression_strategy: CompressionStrategy,
    pub target_tokens: Option<usize>,
    pub compression_work_limit: usize,   // default 16384; clamped to 1..=16384 when the request is built
    pub preservation_policy: PreservationPolicy,  // default Bounded
}
impl DistilledRecallInput {
    pub fn new(query: impl Into<String>) -> Self;
    pub fn with_limit(query: impl Into<String>, limit: usize) -> Self;
    pub fn with_filter(query: impl Into<String>, filter: Filter) -> Self;
    pub fn with_compression(self, strategy: CompressionStrategy, target_tokens: usize,
                            policy: PreservationPolicy) -> Self;
}

pub struct DistilledRecallOutput {
    pub matches: Vec<DistilledMatch>,
    pub discrimination: DistilledDiscriminationLevel,
    pub compression_results: Vec<CompressionResult>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DistilledSavings {
    pub returned_tokens: i64,
    pub original_tokens: i64,
    pub saved_tokens: i64,       // negative means growth
    pub saved_percent: i64,      // 0 when original_tokens is 0
    pub estimated: bool,
    pub estimator: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skim: Option<DistilledSkim>,  // absent when skim was not applied
    pub display: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DistilledSkim { pub omitted_tokens: i64 }

pub const ESTIMATOR_NAME: &str = "ContextDistillLib.estimateTokens (TokenCompaction v1)";

// saved_tokens = original_tokens - distilled_tokens (skim is separate).
// saved_percent = saved_tokens * 100 / original_tokens, half-away-from-zero; 0 when original_tokens is 0.
// display follows the grammar pinned by the shared vector distilled_savings_vectors.json (SPEC § 4.5).
pub fn measure_distilled_savings(
    original_tokens: i64,
    distilled_tokens: i64,
    skim_omitted_tokens: Option<i64>,
) -> DistilledSavings;

// `now` is epoch milliseconds, the caller's clock. Recall and the learned compressor
// receive it unchanged; a scorer deadline is `now + 30_000` ms (saturating).
// `limits` are forwarded to ContextDistiller and bind only its complete-form dispatch
// (CompleteFormV6), which the retained v23 converter does not reach.
pub fn run_distilled_recall(
    input: &DistilledRecallInput,
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    now: i64,
    limits: ReferenceExpansionLimits,
) -> Result<DistilledRecallOutput, DistilledRecallError>;

pub fn run_distilled_recall_with_compression(
    input: &DistilledRecallInput, coord: &EstateCoordinator,
    handle: &EstateHandle, now: i64, limits: ReferenceExpansionLimits,
    scorer: Option<&dyn TokenScorer>,
) -> Result<DistilledRecallOutput, DistilledRecallError>;

pub fn classify_distilled_discrimination(scores: &[f64]) -> DistilledDiscriminationLevel;
```

Thresholds: `HIGH_MARGIN = 0.25`, `LOW_MARGIN = 0.05`, `LOW_SPREAD = 0.15`.
These match across ports byte-for-byte.

Compression types belong to ContextDistillLib (Rust
`context_distill_lib::learned_evidence_compression`). Rust constructors default to
`Deterministic`, no explicit budget, `Bounded` and `compression_work_limit` 16384;
`run_distilled_recall` delegates without a scorer. Both ports default `preservationPolicy`
to `bounded`; `completeSourceOnFailure` (Rust `CompleteSourceOnFailure`) is opt-in.
Swift `DistilledRecall.run(input:estate:kit:)` takes no scorer and is unchanged. Deterministic output has no
learned compression receipts. The opt-in path uses one receipt per source;
`targetTokens` is a per-source budget, with the deterministic text estimate used
when omitted. See Spec §4.5 for fallback, budget units and qualification limits.
There is no implemented `FactCollection` or `RecalledEvidence` recipe API in
this promotion; ARIA canonical fact tools call GLK's structured fact query.

### WalkRecall (SPEC § 4.11)

**Swift**

```swift
public enum WalkStage: String, Sendable, Equatable, Codable {
    case stage1SessionHybrid = "stage1_session_hybrid"
    case stage2PreciseHamming = "stage2_precise_hamming"
}

public struct WalkMatch: Sendable, Equatable, Codable {
    public let id: String
    public let room: String
    public let content: String
    public let score: Double
    public let stage: WalkStage
    public let spanHit: SpanRerankHit?
    public init(id: String, room: String, content: String,
                score: Double, stage: WalkStage, spanHit: SpanRerankHit? = nil)
}

public struct WalkRecallOutcome: Sendable {
    public let matches: [WalkMatch]
    public let stage: WalkStage
    public let stoppedEarly: Bool
    public init(matches: [WalkMatch], stage: WalkStage, stoppedEarly: Bool)
}

public enum WalkRecall {
    public static let stage1Preset: String       // "session_hybrid"
    public static let stage1Pool: Int            // 20
    public static let stage2Composition: String  // "hamming+text"
    public static let stopThreshold: Double      // 0.25 (= RecallDiscrimination.HIGH_MARGIN)

    public static func run(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        query: String,
        filter: LocusKit.Filter,
        limit: Int,
        now: Date    // caller clock; forwarded into Stage 1 (session_hybrid shaped recall); the walk's own stop gate and ranking do not read it
    ) async throws -> WalkRecallOutcome

    internal static func isConfident(_ scores: [Double]) -> Bool
}
```

**Rust**

```rust
pub enum WalkStage {
    Stage1SessionHybrid,
    Stage2PreciseHamming,
}

pub struct WalkRecallOutcome {
    pub matches: Vec<PreciseMatch>,  // re-uses PreciseMatch (id, room, content, score, event_time, span_hit)
    pub stage: WalkStage,
    pub stopped_early: bool,
}

pub const STAGE1_PRESET: &str = "session_hybrid";
pub const STAGE1_POOL: usize = 20;
pub const STAGE2_COMPOSITION: &str = "hamming+text";
pub const STOP_THRESHOLD: f64 = 0.25;  // mirrors RecallDiscrimination HIGH_MARGIN

pub fn run(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    query: &str,
    filter: Filter,
    limit: usize,
    now: i64,    // caller clock (the recall clock's unit, epoch millis); forwarded into Stage 1 (session_hybrid shaped recall); the walk's own stop gate and ranking do not read it
    node_names: &HashMap<String, (String, String)>,
) -> Result<WalkRecallOutcome, RecipeRunError>;

pub fn is_confident(scores: &[f64]) -> bool;
```

Stop criterion (both ports): `topGap = (s0 - s1) / max(|s0|, eps) ≥ 0.25`.
Empty list → not confident (escalate). Single result → confident (stop).
Catalog entry 29 of 30 in both ports. MCP surface: `moot_recall_walk`. Rust
re-exports `run` as `run_walk_recall` and `is_confident` as
`walk_recall_is_confident`.

**Known gap (SPEC C-7: matching result shapes).** Swift returns
`WalkMatch` (id, room, content, score, stage, span hit; no event time); Rust returns
`PreciseMatch` (id, room, content, score, event_time, span_hit; no per-match stage).

**`now` routing.** Both ports forward the caller's `now` into Stage 1
(`session_hybrid`). Swift passes it to `hybridRecall(now:)` through
`ShapedRecall.Input.now`; Rust passes it into the GLK recall that `run_shaped`
makes. The walk's own stop gate and ranking do not read it.

### SimilarRecall (SPEC § 4.6)

The paraphrase door: nearest drawers by whole-record LSA vector, lane order,
no fusion, no rerank. Both ports wrap the GeniusLocusKit verb and project
`PreciseMatch` rows.

**Swift** (`SimilarRecall.swift`)

```swift
public struct SimilarRecall: Recipe {
    public struct Input: Sendable {
        public let query: String
        public let limit: Int
        public let filter: LocusKit.Filter
        public init(query: String, limit: Int, filter: LocusKit.Filter)
    }
    public struct Output: Sendable {
        public let matches: [PreciseMatch]     // nearest-first; score = raw cosine in [−1, 1]
        public init(matches: [PreciseMatch])
    }
    public init()
    public let name = "similar_recall"
    public let version = "1.0.0"
    public let description: String
    public let requiredCapabilities: [NeuronKitCapability]   // []
    public func run(input: Input, estate: EstateHandle, kit: GeniusLocusKit) async throws -> Output
}
```

**Rust** (`similar_recall/`; re-exported as `run_similar_recall`, `SimilarRecallOutput`)

```rust
pub struct SimilarRecallOutput { pub matches: Vec<PreciseMatch> }   // nearest-first; score = raw cosine in [-1, 1]
pub fn run(
    coord: &EstateCoordinator, handle: &EstateHandle,
    query: &str, limit: usize, filter: Filter, now: i64,
    node_names: &HashMap<String, (String, String)>,   // room-name resolution for the match projection
) -> Result<SimilarRecallOutput, RecipeRunError>;
```

### ScopedRecall (SPEC § 4.8)

Two stages: the cue's neighbourhood (cue hits, seed facts' sources,
fact-matched memories, tunnel far-ends from one batched tunnel read), then
the question searched inside it. Not a catalog descriptor; its consumer is
`moot_recall_scoped`. The cue recall is corpusOnly with failClosed; an estate
with no Corpus refuses it (Swift `recallLaneUnavailable(.corpus)`, Rust
`RecallLaneUnavailable { lane: Corpus }`), the recipe reads that as no cue hits
and the scope comes from the seed facts, their sources, the fact-matched
memories and tunnels, never the newest rows; any other recall error propagates.

**Swift** (`ScopedRecall.swift`)

```swift
public struct ScopedMatch: Sendable, Equatable, Codable {
    public let id: String
    public let room: String
    public let content: String
    public let score: Double
    public let source: String          // "hit" | "fact" | "fact-match" | "tunnel"
    public let spanHit: SpanRerankHit?
    public init(id: String, room: String, content: String, score: Double, source: String,
                spanHit: SpanRerankHit? = nil)
}
public enum ScopedRecall {
    public static let defaultScopeHits = 20
    public static let defaultSeedFacts = 10
    public static let defaultFactMatches = 10
    public static let tunnelCap = 65_536   // denial-of-service guard = recall pool ceiling
    public static func run(
        kit: GeniusLocusKit, handle: EstateHandle, cue: String, query: String,
        filter: LocusKit.Filter, wing: String, limit: Int,
        scopeHits: Int = defaultScopeHits, seedFacts: Int = defaultSeedFacts,
        factMatches: Int = defaultFactMatches, now: Date
    ) async throws -> [ScopedMatch]
    // `now` is the caller's instant: the cue recall, the fact-match read and the question search all run at it.
}
```

**Rust** (`scoped_recall.rs`; module path `cognition_kit::scoped_recall::*`, not re-exported at the crate root)

```rust
pub struct ScopedMatch {
    pub id: String, pub room: String, pub content: String, pub score: f64, pub source: String,
    pub span_hit: Option<genius_locus_kit::span_rerank::SpanRerankHit>,
}
pub const SCOPED_DEFAULT_SCOPE_HITS: usize = 20;
pub const SCOPED_DEFAULT_SEED_FACTS: usize = 10;
pub const SCOPED_DEFAULT_FACT_MATCHES: usize = 10;
pub const SCOPED_TUNNEL_CAP: usize = 65_536;
pub fn run_scoped_recall(
    coord: &EstateCoordinator, handle: &EstateHandle, cue: &str, query: &str, wing: &str,
    filter: Filter, limit: usize, scope_hits: usize, seed_facts: usize, fact_matches: usize, now: i64,
) -> Result<Vec<ScopedMatch>, RecipeRunError>;
```

`ScopedMatch.room` is the room display name, `""` for an unknown parent node id
(the PreciseRecall room rule above). Swift resolves the map with GeniusLocusKit
`resolveNodeNames`, Rust with `EstateCoordinator::try_resolve_drawer_node_names`,
and a resolver error propagates: Swift rethrows GeniusLocusKit's error, Rust
returns `RecipeRunError::Substrate` with operation
`"try_resolve_drawer_node_names"`. Neither signature takes a map.

### ComposedRecall (SPEC § 4.9)

The composable recall executor: gather, sequence, select and return slots
filled by the caller's configuration, every computation a GeniusLocusKit
verb or pure operator. Catalog name `recall_composed`, version `1.0.0`, no
required capabilities.

The configuration is the wire contract: Swift `Codable` and Rust `serde`
decode the same JSON, every key required. The GeniusLocusKit parameter types
it carries (`SequenceKey`, `SplitRule`, `UnitOrder`, `ScoreSignal`,
`ScoreAggregate`, `UnitThreshold`, `PickMode`, `ComposedUnitBody`) are the
GENIUSLOCUSKIT_INTERFACE composed-recall types; a `TunnelKind` is its raw
integer and a `TunnelReadDirection` its raw string.

```json
{"query": "…",
 "gather": [{"chain": {"anchorIDs": ["…"], "kinds": [9], "direction": "incoming", "depth": 1}},
            {"search": {"door": "memory_search", "query": "…", "limit": 50}}],
 "combine": "union",
 "sequence": {"key": {"eventTime": {}}, "split": {"timeGap": {"seconds": 43200}},
              "unitOrder": "lastTime", "newestFirst": true},
 "select": {"score": ["bm25", "span"], "aggregate": "max",
            "thresholds": [{"topN": {"signal": "span", "n": 3}}], "revisions": true, "pick": "latest"},
 "limit": 1, "unitBudgetChars": 4000}
```

**Swift** (`ComposedRecall.swift`)

```swift
public enum GatherSource: Sendable, Equatable, Codable {
    case search(door: String, query: String?, limit: Int)
    case chain(anchorIDs: [String], kinds: Set<TunnelKind>, direction: TunnelReadDirection, depth: Int)
}
public enum GatherCombine: String, Sendable, Equatable, Codable { case union, intersect, feed }
public struct ComposedSequence: Sendable, Equatable, Codable {
    public let key: SequenceKey; public let split: SplitRule
    public let unitOrder: UnitOrder; public let newestFirst: Bool
    public init(key: SequenceKey, split: SplitRule, unitOrder: UnitOrder, newestFirst: Bool)
}
public struct ComposedSelect: Sendable, Equatable, Codable {
    public let score: [ScoreSignal]; public let aggregate: ScoreAggregate
    public let thresholds: [UnitThreshold]; public let revisions: Bool; public let pick: PickMode
    public init(score: [ScoreSignal], aggregate: ScoreAggregate, thresholds: [UnitThreshold],
                revisions: Bool, pick: PickMode)
}
public struct ComposedRecallConfig: Sendable, Equatable, Codable {
    public let query: String; public let gather: [GatherSource]; public let combine: GatherCombine
    public let sequence: ComposedSequence; public let select: ComposedSelect
    public let limit: Int; public let unitBudgetChars: Int
    public init(query: String, gather: [GatherSource], combine: GatherCombine,
                sequence: ComposedSequence, select: ComposedSelect, limit: Int, unitBudgetChars: Int)
}
public struct ComposedRecallRequest: Sendable {
    public let config: ComposedRecallConfig
    public let filter: LocusKit.Filter      // lifecycle plus the as_of bound (eventBefore)
    public let asOf: Date?                  // required by a timeWindow threshold
    public let now: Date?                   // nil only from the staged init without `now`
    public init(config: ComposedRecallConfig, filter: LocusKit.Filter, asOf: Date?, now: Date)   // every GLK recall runs at `now`
}
public struct ComposedRecallTrace: Sendable, Equatable, Codable {
    public let gathered: Int; public let bounded: Int; public let units: Int
    public let afterThreshold: Int; public let picked: Int
}
public struct ComposedRecallResult: Sendable, Equatable {
    public let units: [ComposedUnitBody]    // pick order; members, times, score columns, replacedBy, bodies, cut member
    public let withheld: Int
    public let absentSignals: [ScoreSignal]
    public let trace: ComposedRecallTrace
}
public struct ComposedRecall: Recipe {
    public typealias Input = ComposedRecallRequest
    public typealias Output = ComposedRecallResult
    public init()
    public let name = "recall_composed"
    public let version = "1.0.0"
    public let description: String
    public let requiredCapabilities: [NeuronKitCapability]   // []
    public func run(input: ComposedRecallRequest, estate: EstateHandle, kit: GeniusLocusKit)
        async throws -> ComposedRecallResult
}
```

**Rust** (`composed_recall.rs`; module path `cognition_kit::composed_recall::*`, not re-exported at the crate root)

```rust
pub const COMPOSED_RECALL_NAME: &str = "recall_composed";
pub enum GatherSource {                 // serde: {"search":{…}} | {"chain":{…}}
    Search { door: String, query: Option<String>, limit: i64 },
    Chain { anchor_ids: Vec<String>, kinds: Vec<TunnelKind>, direction: TunnelReadDirection, depth: i64 },
}
pub enum GatherCombine { Union, Intersect, Feed }
pub struct ComposedSequence { pub key: SequenceKey, pub split: SplitRule, pub unit_order: UnitOrder, pub newest_first: bool }
pub struct ComposedSelect {
    pub score: Vec<ScoreSignal>, pub aggregate: ScoreAggregate, pub thresholds: Vec<UnitThreshold>,
    pub revisions: bool, pub pick: PickMode,
}
pub struct ComposedRecallConfig {
    pub query: String, pub gather: Vec<GatherSource>, pub combine: GatherCombine,
    pub sequence: ComposedSequence, pub select: ComposedSelect, pub limit: i64, pub unit_budget_chars: i64,
}
pub struct ComposedRecallRequest { pub config: ComposedRecallConfig, pub filter: Filter, pub as_of: Option<i64> }
pub struct ComposedRecallTrace { pub gathered: usize, pub bounded: usize, pub units: usize, pub after_threshold: usize, pub picked: usize }
pub struct ComposedRecallResult {
    pub units: Vec<ComposedUnitBody>, pub withheld: usize,
    pub absent_signals: Vec<ScoreSignal>, pub trace: ComposedRecallTrace,
}
pub fn validate(config: &ComposedRecallConfig, as_of: Option<i64>) -> Result<(), RecipeError>;
pub fn run_composed_recall(
    coord: &EstateCoordinator, handle: &EstateHandle, request: &ComposedRecallRequest, now: i64,
) -> Result<ComposedRecallResult, RecipeRunError>;
```

Refusals are `RecipeError.invalidConfiguration` / `RecipeError::InvalidConfiguration`
with the same `parameter` and `reason` in both ports (SPEC § 4.9 lists the
rules); a GLK verb failure is propagated unchanged in Swift and as
`RecipeRunError::Substrate` naming the verb in Rust.

### TranscriptRecall (SPEC § 4.14)

The fixed transcript composition: the balanced `unionBest` / `matrixAware`
first stage with the strict transcript reranker required. The recall request
carries door `memory_recall_transcript`. Its consumer is
`memory_recall_transcript` on the ARIA surface.

**Catalog exemption.** TranscriptRecall is not a catalog descriptor in
either port. It is a fixed composition behind one operation, not a
discoverable recipe, the same standing as `PreciseRecall`, `SimilarRecall`
and `ScopedRecall`. The Swift type still carries descriptor-shaped metadata
(`name = "transcript_recall"`, `version = "1.0.0"`, no capabilities).

**Swift** (`TranscriptRecall.swift`)

```swift
public struct TranscriptRecall: Recipe {
    public static let policyVersion = StrictTranscriptRerankOutcome.policyVersion
    public struct Input: Sendable {
        public let query: String
        public let filter: LocusKit.Filter
        public let now: Date?                    // nil only from the staged init without `now`
        public init(query: String, filter: LocusKit.Filter, now: Date)   // every GLK recall runs at `now`
    }
    public struct Output: Sendable {
        public let matches: [PreciseMatch]
        public let outcome: StrictTranscriptRerankOutcome
    }
    public enum Error: Swift.Error, Sendable { case missingStrictOutcome }
    public init()
    public func run(input: Input, estate: EstateHandle, kit: GeniusLocusKit) async throws -> Output
}
```

**Rust** (`transcript_recall/`; re-exported as `run_transcript_recall`,
`TranscriptRecallOutput` and the four constants)

```rust
pub const TRANSCRIPT_POOL: usize = 50;
pub const TRANSCRIPT_HEAD: usize = 30;
pub const TRANSCRIPT_SPANS: usize = 3;
pub const TRANSCRIPT_RRF_K: usize = 60;
pub struct TranscriptRecallOutput {
    pub matches: Vec<PreciseMatch>,
    pub cross_encoder: CrossEncoderReport,
    pub strict: StrictTranscriptEvidence,
}
pub fn run(
    coord: &EstateCoordinator, handle: &EstateHandle, query: &str, filter: Filter,
    now: i64, node_names: &HashMap<String, (String, String)>,
) -> Result<TranscriptRecallOutput, RecipeRunError>;
```

Both ports return no matches when the strict stage did not apply, so a
caller never receives the first-stage order as a reranked result. Port
differences: Swift reports the stage as `StrictTranscriptRerankOutcome`
(`status == .applied` gates the matches) and throws
`TranscriptRecall.Error.missingStrictOutcome` when the recall carried no
strict outcome; Rust reports `CrossEncoderReport` plus
`StrictTranscriptEvidence` (`strict.available` gates the matches) and
returns `RecipeRunError::Substrate` (operation `recall_transcript`) when the
report or evidence is missing. Swift names the pool constants inside
`ShapedRecall.balancedTranscriptRequest`; Rust exports them.

### TemporalRecall (SPEC § 4.12)

The query-date window recipe: resolve a date window (explicit `from` /
`to`, else parsed from the query), grab a coarse high-recall pool, then
apply the window as a boost (`loose`) or a hard filter (`tight`), widening
one day at a time up to ±10 days while members are short of `limit`, with
late hydration of the survivors. Read-only and deterministic: neither port
reads a clock (Swift takes no `now`; month-only expressions expand against
the pool's own event-time years). Not a catalog entry; its consumer is the
ARIA temporal recall operation.

**Swift** (`TemporalRecall.swift`)

```swift
public enum TemporalWindowMode: String, Sendable { case loose, tight }
public enum TemporalGrab: String, Sendable { case pool, dated }
public struct TemporalMatch: Sendable, Equatable, Codable {
    public let id: String, room: String, content: String
    public let eventTime: String?   // UTC ISO8601
    public let inWindow: Bool
    public let padDays: Int?        // 0 = inside the stated window; nil = outside every padded window
    public let spanHit: SpanRerankHit?
}
public struct TemporalRecallOutcome: Sendable {
    public let matches: [TemporalMatch]
    public let windows: [QueryDateWindow]
    public let windowSource: String  // "explicit" | "parsed" | "date-seeking" | "none"
    public let mode: TemporalWindowMode
    public let grab: TemporalGrab
    public let appliedPad: Int
}
public enum TemporalRecallError: Error, CustomStringConvertible {
    case tightModeRequiresWindow
    case invalidExplicitWindow(String)
}
public enum TemporalRecall {
    public static let defaultPool = 120
    public static let maxPadDays = 10
    public static let rerankCap = 200
    public static func run(kit: GeniusLocusKit, handle: EstateHandle, query: String,
                           filter: LocusKit.Filter, limit: Int, pool: Int = defaultPool,
                           mode: TemporalWindowMode = .loose, from: String? = nil,
                           to: String? = nil, grab: TemporalGrab = .pool, now: Date)   // every GLK recall runs at `now`
        async throws -> TemporalRecallOutcome
}
```

**Rust** (`temporal_recall/`; re-exported as `run_temporal_recall` with
the types and the three constants)

```rust
pub const TEMPORAL_DEFAULT_POOL: usize = 120;
pub const TEMPORAL_MAX_PAD_DAYS: i64 = 10;
pub const TEMPORAL_RERANK_CAP: usize = 200;
pub enum TemporalWindowMode { Loose, Tight }   // parse(Option<&str>) -> Result<Self, String>, as_str()
pub enum TemporalGrab { Pool, Dated }          // parse(Option<&str>) -> Result<Self, String>, as_str()
pub struct TemporalMatch {
    pub id: String, pub room: String, pub content: String,
    pub event_time: Option<String>, pub in_window: bool, pub pad_days: Option<i64>,
    pub span_hit: Option<genius_locus_kit::span_rerank::SpanRerankHit>,
}
pub struct TemporalRecallOutcome {
    pub matches: Vec<TemporalMatch>, pub windows: Vec<QueryDateWindow>,
    pub window_source: String, pub mode: TemporalWindowMode,
    pub grab: TemporalGrab, pub applied_pad: i64,
}
pub fn epoch_ms_to_iso(ms: i64) -> String;
pub fn iso_to_epoch_ms(iso: &str) -> Option<i64>;
pub fn run(
    coord: &EstateCoordinator, handle: &EstateHandle, query: &str, filter: Filter,
    limit: usize, pool: usize, mode: TemporalWindowMode, grab: TemporalGrab,
    from: Option<&str>, to: Option<&str>, now: i64,
    node_names: &HashMap<String, (String, String)>,
) -> Result<TemporalRecallOutcome, RecipeRunError>;
```

Explicit bounds accept `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM:SSZ` in both ports.
Port differences: Swift raises `TemporalRecallError`; Rust returns
`RecipeRunError::Substrate` with operation `temporal_recall` whose `detail`
is the Swift `description` byte for byte. Rust parses mode and grab from strings itself
(`TemporalWindowMode::parse`, `TemporalGrab::parse`); Swift uses the
`rawValue` initializers. Rust also exports the ISO / epoch helpers.

`TemporalMatch.room` / `room` is the room display name, `""` for an unknown
parent node id (the PreciseRecall room rule above). Swift `TemporalRecall.run`
resolves the node-name map itself with GeniusLocusKit `resolveNodeNames` over
the pooled hits' parent node ids (errors propagate; signature unchanged); Rust
takes it as the caller's `node_names`.

### ConnectedRecall (SPEC § 4.13)

Multi-hop retrieval by graph diffusion: scored anchor grab, a seeded random
walk with restart from the top anchors over tunnels and dream associations
together, fusion of the walk ranking with the anchor ranking, hydrated
matches. Deterministic: walk seeds derive from the anchor drawer ids by
FNV-64. Not a catalog entry; its consumer is `recall_connected`.

**Swift** (`ConnectedRecall.swift`)

```swift
public struct ConnectedMatch: Sendable, Equatable {
    public let id: String
    public let room: String
    public let content: String
    public let source: String   // "anchor" | "walk" | "both"
    public let spanHit: SpanRerankHit?   // nil on walk-only rows
    public init(id: String, room: String, content: String, source: String,
                spanHit: SpanRerankHit? = nil)
}
public enum ConnectedRecall {
    public static let defaultSeeds = 3
    public static let defaultSteps = 4_000
    public static let defaultRestart: Float32 = 0.15
    public static func run(kit: GeniusLocusKit, handle: EstateHandle, query: String,
                           wing: String, filter: LocusKit.Filter, limit: Int,
                           seeds: Int = defaultSeeds, steps: Int = defaultSteps,
                           restartProbability: Float32 = defaultRestart, now: Date)   // every GLK recall runs at `now`
        async throws -> [ConnectedMatch]
}
```

**Rust** (`connected_recall.rs`, module path only)

```rust
#[derive(Debug, Clone, PartialEq)]   // no Eq: SpanRerankHit holds an f32 (S-511)
pub struct ConnectedMatch {
    pub id: String, pub room: String, pub content: String, pub source: String,
    pub span_hit: Option<genius_locus_kit::span_rerank::SpanRerankHit>,   // None on walk-only rows
}
pub const CONNECTED_DEFAULT_SEEDS: usize = 3;
pub const CONNECTED_DEFAULT_STEPS: usize = 4_000;
pub const CONNECTED_DEFAULT_RESTART: f32 = 0.15;
pub fn run_connected_recall(
    coord: &EstateCoordinator, handle: &EstateHandle, query: &str, wing: &str,
    filter: Filter, limit: usize, steps: usize, now: i64,
) -> Result<Vec<ConnectedMatch>, RecipeRunError>;
```

Both ports clamp the walk length to `[1, 50_000]`. **Port divergence:** Swift
lets the caller set the seed count and restart probability; Rust takes only
`steps` and always uses `CONNECTED_DEFAULT_SEEDS` and
`CONNECTED_DEFAULT_RESTART`.

`ConnectedMatch.room` is the room display name, `""` for an unknown parent
node id (the PreciseRecall room rule above), on anchor rows and walk-only rows
in both ports. Each port resolves the node-name map inside the recipe through
GeniusLocusKit, Swift with `resolveNodeNames`, Rust with
`EstateCoordinator::try_resolve_drawer_node_names`, and a resolver error
propagates: Swift rethrows GeniusLocusKit's error, Rust returns
`RecipeRunError::Substrate` with operation `"try_resolve_drawer_node_names"`.
Neither signature changed and neither takes a map. Tests:
`RecallRoomDisplayNameTests+ConnectedRecall.swift`, `RecallRoomDisplayNameTests+Recipes.swift` / `rust/tests/connected_recall_room/room_display_name.rs`.

**Walk-only hydration (SPEC § 4.13 step 5).** Walk-only ids are hydrated through
GeniusLocusKit under the caller's filter plus the default gates: Swift
`hydrate(_:ids:matchingFrame:)`, Rust
`EstateCoordinator::get_drawers_matching_frame`. An id the filter excludes is
dropped in both ports. A failed hydration is the recipe's error, never a partial
result: Swift rethrows GeniusLocusKit's error, Rust returns
`RecipeRunError::Substrate` with operation `get_drawers_matching_frame`. Tests:
`DeclaredReadRefusalTests.swift` / `rust/tests/declared_read_refusal/connected_recall_refusal.rs`.

### SessionHybridFusion helpers (SPEC § 4.16)

The temporal and speaker boosts applied on the shaped-recall
`session_hybrid` path: a secondary sort key over the ranked list
(`1/(rank + 60 + 1)` plus a temporal boost and a speaker boost, each at most
0.003), stable re-sort, cue terms capped at the grounding pool bound (200).
Not a recipe and not a catalog entry.

| Helper | Swift (`SessionHybridFusion.swift`, internal) | Rust (`session_hybrid_fusion.rs`, public module) |
|---|---|---|
| Cue terms | `SessionHybridFusion.cueTerms(from:)`, cap `cueTermsCap` | `query_to_cue_terms(&str) -> Vec<String>`, cap `pub const CUE_TERMS_CAP` |
| Temporal window | `extractTemporalWindow(from:) -> (start: Date?, end: Date?)?` | `extract_temporal_window(&Filter) -> Option<(Option<i64>, Option<i64>)>` (epoch millis) |
| Self-reference query | `isSelfReferenceQuery(_:) -> Bool` | `is_self_reference_query(&str) -> bool` |
| Boost | `boost(drawers:filter:query:limit:) -> [(drawer: Drawer, score: Double)]` | `boost(Vec<Drawer>, &Filter, &str, usize) -> Vec<(Drawer, f64)>` |

**Visibility divergence.** The Swift namespace is module-internal; the Rust
functions are public at `cognition_kit::session_hybrid_fusion::*` (not
re-exported at the crate root). Only the Swift shaped recall calls
`cueTerms`; the Rust shaped recall calls `boost` only.

### Retired recipes

`Consolidate`, `Recollect` and `Redistill` are removed from both recipe
catalogs. Use source drawer IDs for full hydration and `DistilledRecall`
for an inline compact rendering. See
[the retirement ledger](../decisions/DECISION_RETIRED_TECHNIQUES_LEDGER.md).

## § 6b: Dataset analysis utilities (non-catalog, SPEC § 4.17)

Standalone analysis namespaces that accept user-supplied column-value rows
from the tool layer (typically fetched from a `DatasetStore`). These are
**not catalog-registered Recipe types**: they have no `run(input:estate:kit:)`
boundary and no capability gate. They are pure stateless functions callable
directly from the tool layer.

### DatasetAssociations

Dataset-targeted twin of the `association_rules` lens: applies the same
`MatrixO` + `mineAssociationRules` path over caller-supplied
`(columnName, value)` row dictionaries instead of Drawer categorical facets.
Label cap: 64 distinct `"columnName:value"` labels (alphabetical overflow).

**Swift**

```swift
public enum DatasetAssociations {
    public struct Output: Sendable {
        public let rules: [AssociationRuleResult]
        public let rowCount: Int
        public let labelOverflow: Bool
        public init(rules: [AssociationRuleResult], rowCount: Int, labelOverflow: Bool)
    }
    public static func run(
        rows: [[String: String]],
        thresholds: MiningThresholds
    ) -> Output
}
```

**Rust**

```rust
pub struct DatasetAssociationsOutput {
    pub rules: Vec<AssociationRuleResult>,
    pub row_count: usize,
    pub label_overflow: bool,
}
pub fn run_dataset_associations(
    rows: &[HashMap<String, String>],
    thresholds: MiningThresholds,
) -> DatasetAssociationsOutput;
```

### DatasetCohesion

Column-value anomaly scorer for dataset rows. Numeric columns use the robust
z-score (`|x - median| / (1.4826 × MAD)`); categorical columns use
information-theoretic rarity (`-log₂(count(v) / total_non_null)`). Row
scores are the sum of per-column signals. Processes up to `scanCap` rows.

**Swift**

```swift
public enum DatasetColumnValue: Sendable, Equatable {
    case numeric(Double)
    case categorical(String)
    case null
}

public struct RowAnomalyScore: Sendable, Equatable {
    public let rowIndex: Int
    public let score: Double
    public init(rowIndex: Int, score: Double)
}

public struct DatasetCohesionOutput: Sendable, Equatable {
    public let topAnomalies: [RowAnomalyScore]  // sorted score desc, rowIndex asc for ties
    public let rowsScored: Int
    public init(topAnomalies: [RowAnomalyScore], rowsScored: Int)
}

public enum DatasetCohesion {
    public static let scanCap: Int  // = 10_000
    public static func run(
        rows: [[DatasetColumnValue]],
        topN: Int = 10,
        maxRows: Int = DatasetCohesion.scanCap
    ) -> DatasetCohesionOutput
}
```

**Rust**

```rust
pub enum DatasetColumnValue { Numeric(f64), Categorical(String), Null }
pub struct RowAnomalyScore { pub row_index: usize, pub score: f64 }
pub struct DatasetCohesionOutput {
    pub top_anomalies: Vec<RowAnomalyScore>,
    pub rows_scored: usize,
}
pub const SCAN_CAP: usize = 10_000;
pub fn run_dataset_cohesion(
    rows: &[Vec<DatasetColumnValue>],
    top_n: usize,
    max_rows: usize,
) -> DatasetCohesionOutput;
```

All arithmetic is `f64` (Double) on both ports. Sort order: score descending,
row index ascending for ties, deterministic across ports.

### DatasetComplexity

Dataset-targeted twin of the `complexity` lens: applies the same
`NeuronKit.complexity` path (Shannon entropy, optional mutual information) over
caller-supplied `[String?]` column-value arrays instead of recalled Drawer
label fields. Null values are excluded from entropy computation.

**Swift**

```swift
public enum DatasetComplexity {
    public struct ColumnEntropyOutput: Sendable, Equatable {
        public let result: ComplexityResult  // entropyA; entropyB+mutualInformation when columnB supplied
        public let nonNullCount: Int         // count of rows where all supplied columns are non-null
        public let nullCount: Int            // rows excluded due to at least one nil value
        public init(result: ComplexityResult, nonNullCount: Int, nullCount: Int)
    }
    public static func runColumn(
        columnA: [String?],
        columnB: [String?]? = nil
    ) -> ColumnEntropyOutput
}
```

**Rust**

```rust
pub struct ColumnEntropyOutput {
    pub result: ComplexityResult,
    pub non_null_count: usize,
    pub null_count: usize,
}
pub fn run_dataset_column_entropy<'a>(
    column_a: &[Option<&'a str>],
    column_b: Option<&[Option<&'a str>]>,
) -> ColumnEntropyOutput;
```

Distinct-value bins are sorted alphabetically on both ports for determinism.
`nonNullCount`/`non_null_count` for the two-column case counts rows where
BOTH columns are non-null.

## § 7: The catalog (SPEC § 8)

**Swift**

```swift
public struct RecipeDescriptor: Sendable, Equatable, Codable {
    public let name: String
    public let version: String
    public let description: String
    public let requiredCapabilities: [NeuronKitCapability]
}

public enum RecipeCatalog {
    public static var all: [RecipeDescriptor] { get }
    public static func descriptor(named: String) -> RecipeDescriptor?
    public static var names: [String] { get }
}
```

**Rust**

```rust
pub struct RecipeDescriptor {
    pub name: String,
    pub version: String,
    pub description: String,
    pub required_capabilities: Vec<NeuronKitCapability>,   // serde rename: "requiredCapabilities"
}

pub fn recipe_catalog() -> Vec<RecipeDescriptor>;
pub fn recipe_descriptor(name: &str) -> Option<RecipeDescriptor>;
pub fn recipe_names() -> Vec<String>;
```

The descriptor strings and field shape match across versions byte-for-byte
(SPEC § 8, C-8). The catalog lists exactly the recipes present in both
versions; a recipe enters only when both ports land together (SPEC § 8).
The catalog has **30 entries**, in this order in both ports:

1. Foundational (2): `grounded_synthesis`, `migration_benchmark`.
2. Reasoning lenses, first block (16): `keystones`, `constellation`,
   `free_association`, `theme_weather`, `latent_themes`, `bias`, `drift`,
   `node_motion`, `cohesion`, `lens_contradiction`,
   `trust_grounded_synthesis`, `partial_cue_recall`, `anticipate`,
   `tunnel_successor`, `mind_overlap`, `estate_divergence`.
3. Analytics (3): `association_rules`, `formal_concepts`, `apriori_rules`.
4. Reasoning lenses, time and information block (4): `moment`, `rhythm`,
   `precedence`, `complexity`.
5. Recall (5): `shaped_recall`, `recall_exploratory`, `distilled_recall`,
   `walk_recall` (entry 29), `recall_composed` (entry 30).

That is 2 foundational + 20 lens descriptors + 3 analytics + 5 recall = 30.
Of the 20 lens descriptors, 18 are implemented in both ports and two
(`node_motion`, `lens_contradiction`) are catalog-only. Swift registers
`GroundedSynthesis`, `MigrationBenchmark`, `AssociationRules`,
`FormalConcepts`, `AprioriRules`, `ShapedRecall`, `ExploratoryRecall`,
`DistilledRecall` and `ComposedRecall` through `RecipeDescriptor(_ recipe:)`
and the rest as literal descriptors; Rust declares every entry literally
(`recall_composed` takes its name from `composed_recall::COMPOSED_RECALL_NAME`).

Not in the catalog (fixed compositions behind one operation each):
`PreciseRecall`, `SimilarRecall` (SPEC § 4.6), `ScopedRecall`,
`TranscriptRecall`, `TemporalRecall`, `ConnectedRecall`, the assisted-recall
presets, and the § 6b dataset utilities.

**Catalog-only lens note:** `node_motion` and `lens_contradiction` are
registered as descriptors in both ports but have no implementing body in
either (SPEC § 4.2 requires them; see § 6 known gap). `cohesion` is
implemented: its body is Swift `Contradiction` / Rust `run_contradiction`,
the statistical content-cohesion anomaly detector.

---

## Swift/Rust Concordance

One row per public CONCEPT. The Swift column and Rust column each name a
real top-level public symbol. **Shape rule** records how the two ports are
permitted to differ. **Test/vector binding** names the conformance/parity
test that proves Swift == Rust. **Status**: Confirmed (both present +
test-bound) | Exempt (platform binding).

### Naming-pattern note (sanctioned, structural)

CognitionKit uses a deliberate cross-port idiom that recurs in nearly
every row, so it is stated once here rather than repeated:

- **Recipe entry points.** Swift exposes each recipe as a *type with a
  member*: either a `Recipe`-conforming `struct` with an `async throws`
  `run(input:estate:kit:)`, or a caseless `enum` namespace with a
  `public static func run(...)`. Rust exposes each recipe as a *free
  `run_*` function*. There is no `Recipe` trait in Rust; the function
  signature is the contract (§ 2). This Swift-type-namespace ↔
  Rust-free-function shape is the sanctioned recipe idiom and is recorded
  as **Shape rule "Swift enum/struct namespace + run / Rust free run_\*
  fn"** below.
- **async/sync seam.** The live, estate-bound Swift recipes are `async
  throws` over `GeniusLocusKit`; the Rust ports are synchronous over an
  `EstateCoordinator` (no async runtime: sanctioned, cf. NeuronKit
  policy-store seam).
- **camelCase ↔ PascalCase** enum cases, and **ID ↔ Id** idiom
  (`drawerID`/`drawer_id`), are sanctioned and not flagged as drift.

### Core contract, capabilities, errors, catalog

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Recipe contract | `Recipe` protocol (`Recipe.swift`) | *(no trait)*: free `run_*` fn convention | Swift public protocol; Rust: convention only | Swift protocol / Rust free-fn convention (§ 2): sanctioned recipe idiom | `RecipeCatalogTests.swift` (`descriptorMatchesLiveRecipeMetadata`, `descriptorProjectionFromRecipe`) | Confirmed |
| Capability set | `NeuronKitCapability` enum (`NeuronKitCapability.swift`) | `NeuronKitCapability` enum + `NeuronKitCapability::ALL` const (`capability/neuron_kit_capability.rs`) | public both | 9 cases; camelCase ↔ PascalCase; `rawValue`/`raw_value(self)` strings match byte-for-byte; Swift `allCases` order ↔ Rust `ALL` order | `NeuronKitCapabilityTests.swift` + `capability/tests.rs` | Confirmed |
| Shipped capabilities | `shippedNeuronKitCapabilities` let (`ShippedNeuronKitCapabilities.swift`) | `shipped_capabilities()` fn (`capability/shipped_capabilities.rs`) | public both | Swift constant `Set` / Rust fn returning `Vec` (same membership) | `NeuronKitCapabilityTests.swift` + `capability/tests.rs` | Confirmed |
| Capability verify | `verifyCapabilities(required:available:)` fn (`VerifyCapabilities.swift`) | `verify_capabilities(required: &[_], available: &[_])` fn (`capability/verify_capabilities.rs`) | public both | Swift `throws`, `available: Set` defaulting to the shipped set / Rust `Result`, `available` slice with no default: deterministic first-missing order matches. Rust migration benchmark does not call it (§ 3 known gap, SPEC K-3); Rust association, apriori, formal-concepts and exploratory-recall recipes call it but wrap a failure as a `SubstrateError` (§ 4 known gap, SPEC K-15) | `NeuronKitCapabilityTests.swift` + `capability/tests.rs` | Confirmed (gate); call sites: Known gap |
| Recipe error | `RecipeError` enum (`RecipeError.swift`) | `RecipeError` enum (`error/recipe_error.rs`) | public both | 10 cases: names, payloads, `description`/`Display` strings match byte-for-byte; includes DoS-guard cases `tooManyPlans`/`TooManyPlans` and `tooManyOriginEntries`/`TooManyOriginEntries`, `invalidCap`/`InvalidCap` and `invalidConfiguration`/`InvalidConfiguration` | `RecipeErrorTests.swift` + `error/tests.rs` (case-mirror gate) | Confirmed |
| Substrate error | `SubstrateError` struct (`SubstrateError.swift`) | `SubstrateError` struct (`error/substrate_error.rs`) | public both | `operation: String, detail: String`; `"SubstrateError.{op}: {detail}"` | `RecipeRunErrorTests.swift` + `error/tests.rs` | Confirmed |
| Run-error wrapper | `RecipeRunError` enum (`RecipeRunError.swift`) | `RecipeRunError` enum (`error/recipe_run_error.rs`) | public both | 2 cases `.recipe`/`.substrate`; Swift `init`+`asRunError`, Rust `From` impls | `RecipeRunErrorTests.swift` (15) + `error/tests.rs` (case-mirror gate) | Confirmed |
| Recipe-specific errors | `TemporalRecallError`, `DistilledRecallCompressionError`, `TranscriptRecall.Error` (+ `AnchorNotInRecalledSetError`, lens table) | *(none for `TemporalRecallError` and `TranscriptRecall.Error`: `RecipeRunError::Substrate`)* + `DistilledRecallError` + `AnchorNotInRecalledSetError` | Swift public; Rust: distilled and anchor errors | § 4 table; Rust reports the same conditions through the shared wrappers | `TemporalExplicitBoundTests.swift`, `DistilledRecallTests.swift`, `TranscriptRecallTests.swift` / each module's `tests.rs` | Divergent (temporal, transcript: typed in Swift, wrapped in Rust) |
| Recipe descriptor | `RecipeDescriptor` struct (`RecipeDescriptor.swift`) | `RecipeDescriptor` struct (`catalog/recipe_descriptor_type.rs`) | public both | identical fields; Rust serde-renames `required_capabilities`→`requiredCapabilities` | `RecipeCatalogTests.swift` + `catalog/tests.rs` | Confirmed |
| Catalog accessors | `RecipeCatalog` enum (`RecipeCatalog.swift`) | `recipe_catalog()` / `recipe_descriptor(_)` / `recipe_names()` (`catalog/recipe_catalog.rs`, `catalog/recipe_descriptor.rs`, `catalog/recipe_names.rs`) | public both | Swift enum-namespace static members / Rust free fns; descriptor strings byte-for-byte | `RecipeCatalogTests.swift` + `catalog/tests.rs` | Confirmed |

### Foundational recipes (SPEC § 4.1)

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Grounded synthesis | `GroundedSynthesis` struct + `groundingPoolBound` (`GroundedSynthesis.swift`) | `run_grounded_synthesis`, `run_grounded_synthesis_with_provenance_gate`, `run_grounded_synthesis_with_provenance_gate_and_scoring` fns + `GroundedOutput` struct + `grounded_synthesis::GROUNDING_POOL_BOUND` (`grounded_synthesis/`) | public both | Swift `Recipe` struct (async), one `Input` with `excludeProvenanceSensitive` and `scoredLaneScoring` / Rust three free fns, one per gate-and-scoring combination (§ 5); descriptor matches | `GroundedSynthesisTests.swift` + `grounded_synthesis/tests/` (`recall_and_cap.rs`, `capability_gate.rs`, `scoring_evidence_gate.rs`, `provenance_gate.rs`) + telemetry gates `groundedSynthesisRecipeRunTsIsCallerNowInSeconds` (`CognitionKitTelemetrySuite+GroundedSynthesisEmissionTests.swift`) and `grounded_synthesis_recipe_run_ts_is_caller_now_in_seconds` (`rust/tests/cognitionkit_telemetry_tests/grounded_synthesis_stamp.rs`) | Confirmed |
| Migration orchestration core | `MigrationOrchestration` enum (`MigrationOrchestration.swift`) | `run_migration_benchmark` fn (`migration_orchestration/run_migration_benchmark.rs`) | public both | Swift enum-namespace `static run` + nested types / Rust free fn + flat types | `MigrationOrchestrationTests.swift` + `migration_orchestration/tests.rs` | Confirmed |
| Recipe-substrate seam | `RecipeSubstrate` protocol (`RecipeSubstrate.swift`), including `disqualifyBranch(branchID:reason:)` (non-throwing) | `RecipeSubstrate` trait (`migration_orchestration/recipe_substrate.rs`), including `disqualify_branch(&mut self, branch_id, reason)` | public both | Swift `AnyObject` protocol / Rust trait: estate-agnostic seam | `MigrationOrchestrationTests.swift` (mock substrate, disqualify call log) | Confirmed |
| Origin entry | `MigrationOrchestration.OriginEntry` (`MigrationOrchestration.swift`) | `OriginEntry` struct (`migration_orchestration/origin_entry.rs`) | public both | Swift nested `MigrationOrchestration.OriginEntry` / Rust flat `OriginEntry` | `MigrationOrchestrationTests.swift` + `migration_orchestration/tests.rs` | Confirmed |
| Plan input | `MigrationOrchestration.PlanInput` (`MigrationOrchestration.swift`) | `PlanInput` struct (`migration_orchestration/plan_input.rs`) | public both | Swift nested / Rust flat; fields match (Swift `sensitivity: Int` ↔ Rust field) | `MigrationOrchestrationTests.swift` + `migration_orchestration/tests.rs` | Confirmed |
| Corpus entry | `MigrationOrchestration.CorpusEntry` (`MigrationOrchestration.swift`) | `CorpusEntry` struct (`migration_orchestration/corpus_entry.rs`) | public both | Swift nested / Rust flat | `MigrationOrchestrationTests.swift` + `migration_orchestration/tests.rs` | Confirmed |
| Benchmark outcome | `MigrationOrchestration.BenchmarkOutcome` (`MigrationOrchestration.swift`) | `BenchmarkOutcome` struct (`migration_orchestration/benchmark_outcome.rs`) | public both | Swift nested / Rust flat; `recallOverlap`/`meanReciprocalRank`/`notFound` | `MigrationOrchestrationTests.swift` + `migration_orchestration/tests.rs` | Confirmed |
| Plan result (core) | `MigrationOrchestration.PlanResultCore` (`MigrationOrchestration.swift`) | `PlanResultCore` struct (`migration_orchestration/plan_result_core.rs`) | public both | Swift nested / Rust flat | `MigrationOrchestrationTests.swift` + `migration_orchestration/tests.rs` | Confirmed |
| Core report | `MigrationOrchestration.CoreReport` (`MigrationOrchestration.swift`) | `CoreReport` struct (`migration_orchestration/core_report.rs`) | public both | Swift nested / Rust flat; same field shape | `MigrationOrchestrationTests.swift` + `migration_orchestration/tests.rs` | Confirmed |
| Ranking namespace | `MigrationRanking` enum (`MigrationRanking.swift`) | `rank()` / `first_duplicate()` / `lost_concepts()` / `partition_origin()` fns (`migration_ranking/rank.rs`, `migration_ranking/first_duplicate.rs`, `migration_ranking/lost_concepts.rs`, `migration_ranking/partition_origin.rs`) | public both | Swift enum-namespace static members / Rust free fns; **shared-vector gated** | `CognitionVectorConformanceTests.swift` ↔ `rust/tests/cognition_conformance/migration_ranking.rs` (`Fixtures/cognition_vectors.json`) | Confirmed |
| Plan outcome | `MigrationRanking.PlanOutcome` (`MigrationRanking.swift`) | `PlanOutcome` struct (`migration_ranking/plan_outcome.rs`) | public both | Swift nested / Rust flat | `CognitionVectorConformanceTests.swift` (shared vectors) | Confirmed |
| Ranked plan | `MigrationRanking.RankedPlan` (`MigrationRanking.swift`) | `RankedPlan` struct (`migration_ranking/ranked_plan.rs`) | public both | Swift nested / Rust flat; `combinedScore` | `CognitionVectorConformanceTests.swift` (shared vectors) | Confirmed |
| Disqualified (core) | `MigrationRanking.DisqualifiedCore` (`MigrationRanking.swift`), computed `reason` (`MigrationRanking+DisqualifiedCore.swift`) | `DisqualifiedCore` struct (`migration_ranking/disqualified_core.rs`), `reason()` (`migration_orchestration/disqualified_core_impl.rs`) | public both | Swift nested / Rust flat; `reason` is computed, not stored, not a key | `CognitionVectorConformanceTests.swift` (shared vectors) | Confirmed |
| Disqualification reason text | `MigrationOrchestration.disqualificationReason(lostConcepts:)` (`MigrationOrchestration+Run.swift`) | `disqualification_reason` fn (`migration_orchestration/disqualification_reason.rs`, re-exported at crate root) | public both | Swift static / Rust free fn; byte-identical text | `MigrationOrchestrationTests.swift` + `migration_orchestration/tests.rs` (reason vectors) | Confirmed |
| Ranking result | `MigrationRanking.Result` (`MigrationRanking.swift`) | `RankingResult` struct (`migration_ranking/ranking_result.rs`) | public both | Swift nested `Result` / Rust `RankingResult` (rename: `Result` is reserved-by-convention in Rust); same fields | `CognitionVectorConformanceTests.swift` (shared vectors) | Confirmed |

### Migration benchmark: live (GeniusLocusKit-bound) seam

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Live migration recipe | `MigrationBenchmark` struct + `maxPlans`, `maxOriginEntries`, `maxPlanConcurrency` (`MigrationBenchmark.swift`) | `LiveRecipeSubstrate` struct (`migration_live/live_recipe_substrate.rs`) + `run_migration_benchmark` over it; entry point `run_migration_benchmark_sqlite` (`migration_live/run_migration_benchmark_sqlite.rs`) opens a WAL-mode `SqliteDrawerStore`-backed `EstateCoordinator` itself | public both | Swift `Recipe` (`async throws` over the `GeniusLocusKit` it is given) / Rust sync `LiveRecipeSubstrate` over `EstateCoordinator` (no async runtime: sanctioned live seam). Rust has no `maxPlanConcurrency` (serial). Same config surface (origin corpus, plans, `now`: Swift `Input.now: Date` required, Rust `now: i64` epoch milliseconds on `run_migration_benchmark` and `run_migration_benchmark_sqlite`; 4.0.0), but the Rust SQLite entry point opening its own estate is a known gap against SPEC I-2 / C-1 (§ 5) | `MigrationBenchmarkTests+*.swift` + `migration_live/tests/live_run.rs`, `regression.rs`, `sqlite.rs`, `sqlite_reopen.rs` (InMemory and durable SQLite, including a reopen primitive-decode round-trip in `sqlite_reopen.rs`) | Confirmed; `run_migration_benchmark_sqlite`: Known gap (I-2) |
| Promotion confirm step | `MigrationBenchmark.confirmPromotion(winnerPlanName:output:estate:kit:now:)` (returns `Void`) and `confirmPromotion(winnerBranchID:discardBranchIDs:estate:kit:now:)` (returns `[MigrationDiscardOutcome]`) (`MigrationBenchmark+ConfirmPromotionByName.swift`, `MigrationBenchmark+ConfirmPromotionByID.swift`) | `confirm_migration_promotion` (`-> Result<(), RecipeRunError>`) and `confirm_migration_promotion_by_id` (`-> Result<Vec<MigrationDiscardOutcome>, RecipeRunError>`) (`migration_live/confirm_migration_promotion.rs`, `migration_live/confirm_migration_promotion_by_id.rs`) | public both | Swift instance methods / Rust free fns; gated two-step promote (B-3); caller instant (6.0.0): Swift takes a required trailing `now: Date` on both overloads, forwarded unchanged to NeuronKit `promoteBranch(_:replacing:in:now:)` (no default, no wall-clock read, not `Input.now`); Rust takes `now: i64` (epoch milliseconds) on both functions, forwarded unchanged to `neuron_kit::branch_ops::promote_branch` (`migration_live/confirm_migration_promotion.rs:124`, `migration_live/confirm_migration_promotion_by_id.rs:94`); the stored filing time of promoted rows is the open NeuronKit clock limit (S-282, K-811), not closed here; a disqualified winner is refused with `silentConceptLoss` (C-5) in both ports; by-id applies the SPEC § 4.1 guard order and refuses a `won` or `merged` named loser before anything changes (R-115); by-name refuses a disqualified, unknown, discarded, `won` or `merged` winner in the Rust order with the Rust texts (R-131); by-name also refuses a `won` or `merged` branch of another plan with the by-id discard text before anything changes (R-135) | `MigrationBenchmarkTests+ByNameConfirm.swift`, `MigrationBenchmarkTests+ByIDConfirm.swift`, `Tests/Integration/CognitionKitIntegrationTests/MigrationConfirmationInstantTests.swift`, `MigrationBenchmarkTests+PromotedRowStamps.swift` + `migration_live/tests/by_name.rs`, `by_id.rs`, `by_name_terminal_winner.rs`, `by_name_terminal_loser.rs`, `terminal_refusal.rs`, `merged_refusal.rs` | Confirmed (by-id per-id outcomes match; SPEC § 10.1 K-9 closed; by-name matches Rust, R-131 and R-135, except the sanctioned Rust-only winner-id parse refusal and `promote unknown branch <id>` arm) |
| Disqualification marker | `MigrationBenchmark.run` calls `BranchHandle.disqualify(reason:)` per disqualified plan (no separate symbol); `MigrationOrchestration.run` calls the seam `disqualifyBranch(branchID:reason:)` | `run_migration_benchmark` calls the seam `disqualify_branch`; `LiveRecipeSubstrate::disqualify_branch` calls `coord.glk_disqualify_branch` (`migration_live/live_recipe_substrate_recipe_substrate.rs`) | Swift internal step / Rust seam method | Marks, never discards: the branch stays active with its reason, counts toward the 64-branch active limit, and promotion and merge refuse it (C-5). The run discards nothing (SPEC B-3, I-4) | `MigrationBenchmarkTests+Disqualified.swift` + `migration_live/tests/disqualified_marker.rs`, `sqlite.rs` | Confirmed |
| Confirmed discard | `MigrationBenchmark.confirmDiscard(branchIDs:kit:now:)` (`MigrationBenchmark+ConfirmDiscard.swift`) | `confirm_migration_discard` fn (`migration_live/confirm_migration_discard.rs`, re-exported) | public both | Swift takes a required trailing `now: Date`, Rust `now: i64`; each discard receives it. Discard-only, two-pass, all-or-nothing, validated in sorted id order; refuses unknown, non-disqualified and terminal-status (`won` or `merged`) ids with `userConfirmationRequired`, naming the first refused id, lowercase text (SPEC I-4, R-115) | `MigrationBenchmarkTests+ConfirmDiscard.swift` + `migration_live/tests/confirm_discard.rs`, `terminal_refusal.rs`, `terminal_refusal_order.rs`, `terminal_status_text.rs`, `by_id_discard_list.rs`, `merged_refusal.rs` | Confirmed |
| Discard outcome | `MigrationDiscardStatus` enum + `MigrationDiscardOutcome` struct (`MigrationDiscardStatus.swift`, `MigrationDiscardOutcome.swift`) | `MigrationDiscardStatus` enum + `MigrationDiscardOutcome` struct (`migration_live/migration_discard_status.rs`, `migration_live/migration_discard_outcome.rs`, re-exported) | public both | Same five cases and the same per-id fields; Rust variants are PascalCase | `MigrationBenchmarkTests+ConfirmDiscard.swift` + `migration_live/tests/confirm_discard.rs`, `by_id.rs`, `by_id_discard_list.rs`, `by_id_refused_winner.rs` | Confirmed |
| Migration plan (live) | `MigrationPlan` struct (`MigrationPlan.swift`) | *(folded into `PlanInput`, `migration_orchestration/plan_input.rs`)* | Swift public; Rust: live form folded into core `PlanInput` | Swift carries `AdjectiveSensitivity`/`BranchID`-typed live form; Rust live path reuses core `PlanInput` (sanctioned: Rust has one plan type, Swift splits live vs core) | `MigrationBenchmarkTests+Ranking.swift` (live) / core vectors | Confirmed |
| Branch ranking (live) | `BranchRanking` struct (`BranchRanking.swift`) | *(maps to `RankedPlan`, `migration_ranking/ranked_plan.rs`)* | Swift public; Rust: `RankedPlan` | Swift live form carries `BranchID`; Rust returns core `RankedPlan` (live/core split is Swift-side, sanctioned) | `MigrationBenchmarkTests+Ranking.swift` ↔ shared ranking vectors | Confirmed |
| Disqualified plan (live) | `DisqualifiedPlan` struct (`DisqualifiedPlan.swift`), computed `reason` | *(maps to `DisqualifiedCore`, `migration_ranking/disqualified_core.rs`)* | Swift public; Rust: `DisqualifiedCore` | Swift live form carries `BranchID`; Rust core `DisqualifiedCore`; `reason` is computed, not stored, not a `Codable` key | `MigrationBenchmarkTests+Disqualified.swift` ↔ shared ranking vectors | Confirmed |
| Comparison report (live) | `MigrationComparisonReport` struct (`MigrationComparisonReport.swift`) | *(maps to `CoreReport`, `migration_orchestration/core_report.rs`)* | Swift public; Rust: `CoreReport` | Swift live form (`BranchID` winner) / Rust `CoreReport` (string winner): live/core split | `MigrationBenchmarkTests+Ranking.swift` ↔ core vectors | Confirmed |

### Reasoning-lens recipes (SPEC § 4.2)

> NOTE: the catalog registers twenty lens descriptors. Eighteen are
> implemented in both ports (Swift caseless-`enum` namespaces with a
> `public static func run`; Rust free `run_*` fns), as § 6 states; each row
> below is anchored to both. Two (`lens_contradiction`, `node_motion`) are
> catalog-only with no body in either port (Known gap, SPEC § 4.2).
> `cohesion` is implemented by `Contradiction` / `run_contradiction`. The
> three catalog descriptor rows are listed separately below.

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Keystones (structure) | `Keystones` enum (`Keystones.swift`) | `run_keystones` fn (`keystones_recipe/run_keystones.rs`) | public both | Swift enum-namespace `static run` / Rust free fn; result `Keystone` from NeuronKit | `KeystonesTests.swift` + `keystones_recipe/tests.rs` | Confirmed |
| Constellation (structure) | `ConstellationLens` enum (`Constellation.swift`) | `run_constellation` fn (`constellation_recipe/run_constellation.rs`) | public both | Swift `…Lens` namespace / Rust free fn; result `Constellation` from NeuronKit | `ConstellationTests.swift` + `constellation_recipe/tests.rs` | Confirmed |
| Free association (structure) | `FreeAssociationLens` enum (`FreeAssociation.swift`) | `run_free_association` fn (`free_association_recipe/run_free_association.rs`) | public both | Swift `…Lens` namespace / Rust free fn | `FreeAssociationTests.swift` + `free_association_recipe/tests.rs` | Confirmed |
| Association result | `Association` struct (`Association.swift`) | `Association` struct (`free_association_recipe/association.rs`) | public both | `drawerID`/`drawer_id` (ID idiom); `activation` | `FreeAssociationTests.swift` + `free_association_recipe/tests.rs` | Confirmed |
| Latent themes (topics) | `LatentThemesLens` enum (`LatentThemes.swift`) | `run_latent_themes` fn (`latent_themes_recipe/run_latent_themes.rs`) | public both | Swift `…Lens` namespace / Rust free fn; result `LatentThemes` from NeuronKit | `LatentThemesTests.swift` + `latent_themes_recipe/tests.rs` | Confirmed |
| Theme weather (topics) | `ThemeWeather` enum (`ThemeWeather.swift`) | `run_theme_weather` fn (`theme_weather_recipe/run_theme_weather.rs`) | public both | Swift enum-namespace `static run` / Rust free fn; result `CategoryMomentum` from NeuronKit | `ThemeWeatherTests.swift` + `theme_weather_recipe/tests.rs` | Confirmed |
| Bias (preference) | `Bias` enum (`Bias.swift`) | `run_bias` fn (`bias_recipe/run_bias.rs`) | public both | Swift enum-namespace `static run(kit:handle:reference:now:)`, `now: Date` / Rust free fn `run_bias(coord, handle, reference, now)`, `now: i64` in epoch milliseconds (converted to seconds for the Bradley-Terry telemetry, 3.0.0) | `BiasTests.swift` + `bias_recipe/tests.rs` + `rust/tests/cognitionkit_telemetry_tests/bias_stamp.rs` (gate `run_bias_bt_update_ts_is_caller_now_in_seconds`) | Confirmed |
| Bias report | `BiasReport` struct (`BiasReport.swift`) | `BiasReport` struct (`bias_recipe/bias_report.rs`) | public both | `biasedFor`/`biased_for` etc. (snake idiom); same fields | `BiasTests.swift` + `bias_recipe/tests.rs` | Confirmed |
| Dismissal rate | `DismissalRate` struct (`DismissalRate.swift`) | *(Rust `BiasReport.dismissal: Vec<(String, f64)>`, `bias_recipe/bias_report.rs`)* | Swift public struct; Rust: inline tuple | Swift names the `(nodeId, rate)` pair as a struct (the node-integrity contract: nodeId = parentNodeId); Rust inlines it as a tuple field in `BiasReport` (sanctioned: same data, Swift gives it a nominal type) | `BiasTests.swift` + `bias_recipe/tests.rs` (report parity) | Confirmed |
| Drift (surprise) | `Drift` enum (`Drift.swift`) | `run_drift` fn (`drift_recipe/run_drift.rs`) | public both | Swift enum-namespace `static run` / Rust free fn | `DriftTests.swift` + `drift_recipe/tests.rs` | Confirmed |
| Drift output | `DriftOutput` struct (`DriftOutput.swift`) | `DriftOutput` struct (`drift_recipe/drift_output.rs`) | public both | `drift: DriftScore`, before/after counts; identical | `DriftTests.swift` + `drift_recipe/tests.rs` | Confirmed |
| Cohesion / contradiction (surprise) | `Contradiction` enum (`Contradiction.swift`) | `run_contradiction` fn (`contradiction_recipe/run_contradiction.rs`) | public both | Swift enum-namespace `static run` / Rust free fn; catalog name `cohesion` (renamed from `contradiction`: statistical shingle-similarity anomaly detection) | `ContradictionTests.swift` + `contradiction_recipe/tests.rs` | Confirmed |
| Contradiction output | `ContradictionOutput` struct (`ContradictionOutput.swift`) | `ContradictionOutput` struct (`contradiction_recipe/contradiction_output.rs`) | public both | `outliers: [String]`, `considered: Int`; identical | `ContradictionTests.swift` + `contradiction_recipe/tests.rs` | Confirmed |
| Cohesion catalog entry | *(literal descriptor in `RecipeCatalog.swift`)* | *(literal descriptor in `catalog/recipe_catalog.rs`)* | descriptor both; implemented | No dedicated `Recipe` type; implemented by `Contradiction`/`run_contradiction` | `RecipeCatalogTests.swift` + `catalog/tests.rs` (catalog-all count) | Confirmed |
| Lens contradiction catalog entry | *(literal descriptor in `RecipeCatalog.swift`)* | *(literal descriptor in `catalog/recipe_catalog.rs`)* | catalog-only both | Explicit KG contradiction detection; descriptor registered in both ports; no implementing body in either | `RecipeCatalogTests.swift` + `catalog/tests.rs` (catalog-all count) | Known gap (no body) |
| Node motion catalog entry | *(literal descriptor in `RecipeCatalog.swift`)* | *(literal descriptor in `catalog/recipe_catalog.rs`)* | catalog-only both | Diffusion node layer; descriptor registered in both ports; no implementing body in either | `RecipeCatalogTests.swift` + `catalog/tests.rs` (catalog-all count) | Known gap (no body) |
| Trust lens (grounding) | `TrustLens` enum (`TrustLens.swift`) | `run_trust_grounded_synthesis` fn (`trust_lens_recipe/run_trust_grounded_synthesis.rs`) | public both | Swift enum-namespace `static run` / Rust free fn | `TrustLensTests.swift` + `trust_lens_recipe/tests.rs` | Confirmed |
| Trust output | `TrustGroundedOutput` struct (`TrustGroundedOutput.swift`) | `TrustGroundedOutput` struct (`trust_lens_recipe/trust_grounded_output.rs`) | public both | v1.1.0: `context`, `rankedIDs`/`ranked_ids`, `highTrustCount`/`high_trust_count`, `calibratedConfidences`/`calibrated_confidences` (optional) | `TrustLensTests.swift` + `trust_lens_recipe/tests.rs` | Confirmed |
| Partial-cue recall (associative) | `PartialCueRecall` enum (`PartialCueRecall.swift`) | `run_partial_cue_recall` fn (`feels_like_recipe/run_partial_cue_recall.rs`) | public both | Swift enum-namespace `static run` / Rust free fn | `PartialCueRecallTests.swift` + `feels_like_recipe/tests.rs` | Confirmed |
| Cue mode | `CueMode` enum (`CueMode.swift`) | `CueMode` enum (`feels_like_recipe/cue_mode.rs`) | public both | 3 cases `feelsLike`/`aboutThis`/`fromThen` ↔ `FeelsLike`/`AboutThis`/`FromThen` | `PartialCueRecallTests.swift` + `feels_like_recipe/tests.rs` | Confirmed |
| Cue match | `CueMatch` struct (`CueMatch.swift`) | `CueMatch` struct (`feels_like_recipe/cue_match.rs`) | public both | `id: String`, `score: Double/f64`; identical | `PartialCueRecallTests.swift` + `feels_like_recipe/tests.rs` | Confirmed |
| Anchor-not-recalled error | `AnchorNotInRecalledSetError` struct (`AnchorNotInRecalledSetError.swift`) | `AnchorNotInRecalledSetError` struct (`error/anchor_not_in_recalled_set_error.rs`) | public both | Swift `public struct … : Error, Equatable, CustomStringConvertible`; Rust `#[derive(Debug, Clone, PartialEq, Eq)]` + `std::error::Error`. Wrapped in `SubstrateError` at the `RecipeRunError` boundary (return type unchanged); Swift `description` and Rust `Display` give the same text byte for byte. | `PartialCueRecallTests.swift`, `RecipeErrorTests.swift` (`anchorNotRecalledEquatable`, `anchorNotRecalledDisplayMirrorsSwift`) + `error/tests.rs` (4 tests: field, display, equatable, Error impl) | Confirmed |
| Distilled recall error | `DistilledRecallCompressionError` enum (`DistilledRecallCompressionError.swift`) | `DistilledRecallError` enum (`error/distilled_recall_error.rs`) | public both | Swift 1 case `learnedProviderUnavailable(String)`; Rust `LearnedProviderUnavailable(String)` with the same reason text, plus `Recall(VerbDispatchError)` pass-through (Swift throws GLK errors directly). Rust Display `"DistilledRecallError.learnedProviderUnavailable: {reason}"`; Swift has no description | `DistilledRecallTests.swift` (requiredLearnedFailure) + `distilled_recall/tests.rs` (learned_fallback_uses_v23_and_explicit_policies, glk_recall_error_passes_through_unchanged) | Confirmed |
| Anticipate (prediction) | `Anticipate` enum (`Anticipate.swift`) | `run_anticipate` fn (`anticipate_recipe/run_anticipate.rs`) | public both | Swift enum-namespace `static run` / Rust free fn; result `ActionPrediction` from NeuronKit | `AnticipateTests.swift` + `anticipate_recipe/tests.rs` | Confirmed |
| Tunnel successor (prediction) | `TunnelSuccessor` enum (`TunnelSuccessor.swift`) | `run_tunnel_successor` fn (`tunnel_successor_recipe/run_tunnel_successor.rs`) | public both | Swift enum-namespace `static run` / Rust free fn | `TunnelSuccessorTests.swift` + `tunnel_successor_recipe/tests.rs` | Confirmed |
| Successor result | `Successor` struct (`Successor.swift`) | `Successor` struct (`tunnel_successor_recipe/successor.rs`) | public both | `id: String`, `weight: Int/usize`; identical | `TunnelSuccessorTests.swift` + `tunnel_successor_recipe/tests.rs` | Confirmed |
| Mind overlap (federated) | `MindOverlapLens` enum (`MindOverlapLens.swift`) | `run_mind_overlap` fn (`mind_overlap_recipe/run_mind_overlap.rs`) | public both | Swift `…Lens` namespace / Rust free fn (generic over frame factory) | `MindOverlapTests.swift` + `mind_overlap_recipe/tests.rs` | Confirmed |
| Mind overlap result | `MindOverlap` struct (`MindOverlap.swift`) | `MindOverlap` struct (`mind_overlap_recipe/mind_overlap.rs`) | public both | `overlap`, `aSufficient`/`a_sufficient`, `bSufficient`/`b_sufficient` (k-anonymity flags; exact counts not exposed) | `MindOverlapTests.swift` + `mind_overlap_recipe/tests.rs` | Confirmed |
| Estate divergence (federated) | `EstateDivergenceLens` enum (`EstateDivergenceLens.swift`) | `try_run_estate_divergence` fn (`try_run_estate_divergence.rs`) | public both | Swift `…Lens` namespace / Rust free fn | `EstateDivergenceTests.swift` + `tests/integration/estate_divergence_minds.rs` + `try_run_estate_divergence/tests.rs` + `tests/integration/recipe_room_name_errors.rs` | Confirmed |
| Estate divergence result | `EstateDivergence` struct (`EstateDivergence.swift`) | `EstateDivergence` struct (`estate_divergence_recipe.rs`) | public both | `divergence: DriftScore`, `aCount`/`a_count`, `bCount`/`b_count` | `EstateDivergenceTests.swift` + `tests/integration/estate_divergence_minds.rs` | Confirmed |
| Moment (time) | `Moment` enum (`Moment.swift`) | `run_moment` fn (`moment_recipe/run_moment.rs`) | public both | Both read the estate: Swift via GLK `glkFingerprintsCaptured` with `ClosedRange<Date>` windows; Rust via coordinator + handle with `(i64, i64)` windows and `now`, returning `Result<MomentOutput, RecipeRunError>` | `MomentTests.swift` + `moment_recipe/tests.rs` | Confirmed |
| Moment output | `MomentOutput` struct (`MomentOutput.swift`) | `MomentOutput` struct (`moment_recipe/moment_output.rs`) | public both | `result: MomentSignatureResult`, `windowCount`/`window_count`, `comparisonCounts`/`comparison_counts` | `MomentTests.swift` + `moment_recipe/tests.rs` | Confirmed |
| Rhythm (time) | `Rhythm` enum (`Rhythm.swift`) | `run_rhythm` fn (pre-fetched `&[bool]`, no `Result`) + `rhythm_recipe::run_rhythm_from_estate` fn (coordinator + handle, `Result<_, VerbDispatchError>`, not re-exported) (`rhythm_recipe/run_rhythm.rs`, `rhythm_recipe/run_rhythm_from_estate.rs`) | public both | Swift reads GLK `glkFingerprintBitSeries`; Rust `run_rhythm_from_estate` is the estate-reading twin, `run_rhythm` the pure core | `RhythmTests.swift` + `rhythm_recipe/tests.rs` | Confirmed |
| Rhythm output | `RhythmOutput` struct (`RhythmOutput.swift`) | `RhythmOutput` struct (`rhythm_recipe/rhythm_output.rs`) | public both | `periods: [DominantPeriod]`, `bucketCount`/`bucket_count` | `RhythmTests.swift` + `rhythm_recipe/tests.rs` | Confirmed |
| Precedence (time) | `Precedence` enum (`Precedence.swift`) | `run_precedence` fn (`precedence_recipe/run_precedence.rs`) | public both | Swift reads GLK `glkEventLagPairs` over a `ClosedRange<Date>` window; Rust accepts only a pre-fetched `&[TemporalAuditEntry]` slice and returns no `Result` (no estate-reading Rust entry point) | `PrecedenceTests.swift` + `precedence_recipe/tests.rs` | Divergent (input shape) |
| Precedence output | `PrecedenceOutput` struct (`PrecedenceOutput.swift`) | `PrecedenceOutput` struct (`precedence_recipe/precedence_output.rs`) | public both | `antecedents: [AntecedentRank]`, `entryCount`/`entry_count` | `PrecedenceTests.swift` + `precedence_recipe/tests.rs` | Confirmed |
| Complexity (topics) | `Complexity` enum (`Complexity.swift`) | `run_complexity` fn (`complexity_recipe/run_complexity.rs`) | public both | Swift: `GeniusLocusKit.recall`; Rust: `EstateCoordinator::recall`. Both identical flow: recall → distribution → NeuronKit.complexity | `ComplexityTests.swift` + `complexity_recipe/tests.rs` | Confirmed |
| Complexity output | `ComplexityOutput` struct (`ComplexityOutput.swift`) | `ComplexityOutput` struct (`complexity_recipe/complexity_output.rs`) | public both | `result: ComplexityResult`, `totalCount`/`total_count` | `ComplexityTests.swift` + `complexity_recipe/tests.rs` | Confirmed |

### Knowledge-discovery recipes (association-rule + FCA family)

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Association rules recipe | `AssociationRules` struct (`AssociationRules.swift`) | `run_association_rules` fn (`association_rules_recipe/run_association_rules.rs`) | public both | Swift `Recipe` struct (async) + nested `Output` / Rust free fn + `AssociationRulesOutput` | `AssociationRulesTests.swift` + `association_rules_recipe/tests/rule_mining.rs`, `labels.rs` | Confirmed |
| Association rule result | `AssociationRuleResult` struct (`AssociationRuleResult.swift`) | `AssociationRuleResult` struct (`association_rules_recipe/association_rule_result.rs`) | public both | identical fields (`support`/`confidence`/`lift`/`conviction`/`leverage`) | `AssociationRulesTests.swift` + `association_rules_recipe/tests/rule_mining.rs`, `labels.rs` | Confirmed |
| Association rules output | `AssociationRules.Output` (`AssociationRules.swift`) | `AssociationRulesOutput` struct (`association_rules_recipe/association_rules_output.rs`) | public both | Swift nested `Output` / Rust flat `AssociationRulesOutput`; same fields | `AssociationRulesTests.swift` + `association_rules_recipe/tests/rule_mining.rs`, `labels.rs` | Confirmed |
| Apriori rules recipe | `AprioriRules` struct (`AprioriRules.swift`) | `run_apriori_rules` fn + `AprioriRulesOutput` struct (`association_rules_recipe/run_apriori_rules.rs`, `association_rules_recipe/apriori_rules_output.rs`) | public both | Swift `Recipe` struct (async, delegates to `GeniusLocusKit.mineAprioriRules`) / Rust free fn (delegates to `EstateCoordinator::mine_apriori_rules`, which synthesises `RowAuditEntry` from drawer bitmap columns: sanctioned Rust-side adaptation, no in-memory audit log); output preserves engine `AprioriRule` values verbatim | `AssociationRulesTests+AprioriRules.swift` + `association_rules_recipe/tests/apriori_rules.rs` (mirror tests) | Confirmed |
| Formal concepts recipe | `FormalConcepts` struct (`FormalConcepts.swift`) | `run_formal_concepts` fn (`formal_concepts_recipe/run_formal_concepts.rs`) | public both | Swift `Recipe` struct (async) + nested `Output` / Rust free fn + `FormalConceptsOutput` | `FormalConceptsTests.swift` + `formal_concepts_recipe/tests/` (`mining.rs`, `attribute_vocabulary.rs`, `discovery_spine.rs`) | Confirmed |
| Formal concept result | `FormalConceptResult` struct (`FormalConceptResult.swift`) | `FormalConceptResult` struct (`formal_concepts_recipe/formal_concept_result.rs`) | public both | `intent`, `extentDrawerIDs`/`extent_drawer_ids`, `support` in both; `stability: Double?` Swift only | `FormalConceptsTests.swift` + `formal_concepts_recipe/tests/` (`mining.rs`, `attribute_vocabulary.rs`, `discovery_spine.rs`) | Known gap (`stability` Swift only) |
| Formal concepts output | `FormalConcepts.Output` (`FormalConcepts.swift`) | `FormalConceptsOutput` struct (`formal_concepts_recipe/formal_concepts_output.rs`) | public both | `concepts`, `drawerCount`/`drawer_count` in both; `coverDeltas` and `implications` Swift only (and Swift `Input.maxImplications` / `maxPremiseSize`) | `FormalConceptsTests.swift`, `FormalConceptsTests+CoverDeltas.swift` + `formal_concepts_recipe/tests/mining.rs` | Known gap (Swift-only fields) |
| Formal concepts receipt | *(none)* | `FormalConceptsReceipt` struct + `run_formal_concepts_receipt` fn (`formal_concepts_recipe/formal_concepts_receipt.rs`, `formal_concepts_recipe/run_formal_concepts_receipt.rs`, re-exported) | Rust only | Engine-native `raw_concepts`, `context`, `drawer_ids` from the same gated recall and mining; consumed by the AriaMcpKit Rust lens lowering | `formal_concepts_recipe/tests/attribute_vocabulary.rs` | Known gap (Rust only, C-7) |
| Association exemplar cap | `associationExemplarCap` let (`AssociationExemplarCap.swift`) | `ASSOCIATION_EXEMPLAR_CAP` const (`association_rules_recipe/association_exemplar_cap.rs`, module path) | public both | 5 in both; bounds `exemplarDrawerIDs`/`exemplar_drawer_ids` per rule | `AssociationRulesTests+Exemplars.swift` + `association_rules_recipe/tests/exemplars.rs` | Confirmed |
| Precise-recall match | `PreciseMatch` (`PreciseMatch.swift`) | `PreciseMatch` (`precise_recall/precise_match.rs`) | public both | 6 fields: `id`, `room`, `content`, `score: Double`/`f64`, `eventTime: Date?` / `event_time: Option<i64>` (epoch millis), and `spanHit: SpanRerankHit?` / `span_hit: Option<SpanRerankHit>` (S-510). Swift camelCase / Rust snake_case fields: idiom. | `PreciseRecallTests+Ranking.swift` / `precise_recall/tests.rs` | Confirmed |
| Precise-recall runner | `PreciseRecall` (`PreciseRecall.swift`) | `run_precise_recall` (re-export of `precise_recall::run`) + `PRECISE_DEFAULT_POOL` (re-export of `DEFAULT_POOL`) (`precise_recall/run.rs`, `precise_recall/default_pool.rs`) | Swift public caseless-enum namespace / Rust pub free fn | Swift `PreciseRecall.run(kit:handle:query:filter:limit:pool:composition:)` (async throws) / Rust `run_precise_recall(coord, handle, query, filter, limit, pool, composition, now, node_names)` (sync `Result`): sanctioned recipe idiom; async↔sync seam. `defaultPool`/`DEFAULT_POOL` = 30 on both ports. `room` is the room display name (`""` unknown): Swift resolves node names internally, Rust takes `node_names` (§ 6a). | `PreciseRecallTests+Ranking.swift`, `PreciseRecallTests+Manifest.swift`, `RecallRoomDisplayNameTests+ConnectedRecall.swift` / `precise_recall/tests.rs` | Confirmed |
| Similar-recall recipe | `SimilarRecall` struct (`SimilarRecall.swift`) | `run_similar_recall` free fn + `SimilarRecallOutput` struct (`similar_recall/run.rs`, `similar_recall/similar_recall_output.rs`) | public both | Swift `Recipe` struct (async) with nested `Input` (query/limit/filter) + `Output` (matches: [PreciseMatch]) / Rust free fn taking `node_names` for room resolution + flat `SimilarRecallOutput`; name `similar_recall`, version `1.0.0`, no required capabilities; both wrap `similarRecall` / `similar_recall` and project `PreciseMatch` rows with raw-cosine scores; `room` is the room display name (`""` unknown) in both, Swift resolving node names internally | `SimilarRecallTests.swift` ; `similar_recall/tests.rs` ; `aria_v2_similar_recall_tests.rs` (AriaMcpKit, `rust/tests/`) | Confirmed |
| Shaped-recall recipe | `ShapedRecall` struct (`ShapedRecall.swift`) | `run_shaped_recall` (re-export of `shaped_recall::run`) + `ShapedRecallOutput` struct; `shaped_recall::run_signal` (module path) (`shaped_recall/run.rs`, `shaped_recall/run_signal.rs`, `shaped_recall/shaped_recall_output.rs`) | public both | Swift `Recipe` struct (async) with nested `Input` (query/preset/filter/limit/now/frontierK, or the signal initializer) + `Output` (matches/appliedPreset/selectedSignalResult/readReceipt) / Rust `run_shaped_recall(coord, handle, query, preset, filter, limit, now, node_names, frontier_k)` (sync `Result`) returning `ShapedRecallOutput`. Resolves a named GLK `RecallShape` preset; `"balanced"`/unknown ⇒ unsteered. Reuses `PreciseMatch`. Registered as `shaped_recall`. The explicit-signal path is Swift's signal initializer / Rust `run_signal`. The `session_hybrid` preset takes different paths in the two ports (§ 3 known gap), and `now` reaches different recall calls per port (Swift `hybridRecall(now:)` on `session_hybrid` only, the preset path's GLK `recall(_:_:now:)` runs at it, the signal path's GLK `querySignal` takes no clock, K-5; Rust `run` passes it to `recall_scored`, which uses it, `run_signal` to `query_signal`, which discards it; SPEC § 4.7). `room` is the room display name (`""` unknown) on every path in both ports, the projected signal `matches` included; Swift resolves node names internally, Rust `run` and `run_signal` take `node_names` | `ShapedRecallTests.swift`, `SessionHybridTests.swift`, `SignalOnlyShapedRecallTests.swift` / `shaped_recall/tests.rs`, `rust/tests/signal_only_shaped_recall_tests.rs` | Confirmed; `session_hybrid` path divergent |
| Exploratory-recall recipe | `ExploratoryRecall` struct (`ExploratoryRecall.swift`) | `run_exploratory_recall` free fn + `ExploratoryRecallOutput` struct (`exploratory_recall_recipe/run_exploratory_recall.rs`, `exploratory_recall_recipe/exploratory_recall_output.rs`) | public both | Swift `Recipe` struct (async) with nested `Input` (wing/seedDrawerID/steps/restartProbability/k) + `Output` (results/visitedCount) / Rust free `run_exploratory_recall(coord, handle, wing, seed_drawer_id, steps, restart_probability, k)` (sync Result) returning `ExploratoryRecallOutput`. Both build a RowId adjacency from the tunnel graph, derive the RNG seed via FNV hash64, and delegate to `SubstrateML.RandomWalks.walkWithRestart`/`walk_with_restart`. Excludes seed from results; k=0 returns all. Declares `exploratoryRecall` capability. | `ExploratoryRecallTests.swift` (7 tests) / `exploratory_recall_recipe/tests.rs` (7 tests, CK-ER-1..7) | Confirmed |
| Exploratory result | `ExploratoryResult` struct (`ExploratoryResult.swift`) | `ExploratoryResult` struct (`exploratory_recall_recipe/exploratory_result.rs`) | public both | `drawerID`/`drawer_id`: UUID string; `visitCount`/`visit_count`: Int/u64, visit count for that drawer. Sorted descending by visit count, then ascending by drawer id (stable tie-break, cross-version identical). | `ExploratoryRecallTests.swift` + `exploratory_recall_recipe/tests.rs` | Confirmed |

### Inline distilled recall (SPEC § 4.5)

| Surface | Swift | Rust | Contract |
|---|---|---|---|
| Recall recipe | `DistilledRecall` | `run_distilled_recall` | Original-record ranking with inline compact hydration |
| Match | `DistilledMatch` | `DistilledMatch` | Source ID and text with distilled and original token counts, score, parent node ID and span hit |
| Discrimination | `DistilledDiscriminationLevel` | `DistilledDiscriminationLevel` | Computed from recall scores |
| Savings | `DistilledSavings` | `DistilledSavings` | Applied by the ARIA v2 surface over emitted rows; estimated tokens returned vs original, signed saving and percent, estimator name, optional skim block, display line; shared vector `distilled_savings_vectors.json` |

### Scoped and composed recall (SPEC § 4.8, § 4.9)

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Scoped recall | `ScopedRecall` enum (`ScopedRecall.swift`) | `scoped_recall::run_scoped_recall` fn (`scoped_recall/run_scoped_recall.rs`, module path, not re-exported) | public both | Swift enum-namespace `static run` (async) / Rust free fn; constants `defaultScopeHits`/`SCOPED_DEFAULT_SCOPE_HITS`, `defaultSeedFacts`/`SCOPED_DEFAULT_SEED_FACTS`, `defaultFactMatches`/`SCOPED_DEFAULT_FACT_MATCHES`, `tunnelCap`/`SCOPED_TUNNEL_CAP`; `room` is the room display name (`""` unknown) in both, each resolving node names internally | unit `ScopedRecallTests.swift` ↔ `rust/tests/integration/scoped_recall/cue_neighbourhood.rs` and `rust/tests/integration/scoped_recall_history.rs`; integration `ScopedRecallTests.swift` ↔ `rust/tests/integration/scoped_recall/seed_fact_memories.rs`; integration `ScopedRecallTests+NoCorpus.swift` ↔ `rust/tests/integration/scoped_recall/no_corpus_scope.rs` | Confirmed |
| Scoped match | `ScopedMatch` struct | `scoped_recall::ScopedMatch` struct | public both | same fields, `spanHit` / `span_hit` last | unit `ScopedRecallTests.swift` ↔ `rust/tests/integration/scoped_recall/cue_neighbourhood.rs`; integration `ScopedRecallTests.swift` ↔ `rust/tests/integration/scoped_recall/seed_fact_memories.rs` | Confirmed |
| Composed recall | `ComposedRecall` struct (`ComposedRecall.swift`) | `composed_recall::run_composed_recall` fn (`composed_recall/run_composed_recall.rs`, module path, not re-exported) | public both | Swift `Recipe` struct (async) / Rust free fn; descriptor matches | `ComposedRecallTests+SharedCases.swift` ↔ `rust/tests/composed_recall/shared_cases.rs` (`Fixtures/composed_recall_cases.json` over GLK `composed_recall_vectors.json`) | Confirmed |
| Composed configuration | `ComposedRecallConfig`, `GatherSource`, `GatherCombine`, `ComposedSequence`, `ComposedSelect` | same names | public both | Codable ↔ serde, the same JSON; Swift `Set<TunnelKind>` ↔ Rust `Vec<TunnelKind>` (raw integers), Swift `Int` ↔ Rust `i64` | `ComposedRecallTests+Wire.swift` ↔ `rust/tests/composed_recall/wire_configuration.rs` (`wire`, `undecodable`) | Confirmed |
| Composed request | `ComposedRecallRequest` struct | `ComposedRecallRequest` struct | public both | Swift `asOf: Date?` ↔ Rust `as_of: Option<i64>` epoch seconds | `ComposedRecallTests+SharedCases.swift` ↔ `rust/tests/composed_recall/shared_cases.rs` | Confirmed |
| Composed result | `ComposedRecallResult`, `ComposedRecallTrace` | same names | public both | same fields; Swift `Int` ↔ Rust `usize` | `ComposedRecallTests+SharedCases.swift` ↔ `rust/tests/composed_recall/shared_cases.rs` | Confirmed |
| Configuration validation | `ComposedRecall.validate(_:asOf:)` (internal static) | `composed_recall::validate` fn | Swift internal / Rust public | same rules, order, `parameter` and `reason` strings | `ComposedRecallTests+SharedCases.swift` ↔ `rust/tests/composed_recall/shared_cases.rs` (`refusals`) | Confirmed |

### Transcript, temporal, connected, assisted recall and session-hybrid helpers (SPEC § 4.12 to § 4.16)

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Transcript recall | `TranscriptRecall` struct (`TranscriptRecall.swift`) | `run_transcript_recall` (re-export of `transcript_recall::run`) + `TranscriptRecallOutput` + `TRANSCRIPT_POOL`/`HEAD`/`SPANS`/`RRF_K` (`transcript_recall/`) | public both | Swift `Recipe` struct (not in the catalog) returning `matches` + `StrictTranscriptRerankOutcome` / Rust free fn returning `matches` + `CrossEncoderReport` + `StrictTranscriptEvidence`; both return no matches when the strict stage did not apply (§ 6a); `room` is the room display name (`""` unknown) in both, Swift resolving node names internally, Rust taking `node_names` | `TranscriptRecallTests.swift` / `transcript_recall/tests.rs` | Divergent (outcome shape) |
| Temporal recall | `TemporalRecall` enum + `TemporalWindowMode`, `TemporalGrab`, `TemporalMatch`, `TemporalRecallOutcome` (`TemporalRecall.swift`, `TemporalWindowMode.swift`, `TemporalGrab.swift`, `TemporalMatch.swift`, `TemporalRecallOutcome.swift`) | `run_temporal_recall` (re-export of `temporal_recall::run`) + same type names + `TEMPORAL_DEFAULT_POOL`/`MAX_PAD_DAYS`/`RERANK_CAP` (`temporal_recall/`) | public both | Swift enum-namespace `static run` (no `now`) / Rust free fn (`now`, room-name map); `room` is the room display name (`""` unknown) in both, Swift resolving node names internally; `defaultPool`/`maxPadDays`/`rerankCap` = 120/10/200 in both; errors typed in Swift, `Substrate` arm in Rust; `TemporalMatch` carries `spanHit` / `span_hit` last (S-510) | `TemporalExplicitBoundTests.swift` / `temporal_recall/tests.rs` | Confirmed |
| Connected recall | `ConnectedRecall` enum + `ConnectedMatch` (`ConnectedRecall.swift`, `ConnectedMatch.swift`) | `connected_recall::run_connected_recall` + `ConnectedMatch` + `CONNECTED_DEFAULT_*` (`connected_recall/`, module path) | public both | Swift takes `seeds`, `steps`, `restartProbability`; Rust takes `steps` only and uses the default seeds and restart. `room` is the room display name (`""` unknown) on every row in both ports, each resolving node names internally. Walk-only hydration goes through GLK in both; a filter-excluded id is dropped and a hydration error propagates (Rust operation `get_drawers_matching_frame`). `ConnectedMatch` carries `spanHit` / `span_hit`, nil / `None` on walk-only rows; Swift has an explicit `init(id:room:content:source:spanHit:)`, Rust derives `Debug, Clone, PartialEq` without `Eq` because `SpanRerankHit` holds an `f32` (S-511) | `RecallRoomDisplayNameTests+ConnectedRecall.swift`, `RecallRoomDisplayNameTests+Recipes.swift` / `rust/tests/connected_recall_room/room_display_name.rs`; `DeclaredReadRefusalTests.swift` / `rust/tests/declared_read_refusal/connected_recall_refusal.rs` | Divergent (parameters) |
| Assisted recall | `ShapedRecall.runAssisted(...)` + `assistedPresetNames` + `AssistedRecallReceipt` (`ShapedRecall+Assisted.swift`, `AssistedRecallReceipt.swift`) | `shaped_recall::run_assisted` + `ASSISTED_PRESET_NAMES` + `AssistedRecallReceipt` (`shaped_recall/run_assisted.rs`, `shaped_recall/assisted_preset_names.rs`, `shaped_recall/assisted_recall_receipt.rs`, module path) | public both | Same three presets, pool and fusion; Swift `Set` / Rust slice; Swift rescored matches drop `eventTime` (§ 6a); both take the caller's `now` (Swift `runAssisted(... now:)` before `estate`, Rust `now: i64`), its `balanced` base recall runs at it and its `querySignal` reads cannot consume it (K-5), while Rust passes it to the base recall's `recall_scored`, which uses it, and to the `query_signal` reads, which discard it (SPEC § 4.15) | `ShapedRecallTests.swift` / `shaped_recall/tests.rs` | Confirmed |
| Session-hybrid fusion helpers | `SessionHybridFusion` enum (`SessionHybridFusion.swift`) | `session_hybrid_fusion::{query_to_cue_terms, extract_temporal_window, is_self_reference_query, boost, CUE_TERMS_CAP}` (`session_hybrid_fusion/`) | Swift internal / Rust public module | Same boosts and cap; Rust millisecond window bounds vs Swift `Date` | `SessionHybridTests.swift`, `SessionHybridTests+CueTerms.swift`, `SessionHybridTests+EvidenceGate.swift`, `SessionHybridTests+NoBoost.swift`, `SessionHybridTests+SpeakerBoost.swift` / `session_hybrid_fusion/tests.rs` | Confirmed (visibility differs) |

### Dataset analysis utilities (non-catalog, SPEC § 4.17)

Not `Recipe`-conforming. No catalog entry. No capability gate. Pure stateless
functions intended to be called directly from the tool layer with
pre-fetched dataset column data.

| Concept | Swift symbol | Rust symbol | Visibility | Shape rule | Test/vector binding | Status |
|---|---|---|---|---|---|---|
| Dataset associations | `DatasetAssociations` enum (`DatasetAssociations.swift`) | `run_dataset_associations` fn + `DatasetAssociationsOutput` struct (`dataset_associations/run_dataset_associations.rs`, `dataset_associations/dataset_associations_output.rs`) | public both | Swift caseless-enum namespace `static run` / Rust free fn. Input: `rows: [[String:String]]` / `rows: &[HashMap<String,String>]`. Label cap 64. Output: `rules: [AssociationRuleResult]`, `rowCount`/`row_count`, `labelOverflow`/`label_overflow`. | `DatasetAssociationsTests.swift` + `dataset_associations/tests.rs` | Confirmed |
| Dataset cohesion column value | `DatasetColumnValue` enum (`DatasetColumnValue.swift`) | `DatasetColumnValue` enum (`dataset_cohesion/dataset_column_value.rs`) | public both | 3 cases `numeric(Double/f64)`, `categorical(String)`, `null/Null`; identical | `DatasetCohesionTests.swift` + `dataset_cohesion/tests.rs` | Confirmed |
| Row anomaly score | `RowAnomalyScore` struct (`RowAnomalyScore.swift`) | `RowAnomalyScore` struct (`dataset_cohesion/row_anomaly_score.rs`) | public both | `rowIndex`/`row_index: Int/usize`, `score: Double/f64`; identical. Sort: score desc, index asc for ties, deterministic across ports. | `DatasetCohesionTests.swift` + `dataset_cohesion/tests.rs` | Confirmed |
| Dataset cohesion output | `DatasetCohesionOutput` struct (`DatasetCohesionOutput.swift`) | `DatasetCohesionOutput` struct (`dataset_cohesion/dataset_cohesion_output.rs`) | public both | `topAnomalies`/`top_anomalies`, `rowsScored`/`rows_scored: Int/usize` | `DatasetCohesionTests.swift` + `dataset_cohesion/tests.rs` | Confirmed |
| Dataset cohesion scorer | `DatasetCohesion` enum (`DatasetCohesion.swift`) | `run_dataset_cohesion` fn + `SCAN_CAP: usize` (`dataset_cohesion/run_dataset_cohesion.rs`, `dataset_cohesion/scan_cap.rs`) | public both | Swift caseless-enum namespace; Rust free fn + constant. `scanCap`/`SCAN_CAP = 10_000`. All arithmetic f64/Double: no Float32. | `DatasetCohesionTests.swift` + `dataset_cohesion/tests.rs` | Confirmed |
| Column entropy output | `DatasetComplexity.ColumnEntropyOutput` struct (`DatasetComplexity.swift`) | `ColumnEntropyOutput` struct (`dataset_complexity/column_entropy_output.rs`) | public both | `result: ComplexityResult`, `nonNullCount`/`non_null_count`, `nullCount`/`null_count: Int/usize`. Swift nested / Rust flat. | `DatasetComplexityTests.swift` + `dataset_complexity/tests.rs` | Confirmed |
| Dataset column entropy | `DatasetComplexity` enum (`DatasetComplexity.swift`) | `run_dataset_column_entropy` fn (`dataset_complexity/run_dataset_column_entropy.rs`) | public both | Swift caseless-enum namespace `static runColumn(columnA:columnB:)` / Rust free `run_dataset_column_entropy<'a>(column_a, column_b)`. Input: `[String?]` / `&[Option<&str>]`. Two-column case: `nullCount` counts rows where EITHER column is nil. Bins sorted alphabetically for determinism. | `DatasetComplexityTests.swift` + `dataset_complexity/tests.rs` | Confirmed |

### Shared-vector conformance artifacts

Four shared JSON fixtures live in `Tests/CognitionKitTests/Fixtures/`. Three
are read from disk by both ports and the fourth is restated inline in Rust, so the two are checked against the same inputs and expected
outputs (not merely against each other):

| Fixture | Swift reader | Rust reader |
|---|---|---|
| `cognition_vectors.json` (migration ranking) | `CognitionVectorConformanceTests.swift` | `rust/tests/cognition_conformance/migration_ranking.rs`, `rust/tests/cognition_conformance/support.rs` |
| `dataset_vectors.json` (dataset utilities) | `DatasetAssociationsTests.swift`, `DatasetCohesionTests.swift`, `DatasetComplexityTests.swift` | not read from disk: `dataset_associations/tests.rs`, `dataset_cohesion/tests.rs`, `dataset_complexity/tests.rs` restate the fixture rows inline |
| `distilled_savings_vectors.json` | `DistilledSavingsConformanceTests.swift` | `rust/tests/distilled_savings_conformance.rs` |
| `composed_recall_cases.json` | `ComposedRecallTests+SharedCases.swift` | `rust/tests/composed_recall/support/cases.rs` |

The signal-only shaped-recall tests in both ports read a GeniusLocusKit
fixture (`adr032033/P01-signal-only.json`) rather than a CognitionKit one.

## § 8: Telemetry API (SPEC § 11)

CognitionKit emits self-report metrics through IntellectusLib. Two recipes
emit: grounded synthesis and the migration benchmark. The emit helpers are
internal to the kit; the metric-name constant is public in Swift
(`CognitionKitMetrics.recipeRun`) and crate-private in Rust.

### Swift

```swift
// CognitionKitTelemetry.swift
public enum CognitionKitMetrics {          // public
    /// Stable metric name for recipe-run activity.
    public static let recipeRun = "cognitionkit.recipe.run"
}

// Module-internal helpers (`EmitRecipeStart.swift`, `EmitRecipeComplete.swift`) — not part of the public API.
@inline(__always)
func emitRecipeStart(name: String, ts: Double)

@inline(__always)
func emitRecipeComplete(name: String, stepCount: Int, ts: Double)
```

Both helpers call `Intellectus.report(.metric(...))`. When
`Intellectus.isEnabled` is false, the `@autoclosure` argument is never
evaluated: off-path cost is a single atomic load plus branch.

### Rust

```rust
// grounded_synthesis/metric_recipe_run.rs, emit_recipe_start.rs, emit_recipe_complete.rs (pub(crate))
pub(crate) const METRIC_RECIPE_RUN: &str = "cognitionkit.recipe.run";

pub(crate) fn emit_recipe_start(recipe: &str, ts: f64)
pub(crate) fn emit_recipe_complete(recipe: &str, step_count: usize, ts: f64)

// migration_orchestration/migration_benchmark_telemetry.rs (module-private)
fn emit_recipe_start_mb(ts: f64)
fn emit_recipe_complete_mb(step_count: usize, ts: f64)
```

All helpers call the `report!` macro which short-circuits when monitoring is
disabled.

### Emit sites

| Recipe | Language | Start placement | Complete placement |
|---|---|---|---|
| GroundedSynthesis | Swift (`GroundedSynthesis.run`) | After `verifyCapabilities` and the `cap > 0` guard | Before `return Output(...)` |
| GroundedSynthesis | Rust (`run_grounded_synthesis*`, shared body) | After `verify_capabilities(...)`, the `cap` guard and tuning resolution | Before `Ok(GroundedOutput { ... })` |
| MigrationBenchmark | Swift (`MigrationBenchmark.run`) | After `verifyCapabilities`, the empty-plans, `maxPlans`, `maxOriginEntries` and `firstDuplicate` checks | After the disqualify-marking loop (`BranchHandle.disqualify(reason:)` per disqualified plan), before `return Output(...)` |
| MigrationBenchmark | Rust (`run_migration_benchmark`, the orchestration core) | After the empty-plans, `MAX_MIGRATION_PLANS`, `MAX_MIGRATION_ORIGIN_ENTRIES` and `first_duplicate` checks (no capability gate) | Before `Ok(CoreReport { ... })` |

The Swift migration emit lives in the live recipe (`MigrationBenchmark`),
not in `MigrationOrchestration.run`; the Rust emit lives in the core
`run_migration_benchmark`, so every Rust caller of the core emits, including
mock substrates. Timestamps: both recipes in both ports stamp the caller's `now` in
epoch seconds and read no wall clock. Swift `GroundedSynthesis.run` and
`MigrationBenchmark.run` use `input.now.timeIntervalSince1970` (4.0.0); Rust grounded
synthesis (3.0.1) and `run_migration_benchmark` (4.0.0) use the caller's `now` (epoch
milliseconds) divided by 1000. The Bradley-Terry
telemetry stamp that `Bias` causes NeuronKit to emit is not a recipe emit. Both ports
take the caller's `now` for it (Swift `learnedPreference(records:now:)` as `Date`; Rust
`learned_preference` as epoch seconds, converted from `run_bias`'s milliseconds; 3.0.0).

### Swift/Rust concordance for telemetry

| Concept | Swift | Rust | Notes |
|---|---|---|---|
| Metric name constant | `CognitionKitMetrics.recipeRun` | `METRIC_RECIPE_RUN` | Same string value |
| Metric name visibility | `public` | `pub(crate)` (`grounded_synthesis/metric_recipe_run.rs`) | Swift exposes the name; Rust does not |
| Start emit helper | `emitRecipeStart(name:ts:)` | `emit_recipe_start(recipe, ts)`; migration uses module-private `emit_recipe_start_mb(ts)` | Internal/pub(crate) |
| Complete emit helper | `emitRecipeComplete(name:stepCount:ts:)` | `emit_recipe_complete(recipe, step_count, ts)`; migration uses module-private `emit_recipe_complete_mb(step_count, ts)` | Internal/pub(crate) |
| GroundedSynthesis step_count | `rowsToSynthesize.count` (drawers fed to synthesis, post-cap) | `drawer_count` (`page.rows.len()`, reranked rows fed to synthesis, post-cap) | Parity: same value |
| MigrationBenchmark step_count | `input.plans.count` | `plans.len()` | Parity: same value |
| Recipe-run `ts` | `input.now.timeIntervalSince1970` (grounded synthesis, migration benchmark) | caller `now` (epoch ms) `/ 1000.0` (grounded synthesis, `run_migration_benchmark`) | Parity: same instant in epoch seconds (4.0.0) |

---

### Text-pair display helper

Text-pair display helper; behavior is specified in SPEC 2.4.0. Reuses the existing
estimator and display formatter; no new wire fields or implicit Skim invocation.

```swift
public static func text(
    original: String, reduced: String, enabled: Bool, skimmed: String? = nil
) -> String // on DistilledSavings

let line = DistilledSavings.text(original: originalText, reduced: distilledText,
                                enabled: tokenSaverEnabled, skimmed: previewText)
```

```rust
pub fn distilled_savings_text(
    original: &str, reduced: &str, enabled: bool, skimmed: Option<&str>,
) -> String; // cognition_kit re-export
```

*End of CognitionKit Interface.*
