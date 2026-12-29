---
title: Signal Schedule Specification
version: 1.0.1
status: draft
date: 2026-12-10
description: When each derived signal is computed and paid, on which of the four paths (creation, resident cadence, import or reindex, dreaming, drain finisher), under which name in the duty queue, the drain status and the estate tables.
spec_type: protocol
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/GENIUSLOCUSKIT_SPEC.md (§ DUTY_LIFECYCLE; the duty queue and the drain lanes)
  - docs/reference/GENIUSLOCUSKIT_INTERFACE.md (drainStatuses / drain_statuses; the duty kinds)
  - docs/reference/CORPUSKIT_SPEC.md (the basis, lexicon and topic stores)
  - docs/decisions/ADR-032-derived-signals-at-the-unit-that-owns-them.md (placement of each signal)
---

# Signal Schedule Specification

One row per signal, one name per thing. The technical name is the algorithm;
the duty name is the queue stream (`duty-<name>`); the lane name is what
`moot_drain_status` and `moot_estate_status` report. The estate table is where
the result lives. The four paths are the only ways a signal is computed.

## § 1: Names

| Signal (technical name) | Duty name | Lane name | Estate rows |
|---|---|---|---|
| Dense span embeddings, from the active encoder | `span-encode` | `span_encode` | the span index and the vectors file |
| Fact vectors, the subject and body halves of each KG fact | paid inside `span-encode` | `facts.vectors` | vectors keyed by fact id |
| LSA basis with RI (latent semantic analysis; random indexing terms) | `retrain-basis` | `retrain_basis` | `corpus_provider_basis` (`lsa-v1`, `random-indexing-v1`), term dictionary and payload |
| PPMI wing lexicon (positive pointwise mutual information) | `wing-lexicon` | `wing_lexicon` | `corpus_wing_lexicon_payload` |
| NMF room topics (non-negative matrix factorization; a model per room, topic vectors per chest) | `room-topics` | `room_topics` | room topic model rows; the `p05-container-centroids` checkpoints carry the centroid by-product |
| Container centroids, the container vector of kind 3 | paid inside `span-encode` and by the sweep | none | `vectors`, item id is a node id |
| Lattice score (LatticeLib cohesion and anomaly scoring) | `lattice-score` | `lattice_score` | drawer lattice-score rows |
| Anomaly sweep, container cohesion scoring | `anomaly-sweep` | none | checkpoint rows |
| Chest re-bin | `chest-rebin` | none | room placement |
| Fact extraction (the KG fact extractor; not finished) | `fact-extraction` | `fact_extraction` | `kg_facts` |

The `retrain_basis`, `wing_lexicon`, `room_topics` and `lattice_score` lanes
render while a Corpus is registered; none gates the encode barrier.

## § 2: Paths

- **Realtime at creation.** The capture itself: the corpus encode of the new
  drawer (the `encode` stream). No derived signal is computed at creation.
- **Resident cadence.** The resident daemon's signal tick enqueues every
  resident duty the estate owes (`DutyKind.residentDuties`: span-encode,
  subject-backfill, fact-extraction, wing-lexicon, lattice-score, room-topics,
  chest-rebin, anomaly-sweep) and pays them through the queue.
- **Batch on import or reindex.** `rebuildDerivedSignals` /
  `rebuild_derived_signals` over the touched wings: the LSA basis, the PPMI
  wing lexicon and, when asked or owed, the NMF room topics. The maintenance
  report names the wings and rooms rebuilt.
- **Dreaming.** `mootx01 dream`, the one-shot coordinator: the due REM cycles
  first, then one bounded batch each of fact-extraction and lattice-score, then
  of subject-backfill, chest-rebin, anomaly-sweep, wing-lexicon and room-topics,
  with span-encode last, in both ports; the dreaming theta hook requests the
  basis retrain.
- **Drain finisher.** `mootx01 drain`: settles the encode queue, reclaims any
  duty job a dead process left claimed, then settles span-encode,
  subject-backfill, chest-rebin, anomaly-sweep, fact-extraction, wing-lexicon,
  room-topics and lattice-score to zero debt, then pays the basis retrain when
  one is owed.

## § 3: Schedule

`built` means the path computes it today; `not required` means the signal is
not computed on that path by design; `unbuilt` means the path should and does
not.

| Signal | Creation | Resident cadence | Import or reindex | Dreaming | Drain finisher |
|---|---|---|---|---|---|
| Dense span embeddings | not required | built | built | built | built |
| Fact vectors | not required | built, inside span-encode | built, by the upgrade | built, inside span-encode | built, inside span-encode |
| LSA basis with RI | not required | not required, requested by dreaming | built | built | built |
| PPMI wing lexicon | not required | built | built | built | built |
| NMF room topics | not required | built | built | built | built |
| Lattice score | not required | built | not required | built | built |
| Fact extraction | not required | built, preference off by default | not required | built | built, the extractor itself unfinished |

## § 4: Known gaps

- The fact extractor is not finished; every drain-plumbing artifact runs with
  the `fact_extraction` preference off until it is.
