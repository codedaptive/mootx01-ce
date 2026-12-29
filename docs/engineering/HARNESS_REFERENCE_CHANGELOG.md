# HARNESS_REFERENCE changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from HARNESS_REFERENCE.md on 2026-12-09

### 1.7.6 -- 2026-11-03

The KGFact acceptance runbook (§11) states how the compare script is found
(S-272, K-797). Both ports and `make kgf-acceptance` take
`KGF_ACCEPTANCE_COMPARE` (make: `KGF_COMPARE`) when given, else the model
lab's `extractor/acceptance_compare.py`. There is no bundle-relative default.
The port runs the compare before its own checks, not as its last step. The
variables table gains `KGF_MODEL_LAB`, and the run says when make skips the
standalone compare. Check 8 names the Core AI venv's Python by role, not by a
home-directory path. No contract change.

### 1.7.5 -- 2026-10-24

§11 check 8 and the 1.7.0 entry name the near-tie script's lab by role, not by its
repository name (S-17). No contract change.

### 1.7.4 -- 2026-10-18

The CI conformance workflow landed (R-97).
- §0 and §10: the known-gap note is replaced by what the workflow runs
  and when.
- §5 step 11: a new primitive needs no workflow edit; the vector glob
  picks its file up.

### 1.7.3 -- 2026-10-18

