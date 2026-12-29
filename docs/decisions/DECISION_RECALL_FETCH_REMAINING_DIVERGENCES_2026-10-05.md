---
version: 1.0.1
status: superseded
superseded_by: "Bob's ruling M-R1 B, 2026-10-12 (GENIUSLOCUSKIT_SPEC § Pool ceiling, 4.64.0): union-best recall scores every lane's proposals before the caps, up to the 65,536 ceiling, cap-cut rows included, in both ports. Superseded in part: the compute row set gives way; the Hamming cut on admissible rows still holds as the lane-admissibility rule kept on the pool load"
question: Under a frame that excludes some rows, should the Swift Hamming lane be cut after the frame's admissibility, and should both ports pick the cross-encoder pool from the same row set, so a filtered unionBest recall builds the same pool in both ports whatever lanes are live?
authors: MOOTx01 maintainers
date: 2026-10-05
relates_to:
  - docs/reference/GENIUSLOCUSKIT_SPEC.md (§ Plan, fetch; § Recall settings)
  - docs/decisions/DECISION_RECALL_FETCH_ADMISSIBILITY_ORDER_2026-10-04.md (accepted, option A: the lexical lane)
supersedes: none
context:
  - GENIUSLOCUSKIT_SPEC 4.55.0 (2026-10-05) aligned the lexical lane (ranked and cut after admissibility in both ports) and the question's withheld count (every lane's uncut ids, each once, in both ports).
  - Review round 1 (correctness and architecture reviews) named two fetch differences the accepted record does not cover.
---

**Superseded 2026-10-12 by Bob's ruling M-R1 B**: the compute rows this record set (both ports pick the pool from the capped lane lists' rows) gives way to the pool ceiling, under which union-best recall scores every lane's proposals before the caps, up to the 65,536 ceiling, cap-cut rows included (GENIUSLOCUSKIT_SPEC § Pool ceiling, 4.64.0). The admissibility rules recorded here still hold on the pool load. The record is kept as history.

# The Hamming cut and the compute row set under a filtering frame

## Context

Both ports now rank and cut the lexical lane on its admissible rows only. Two
differences remain, and either one changes a filtered recall's pool once the
lane it concerns is live:

1. **The Hamming lane.** Swift (`RecallFetch.swift`, step 6) sorts and cuts
   the Hamming list at frontierK before the frame decides; its frame-excluded
   rows drop at the pool, so the cut can hold fewer admissible rows. Rust
   (`recall_fetch.rs`, step 6) keeps the admissible vector rows before the cut.
   The `hamming` lane rank and the rows it supplies then differ by port.
2. **The compute row set.** Swift's compute stage reads the merged buffer: the
   capped lane lists. Rust's reads `f.sorted_ids`: every lane's ids before the
   caps, filtered per use by `drawer_index`. A row ranked beyond a lane's cut
   is a pool candidate in Rust and absent in Swift. With the pool at or below
   every level's BM25 cap and the lexical lane the only supplier this changes
   nothing; with other lanes live it can.

The Swift fetch already loads every lane's uncut ids through the frame (the
lane admissibility load), so option A below costs no extra read.

## Options

- **A. Rust's order for the Hamming lane, Swift's capped row set for the
  pool.** Swift drops the frame-excluded Hamming rows (from the admissibility
  load it already makes) before the frontierK cut; Rust builds its pool rows
  from the capped lane lists, as Swift does.
- **B. Rust's order and row set in both ports.** Swift drops the
  frame-excluded Hamming rows before the cut, and its compute stage reads every
  lane's uncut admissible ids (a larger buffer).
- **C. Keep both differences** and state them as each port's own.

## Recommendation

A: the Hamming change is the same rule the lexical lane now follows, and the
capped row set is the one the BM25 cap and the pool limits were sized for.
Swift is primary; the change is a fetch change of its own with a cross-port
fixture whose estate has a live Hamming lane. It should land before any
filtered-frame benchmark baseline is recorded.

## Status

Accepted, option A. Delivered in GENIUSLOCUSKIT_SPEC 4.63.0 (2026-10-05):
the Swift Hamming list drops the frame-excluded rows
from the lane admissibility load before its frontierK cut, and the Rust
compute rows are the capped lane lists' ids. Pinned by
`Tests/Conformance/recall_fetch_hamming_filtered_fixture.txt`
(`RecallFetchHammingTests.swift`, `recall_fetch_hamming_tests.rs`).

## Changelog

- 1.0.1 (2026-10-26): Team-process words reworded for publication (K-722). No contract change.
- 1.0.0 (2026-10-05): Accepted.
