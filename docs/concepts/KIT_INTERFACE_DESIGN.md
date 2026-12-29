---
title: Kit Interface Design
status: canon
authors: MOOTx01 maintainers
date: 2026-12-14
version: 1.1.8
description: The cross-kit rollup of how each kit's public interface composes into the MOOTx01 substrate, grounding, composition, reasoning, and access layers.
---

# Kit Interface Design

**Purpose:** Rollup of how each Kit's public interface composes with the others,
derived from current source, canonical specifications, and the engineering
masters.

**Use this to:**
- Verify that a Kit's public API matches its spec
- Detect when functions are in the wrong Kit
- Audit cross-Kit dependencies
- Understand which Kit owns which concern

**Source of truth hierarchy:**
1. Source and conformance tests: shipped implementation
2. `docs/reference/`: current package specifications and interfaces
3. `docs/engineering/`: cross-cutting invariants and ownership
4. `docs/concepts/TOPOLOGY.md` and `docs/concepts/MOOTX01_AND_ARIA_CANON.md`: explanatory role and composition

---

## Foundation Layer

### AriaLexiconLib

**Canonical Role:** Reified ARIA grammar as a zero-dependency module. The single source of truth for the grammar contract: every call is one verb applied to a noun, optionally constrained by adjectives.

**Spec:** ARIA_LEXICON.md + TOPOLOGY.md § The grammar is reified in `AriaLexiconLib`

**Invariants (design-time, per ARIA_LEXICON.md and the architecture spec):**
- One noun: the drawer
- Nine verbs: fixed count
- Four adjective categories: fixed count
- Acceptance matrix: fixed design-time semantics of which verbs each noun accepts

**Public Interface:**
- `AriaLexiconLib` enum
  - `grammar: String` (statement of the contract)

**Dependencies:** None

---

### The substrate: four packages

The substrate ships as four packages (I-30): SubstrateTypes holds the
values, SubstrateKernel the hot-path bit operations, SubstrateML the
cold-path algorithms, and SubstrateLib the orchestration over the other
three. A kit depends on the packages it uses. Every substrate atomic
(bitfield extract/write, mask, shift, AND / OR / XOR, popcount, Hamming
distance, fold / reduce, the SHA-256 content hash, and the Hybrid
Logical Clock) lives in SubstrateTypes or SubstrateKernel and is
consumed by name; no kit reimplements the math.

### SubstrateTypes

**Canonical Role:** The data foundation. Every value that crosses a
substrate boundary (between kits, between Swift and Rust, between peers
in a federated estate, between memory and the audit log on disk) is a
SubstrateTypes type. Pure values and functions: no managed state, no I/O.

**Spec:** docs/reference/SUBSTRATETYPES_SPEC.md + SUBSTRATETYPES_INTERFACE.md

**Invariant (I-25):** each algebra primitive (Hamming, SimHash,
OR-reduce, FNV, Jaccard) has one canonical implementation. Multiple
hardware-dispatched bodies are admitted (SubstrateKernel); multiple
algebraic definitions are not.

**Core Types:**
- `Fingerprint256`: 256-bit typed vector (four 64-bit blocks)
- `HLC`, `HLCGenerator`: Hybrid Logical Clock; one generator per HLC-ordered sequence (I-28)
- `AuditEvent`; `GSetAuditLog`, `AuditEntry`: the append-only audit CRDT
- `Row`, `RowId`, `RowBitmaps`; `RowState`, `RowVerb`: the row and its lifecycle vocabulary
- `NounType`, `LatticeAnchor`, `CountVector256`, `TimeRange`, `MatrixF` / `MatrixC` / `MatrixO` / `MatrixT`
- `ContentHash`, `MerkleRoot`, `SnapshotId`, `AsOfCoordinate`

**Algebra primitives (scalar reference):** `Hamming`, `SimHash`, `ORReduce`, `BitwiseArithmetic`, `FNV`, `Jaccard`

**Dependencies:** None

---

### SubstrateKernel

**Canonical Role:** The hot-path layer. Every operation in the
cookbook's §17.6 measured fast path (SimHash signing, Hamming distance
over large vectors, OR-reduce, the audit-log per-event hash, the
bit-field write into a packed bitmap) has its scalar reference, its
kernel-dispatched implementations and its conformance vectors here.

**Spec:** docs/reference/SUBSTRATEKERNEL_SPEC.md + SUBSTRATEKERNEL_INTERFACE.md

**Architectural decisions:**
- the measured Hamming selection
- the kernel-dispatch design
- the measured SimHash selection
- the measured OR-reduce selection

**Kernel Protocol:**
- `SubstrateKernel`: the dispatch protocol each backend implements
- `PortableKernel`: the runtime dispatcher
- Backends: `ScalarKernel` (reference), `SimdKernel`, `NeonKernel`, `MetalKernel`, and `Avx512HammingKernel` (Rust only); each is conformance-gated against `ScalarKernel`

**Public Functions (through the kernel):**
- `hammingDistance256(_ a: Fingerprint256, _ b: Fingerprint256) -> Int`
- `hammingDistanceBatch(probe: Fingerprint256, candidates: [Fingerprint256]) -> [Int]`
- `hammingTopK(probe: Fingerprint256, candidates: [Fingerprint256], k: Int) -> [(index: Int, distance: Int)]`
- `orReduce256(_ fingerprints: [Fingerprint256]) -> Fingerprint256`

