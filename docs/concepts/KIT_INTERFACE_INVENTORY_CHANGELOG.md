# KIT_INTERFACE_INVENTORY changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from KIT_INTERFACE_INVENTORY.md on 2026-11-12

### 1.1.6 -- 2026-11-08
Correction: CorpusKit's public functions name the surface both ports declare.
The caller-driven `CorpusContentEngine.applyChange` / `apply_change` and
`reindex` replace `Corpus.applySourceChanges` and `rebuildFromSource`, which
neither port declares, and the recall hit type is `CorpusContentHit`, not
`CorpusHit`.

### 1.1.5 -- 2026-10-28
Correction: SynapseKit's SubstrateTypes dependency is marked (Rust, tests). The Swift
package no longer declares it, and the Rust crate declares it only for tests, as
both manifests now say.

### 1.1.4 -- 2026-10-28
Correction (K-739): the aria-mcp row covers both ports, as its section says (Swift +
Rust), so the dependencies only the Swift server declares are marked (Swift):
PersistenceKit, LocusKit, SynapseKit and CorpusKit.

### 1.1.3 -- 2026-10-28
Correction: a dependency both ports declare but one uses only in tests is marked
(tests in Swift) or (tests in Rust), naming that port. This marks SQLCipher under
GeniusLocusKit. The legend says so.

### 1.1.2 -- 2026-10-28
Correction: the dependency summary now states what each package's manifests declare.
Every in-repo package either port's manifest declares, read from Package.swift
and Cargo.toml; a port-only one is marked (Swift) or (Rust), a test-only one (tests).
It becomes a table and covers aria-mcp, its Rust port and Mootx01-App; the substrate
Role lines no longer repeat dependencies.

### 1.1.1 -- 2026-10-28
Correction: the substrate is four packages, as the code and the four package
specifications have it. The SubstrateLib section becomes SubstrateTypes,
SubstrateKernel, SubstrateML and SubstrateLib, each with the types it defines. The
summary table and the dependency summary follow. `Fingerprint512` and `TopKResult`
are gone; no package defines them. The kit dependency lines outside the substrate
are unchanged.

## 1.1.7 -- 2026-11-12

- 2026-11-11 — s472-dependency-lines (S-472): the KIT_INTERFACE design and inventory dependency lines match the manifests: CognitionKit lists QueueKit (Swift tests) and CorpusKit (tests); AriaLexiconLib is removed from the AriaMcpKit and mootx01 rows, as neither manifest depends on it.

## 1.1.8 -- 2026-11-28

- tzqxmxnnlnnlqnotzzvzzknxmqrrnxzm: squash zone/orc

## 1.1.9 -- 2026-12-14

- tylwwqxzoukrwtyuoqptvnszmusymlpq: Specs: M8 lattice FGZ in both ports, Bonsai retired in Swift (LATTICELIB § 11 incl. Swift architecture fdc-lattice-gliclass-fgz-coreai, MODELRUNTIMEKIT receipt key, MODEL_ENGINE_TARGETS, ADR 0033); M5 ServingLib (ADR 0038, SERVINGLIB_SPEC and INTERFACE, LoopbackHTTP Rust port, ARIA_MCP serve-through, PersistenceKit Python surface). jin.toml: checks dir-PersistenceKit-python-zone and lattice-lib-providers-integration. Doc-Level: major
- zspzopssrsxlyoonpkvovzxmpxktlpzl: land zspzopssrsxlyoonpkvovzxmpxktlpzl (orc)
- usmwwyvzzzwqvrxuykzuvwyyqrotoszu: squash zone/orc
