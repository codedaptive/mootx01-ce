# EIDETICLIB changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries from the kit changelog


- 2026-10-16 — first-capture-warmup: EideticLib.warm() in both ports pays LatticeLib's one-time FDC load before the first capture; SPEC/INTERFACE 1.8.0.
- 2026-10-16 — first-capture-warmup: Swift warm() also loads the word-class table, as Rust does; SPEC/INTERFACE 1.8.1.
- 2026-10-16 — comment-review-1016: comments in Sources, Tests and rust match current behaviour.
- 2026-10-16 — eideticlib-tidy: test renames (scored-anchor files, segmenter pair, no-match and anchor-shape tests), unreachable Rust segmenter backstop removed, UDC-era tools/ deleted; SPEC/INTERFACE 1.8.2. Code-state vectors now also assert classifyLatticeCode / classify_lattice_code per SPEC B-5 (well-formed code gives the vector state, a grammar failure gives malformed).
- 2026-10-17 — eidetic-content-lookup: Swift lookup(_:recordNovel:) and lookup(_:contentKind:recordNovel:) and Rust lookup_no_record removed; the content-kind lookup is the only non-recording form; SPEC/INTERFACE 2.0.0 (major: public functions removed).
- 2026-10-24 — test-migration-EideticLib: the four Rust integration-test files in EideticLib now build and run as one program, so a change relinks one program instead of four; the same 55 Rust and 90 Swift tests pass, and the 16 Swift tests over 5 s carry a reason (they wait on LatticeLib's one-time FDC bundle load). Test-only, no SPEC or INTERFACE change.
- 2026-10-24 — eidetic-docs-sync: EideticLib's README, install and contributing guides now describe the FDC lookup through LatticeLib, its real public surface and dependencies, and building through make, instead of the old UDC gazetteer; licence text unchanged under the licence freeze.
- 2026-10-24 — eidetic-vector-name (K-492): the description in EideticLib's word-class test vectors now names the function they test and the one test suite that reads them; test data only.
- 2026-10-29 — eidetic-comment-sweep: EideticLib's code comments in both ports are corrected to describe what the code does today; no behaviour change.
- 2026-10-29 — eidetic-word-class-vectors-rust: EideticLib's Rust port now checks the shared word-class vectors as the Swift port does, with matching test names.

## Earlier entries, moved from EIDETICLIB_SPEC.md on 2026-12-28

### 2.0.1 — 2026-11-08

C-1 and C-10 cite the current cross-port tests. No requirement changed.

### 2.0.0 — 2026-10-17

Breaking (major bump, VERSIONING.md): public functions are removed. I-10, B-6 and B-7 name the content-kind lookup as the only non-recording form:
Swift `lookup(_:recordNovel:)` and `lookup(_:contentKind:recordNovel:)` and Rust
`lookup_no_record` are removed (eidetic-content-lookup).

### 1.8.2 — 2026-10-16

Version kept in step with the interface, whose test-file list renames the
scored-anchor tests (`ScoredAnchorTests`, `scored_anchor_test.rs`). No
behavioural change.

### 1.8.1 — 2026-10-16

B-8: `warm()` loads the word-class table in both ports. Swift, where the
table is a separate lazy static, does it with one non-recording encode of a
table-resident word; Rust already seeded it with the FDC bundle. C-12 adds
the table-version check and its test pair.

### 1.8.0 — 2026-10-16

New B-8 and C-12: `warm()` in both ports loads the FDC artifacts ahead of
the first lookup, blocks, is idempotent, records nothing and crashes loud
like `lookup` when the artifacts are missing. § 6 names it beside `lookup`.

### 1.7.0 — 2026-10-14

Rulings R-17, R-18 and R-19. I-8 and C-4 name `grammar_vectors.json` and the
test that runs every vector through both grammars in both ports. I-9 and C-11
name `segmenter_vectors.json`; I-9 states that both ports split on Unicode
scalars (`"\r\n"` and a combining mark after a delimiter split the same way in
both). New I-11 states the single `LatticeCodeState` wire form, pinned by
`code_state_vectors.json`; C-5 cites it. These were recorded gaps; none remains.

### 1.6.0 — 2026-10-14

B-7 and I-10 follow ruling R-16: the content-kind lookup never records, and the Swift overload `lookup(_:contentKind:)` states that without a flag. No requirement changed.

### 1.5.1 — 2026-10-14

Test names and the vector id follow rulings R-15 and R-14. The pinned vector
`punctuation_only_drops_to_empty` is renamed `punctuation_only_unclassified`
(it expects `"000"`), and C-10 cites the renamed Rust test
`anchor_round_trips_through_json`. No requirement changed.

### 1.5.0 — 2026-10-14

Version aligned with the INTERFACE, which adds surface at 1.5.0 (the pair
carries one version, VERSIONING §5). No requirement changed.

### 1.4.2 — 2026-10-14

Corrections to match the code; no requirement changed. §1 names the Swift and
Rust NeuronKit consumers. §3 lists the Rust dependencies as they are
(`lattice-lib`, not `unicode-segmentation`) and adds GeniusLocusKit and
AriaMcpKit as consumers. I-3 names the pinned vector `empty_input` and states
that whitespace-only input yields the empty anchor while punctuation-only input
yields `"000"`. C-10 and C-11 name the tests that exist.

### 1.4.1 — 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 1.4.0 — 2026-09-23

Add the filing-score projection with Swift/Rust symbols and consumer boundaries.


### 1.3.0 -- 2026-09-04

- Cross-reference updated: VECTORKIT_SPEC.md and VECTORKIT_INTERFACE.md renamed to SYNAPSEKIT_SPEC.md and SYNAPSEKIT_INTERFACE.md; VectorKit renamed to SynapseKit throughout. No behavioral changes.

### 1.2.0 -- 2026-07-16
Corrected I-3, B-3, and C-2 to document the two distinct unresolved-input
paths: encoder returns `nil` (truly empty concept bag) → empty anchor
(`code == ""`, confidence 0); encoder returns `"000"` via hierarchy-first
resolution (non-empty concept bag, no specific signature overlap) →
anchor with `code == "000"` at confidence 32. Both paths are pinned by the
cross-port conformance gate. Previously I-3, B-3, and C-2 incorrectly
described only the `code == ""` path, omitting the shipped `"000"` sentinel
behavior.

### 1.1.0 -- 2026-07-16
Added I-10 (non-recording lookup result identity); added B-6 (non-recording
lookup behavioral contract) and B-7 (content-kind lookup behavioral contract)
to cover the `recordNovel` overloads and the `EideticContentKind`-keyed
content-aware path that shipped in the GLK capture seam.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## 2.0.2 -- 2026-12-28

- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)
