---
title: "ADR-032: derived signals at the unit that owns them"
version: 0.4.0
status: accepted
date: 2026-10-20
description: "Five derived signals are placed, or re-placed, at the estate unit that owns their meaning: the LSA basis moves to the wing, PPMI returns as a wing lexicon table, NMF returns as topic vectors per chest with a model per room, the classification lattice gains a GLiClass scorer beside FDC, and the random-indexing float lane is measured at lower precision. For each the record says where it is stored, how it is computed on the fly, how drift is measured, what triggers a recompute, and what a bulk import does. No schema change; no row syncs; every aggregate obeys the sensitivity cohort rule."
---

# ADR-032: derived signals at the unit that owns them

## Status

Accepted and implemented in both ports, with the amendment and the open
items below. The governed specifications and interfaces (GeniusLocusKit,
CorpusKit, SynapseKit, SubstrateML, LatticeLib, EideticLib, CognitionKit and
ARIA MCP) describe the shipped contracts; where they and this record differ,
they govern.

- Item 1 (wing LSA), item 2 (wing lexicon), item 3 (room topics) and item 6
  (container centroids) are built. Their readers stay behind explicit shape
  keys or verbs; the default recall score is unchanged.
- Item 4 (GLiClass lattice scorer) is built and is activated per estate from
  its configuration. The per-drawer operational bit 30 that would mark a
  drawer as scored is not built.
- Item 5 (RI at lower precision) is built as optional int8/2048 and int8/512
  comparison profiles beside the fp32/2048 default. The measurement that
  decides between them has not run, and no command starts the profile
  rebuild yet.
- Not built: automatic container and topic routing, and the `routed`,
  `topic_routed` and `lexicon_expanded` recall presets. They are folded into
  the signal-setting work below.

### Amendment, 2026-09-28: signals can be switched off

The opening ruling that no signal is turned off is superseded. Each derived
signal has a per-estate on/off setting. A signal that is off is not computed
and its recall lane weight is 0. A signal that is on uses the lane weight set
for the current combination of signals that are on; defaults are fixed in
code and an estate can override them. A signal switched from off to on is
degraded until the records it has not yet covered are computed, and a bulk
import queues the computation of every signal that is on. Settings take
effect when the server restarts. Whether a signal's stored rows are kept or
removed while it is off is decided with that implementation.

### Amendment, 2026-10-20: the scorer runs in the mootai child

Item 4 placed the scorer's host on ADR-031's pattern, a worker child or an
inline host chosen when the binary is built. ADR-031 is superseded by
mootai-wire-in: every model a process runs, the GLiClass scorer included, runs
in the process's one `mootai serve` child (FACTEXTRACTIONKIT_SPEC § The mootai
child, MODELRUNTIMEKIT_SPEC § The model worker program), and no build chooses a
host. Item 4 and the rules below say so; what a process does with no child
installed is the governed specifications' to state.

## Context

The estate is a tree: wing, room, chest, drawer. Every derived signal today
is computed and stored per drawer, and the corpus-trained ones are trained
over the whole estate. That puts two costs in the wrong place:

- A basis trained over the estate is retrained over the estate when any
  part of it drifts, and every drawer is re-embedded. On the complete
  estate that is a whole-corpus pass for a change in one wing.
- Topic and lexicon signals that describe a container were stored as one
  vector per drawer, which is why they were expensive enough to retire
  (PPMI, NMF, 3.32.0) rather than kept for the domains that need them.

The ruling that opened this record (Bob, 2026-09-22): no signal is turned
off or thrown away because the default score does not read it today; a
signal may be needed for a domain the benchmarks do not cover, and the
cost of finding that out later is a full recompute. The question is only
whether each calculation has a better unit than the drawer.

Measured on the Rust complete estate, 2026-09-22 (185,480 drawers, 2 wings,
14 rooms, about 740 chests once re-binned):

| Lane | Unit today | Per unit | Stored | Score weight |
|---|---|---|---|---|
| BM25 | drawer | ~100 int rows | tens of MB | fused |
| Arctic spans | span | 384 B int8 | 665 MB | fused |
| LSA float | drawer, basis per estate | 256 B | 47 MB | 0 |
| RI float | drawer | 8 KB | 1.52 GB | 0 |
| RI binary | drawer | 32 B | 6 MB | 0 |
| Distilled binary | drawer | 32 B | 4.5 MB | 0 |

## Decision

### Rules that hold for every item

- **No schema change.** Every new row lands in a table that exists with
  the columns it has. Scope enters through the model id:
  `<model>/<scope node id>` in `corpus_provider_basis`,
  `corpus_provider_counts`, the term dictionary and payload tables,
  `corpus_provider_coverage`, `vector_generations` and `vectors`. A
  container vector is a `vectors` row of a new kind (3, `.container`)
  whose `item_id` is a node id. Container-level and scope-level state
  (running sums, dirtiness, baselines, scores) is a row in the queue
  checkpoint store keyed by node id or drawer id, the anomaly roster
  pattern. Flags use bits already reserved: drawer operational bit 30,
  the corpus index-state slots K=1, K=3 and K=4 that were reserved for
  exactly these families.
