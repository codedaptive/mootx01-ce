---
title: Reference Directory Index
version: 2.4.1
status: active
date: 2026-12-14
description: "Index of the current reference contract surface: the SPEC and INTERFACE documents for every active kit, lib, protocol, and canonical encoder, including the first-party provider."
authors: MOOTx01 maintainers
relates_to:
  - VERSIONING.md
---

# Reference

Specifications and interfaces. Each kit or lib publishes a paired
`<NAME>_SPEC.md` (the behavioural contract) and `<NAME>_INTERFACE.md`
(the public API surface); cross-cutting protocols and canonical encoders
carry a single spec. This is the contract surface: what each package
publishes and what it promises to consumers. Conceptual framing lives in
[`../concepts/`](../concepts/); the rationale behind each contract lives
in [`../decisions/`](../decisions/); this directory is the authoritative
"what does it do, signed in writing" layer.

The catalog is ordered bottom-up, mirroring the kit stack in
[`../concepts/TOPOLOGY.md`](../concepts/TOPOLOGY.md).

## Foundation libraries

| Package | Spec | Interface | What it is |
|---|---|---|---|
| SubstrateTypes | [SPEC](SUBSTRATETYPES_SPEC.md) | [INTERFACE](SUBSTRATETYPES_INTERFACE.md) | Value types (HLC, Fingerprint256, Row, the matrix carriers) plus algebra primitives (SimHash, Hamming, ORReduce, FNV). Zero-dependency. |
| SubstrateKernel | [SPEC](SUBSTRATEKERNEL_SPEC.md) | [INTERFACE](SUBSTRATEKERNEL_INTERFACE.md) | Kernel dispatch over hardware backends: scalar, SIMD, NEON, Metal, BNNS. |
| SubstrateML | [SPEC](SUBSTRATEML_SPEC.md) | [INTERFACE](SUBSTRATEML_INTERFACE.md) | Learning and graph algorithms (Bradley-Terry, NMF, FFT, centrality, anomaly) plus the ambient-signal extractors. |
| ContextDistillLib | [SPEC](CONTEXTDISTILLLIB_SPEC.md) | [INTERFACE](CONTEXTDISTILLLIB_INTERFACE.md) | Complete post-retrieval Distiller, retained v23.2 recipe, and separately invoked prototype orderReducer and Skim. |
| SubstrateLib | [SPEC](SUBSTRATELIB_SPEC.md) | [INTERFACE](SUBSTRATELIB_INTERFACE.md) | Orchestration: the audit write-gate, G-Set audit log, fold/decay, SHA-256, HammingNN. |
| AriaLexiconLib | [SPEC](ARIALEXICONLIB_SPEC.md) | [INTERFACE](ARIALEXICONLIB_INTERFACE.md) | The reified ARIA grammar: one noun, nine verbs, four adjectives, and the verb-noun acceptance matrix. Zero-dependency. |
| IntellectusLib | [SPEC](INTELLECTUSLIB_SPEC.md) | [INTERFACE](INTELLECTUSLIB_INTERFACE.md) | The telemetry/stat primitives the observability surfaces emit through. |
| LoopbackHTTP | [SPEC](LOOPBACKHTTP_SPEC.md) | [INTERFACE](LOOPBACKHTTP_INTERFACE.md) | The loopback-pinned POSIX socket and HTTP/1.1 + SSE transport primitive. |
| ServingLib | [SPEC](SERVINGLIB_SPEC.md) | [INTERFACE](SERVINGLIB_INTERFACE.md) | The serving layer over LoopbackHTTP: JSON-RPC and MCP framing, Host and Origin guards, the shedding gate, the bridge core, the first-party lane protocol under a host profile, and a conformance harness. |
| ObserverSink | [SPEC](OBSERVERSINK_SPEC.md) | [INTERFACE](OBSERVERSINK_INTERFACE.md) | The PersistenceKit-backed telemetry sink that persists stat samples into SQLite. |
| EngramLib | [SPEC](ENGRAMLIB_SPEC.md) | [INTERFACE](ENGRAMLIB_INTERFACE.md) | The typed 256-bit Engram API over SubstrateLib: similarity, nearest-neighbour, threshold, union. |
| EideticLib | [SPEC](EIDETICLIB_SPEC.md) | [INTERFACE](EIDETICLIB_INTERFACE.md) | Text-to-anchor grounding: an FDC code plus a Wikidata Q-ID, offline and deterministic. |
| MootProductIdentity | [SPEC](MOOTPRODUCTIDENTITY_SPEC.md) | [INTERFACE](MOOTPRODUCTIDENTITY_INTERFACE.md) | The product's identity strings, the shared config.json settings reader, seeder, writer and remover, and the installed-share resolver. |
| OnnxRuntimeLib | [SPEC](ONNXRUNTIMELIB_SPEC.md) | [INTERFACE](ONNXRUNTIMELIB_INTERFACE.md) | The one owner of ONNX Runtime initialization in a mootx01 process (Rust). |
| LatticeLib | [SPEC](LATTICELIB_SPEC.md) | [INTERFACE](LATTICELIB_INTERFACE.md) | The FDC encoder (FDCMatcher / FDCRuntime) plus the FDC frame and signatures. |

