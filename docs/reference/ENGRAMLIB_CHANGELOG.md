# ENGRAMLIB changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from ENGRAMLIB_INTERFACE.md on 2026-11-11

### 1.3.1 (2026-11-08)

- § 4 describes failable hex parsing and the word-count and deal preconditions.
- § 5 gives the current Swift and Rust test commands.

### 1.3.0 (2026-10-14)

- 1.3.0 is the kit version, shared with ENGRAMLIB_SPEC.md (spec-sync
  amendment 3).
- § 3: `jaccardSimilarities` / `jaccard_similarities`, public in both
  ports, now listed; concordance rows for Jaccard and the chest
  placement key.
- § 1: `MortonKey.swift` and `morton_key.rs` listed in the package layout;
  § 2 shows `chest_placement` nested in `morton_key` and re-exported.
- § 5: test entry points go through `make test-one`.

### 1.2.0 (2026-09-18)

- `MortonKey`, `KeyRange`, `ChestPlacement` (ADR-026): the chest placement
  key, its deal and range search, and the key's 128-hex name form.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## Earlier entries, moved from ENGRAMLIB_SPEC.md on 2026-11-11

### 1.3.1 (2026-11-08)

- I-2 states that Swift resolves the kernel lazily on first use.
- § 6 describes failable hex parsing and the word-count and deal preconditions.

### 1.3.0 (2026-10-14)

- Version set to the kit version, one number with ENGRAMLIB_INTERFACE.md
  (spec-sync amendment 3). No content change.

### 1.2.0 (2026-10-14)

- Dependencies corrected to the code: SubstrateTypes and SubstrateKernel
  (front matter, § 1, § 2, § 3, I-4, C-4, § 6), not SubstrateLib.
- § 3 consumers widened to the seven kits that import the library.
- B-7 added: batch Jaccard similarity, a public operation in both ports
  that the specification did not describe; I-4 states its delegation.
- B-4 states the Rust bound is unsigned, so the negative-bound rule is
  Swift's.
- § 5.x numbered § 5.1; § 1 and § 2 name the chest placement key.

### 1.1.0 (2026-09-18)

- § 5.x chest placement key (ADR-026): `MortonKey`, `KeyRange`,
  `ChestPlacement`, the permutation, the deal, the hex name form.

### 1.0.1 -- 2026-07-16
Corrected I-2: the Swift static API caches the kernel at module scope
(a stateless `Sendable` value resolved once at load); the Rust static
functions construct a fresh kernel per call. The previous text
incorrectly claimed every static call obtains and discards its own
kernel. Corrected I-4: pairwise-union overloads (`union(_:_:)` Swift /
`union_pair` Rust) operate directly on the `Fingerprint256` block
representation without a kernel dispatch call; qualified the
"all compute delegates to kernels" claim accordingly.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## 1.3.2 -- 2026-11-11

- 2026-11-11 — agent-a16340e740fab430d (K-853, ADR-026 D2): EngramLib comments, docs and one test title made to match the landed code: the Morton key sorts as one fixed bit order (ADR-026 v0.11.2), kernel selection wording, deal and hex name wording, test counts (39 Swift in 4 suites; 41 Rust integration and 3 unit). No code, public surface or pinned vector change.

## 1.4.0 -- 2026-12-09

- vvyxxyspklpmsvqvzqkrrknnmzlnlyuv: feat(EngramLib): engram-wire-band-accessors. EngramLib names the substrate wire error as its own: Swift EngramLib.WireError (typealias of Fingerprint256Error, EngramLib+WireError.swift), Rust engram_lib::WireError (crate-root re-export, lib.rs). zero, block0-3, wireBytes and init(wireBytes:) (Rust ZERO, block fields, wire_bytes, from_wire_bytes) are EngramLib surface through the Engram alias in both ports, as ENGRAMLIB_INTERFACE now states; no same-name forwarding members, no @_exported import. Twin wire tests use EngramLib alone: Swift EngramLibWireTests, Rust tests/engram_wire_tests.rs, same pinned 32-byte vector. Origin: Kong upnmtzur#2, Nagatha upnmtzur#1 (closed when SynapseKit drops SubstrateTypes). G4: zit EngramLib PASS (no zone integration tests).

## 1.4.1 -- 2026-12-09

- mxylllzlxwqsvnytzzxrrnouyqknsoym: orc: spec text for published code. MODELRUNTIMEKIT_SPEC says MootAIChild refuses a mootai path that is not a regular file with an exec bit, symlinks followed, in both ports, and that no check ties the child to the running image. ARIA_MCP_SPEC 8.3 says a candidate row withholds sscFacts for a drawer whose undeclared provenance sensitivity LocusKit's fail-closed decode reads as secret. MOOTX01_CLI_SPEC cites follow the code on develop. ENGRAMLIB_SPEC states the wire surface EngramLib exposes through the Engram alias, the WireError name in both ports and a new conformance item C-5 for the wire form. jin.toml adds the zone-level idle-watch startup-boundary check. Public copies regenerated.
