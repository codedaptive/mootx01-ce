# README changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from README.md on 2026-12-14

### 2.4.0 -- 2026-10-14

Added rows for aria-mcp-server, moot-bridge, moot-memory and the mootx01
CLI pairs, a Tools section with moot-math-speedtest, and the moot-mgr
INTERFACE link. The installer interface has its own row.

### 2.3.0 -- 2026-10-14

Added rows for EstateEncryption, MootProductIdentity, OnnxRuntimeLib,
FactExtractionKit, ModelRuntimeKit, MootIntentKit (its public MootIntentCore
pair), Mootx01-Setup and the MOOTx01 plugin; LatticeLib and VaultKit now link
their SPECs.

### 2.2.2 -- 2026-10-14

The MOOTx01-App row no longer links a specification: that specification is
maintainer-only and is not part of this directory. No contract change.

### 2.2.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 2.2.0 -- 2026-09-29

Adds the cross-cutting `SIGNAL_SCHEDULE_SPEC.md`.

### 2.1.0 -- 2026-09-12

Added the independently versioned FirstPartyProvider specification and interface
pair, plus the native-app specification and interface. The provider's fixed
26-operation contract is separate from ARIA MCP's v2-only public catalog.

### 2.0.0 -- 2026-09-12

Removed the retired WorkPacketKit pair from the current reference catalog.
The preserved historical documents are archived outside the published tree; the current
no-replacement retirement record is [ARIA_MCP_SPEC.md](ARIA_MCP_SPEC.md).

### 1.0.7 -- 2026-09-11
Removed WorkPacketKit from the kit table before its historical documents moved
to the archive.

### 1.0.6 -- 2026-09-08
Added cross-encoder spec and interface entry: `CROSSENCODER_SPEC.md` /
`CROSSENCODER_INTERFACE.md`, the retrieval-time ms-marco-MiniLM-L-6-v2 pair
classifier, pair-scoring contract in CorpusKit, and the GeniusLocusKit stage.

### 1.0.5 -- 2026-09-08

Index the ContextDistillLib spec/interface pair and its native TokenSaver APIs.

### 1.0.4 -- 2026-09-04
SynapseKit row updated: VECTORKIT_SPEC.md and VECTORKIT_INTERFACE.md renamed to SYNAPSEKIT_SPEC.md and SYNAPSEKIT_INTERFACE.md. The kit was renamed from VectorKit to SynapseKit because the name VectorKit collides with an Apple private framework in MapKit.

## 2.4.1 -- 2026-12-14

- tylwwqxzoukrwtyuoqptvnszmusymlpq: Specs: M8 lattice FGZ in both ports, Bonsai retired in Swift (LATTICELIB § 11 incl. Swift architecture fdc-lattice-gliclass-fgz-coreai, MODELRUNTIMEKIT receipt key, MODEL_ENGINE_TARGETS, ADR 0033); M5 ServingLib (ADR 0038, SERVINGLIB_SPEC and INTERFACE, LoopbackHTTP Rust port, ARIA_MCP serve-through, PersistenceKit Python surface). jin.toml: checks dir-PersistenceKit-python-zone and lattice-lib-providers-integration. Doc-Level: major