## Storage, sync, and queue

| Package | Spec | Interface | What it is |
|---|---|---|---|
| PersistenceKit | [SPEC](PERSISTENCEKIT_SPEC.md) | [INTERFACE](PERSISTENCEKIT_INTERFACE.md) | Storage backends behind one protocol: SQLite, PostgreSQL, InMemory. |
| ConvergenceKit | [SPEC](CONVERGENCEKIT_SPEC.md) | [INTERFACE](CONVERGENCEKIT_INTERFACE.md) | Sync backends behind one protocol: CloudKit, Federation, None. |
| EstateEncryption | [SPEC](ESTATEENCRYPTION_SPEC.md) | [INTERFACE](ESTATEENCRYPTION_INTERFACE.md) | The plaintext-to-SQLCipher estate conversion and estate file classification. |
| QueueKit | [SPEC](QUEUEKIT_SPEC.md) | [INTERFACE](QUEUEKIT_INTERFACE.md) | A fill-and-drain serial job queue (send / drain / watch / reply) over Filesystem, PersistenceKit, and InMemory backends. |

## Substrate kits

| Package | Spec | Interface | What it is |
|---|---|---|---|
| LocusKit | [SPEC](LOCUSKIT_SPEC.md) | [INTERFACE](LOCUSKIT_INTERFACE.md) | Spatial memory and the knowledge graph for one estate: the four nouns, bitmap state, full audit trail. |
| SynapseKit | [SPEC](SYNAPSEKIT_SPEC.md) | [INTERFACE](SYNAPSEKIT_INTERFACE.md) | On-device model-tagged vector storage and nearest-neighbour machinery. |
| FactExtractionKit | [SPEC](FACTEXTRACTIONKIT_SPEC.md) | [INTERFACE](FACTEXTRACTIONKIT_INTERFACE.md) | Source-grounded fact extraction, shape qualification and canonical values. |
| ModelRuntimeKit | [SPEC](MODELRUNTIMEKIT_SPEC.md) | [INTERFACE](MODELRUNTIMEKIT_INTERFACE.md) | Native model package identity, process admission, lazy lifecycle and backend requests. |
| CorpusKit | [SPEC](CORPUSKIT_SPEC.md) | [INTERFACE](CORPUSKIT_INTERFACE.md) | Standalone-capable RAG database; in GLK, derived indexing over the canonical LocusKit Drawer source. |

## Composition and brain

| Package | Spec | Interface | What it is |
|---|---|---|---|
| GeniusLocusKit | [SPEC](GENIUSLOCUSKIT_SPEC.md) | [INTERFACE](GENIUSLOCUSKIT_INTERFACE.md) | GLK Super System and write surface: composes LocusKit and CorpusKit over one canonical Drawer dataset, exposes the nine verbs, and runs the Brain layer. |
| NeuronKit | [SPEC](NEURONKIT_SPEC.md) | [INTERFACE](NEURONKIT_INTERFACE.md) | The algorithm BrainKit: hybrid recall, the dreaming daemon, Bradley-Terry, SolverBandit. |
| CognitionKit | [SPEC](COGNITIONKIT_SPEC.md) | [INTERFACE](COGNITIONKIT_INTERFACE.md) | The behaviour BrainKit: named, composable workflows (recipes). Sequences NeuronKit; contains no algorithms of its own. |
| VaultKit | [SPEC](VAULTKIT_SPEC.md) | [INTERFACE](VAULTKIT_INTERFACE.md) | A bidirectional bridge between a MOOTx01 estate and a human-readable vault. |

## Access surfaces