**Row and hash primitives:** `BitField` (packed-row field operations), `SHA256` (audit content address), `HammingNN`, `GrantHKDF`, `FloatVecOps`, `Int8Vec`

**Dependencies:** SubstrateTypes, IntellectusLib

---

### SubstrateML

**Canonical Role:** The cold-path and federation-driven algorithm
layer: algorithms run during the dreaming pass, maintenance daemons and
federation handshakes, and the ones that compute the artifacts federated
peers share. Pure values and functions: no managed state, no I/O.

**Spec:** docs/reference/SUBSTRATEML_SPEC.md + SUBSTRATEML_INTERFACE.md

**Algorithm families (SUBSTRATEML_INTERFACE lists every type):**
- Audit fold and decay: `AuditLogFold`, `ProjectedRowState`; `MatrixDecay`, `DecayingMatrix`
- Learning and graph: `BradleyTerryEstimator`, NMF, `FFT`, `EigenvalueCentrality`, `RandomWalks`, `JacobiSVD`, PPMI
- Distance: `FloatSimHash`, `LatticeDistance`, `UDCTreeDistance`, `CompositeDistance`
- Temporal and summary: `MomentSummary`, `TemporalCompression`, `AnomalyDetection`, `CommunityDetection`
- Federation: `PairingHandshake`, `TierContributionFingerprint`, `TierAscendingQuery`, `DPORReduction`
- Mining and distillation: association and Apriori rule mining, formal concept analysis, distillation and conflict cues
- Ambient signals: the five extractors (CoreLocation, EventKit, HealthKit, ScreenTime, SystemTelemetry)

**Dependencies:** SubstrateTypes, SubstrateKernel, ContextDistillLib, IntellectusLib

---

### SubstrateLib

**Canonical Role:** The orchestration control surface. Not data
(SubstrateTypes), not hot-path bit operations (SubstrateKernel), not
cold-path algorithms (SubstrateML): the composition that takes the value
types, calls the kernel primitives, runs the algorithms, and assembles
them into the nine substrate verbs and the AuditGate write path. No
actors, no I/O.

**Spec:** docs/reference/SUBSTRATELIB_SPEC.md + SUBSTRATELIB_INTERFACE.md

**Core Types:**
- `Substrate`: the in-memory estate and its nine verbs (`capture`, `reanchor`, `mutate`, `withdraw`, `expunge`, `recall`, `propose`, `associate`, `learn`); `SubstrateError`
- `RowStateAutomaton`: the lifecycle transition table and the verb transition table
- `AuditGate`: the write gate; every row mutation goes through `AuditGate.admit` (O-1)
- `MerkleHash`: the content-integrity hash pipeline
- `KeyedCommitment`, `CommitmentAuditLog`: keyed commitments and expunge provenance

**Dependencies:** SubstrateTypes, SubstrateKernel, SubstrateML, IntellectusLib

---

### PersistenceKit

**Canonical Role:** Storage abstraction layer. Backend-agnostic interface for row stores, blob stores, vector indices, audit logs, and observers.

**Spec:** docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#41-persistencekit-contract

**Core Protocol:**
- `Storage`: Backend-agnostic interface
  - `open(schema: SchemaDeclaration) async throws`
  - `close() async`
  - `transaction<T>(isolation: IsolationLevel, _ block: @Sendable (...) -> T) async throws -> T`
  - `currentSchemaVersion() async throws -> Int`
  - `migrate(to: SchemaDeclaration) async throws`

**Sub-stores:**
- `RowStore`: Row operations
- `BlobStore`: Opaque byte blobs
- `VectorIndex`: Vector operations and ANN
- `AuditLog`: Append-only fact log
- `StorageObserver`: Change notifications

**Supporting Types:**
- `EstateConfiguration`
- `SchemaDeclaration`
- `IsolationLevel` enum
- `StorageTransaction`
- `StorageError`

**Concrete Backends:**
- `PersistenceKitSQLite` (zero external deps except sqlite-vec)
- `PersistenceKitPostgreSQL`
- `PersistenceKitInMemory` (tests)

**Dependencies:** SubstrateTypes, EstateEncryption, IntellectusLib, MootProductIdentity (Swift), SQLCipher

---

### QueueKit

**Canonical Role:** Fill-and-drain job queue with serial dispatch, maildir-style file structure, and database persistence.

**Spec:** QUEUEKIT_SPEC § 3 (four permanent method names), § 5 (maildir), § 6 (claim semantics)

**Core Types:**
- `Job`: Task record with ID, status, artifacts, claim metadata
- `JobID`: Unique identifier
- `SessionID`: Claim grouping for serial dispatch
- `ObservationStatus` enum
- `ArtifactRef`: Result reference
- `QueueError`: Failure enumeration

**Four Public Methods (spec § 3):**
- `send(_ job: Job) async throws`
- `drain() async throws -> [(job: Job, sessionID: SessionID)]`
- `watch(handler: @escaping @Sendable (Job, SessionID) async throws -> Void) async throws`
- `reply(to: JobID, status:, artifacts:) async throws`