- **No sync.** ConvergenceKit replicates only tables a kit declares in a
  manifest; none of these rows is declared. A receiving device recomputes
  them from content under its own cohort rule (CONVERGENCEKIT pending,
  I-14). The reason is sensitivity: a derived row carries the cohort of
  the device that wrote it.
- **Sensitivity cohort.** Restricted and secret drawers (adjective
  sensitivity) contribute to no basis, lexicon, topic model or centroid;
  a container with fewer than three cohort members has no aggregate row.
  Their own per-drawer rows (vectors, lattice score) are written and read
  under their ceiling as today. This is the anomaly sweep's rule made the
  rule for every aggregate, one function (`aggregateCohort(scope:)`).
- **Deletion.** A tombstone or expunge removes the member from every
  aggregate it fed: subtracted from a centroid sum when its vectors still
  exist, otherwise the container is marked whole and recomputed from its
  live cohort; the wing lexicon is marked dirty (counts cannot be
  subtracted after content is zeroed); the room is marked owed a topic
  model; the drawer's lattice-score row is deleted. The expunge
  refused-sibling rule holds: only scrubbed members leave. A re-bin
  deletes the rows of retired chests and marks standing chests whole.
- **Dark code repurposed.** SubstrateML's `NMFAlternatingLeastSquares`,
  `NMFDoubleFrobeniusSquared` and `JacobiSVD` exist on both ports with
  no product caller since the families retired; they gain callers and
  are not rewritten. The retired per-drawer providers are gone and stay
  gone. The lattice scorer runs in the process's mootai child, as the
  fact extractor does. The only new kernel is PPMI.
- **Both ports, conformance-gated.** Every store, duty, kernel and
  verb change lands in Swift and Rust in the same change with a shared
  fixture.

### 1. The LSA basis moves to the wing

| Question | Answer |
|---|---|
| Storage, where | One provider instance per wing under `lsa-v1/<wing node id>`: basis parts in `corpus_provider_basis`, counts in `corpus_provider_counts`, coverage rows, kind-1 drawer vectors and a `vector_generations` row per scoped id. The per-drawer vector stays per drawer. |
| On the fly | A wing-scoped query is projected onto that wing's basis and searched in that scope. An unscoped query is projected onto each wing's basis and searched per scope, the nearest fused; or routed first by wing centroid (item 6). Nothing trains at query time. |
| Drift | Per wing: `vocab_size` of the wing's counts row against the wing's baseline row on `basis-checkpoints` (`{vocabulary, docCount, trainedAt}`); growth = ratio − 1. |
| Trigger and scope | ALPHA probe and daily THETA fire per wing when growth ≥ `basisDriftThreshold` (0.10) or the wing has no basis. Scope: that wing's cohort, its shadow generation, its publish. The unconditional daily estate retrain retires. `moot_reindex scope:<wing>` is the manual trigger. |
| Bulk import | The tail runs a dense-only, wing-scoped retrain for every wing the import wrote to (the import is what lights dense recall); the receipt names them. BM25 rows are never rewritten by a basis retrain on either port. |
| Migration | One upgrade step re-scopes an estate-wide basis into per-wing bases and reclaims the estate-wide rows; idempotent; no format bump. |

### 2. PPMI returns as a wing lexicon table

| Question | Answer |
|---|---|
| Storage, where | Under `ppmi-v1/<wing node id>`: the co-occurrence counts blob (pairs within ±4 terms, term totals) in `corpus_provider_counts`; one payload row per term in `corpus_provider_term_payload` holding its top-32 neighbours as `(term id, ppmi × 1000 as int16)`; dictionary slot K=1. |
| On the fly | Query expansion when a recall shape sets `expand:lexicon = k`: each query term's top-k wing neighbours join the BM25 query with weight ppmi / max. Off by default. The lexicon also supplies the wing basis's vocabulary. Nothing else reads it at query time. |
| Drift | The same per-wing vocabulary growth as item 1, plus a dirty mark from any deletion. |
| Trigger and scope | Counts are folded on every capture, import and rewrite in the write transaction (cheap, bounded by the wing vocabulary). The PPMI rows are rebuilt by the `wingLexicon` duty for a wing that is dirty or drifted, one pass over the counts (`SubstrateML.PPMI`). Scope: one wing. |
| Bulk import | Counts fold during the import; the tail rebuilds the lexicons of the touched wings (one count pass each) and the receipt names them. |

### 3. NMF returns as topic vectors per chest, a model per room

