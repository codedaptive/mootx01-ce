---
status: proposed
question: Which of the computations chests make cheaper or sharper land before the 1.1 benchmark, and how does each stay comparable against the same artifacts?
authors: MOOTx01 maintainers
date: 2026-09-18
relates_to:
  - docs/decisions/ADR-026-chests-bounded-rooms-and-incremental-cohesion.md
  - docs/reference/LOCUSKIT_SPEC.md
  - docs/reference/LOCUSKIT_INTERFACE.md
  - docs/reference/GENIUSLOCUSKIT_SPEC.md
  - docs/reference/GENIUSLOCUSKIT_INTERFACE.md
  - docs/reference/NEURONKIT_SPEC.md
  - docs/reference/NEURONKIT_INTERFACE.md
supersedes: none
context:
  - ADR-026 landed chests on both ports on 2026-09-18 and listed the computations they open up; this record picks the three worth having before the benchmark measures and defers the rest to 1.2.
  - The triage rule (Bob, 2026-09-18): a change that only makes the system faster with no answer change goes in without comparison; a change that alters an answer must be small, switchable and computed at use, so one artifact set measures it on and off.
---

# ADR-027: Chest leverage: Merkle per chest, chest-mate contradiction candidates, chest-aware recall diversity

## Summary

Three computations move from the room to the chest. The room Merkle root
becomes a fold over per-chest roots, so a write rehashes one chest instead of
the room; pure speed, no answer changes. The contradiction hunt gains a third
candidate lane, a probe's chest-mates, behind an estate preference. Recall's
diversity rerank gains a chest-membership term ahead of its pairwise shingle
term, behind an estate preference. Both preferences default off for the
benchmark's A arm and are switched on for its B arm against the same
artifacts. Everything else on ADR-026's "opens up later" list stays deferred
to 1.2.

## What this decides

### D1. Merkle root per chest

- A chest node carries its own `merkle_root` (the column every node already
  has). It is the interior hash over the chest's live drawers, the same leaf
  rule the room used.
- The room root is the interior hash over its children's roots: its chests,
  plus a leaf set for drawers filed directly on the room (a room never
  re-binned has no chests and hashes its drawers as today). This is the same
  shape as the wing over rooms and the estate over wings.
- The rollup after a write hashes the drawer's chest, then folds the room,
  wing and estate roots as before. A re-bin rehashes every chest it produced
  and folds the room once.
- Roots are recomputed from data; no migration, no switch, no comparison. An
  estate's root value changes once, at the first rollup after this lands,
  which is what a root does when the tree gains a level.

### D2. Chest-mate contradiction candidates

- The hunt's candidate pass today mines pairs by vector proximity from a
  window of the newest probes (two lanes: drawer-keyed and chunk-keyed
  vectors). A third lane pairs each probe with the drawers in its own
  container (its chest, or the room when the room holds it directly): two
  drawers in one chest already share content, which is where value
  divergence and negation contradictions sit.
- Bounded: a container is at most 500 drawers, so the lane adds at most
  `probeLimit × 500` pairs before the canonical-pair deduplication, and the
  tiered search's caps apply unchanged after it.
- Behind estate preference `chest_contradiction_candidates`, values `on` /
  `off`, default `off`. Off is byte-for-byte today's pass.

### D3. Chest-aware recall diversity

- The MMR rerank on the hybrid-recall page and the union-best deduplication
  compute a pairwise shingle similarity between candidates to spread the
  page. With chests, two candidates sharing a container are the same topic
  by construction. The similarity term becomes: shared container first
  (a fixed similarity of 1.0 for the pair), the shingle term otherwise.
- Cheaper (a container compare is an id compare; the shingle compare is
  skipped for every same-container pair) and sharper (the page spreads
  across topics, not across near-restatements of one).
- Behind estate preference `chest_recall_diversity`, values `on` / `off`,
  default `off`. Off is byte-for-byte today's rerank.
- **Query-time override.** The preference is the default for an unadorned
  call. A recall call may carry the interface-level modifier
  `chest_diversity` (`on` / `off`), stripped at the doorway before the verb
  runs and applied to that call only, like the other global modifiers. One
  query, one list: the benchmark measures the A arm and the B arm as two
  calls against one artifact set, each timed on its own, with no
  re-provision between them. A dual payload (both lists from one call) was
  considered and rejected: no client asks for it, and it would make the
  measured latency pay for both reranks.

### D4. Deferred to 1.2

Node motion between chests, consolidation and dedup walks per chest, the
recall prefilter fold per chest, and the chest vector (ADR-026, "What chests
open up later"). The fold and the vector are stored and answer-changing, so
comparing them needs two artifact sets; the other two are lens quality with
no benchmark input.

## Affected code

Counted 2026-09-18 with `rg`, tests excluded. Both ports in the same
change.

| symbol | Swift | Rust | change |
|---|---|---|---|
| `computeRoomMerkleRoot` / `compute_room_merkle_root` | `MerkleRollup.swift` | `merkle_rollup.rs` | hashes the room's direct drawers as leaves and folds its chests' roots; a new `computeChestMerkleRoot` / `compute_chest_merkle_root` hashes one chest |
| `rollupMerkleRoots(roomNodeId:)` / `rollup_merkle_roots` | `MerkleRollup.swift` | `merkle_rollup.rs` | takes the drawer's container; hashes the chest first when the parent is a chest |
| `rollupRoomsForDrawers` / `rollup_rooms_for_drawers` | `MerkleRollup.swift` | `merkle_rollup.rs` | groups by container, not room |
| `recomputeAllMerkleRoots` / `recompute_all_merkle_roots` | `MerkleRollup.swift` | `merkle_rollup.rs` | per room: chests first, then the room fold |
| `Estate.rebinRoom` / `rebin_room` | `EstateVerbs.swift` | `estate_verbs.rs` | no change; the next rollup rehashes the produced chests (the re-bin marker event drives it) |
| `contradictionCandidatePairs` / `contradiction_candidate_pairs` | `ContradictionHunt.swift` | `coordinator.rs` | lane 3 behind the preference |
| `HybridRecallEngine` MMR `pairSimilarity` | `HybridRecall.swift` | `hybrid_recall.rs` | container term first behind the preference; the engine takes the container id per candidate (`Drawer.parentNodeId` is already on the row) |
| `RecallDirector.unionBest` MMR dedup | `RecallDirector.swift` | `recall_director.rs` | same term, same preference |
| `EstatePreferenceKey` | `EstatePreference.swift` | `estate_preference.rs` | two keys, `on`/`off`, default `off` |
| `moot_help` / preference catalog | ARIA docs | | the two keys documented like `contradiction_sweep` |

Substrate units: none new. The Merkle leaf and interior hashes exist
(`MerkleHash`); the shingle similarity exists; the container id is a column.

## Consequences

- One rollup after landing changes every room root once. Sync compares
  roots to find what changed; every replica changes the same way at its own
  first rollup, so the comparison is noisy for one cycle and exact after.
- The benchmark measures each preference on and off against one artifact
  set. On the contradiction lane the measured number is the contradiction
  lane's; on diversity it is hit@10 and mrr.
- Neither preference is stored in an artifact; both are read at use.

## Changelog

- 2026-09-18 v0.1: proposed, from the triage of 2026-09-18 (three now, four deferred).
- 2026-09-18 v0.2: D3 gains the per-call `chest_diversity` modifier over the preference (Bob); one query, one list.