**Additional Methods:**
- `inFlight() async throws -> [Job]`
- `completed(streamID:) async throws -> [Job]`

**Constructors:**
- `init(root: URL, hlcGenerator: HLCGenerator) throws`: Filesystem backend
- `init(backend: any QueueBackend, root: URL?)`: Explicit backend

**Maildir Mechanics (spec § 5):**
- `ensureMaildir(root: URL) throws`
- `cleanStaleTmpFiles(root: URL) throws`
- `staleTmpThreshold: TimeInterval` (5 minutes)

**Backend Protocol:**
- `QueueBackend`: Abstract interface
- `FilesystemBackend`, `PersistenceKitBackend`: Concrete

**Dependencies:** SubstrateTypes, PersistenceKit, IntellectusLib

---

### ConvergenceKit

**Canonical Role:** Sync abstraction layer. Backend-agnostic interface for pushing, pulling, and subscribing to changes.

**Spec:** docs/engineering/SYSTEM_ENGINEERING_REFERENCE.md#43-convergencekit-contract

**Core Protocol:**
- `SyncEngine`: Backend-agnostic sync
  - `enable(manifest: SyncManifest, storage: Storage) async throws`
  - `disable() async throws`
  - `push() async throws -> SyncReceipt`
  - `pull() async throws -> SyncReceipt`
  - `subscribe() -> AsyncStream<SyncEvent>`
  - `state: SyncState { get async }`

**Supporting Types:**
- `SyncManifest`: Metadata for sync boundary
- `SyncRecord`: Change record
- `SyncReceipt`: Summary of push/pull
- `SyncEvent`: Live activity
- `SyncState`: Current state enum

**Concrete Backends:**
- `ConvergenceKitCloudKit`
- `ConvergenceKitFederation`
- `ConvergenceKitNone` (offline-only)

**Dependencies:** SubstrateTypes, PersistenceKit, MootProductIdentity (Swift)

---

### EngramLib

**Canonical Role:** Typed 256-bit Engram API for similarity, nearest-neighbor retrieval, and aggregation.

**Spec:** Substrate architecture spec

**Core Type:**
- `Engram`: Typealias for `Fingerprint256`
  - `init(blocks b0: UInt64, _ b1: UInt64, _ b2: UInt64, _ b3: UInt64)`

**Public Functions (distance):**
- `distance(_ a: Engram, _ b: Engram) -> Int`
- `distances(probe: Engram, candidates: [Engram]) -> [Int]`

**Public Functions (nearest neighbor):**
- `findNearest(probe: Engram, in: [Engram], k: Int) -> [Match]`
- `findNearest(probe: Engram, in: [Engram]) -> Match?` (convenience)

**Public Functions (filtering):**
- `findWithin(probe: Engram, in: [Engram], maxDistance: Int) -> [Match]`

**Public Functions (aggregation):**
- `union(_ engrams: [Engram]) -> Engram`
- `union(_ a: Engram, _ b: Engram) -> Engram`

**Session API (kernel reuse):**
- `Session` struct
  - Same methods as static API

**Supporting Type:**
- `Match`: Index + distance pair

**Dependencies:** SubstrateTypes, SubstrateKernel

---

## Grounding Layer (Standalone, Parallel to Substrate)

### LatticeLib

**Canonical Role:** Free Decimal Correspondence (FDC) engine: the encoder, the FDC frame (code tree), and the FDC signatures it scores against.

**Spec:** TOPOLOGY.md § FDC, the classification spine; FDC_ENCODER_CANONICAL.md

**Core Types:**
- `FDCFrame` / `FDCEntry`: The FDC code tree
- `FDCMatcher`: Concept-bag → FDC code matcher
- `Code`: FDC code grammar (`isWellFormed`)

**Public Functions:**
- `FDC.encode(_ text: String) -> String?`
- `FDC.encodeAnchor(_ text: String) -> (code: String?, conceptQID: String?)`
- `FDC.isAvailable: Bool` / `FDC.dataVersion: String`
- `Code.isWellFormed(_ code: String) -> Bool`

**Dependencies:** SubstrateKernel, SubstrateML (Swift), MootProductIdentity

---

### EideticLib

**Canonical Role:** Deterministic text-to-anchor lookup, FDC-backed. `lookup` delegates to LatticeLib's `FDC.encodeAnchor` (canonicalize term to a concept bag → match against pinned FDC signatures → FDC code + dominant Wikidata Q-ID).

**Spec:** TOPOLOGY.md § Grounding, EIDETICLIB_SPEC.md

**Core Type:**
- `Anchor`: Result of lookup
  - `code: String`
  - `wikidataQID: String?`
  - `confidence: UInt8`
  - `dataVersion: String`

**Public Functions:**
- `EideticLib.lookup(_ term: String) -> Anchor`
- `EideticLib.classifyLatticeCode(_ code: String, knownCodes: Set<String>) -> LatticeCodeState`
- `EideticLib.sentences(_:)` / `EideticLib.sentencesByDelimiter(_:)`

**Code States:**
- `LatticeCodeState` enum.malformed.known.pending
- `LatticeCodeGrammar`: dependency-free FDC code validator

