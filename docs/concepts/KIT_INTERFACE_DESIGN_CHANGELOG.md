# KIT_INTERFACE_DESIGN changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from KIT_INTERFACE_DESIGN.md on 2026-11-12

### 1.1.5 -- 2026-11-08
Correction: CorpusKit's ranked hit type is `CorpusContentHit`, the name both ports
declare; neither declares a `CorpusHit`.

### 1.1.4 -- 2026-10-28
Correction: SynapseKit's SubstrateTypes dependency is marked (Rust, tests). The Swift
package no longer declares it, and the Rust crate declares it only for tests, as
both manifests now say.

### 1.1.3 -- 2026-10-28
Correction: a dependency both ports declare but one uses only in tests is marked
(tests in Swift) or (tests in Rust), naming that port. This marks QueueKit and CorpusKit
under AriaMcpKit, SQLCipher under GeniusLocusKit, and ContextDistillLib under the mootx01 CLI. The legend says so.

### 1.1.2 -- 2026-10-28
Correction: every package's Dependencies line now states what its manifests declare.
Every in-repo package either port's manifest declares, read from Package.swift
and Cargo.toml; a port-only one is marked (Swift) or (Rust), a test-only one (tests).
Headings no longer repeat the dependency list; each access-layer entry gains a
Dependencies line; the dependency graph becomes a table. Most lines named
SubstrateLib for the whole substrate; only LocusKit and CorpusKit declare it in both
ports, GeniusLocusKit in Rust, and CognitionKit in its Rust tests.

### 1.1.1 -- 2026-10-28
Correction: the substrate is four packages, as the code and the four package
specifications have it. The "SubstrateLib (Zero Dependencies)" section becomes
SubstrateTypes, SubstrateKernel, SubstrateML and SubstrateLib, each with the types
it defines and its real dependencies. The summary table, the dependency graph and
the audit checklist follow. `BitmapEvaluator`, `TopKResult` and `bitwiseOR` are
gone; no package defines them. The kit dependency lines outside the substrate are
unchanged.

## 1.1.6 -- 2026-11-12

- 2026-11-11 — s472-dependency-lines (S-472): the KIT_INTERFACE design and inventory dependency lines match the manifests: CognitionKit lists QueueKit (Swift tests) and CorpusKit (tests); AriaLexiconLib is removed from the AriaMcpKit and mootx01 rows, as neither manifest depends on it.

## 1.1.7 -- 2026-11-28

- tzqxmxnnlnnlqnotzzvzzknxmqrrnxzm: squash zone/orc

## 1.1.8 -- 2026-12-14

- usmwwyvzzzwqvrxuykzuvwyyqrotoszu: squash zone/orc