Restated against the code; no contract change.
- §0: the Merkle/commitment digest is named as the one harness-local
  operation (no shipped substrate implementation); the per-vector case
  count is no longer given as 32 (it ranges from 6 to 40; each vector
  file's `cases` array carries it); drift is caught by `make harness-validate-vectors`, not CI.
- §10: the CI line is replaced by what each make target runs and the
  known gap that no CI workflow runs the vector matrix.

### 1.7.2 -- 2026-10-18

Restated against the code; no contract change.
- §2.0: `merkle_commitment` row now names the harness-local spike files
  with full repository paths; preamble notes the exception.
- §2.1 `merkle_commitment`: the reference code is harness-local
  (`MerkleCommitmentSpike.swift`, `merkle_commitment_spike.rs`), not a
  SubstrateKernel module; types and Rust function names corrected. The
  SubstrateLib production twin is named, with its byte-level relation to
  the spike: leaf, interior, and tombstone preimages match; the
  keyed-commitment preimage and the `keyVersion` type differ, so the
  vector's keyed-commitment cases are not reproducible through the
  production `commit`. CRC `0x2476cee9` confirmed against the vector file.
- §2.3 `hamming_nn` (§8.2): Swift and Rust signatures now include the
  `blocks` parameter and the `HammingNNHit` return type; the algorithm is
  a bounded max-heap, not a sorted ladder. It is not called by any
  product path (only the validation harness); the 604 µs figure belongs
  to `SimdKernel`'s top-K, not to this function.
- §6.2 SubstrateKernel: contents and dependencies restated. SimHash, the
  Fingerprint256 ops, the combinators, and HLCGenerator are SubstrateTypes;
  `BitField` lists Hamming distance. AuditGate is SubstrateLib and runs
  three gates in order (recorded event name, vocabulary and value, basis);
  the event content ID that serves as the audit-event seal is
  SubstrateLib and hashes the recorded event name, NUL-terminated. The
  package also depends on IntellectusLib; the `hamming_nn`
  cross-reference is corrected to §2.3.
- §6.3 SubstrateML: the dependency rule adds ContextDistillLib and
  IntellectusLib (Package.swift and rust/Cargo.toml), and lists the
  manifests that depend on SubstrateML in each port, under `packages/`
  and outside it (speedtest benches, validation harness, validation-app).
- §2.1 merkle: `MerkleDomain` is named as the Rust spike's domain-tag
  type (the Swift spike declares its own `DomainTag`); the byte-identity
  claim is stated for the vector's ASCII inputs, since Swift production
  sorts model IDs by String order and the spike by UTF-8 bytes.
- §2.3 `hamming_nn`: the 604 µs figure is the Swift `SimdKernel`
  measurement; the Rust `SimdKernel` sits behind `simd-nightly` and was
  not measured.

### 1.7.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 1.7.0 -- 2026-10-04
§11 check 8: the near-tie tolerance is part of the contract, `NEAR_TIE_GAP` = 0.1 (the selector lab's near-tie script `tiny_near_tie.py`), recorded beside the near-tie pass rule.

### 1.6.0 -- 2026-10-04
§11: the in-repo checks read the compare's near-tie entries and run after it; the Rust lane checks against the candle
reference; the replay of recorded port directories.

### 1.5.0 -- 2026-10-04
§11: the compare's near-tie rule (check 8; gaps measured on the reference Tiny asset with the Core AI venv as
`PYTHON`), the classifier worker's footprint log and its share of the span peak, and worker children told apart by
subcommand.

### 1.4.0 -- 2026-10-03
§11: a new check, every product raw output ends at its first complete JSON object (the stop rule on the real
engine); a drawer the `capture` verb refuses is recorded as the estate's `LocusKitError.invalidContent`, with the
verb's wrapper under `wrapped_by`.

### 1.3.1 -- 2026-10-03
§11: the router check follows the routing rule (differences inside 1 byte), unrouted entries are counted apart, the Tiny
footprint check and `KGF_ACCEPTANCE_SEGMENTS`, and the Swift lane's home isolation.

### 1.3.0 -- 2026-10-03
Added §11, the runbook of the KGFact acceptance harness: the two ports'
tests, their variables, `make kgf-acceptance`, the checks, the Tiny worker
footprint log and the CHOSEN re-run.

### 1.2.0 -- 2026-08-20
Added `qid_adjacency` as the 31st conformance-gated primitive at CRC
`0x47efbb97`: the Q-ID (Wikidata graph) half of cookbook §8.3
lattice distance (`WikidataGraphDistance`: depth-4 BFS,
1 − exp(−len/3) normalization, null-Q-ID/unreachable → 1.0), ruled
canonical 2026-08-20 with the S8 QueryLatticeAnchor wave. Cases carry
their own adjacency graphs, so the vectors gate the math independent
of the vendored QIDClosure artifact (which stays provenance-stamped
in LatticeLib). Tier 2 grows to 10 ops.

### 1.1.0 -- 2026-08-20
Added `jaccard` as the 30th conformance-gated primitive at CRC
`0x2fe8941e` (cookbook §8.21, W2.5 Track M1 activation: the
fingerprint set-overlap metric behind SynapseKit's
`BinaryMetric.jaccard`). Tier 1 grows to 10 ops; §0/§2 counts and
the §2.0 package map updated. Vector file `vectors/jaccard.json`
(34 cases: 32 seeded pairs cycling identical/complement/subset/
independent, plus two fixed empty-union edge cases).

### 1.0.2 -- 2026-06-20
Added `merkle_commitment` as the 29th conformance-gated primitive
at CRC `0x2476cee9`. The entry records the content-integrity
extension, the SubstrateKernel Swift/Rust byte-contract APIs, the
SubstrateTypes digest wrappers, and the canonical vector file.
Closed the four remaining catalog-only §2 entries for
`association_rule_mining`, `formal_concept_analysis`, `sampling`,
and `shingle_similarity`; this reference now indexes all 29 gated
primitives.

### 1.0.1 -- 2026-06-14
Reconciled the gated-primitive count against ground truth: the harness now gates 28 primitives (per `primitive-catalog.md` and both Swift/Rust harness registries), not 24. The §0 TL;DR, §2 header, §2.4, §5, and §7 count claims were updated; this reference indexes 24 in full, with four newly promoted primitives (`association_rule_mining`, `formal_concept_analysis`, `sampling`, `shingle_similarity`) gated but their per-primitive §2.x entries pending (§5 step 9). `primitive-catalog.md` is named as the authoritative count of record.

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

## 1.8.0 -- 2026-12-09

- tynyynswslyzllwpsqokuxmzulkktowk: land tynyynswslyzllwpsqokuxmzulkktowk (zone/orc)