**Public Constants:**
- `version: String`

**Internals (cached, not exposed):**
- FDC reference artifacts (owned by LatticeLib's FDC runtime)

**Dependencies:** LatticeLib

---

## Main Substrate Layer

### LocusKit

**Canonical Role:** Spatial memory system with knowledge graph. One estate per instance. Owns canonical GLK Drawer content and identity when composed by GeniusLocusKit.

**Spec:** docs/reference/GENIUSLOCUS_ARCHITECTURE_SPEC.md

**Decisions:**
- the containment-hierarchy contract
- the provisional-drawer proposal

**Core Types (spatial primitives):**
- `Drawer`: Verbatim content + metadata
- `DrawerID`: Unique identifier
- `Wing`: Taxonomy parent
- `Room`: Taxonomy child
- `Tunnel`: Typed cross-reference
- `TunnelType`: Link semantics
- `KGFact`: Knowledge graph triple
- `DiaryEntry`: Temporal log entry
- `Filter`: Content predicate

**Estate Actor:**
- `Estate`: Main orchestrator (actor for serialization)
  - Injected storage: `any Storage`
  - Manifest: `Manifest`
  - Schema: `LocusKitSchema`

**Estate Verbs (EstateVerbs extension):**
- `fileClaim(_ drawer: Drawer, in: DrawerID?) -> DrawerID`
- `reclaim(_ id: DrawerID) -> Drawer?`
- `forget(_ id: DrawerID) async`
- `recall(_ frame: RecallFrame) -> RecallStream`
- `witness(_ entry: DiaryEntry) async`
- `tunnel(_ from: DrawerID, _ to: DrawerID, type: TunnelType) async`
- ... (nine verbs total, ARIA-compliant)

**Query Types:**
- `RecallFrame`: Spatial query boundary
- `RecallStream`: Result iterator
- `RecallTraceItem`: Audit entry

**Audit:**
- `EstateAudit`: Audit trail interface
- `auditTrail(since: Date?, until: Date?) async throws -> [AuditEntry]`

**Error Type:**
- `LocusKitError`: Enumeration

**Dependencies:** SubstrateTypes, SubstrateKernel, SubstrateML, SubstrateLib, PersistenceKit, EngramLib, LatticeLib, IntellectusLib, MootProductIdentity (Swift), SQLCipher (Rust, tests)

---

### SynapseKit

**Canonical Role:** On-device embeddings and nearest-neighbor search. Model-tagged vectors.

**Spec:** Substrate architecture spec

**Core Protocols:**
- `EmbeddingProvider`: Embedding model abstraction
  - `embed(_ text: String) -> Vector?`

**Core Types:**
- `EmbeddingModel`: Model metadata
- `Vector`: Typed vector with model tag
- `EmbeddingResult`: Embedding result
- `VectorIndex`: Queryable ANN (HNSW-style)

**Public Functions:**
- `SynapseKit.embed(_ text: String, using: EmbeddingProvider) -> EmbeddingResult?`
- `SynapseKit.findNearest(query: Vector, in: [Vector], k: Int) -> [Match]`
- `SynapseKit.index(_ vectors: [Vector]) -> VectorIndex`

**Concrete Providers (CorpusKitProviders target):**
- `MiniLM`
- `EmbeddingGemma`
- `mpnet`

**Key Invariant (substrate architecture spec):**
- Every vector tagged with model ID and version
- Cross-model comparisons forbidden

**Dependencies:** SubstrateTypes (Rust, tests), SubstrateKernel, SubstrateML, PersistenceKit, EngramLib, IntellectusLib, MootProductIdentity (Swift)

---

### CorpusKit

**Canonical Role:** Standalone-capable RAG database with hybrid BM25 + vector retrieval over an interchangeable content source.

**Spec:** TOPOLOGY.md § Standalone substrate

**Core Types:**
- `CorpusContentSource`: Read/change contract consumed by the indexing engine
- `CorpusContentStore`: Standalone document-owning implementation
- `CorpusContentID`: Canonical result identity supplied by the content source
- `CorpusContentHit`: Ranked content identity plus lane scores and optional evidence range
- `BM25Index`: Inverted text index
- `IndexUnitPolicy`: Whole-content default or optional standalone token-budgeted passages
- `SyncManifest`: Replication metadata

**Operating modes:**
- Standalone: CorpusKit owns canonical documents and may enable passage indexing.
- Composed: GLK injects a LocusKit-backed content source; CorpusKit stores only derived indexes and returns GLK Drawer IDs.

**Chunker:**
- `Chunker`: Optional standalone passage-index policy, internal to CorpusKit
- Passage rows are revision-bound offsets, never copied passage text
- Passage sizing follows provider token budgets, not a global character threshold

**Tokenization:**
- `TokenizerProtocol`: Text tokenization (lives here, not SynapseKit)

**Targets:**
- `CorpusKit`: Core: content-source contract, tokenizer, BM25, indexing, storage adapters, sync
- `CorpusKitProviders`: Providers with CoreML models (MiniLM, mpnet, Gemma)

**Key Design:**
- Tokenization in CorpusKit, not SynapseKit
- Providers (with weights) in CorpusKitProviders to keep weights out of core
- Hybrid retrieval fuses BM25 + vector signals
- One engine and conformance suite run against both standalone and GLK adapters
- Result identity is always the content source's canonical identity

**Dependencies:** SubstrateTypes, SubstrateKernel, SubstrateML, SubstrateLib, PersistenceKit, QueueKit, ConvergenceKit, EngramLib, EideticLib, SynapseKit, IntellectusLib, ModelRuntimeKit, MootProductIdentity, OnnxRuntimeLib (Rust), SQLCipher (Rust, tests)

---

### GeniusLocusKit

**Canonical Role:** Composition layer. Unifies LocusKit and CorpusKit over the same canonical GLK Drawer dataset, runs the Brain layer, and coordinates persistence.

**Shared-content contract:**
- GLK owns construction and lifecycle of the shared content-source instance.
- LocusKit owns the GLK Drawer aggregate and verbatim content.
- GLK supplies a LocusKit-backed `CorpusContentSource` adapter to CorpusKit.
- CorpusKit passage chunking is dark in GLK and MOOTx01.
- BM25, vectors, provider state, and evidence remain derived CorpusKit state keyed by GLK Drawer ID.

**Spec:** TOPOLOGY.md § Composition, MOOTX01_AND_ARIA_CANON.md § Instance mode

**Main Actor:**
- `GeniusLocusKit`: Serialized coordinator (actor model)

**Lifecycle:**
- `open(storage: Storage, owner: String) -> EstateHandle`
- `close(_ handle: EstateHandle) async`
- `handles: [EstateHandle]`
- `openEstateCount: Int`
- `estate(for: EstateHandle) async throws -> LocusKit.Estate`

**Unified Audit Log:**
- `auditLog(for: EstateHandle) async throws -> UnifiedAuditLog`
- `feedAuditLog(for: EstateHandle) async throws`
- `verifyAuditChain` (async)

**Fan-out Queries:**
- `fanOutRecall(_ frame: RecallFrame, region: SpatialRegion) async throws -> AggregatedResults`

**COW Branching:**
- `glkDeriveBranch(from: EstateHandle) -> BranchHandle`
- `glkPromoteBranch(_ branch: BranchHandle) async throws -> PromotionResult`
- `glkMergeDrawers(from: BranchHandle, to: EstateHandle) async throws`

**Standing Signals (Brain layer):**
- `registerStandingSignal(...) async`
- `triggerSignal(for: EstateHandle) async`

**Dependencies:** AriaLexiconLib (Swift), SubstrateTypes, SubstrateKernel, SubstrateML, SubstrateLib (Rust), PersistenceKit, QueueKit, ConvergenceKit, EngramLib (Rust), LatticeLib, EideticLib, LocusKit, SynapseKit, CorpusKit, ContextDistillLib, EstateEncryption (Swift), FactExtractionKit, IntellectusLib, ModelRuntimeKit, MootProductIdentity, SQLCipher (tests in Swift)

---

## Reasoning & Behaviour Layer

### NeuronKit

**Canonical Role:** AI algorithms, reasoning functions and autonomic daemons.

**Spec:** TOPOLOGY.md § Behaviour, MOOTX01_AND_ARIA_CANON.md

**Reasoning Surface:**
- `NeuronKit.inferLatticeAnchor(_ content: String) -> LatticeAnchorInference`

**Supporting Type:**
- `LatticeAnchorInference`

**Autonomic Daemons (NeuronKit spec):**
- `NeuronKit.dreamingDaemon(reader:, sink:, policyStore:, rewardSource:, triggerMode:) -> DreamingDaemon`
- `DreamingDaemon.registerDreamingPolicy(...) async`
- `DreamingDaemon.triggerDreamingCycle(now:) async`

**Daemon Seams (NeuronKit spec):**
- `DreamingSubstrateReader`: Read seam
- `DreamingProposalSink`: Write seam
- `DreamingPolicyStore`: Policy persistence
- `RewardSource` protocol
- `DreamingTriggerMode`

**Branch Operations (NeuronKit spec; thin forwards over GeniusLocusKit):**
- `deriveBranch(from: EstateHandle) -> BranchHandle`
- `promoteBranch(_ branch: BranchHandle) async throws -> PromotionResult`
- `mergeDrawers(from: BranchHandle, to: EstateHandle) async throws`

**Migration Benchmark (NeuronKit spec):**
- `benchmark(branch: BranchHandle, against: ExternalCorpus, queries: [Query], now: Date) async throws -> BenchmarkReport`
- `BenchmarkReport` (includes `notFoundInBranch` zero-tolerance signal)
- `ExternalCorpus` / `ExternalEntry`

**Linguistic Pipeline:**
- `LinguisticPipelineMode` enum (.deterministicReference, .appleNLAccel)
- `NeuronKit.linguisticPipelineMode: LinguisticPipelineMode`

**Public Constants:**
- `version: String` ("0.1.0")

**Dependencies:** SubstrateTypes, SubstrateML, PersistenceKit (tests), QueueKit (tests), EngramLib, LatticeLib, EideticLib, LocusKit, CorpusKit (Rust, tests), GeniusLocusKit, ContextDistillLib, IntellectusLib

**Maturity:** Implemented (Swift + Rust, conformance-gated). Reasoning, dreaming, branch ops, and migration surfaces built.

---

### CognitionKit

**Canonical Role:** Behaviour layer. Named, composable workflows and recipes.

**Spec:** TOPOLOGY.md § Behaviour, MOOTX01_AND_ARIA_CANON.md

**Interface:**
- `Workflow` protocol
- `WorkflowStep`
- `FulcrumDailyFraming` (workflow)
- `ScenarioSkill` (workflow)
- `WorkflowScheduler`

**Dependencies:** SubstrateTypes, SubstrateML, SubstrateLib (Rust, tests), PersistenceKit (tests), QueueKit (Swift, tests), EngramLib (Rust, tests), LocusKit, SynapseKit (Rust, tests), CorpusKit (tests), GeniusLocusKit, NeuronKit, ContextDistillLib, IntellectusLib, ModelRuntimeKit (tests)

**Maturity:** Implemented (Swift + Rust, conformance-gated). Open source (Apache-2.0) Brain layer in CE.

---

## Access Layer

### ServingLib

**Canonical Role:** The serving layer under every loopback MCP or JSON-RPC server: JSON-RPC and MCP framing, Host and Origin guards, the shedding gate and its liveness monitor, the stdio-to-HTTP bridge core, the signed first-party lane protocol under a host profile, and a conformance harness. It holds no estate, tool or product; a host passes its own names in as a `ServingProfile`.

**Spec:** SERVINGLIB_SPEC.md, SERVINGLIB_INTERFACE.md

**Dependencies:** SubstrateKernel, LoopbackHTTP

**Maturity:** Implemented (Swift + Rust). AriaMcpKit, aria-mcp, the mootx01 CLI and its proxy, moot-mgr, Mootx01-App, MootFoundationModelsKit and MootIntentKit serve through it or use its types.

---

### aria-mcp

**Canonical Role:** MCP server exposing any MOOTx01 estate to Claude, Claude Code, and other MCP clients.

**Spec:** MOOTX01_AND_ARIA_CANON.md § Consumption surfaces, ARIA.md, ARIA_LEXICON.md

**Expected Resources (MCP model):**
- `mootx01://estate/{estateHandle}/*` (browsable)

**Expected Tools (MCP model):**
- `estate/file` (create/update drawer)
- `estate/reclaim` (retrieve)
- `estate/recall` (spatial query)
- `estate/witness` (log event)
- `estate/tunnel` (cross-reference)
- ... (nine tools, one per ARIA verb)

**Subscriptions (live notifications):**
- Estate changes as real-time events

**Dependencies:** PersistenceKit, LocusKit, SynapseKit, CorpusKit, GeniusLocusKit, AriaMcpKit, ServingLib

**Maturity:** Implemented (Swift + Rust, conformance-gated).

---

### AriaMcpKit

**Canonical Role:** The library form of the ARIA MCP surface, the reusable Swift/Rust target that `aria-mcp` is built from, embeddable by host apps.

**Spec:** MOOTX01_AND_ARIA_CANON.md § Consumption surfaces

**Dependencies:** SubstrateTypes, SubstrateML, PersistenceKit, QueueKit (tests in Swift), ConvergenceKit (tests), LatticeLib, EideticLib, LocusKit, SynapseKit, CorpusKit (tests in Swift), GeniusLocusKit, NeuronKit, CognitionKit, ContextDistillLib, FactExtractionKit, IntellectusLib, LoopbackHTTP (Swift), ModelRuntimeKit (Rust), MootProductIdentity, ObserverSink, OnnxRuntimeLib (Rust), ServingLib, SQLCipher (Rust, tests), VaultKit

**Maturity:** Implemented (Swift + Rust, conformance-gated).

---

### Mootx01-App

**Canonical Role:** The MOOTx01 host application (macOS and iOS/iPadOS), demonstrating the sidecar pattern and exercising the SDK and the ARIA verb surface natively.

**Spec:** MOOTX01_AND_ARIA_CANON.md § Demonstration apps

**Purpose:** Worked example for developers; teaches sidecar integration and basic SDK usage.

**Dependencies:** PersistenceKit, ConvergenceKit, LocusKit, GeniusLocusKit, AriaMcpKit, LoopbackHTTP, MootFoundationModelsKit, MootIntentKit, MootProductIdentity, ServingLib, mootx01

**Maturity:** Planned after aria-mcp.

---

### aria-mcp Rust port

**Canonical Role:** Rust port of the ARIA MCP surface. **Required** for conformance parity between the Swift and Rust ports.

**Spec:** MOOTX01_AND_ARIA_CANON.md § Demonstration apps (required, not optional)

**Dependencies:** GeniusLocusKit, AriaMcpKit

**Maturity:** Implemented (conformance-gated against the Swift port).

---

## Special Kits

### mootx01 CLI (apps/mootx01)

**Role:** First-run setup, system integration, and app updates via the mootx01 command-line tool.

**Dependencies:** SubstrateTypes, SubstrateKernel, PersistenceKit, QueueKit, ConvergenceKit (Swift), LatticeLib (Swift), LocusKit, SynapseKit, CorpusKit, GeniusLocusKit, NeuronKit (Swift), AriaMcpKit, ContextDistillLib (tests in Rust), EstateEncryption (Swift), FactExtractionKit, LoopbackHTTP (Swift), ModelRuntimeKit, MootFoundationModelsKit (Swift), MootProductIdentity, ServingLib, SQLCipher, VaultKit

**Maturity:** Planned.

---

## Summary by Role

| Role | Kits |
|------|------|
| **Grammar** | AriaLexiconLib |
| **Foundation** | SubstrateTypes, SubstrateKernel, SubstrateML, SubstrateLib, PersistenceKit, ConvergenceKit, QueueKit, EngramLib |
| **Grounding** | LatticeLib, EideticLib |
| **Substrate** | LocusKit, SynapseKit, CorpusKit |
| **Composition** | GeniusLocusKit |
| **Reasoning** | NeuronKit (implemented, Swift + Rust) |
| **Behaviour** | CognitionKit (implemented, Swift + Rust) |
| **Access** | ServingLib (implemented, Swift + Rust), aria-mcp (implemented), AriaMcpKit (implemented), Mootx01-App (planned), aria-mcp Rust port (implemented) |

---

## Cross-Kit Dependency Graph

Every in-repo package a package's manifests declare (`Package.swift`, `Cargo.toml`). (Swift) or (Rust): declared by that port only. (tests): used only by tests in every port that declares it. (Swift, tests) or (Rust, tests): declared by that port only, and used only by its tests. (tests in Swift) or (tests in Rust): declared by both ports, and used only by tests in the port named. IntellectusLib is the telemetry floor.

| Package | Depends on |
|---|---|
| AriaLexiconLib | None |
| SubstrateTypes | None |
| SubstrateKernel | SubstrateTypes, IntellectusLib |
| SubstrateML | SubstrateTypes, SubstrateKernel, ContextDistillLib, IntellectusLib |
| SubstrateLib | SubstrateTypes, SubstrateKernel, SubstrateML, IntellectusLib |
| PersistenceKit | SubstrateTypes, EstateEncryption, IntellectusLib, MootProductIdentity (Swift), SQLCipher |
| QueueKit | SubstrateTypes, PersistenceKit, IntellectusLib |
| ConvergenceKit | SubstrateTypes, PersistenceKit, MootProductIdentity (Swift) |
| EngramLib | SubstrateTypes, SubstrateKernel |
| LatticeLib | SubstrateKernel, SubstrateML (Swift), MootProductIdentity |
| EideticLib | LatticeLib |
| LocusKit | SubstrateTypes, SubstrateKernel, SubstrateML, SubstrateLib, PersistenceKit, EngramLib, LatticeLib, IntellectusLib, MootProductIdentity (Swift), SQLCipher (Rust, tests) |
| SynapseKit | SubstrateTypes (Rust, tests), SubstrateKernel, SubstrateML, PersistenceKit, EngramLib, IntellectusLib, MootProductIdentity (Swift) |
| CorpusKit | SubstrateTypes, SubstrateKernel, SubstrateML, SubstrateLib, PersistenceKit, QueueKit, ConvergenceKit, EngramLib, EideticLib, SynapseKit, IntellectusLib, ModelRuntimeKit, MootProductIdentity, OnnxRuntimeLib (Rust), SQLCipher (Rust, tests) |
| GeniusLocusKit | AriaLexiconLib (Swift), SubstrateTypes, SubstrateKernel, SubstrateML, SubstrateLib (Rust), PersistenceKit, QueueKit, ConvergenceKit, EngramLib (Rust), LatticeLib, EideticLib, LocusKit, SynapseKit, CorpusKit, ContextDistillLib, EstateEncryption (Swift), FactExtractionKit, IntellectusLib, ModelRuntimeKit, MootProductIdentity, SQLCipher (tests in Swift) |
| NeuronKit | SubstrateTypes, SubstrateML, PersistenceKit (tests), QueueKit (tests), EngramLib, LatticeLib, EideticLib, LocusKit, CorpusKit (Rust, tests), GeniusLocusKit, ContextDistillLib, IntellectusLib |
| CognitionKit | SubstrateTypes, SubstrateML, SubstrateLib (Rust, tests), PersistenceKit (tests), QueueKit (Swift, tests), EngramLib (Rust, tests), LocusKit, SynapseKit (Rust, tests), CorpusKit (tests), GeniusLocusKit, NeuronKit, ContextDistillLib, IntellectusLib, ModelRuntimeKit (tests) |
| ServingLib | SubstrateKernel, LoopbackHTTP |
| AriaMcpKit | SubstrateTypes, SubstrateML, PersistenceKit, QueueKit (tests in Swift), ConvergenceKit (tests), LatticeLib, EideticLib, LocusKit, SynapseKit, CorpusKit (tests in Swift), GeniusLocusKit, NeuronKit, CognitionKit, ContextDistillLib, FactExtractionKit, IntellectusLib, LoopbackHTTP (Swift), ModelRuntimeKit (Rust), MootProductIdentity, ObserverSink, OnnxRuntimeLib (Rust), ServingLib, SQLCipher (Rust, tests), VaultKit |
| aria-mcp | PersistenceKit, LocusKit, SynapseKit, CorpusKit, GeniusLocusKit, AriaMcpKit, ServingLib |
| aria-mcp Rust port | GeniusLocusKit, AriaMcpKit |
| Mootx01-App | PersistenceKit, ConvergenceKit, LocusKit, GeniusLocusKit, AriaMcpKit, LoopbackHTTP, MootFoundationModelsKit, MootIntentKit, MootProductIdentity, ServingLib, mootx01 |
| mootx01 CLI | SubstrateTypes, SubstrateKernel, PersistenceKit, QueueKit, ConvergenceKit (Swift), LatticeLib (Swift), LocusKit, SynapseKit, CorpusKit, GeniusLocusKit, NeuronKit (Swift), AriaMcpKit, ContextDistillLib (tests in Rust), EstateEncryption (Swift), FactExtractionKit, LoopbackHTTP (Swift), ModelRuntimeKit, MootFoundationModelsKit (Swift), MootProductIdentity, ServingLib, SQLCipher, VaultKit |

---

## Maturity Legend

| Maturity | Meaning |
|----------|---------|
| Built | Public interface implemented and test-covered |
| In progress | Interface partially built; some surface still landing |
| Planned | Not yet built; gating dependency shown |

---

## Interface Audit Checklist

When reviewing for placement and shape correctness:

**AriaLexiconLib:**
- [ ] Only grammar statements and invariants
- [ ] Zero dependencies
- [ ] Acceptance matrix correct

**SubstrateTypes:**
- [ ] All public items are value types or scalar algebra primitives
- [ ] Zero dependencies; no managed state, no I/O
- [ ] One canonical implementation per algebra primitive (I-25)

**SubstrateKernel:**
- [ ] All public items are hot-path bit operations or kernel dispatch
- [ ] Every backend conformance-gated against `ScalarKernel`
- [ ] Kernel protocol correct

**SubstrateML:**
- [ ] All public items are cold-path or federation algorithms
- [ ] No managed state, no I/O

**SubstrateLib:**
- [ ] All public items are orchestration: the nine verbs, the row-state automaton, the gate, the integrity pipelines
- [ ] Every row mutation goes through `AuditGate.admit` (O-1)
- [ ] No storage, persistence, or application semantics

**PersistenceKit:**
- [ ] All public items are storage protocol, schema, or transactions
- [ ] RowStore/BlobStore/VectorIndex abstractions correct
- [ ] Backend pluggability working

**QueueKit:**
- [ ] Four public methods correct (send, drain, watch, reply per spec § 3)
- [ ] Maildir directory structure correct
- [ ] Job lifecycle and session semantics correct

**ConvergenceKit:**
- [ ] Backend abstraction pattern correct (mirrors PersistenceKit)
- [ ] Manifest defines sync boundary
- [ ] Push/pull/subscribe semantics correct

**EngramLib:**
- [ ] Engram type opaque to callers (no access to blocks outside init)
- [ ] All operations Hamming-distance-based
- [ ] Session API for kernel reuse correct

**LatticeLib:**
- [ ] Only FDC-encoder concerns
- [ ] No network at runtime
- [ ] FDC signatures version pinned and frozen

**EideticLib:**
- [ ] Stateless from caller view; reference data cached by LatticeLib
- [ ] lookup delegates to FDC.encodeAnchor
- [ ] Empty anchor (no fallback code) on a miss

**LocusKit:**
- [ ] Nine verbs ARIA-compliant
- [ ] Spatial primitives correct
- [ ] Estate actor serialization correct
- [ ] Audit trail complete and immutable
- [ ] Canonical GLK Drawer content remains single-owner in composed mode

**SynapseKit:**
- [ ] Every vector tagged with model ID and version
- [ ] Cross-model comparisons forbidden
- [ ] EmbeddingProvider protocol correct

**CorpusKit:**
- [ ] Tokenization lives here, not SynapseKit
- [ ] Hybrid BM25 + vector retrieval
- [ ] Same engine runs over standalone and injected content sources
- [ ] Standalone content storage is complete and independently usable
- [ ] Passage indexing is optional, token-budgeted, and stores offsets rather than copied text
- [ ] Public results retain canonical content identity

**GeniusLocusKit:**
- [ ] Multi-estate coordinator correct
- [ ] Per-estate state isolated
- [ ] Unified audit log merges from all estates
- [ ] Fan-out queries route to overlapping estates
- [ ] COW branches retained through all lifecycle states
- [ ] Standing-signal scheduler per-estate, serial lane
- [ ] Persistence through QueueKit over PersistenceKit
- [ ] One canonical GLK Drawer dataset is shared by LocusKit and CorpusKit
- [ ] CorpusKit chunking remains dark and no duplicate RAG content table is composed

**NeuronKit:**
- [ ] Reasoning surface thin wrapper over EideticLib
- [ ] Dreaming daemon seams correct
- [ ] Branch ops thin forwards (no state stored locally)
- [ ] Benchmark read-only

---

**Last Updated:** 2026-10-28  
**Canonical Source:** docs/concepts/TOPOLOGY.md, docs/concepts/MOOTX01_AND_ARIA_CANON.md  
**Engineering Source:** docs/engineering/README.md
**Code Source:** Actual public interfaces

---
