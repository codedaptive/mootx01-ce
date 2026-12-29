# GENIUSLOCUS_ENGINEERING_COOKBOOK changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from GENIUSLOCUS_ENGINEERING_COOKBOOK.md on 2026-11-14

### 2.0.15 -- 2026-10-28

- §10.5: removed a stray closing quote left from the 2.0.14 rewording (K-740). No contract change.

### 2.0.14 -- 2026-10-28

- §10.5: the expunge's keyed commitment is the HMAC-SHA256 audit entry ADR-017 decides. The Merkle old/new root pair is named snapshot provenance, the complement, not the keyed commitment (S-201). No contract change; ADR-017 already governs.

### 2.0.13 -- 2026-10-28

- §1.4 (I-25): the atomics live in the substrate packages, named by package (BitField, SHA256 and the reductions in SubstrateKernel; HLC and the fingerprint family in SubstrateTypes), not all in SubstrateLib. The four-package split is I-30. No contract change.

### 2.0.12 -- 2026-10-28

- §10.1: the capture error list drops `invalidNounType`. The noun type is a closed enumeration in both ports, so the error could not occur (S-192). No behaviour change.

### 2.0.2 -- 2026-10-18

- §performance-reproduction: replaced bare `.build/release/stress-test` and
  `.build/release/topk-bench` invocations with `make bench-stress-test` /
  `make bench-topk` targets. No contract change.

### 2.0.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.4.0 -- 2026-08-21

- §18.2: Updated the harness gate count from 24 to 31 to match the
  actual gated-primitive count in `HARNESS_REFERENCE.md` (seven
  post-v1.0 promotions: `jaccard`, `merkle_commitment`,
  `qid_adjacency`, `sampling`, `shingle_similarity`,
  `association_rule_mining`, `formal_concept_analysis`). Added all
  seven to the §18.2 ASCII table with their CRCs and section refs.
- §8.17 (sampling), §8.18 (DP-OR temporal reduction), §8.19 (LLM
  calibration curve), §8.20 (shingle similarity), §8.21 (Jaccard
  fingerprint similarity) formalized as proper cookbook sections.
  These sections were referenced by HARNESS_REFERENCE.md and the
  harness primitive metadata but had no body in the cookbook.
- Front-matter `relates_to` updated: "23" → "31" conformance-gated
  primitives.

### 1.3.0 -- 2026-07-20

- Revised §5.12 for the 1.1 shared-content architecture: LocusKit attests
  canonical Drawer content once; CorpusKit may attest only rebuildable index
  state in GLK. Legacy chunk-store roots are standalone compatibility only.

### 1.1.0 -- 2026-06-21
- §5.12: Merkle attestation composition. Documents how LocusKit
  and CorpusKit Merkle roots compose into unified snapshot attestations
  via GeniusLocusKit.createComposedSnapshot.
- §10.5 expunge: keyed-commitment provenance. Documents that expunge
  invalidates Merkle attestation roots and the provenance chain
  (old-root → audit-event → new-root) that proves erasure.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

### 2.0.0 -- 2026-09-06

Replaced stored-distillation bit semantics with the legacy flag boundary.
Documented spanIndexed and removed obsolete column-write instructions.

### 2.0.3 -- 2026-10-18

§18.2 says when the CI conformance workflow runs and what it runs (R-97).

### 2.0.4 -- 2026-10-22

§2.4.2's vague-bit invariants describe the two writers that remain, consolidation and fold-in; the removed one-constituent `foldIn` and its wrong §5.1 cite are gone; the vague level is set and the D8 cap enforced by the GeniusLocusKit cycle, and D10 counts distance rejections, not cap skips (K-367, R-258).

### 2.0.5 -- 2026-10-24

The §9 δ table drops `δ(rejected, mutate.confirm) = accepted`: a rejected row reaches only `tombstoned`, as §9.4, SUBSTRATELIB_SPEC and LOCUSKIT_SPEC already say (S-16).

### 2.0.6 -- 2026-10-25

Corrections, no rule changes. §9.3 drops `δ(accepted, expunge) = tombstoned` (S-3: an accepted row is never expunged while accepted) and calls the §10 table the verb table, not an adapter (S-47). §9.4 states `accepted`'s real exits. §9.9's `isLegalRowState` drops the `has_expunge_completed_flag` check that v0.36 removed from §9.5. §10.4 drops `rejected` from the withdraw sources (S-16). The §2.3 bit-27 row names `Drawer.sealed`. Line numbers are unchanged.

### 2.0.7 -- 2026-10-25

Correction, no rule change. §3.3 describes the Q-ID closure slot as both ports compute it: `FNV.hash16` of the sorted, `|`-joined P31/P279 ancestor closure over the pinned bundled graph, zero-extended to 32 bits. The weighted XOR, the depth-3 bound, the `qid_closure_cache` table and the SPARQL fetch are gone (S-112).

### 2.0.8 -- 2026-10-26

- §3.2, §3.7, §3.7.1, §13, §16.1 and the migration steps: the per-estate
  hyperplane families are derived from the uppercase estate UUID text and
  are not stored (decided 2026-05-20; LOCUSKIT_SPEC B-7c). Removed the
  `hyperplane_seeds` manifest key, the user-entropy PRNG and the bundle's
  seed copy; §13.3 records the cold-start mapping as a known gap.

### 2.0.9 -- 2026-10-26

- §2.4.2 and the bit table: removed a work-stage label from the heading and the bit-20 description. No contract change.

### 2.0.10 -- 2026-10-27

- §9.2, §9.3, §10.3, §10.5: the tables now name the edges both ports implement. §9.3 gains `δ(contested, expunge) = tombstoned` (a row that left `accepted` by `contest` is expunged from its new state, as S-3 and SUBSTRATELIB_SPEC § 5.2 state) and `δ(pending, mutate.automated_confirm) = accepted` (case 2, the §14.4 outcome capture). The §10.3 mutation kinds list `actuator_confirm`. §10.5 states the preconditions in place of "none beyond row existing". No contract change: the verbs already behave this way.

### 2.0.11 -- 2026-10-28

- §9.3: the revive-guard note points at LOCUSKIT_SPEC § 9, where the guard is specified; §6.2 of this document is the correlation matrix. Front matter: the date follows the latest entry, which 2.0.10 did not update. No contract change.

## 2.0.16 -- 2026-11-14

- 2026-11-14 — engineering-shas-s562 (S-562): the 13 EE-only commit ids in the docs/engineering guides are replaced by words naming the work (ARIA_INTERFACE_LANE_DECISIONS, FDC_ENCODER_COOKBOOK, GENIUSLOCUS_ENGINEERING_COOKBOOK, SUBSTRATE_PERFORMANCE_GATE) and their public twins match; no requirement, interface or spec section changes.

## 2.0.17 -- 2026-11-17

- 2026-11-16 — assoc-layout-docs (S-602): GENIUSLOCUS_ARCHITECTURE_SPEC 5.6 gives the association operational layout as the cookbook §2.4 and both ports read it (signal bits 0–11, decay bits 12–17, arity bits 18–19); the cookbook §19.3 and CLAIMS_LEDGER I-23 stop calling binary arity an I-23 limit (I-23 is the pairing algebra, §12.1). No code change.

## 2.1.0 -- 2026-12-09

- tynyynswslyzllwpsqokuxmzulkktowk: land tynyynswslyzllwpsqokuxmzulkktowk (zone/orc)