| Question | Answer |
|---|---|
| Storage, where | Under `nmf-v1/<room node id>`: the topic-by-term factor (k = 32, int8 with per-topic scale) as basis parts in `corpus_provider_basis`; one kind-3 `vectors` row per chest (`item_id` = chest node id, dim 32, float32, 128 B) and one for the room; index-state slot K=3. |
| On the fly | A query's topic vector is its term counts folded through the room factor (one sparse product); compared to chest vectors for routing (`route:topic`) and for the lattice view's labels (top terms of a chest's top topics). No per-drawer topic vector. |
| Drift | Per room: membership delta since the model (captures plus removals over cohort size) from the census; a re-bin is a delta of one. |
| Trigger and scope | The `roomTopics` duty pays one room per batch when: the room has no model; a re-bin happened; the delta ≥ 10%. Scope: one room and its chests. Never at capture. |
| Bulk import | Not computed in the tail (iterative, expensive); the receipt lists the rooms owed and the next cycle pays them. `topics: "now"` on the import verb pays them in the tail. |

### 4. The classification lattice gains a GLiClass scorer

| Question | Answer |
|---|---|
| Storage, where | The FDC code stays on the drawer (`udcCode`), written at capture as today. The scorer's result is a row on `lattice-scorer-checkpoints` keyed by drawer id: `{code, confidence, alternates[≤4], model, modelVersion, contentVersion}`; drawer bit 30 `latticeScored` marks it present. Index-state slot K=4 marks the scorer active. |
| On the fly | Nothing at capture: FDC remains deterministic and on device. The scorer runs as the `latticeScore` duty (debt = live drawers without bit 30 while the `lattice_scorer` preference is on), in the process's mootai child on both ports, model GLiClass edge, label set = the lattice codes at a depth as dot-notation labels. `moot_reclassify_fdc mode:scorer apply:true threshold:0.85` writes the scorer's code where it disagrees with confidence, with an audit reason naming the model. |
| Drift | None: a fixed model. A scorer model version change clears bit 30 estate-wide, like an encoder change. |
| Trigger and scope | Capture and content rewrite clear bit 30; the duty scores the debt in batches of 32. Scope: one drawer at a time. Off by default. |
| Bulk import | Not in the tail; the duty pays after the import like the fact lane, under the same switch discipline (`FACTS`-style env for the harness, the preference for users). |
| Deletion, sensitivity | Expunge deletes the row. Scoring runs on device, in the process's mootai child, so restricted content may be scored; the row is read only under the drawer's ceiling. |

### 5. RI float at lower precision

| Question | Answer |
|---|---|
| Storage, where | Today 2,048 float32 per drawer (8 KB, 1.52 GB on the complete estate). Candidates: int8 with per-row `scale` (2 KB), and 512 dimensions int8 (512 B), in the columns that exist (`payload`, `scale`, `dim`), under a new model version string. |
| On the fly | Unchanged: the reader dequantises on compare. |
| Drift, trigger, import | Unchanged from the lane as it stands. |
| Measurement | On a copy of a stashed estate, re-encode the lane at each candidate, run the same recall set against the copy and the original on the dense-forward and Hamming shapes, record the relative change in hit@10 and MRR and the bytes saved. The ruling follows the measurement; adoption lands as a format capsule that re-encodes rows in place. |

### 6. Supporting: container centroids

Every per-item lane gets one centroid per chest, room and wing in its own
space, as kind-3 rows: a running sum per container on
`centroid-checkpoints` folded by the span-encode duty as members are
encoded, the centroid row rewritten per batch; removals subtract or mark
the container whole; re-bin retires and rebuilds; room and wing centroids
are count-weighted means of their children. Reader: the routing stage
(`route:container = n`: top-n chests by span centroid before the lexical
lane, off by default) and the lattice view. Bulk import: folded during the
span lane, no extra pass.

## Consequences

- No lane is removed. Every lane the artifacts carry stays available to a
  recall shape that asks for it.
- The expensive recomputation scales with the part of the estate that
  moved (a wing, a room), not the estate.
- The default recall score is untouched; every new reader is behind a
  shape key at zero or a preference at off, so the published numbers
  stand and each change is measured as an arm against them.
- The five questions become the template for any future derived signal.

## Order of work

After the benchmark numbers are published and the Codex fact-extractor
exploration has reported. Within the record: 5 (a measurement, no product
code), then 1 with 6 (they share the scoped generation and the span-duty
fold), then 2 and 3 together (they share the wing and room counting and
the duty plumbing), then 4.

## Changelog

### 0.4.0 -- 2026-10-20

Amendment: the lattice scorer runs in the process's mootai child, as every
model does (mootai-wire-in). ADR-031, which item 4 named as the scorer's host
pattern, is superseded; item 4 and the rules no longer cite it.

### 0.3.0 -- 2026-09-28

Status is accepted and implemented, with what is built and what is not listed. Amendment: derived signals can be switched off per estate, superseding the opening ruling that no signal is turned off.

### 0.2.1 -- 2026-09-28

The retired pending reference drafts are no longer named; the decision text is unchanged.

### 0.2.0 -- 2026-09-22

The five questions answered for every item; the cross-cutting rules (no
schema change, no sync, the sensitivity cohort, deletion, dark code
repurposed) stated; item 6 (container centroids) added as the supporting
structure; the affected code counted and the pending specification and
interface drafts written.

### 0.1.0 -- 2026-09-22

Opened from Bob's ruling of 2026-09-22. Items named, the five questions
each must answer set, the measured lane table recorded.