| Surface | Spec | Interface | What it is |
|---|---|---|---|
| aria-mcp | [SPEC](ARIA_MCP_SPEC.md) | [INTERFACE](ARIA_MCP_INTERFACE.md) | The external access surface: the ARIA language projected onto MCP primitives (tools, resources, prompts, sampling, elicitation). |
| aria-mcp-server | [SPEC](ARIA_MCP_SERVER_SPEC.md) | [INTERFACE](ARIA_MCP_SERVER_INTERFACE.md) | The standalone reference MCP server program in Swift and Rust: launch, command line, estate and backend selection, transports, exit codes. |
| moot-bridge | [SPEC](MOOT_BRIDGE_SPEC.md) | [INTERFACE](MOOT_BRIDGE_INTERFACE.md) | The optional stdio MCP multiplexer that serves an AI client from one of two memory backends and mirrors classified writes into the other. |
| moot-memory | [SPEC](MOOT_MEMORY_ADAPTER_SPEC.md) | [INTERFACE](MOOT_MEMORY_ADAPTER_INTERFACE.md) | The Python client that backs the Anthropic memory tool with a governed estate through the daemon's `memory` MCP tool. |
| FirstPartyProvider | [SPEC](FIRST_PARTY_PROVIDER_SPEC.md) | [INTERFACE](FIRST_PARTY_PROVIDER_INTERFACE.md) | The fixed authenticated native operation provider, independently versioned from the v2-only public MCP catalog. |
| moot-mgr | [SPEC](MOOT_MGR_SPEC.md) | [INTERFACE](MOOT_MGR_INTERFACE.md) | The GUI control and monitor surface for the headless mootx01 daemon. |
| MOOTx01-App | n/a | [INTERFACE](MOOTX01_APP_INTERFACE.md) | The Pro native macOS, iOS, and iPadOS presentation layer and its embedded/resident-provider boundary. |
| MootIntentKit | [SPEC](MOOTINTENTKIT_SPEC.md) | [INTERFACE](MOOTINTENTKIT_INTERFACE.md) | MootIntentCore, the caller surface over the ARIA tool seam. |
| Mootx01-Setup | [SPEC](MOOTX01_SETUP_SPEC.md) | [INTERFACE](MOOTX01_SETUP_INTERFACE.md) | The macOS setup assistant the installer launches to wire MCP clients through `mootx01 install`. |
| MOOTx01 plugin | [SPEC](PLUGIN_SPEC.md) | [INTERFACE](PLUGIN_INTERFACE.md) | Plugin packaging and distribution: the canonical source, the packager, the install modes and the platform families. |
| mootx01 CLI | [SPEC](MOOTX01_CLI_SPEC.md) | [INTERFACE](MOOTX01_CLI_INTERFACE.md) | The mootx01 product package in Swift and Rust: the command line, the daemons, the single-writer rule, frozen serving, migrations and the edition switch. |
| Installer | n/a | [INTERFACE](INSTALLER_INTERFACE.md) | MootInstallerCore and MootEstateOpen and their Rust twins, plus the install-family commands of the mootx01 CLI. |

## Tools

| Package | Spec | Interface | What it is |
|---|---|---|---|
| moot-math-speedtest | [SPEC](MOOT_MATH_SPEEDTEST_SPEC.md) | [INTERFACE](MOOT_MATH_SPEEDTEST_INTERFACE.md) | The dual-port application that measures substrate kernel and primitive speed (not retrieval or answer quality). |

## Cross-cutting specifications

**[`GENIUSLOCUS_ARCHITECTURE_SPEC.md`](GENIUSLOCUS_ARCHITECTURE_SPEC.md)**:
the authoritative substrate architecture: estate model, verb surface,
bitmap layouts, audit trail, standing signals, conformance rules. The
contract every conforming implementation must satisfy. Read this first.

**[`SIGNAL_SCHEDULE_SPEC.md`](SIGNAL_SCHEDULE_SPEC.md)**: when each
derived signal (dense spans, fact vectors, the LSA basis with RI, the PPMI
wing lexicon, the NMF room topics, the lattice score, fact extraction) is
computed and paid, on which of the four paths, under which duty, lane and
table names. One grid; the names in one place.

**[`CROSSENCODER_SPEC.md`](CROSSENCODER_SPEC.md)** /
**[`CROSSENCODER_INTERFACE.md`](CROSSENCODER_INTERFACE.md)**: the
retrieval-time cross encoder: the packaged ms-marco-MiniLM-L-6-v2 pair
classifier, the pair-scoring contract in CorpusKit, and the GeniusLocusKit
stage that scores the head of the final recall list on an explicit `apply`
directive and fuses by reciprocal rank. Both ports.

**[`FDC_ENCODER_CANONICAL.md`](FDC_ENCODER_CANONICAL.md)**: the
deterministic linguistic pipeline that maps text to a Free Decimal
Correspondence (FDC) code. No learned model, no network call at runtime;
the classification backbone the substrate adopted as its 1.0 scheme. The
former MOOT Decimal Classification Codes (MDCC) taxonomy was removed in the
MDCC→FDC migration. Its superseded specifications remain available through
Git history and dated validation records.

## Conventions

Spec filenames are bare: no version suffix (VERSIONING.md §3). The
version lives in front matter (`version: MAJOR.MINOR.PATCH`). Material
changes are made in place: bump the front-matter `version` and append a
changelog entry, the filename does not change, so citations from code
and other docs stay stable. A superseded spec leaves the active index and
remains recoverable through Git history.

Each document opens with a front-matter block (`title`, `version`,
`status`, `date`, `description`, `spec_type`, `authors`, `relates_to`).
Code comments that implement a contract reference the spec by filename;
renaming a spec means updating those code citations.

Reference documents define what is required; decision records explain
why; engineering documents describe how. When in doubt, add the contract
here and the reasoning to [`../decisions/`](../decisions/).
