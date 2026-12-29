---
version: 1.0.1
status: superseded
superseded_by: "Bob's ruling M-R1 B, 2026-10-12 (GENIUSLOCUSKIT_SPEC § Pool ceiling, 4.64.0): union-best recall scores every lane's proposals before the caps, up to the 65,536 ceiling, cap-cut rows included, in both ports"
question: Should the three remaining per-port differences in the union-best fetch's row set (Lane B duplicates, graph ranks under a frame, Swift's buffer capacity) be aligned before any filtered-frame or Rust baseline is recorded?
authors: MOOTx01 maintainers
date: 2026-10-05
relates_to:
  - docs/reference/GENIUSLOCUSKIT_SPEC.md (§ Plan, fetch, 4.63.1)
  - docs/decisions/DECISION_RECALL_FETCH_REMAINING_DIVERGENCES_2026-10-05.md (accepted, option A)
  - docs/decisions/DECISION_RECALL_FETCH_ADMISSIBILITY_ORDER_2026-10-04.md (accepted, option A)
supersedes: none
context:
  - GENIUSLOCUSKIT_SPEC 4.63.0 (2026-10-05) aligned the Hamming cut (after the frame) and the compute rows (the capped lane lists) in both ports.
  - a design review and an architecture review named three differences that remain; the SPEC states them as limits.
---

**Superseded 2026-10-12 by Bob's ruling M-R1 B**: the row-set limit this record set (the compute rows are the capped lane lists; Swift's buffer holds the sum of the capped lists) gives way to the pool ceiling, under which union-best recall scores every lane's proposals before the caps, up to the 65,536 ceiling, cap-cut rows included (GENIUSLOCUSKIT_SPEC § Pool ceiling, 4.64.0). The admissibility rules recorded here still hold on the pool load. The record is kept as history.

# The union-best row set: the three remaining per-port limits

## Context

Both ports now rank and cut the lexical and Hamming lanes on admissible rows
and build the compute rows from the capped lane lists. Three differences
remain. Each changes a pool once the case it names occurs:

1. **Lane B duplicates.** Swift appends the structural fingerprint lane (Lane B)
   to the Hamming list without a dedupe (`RecallFetch.swift`, step 3): a row both
   lanes list takes two places in the frontierK cut, and its `hamming` rank is
   the later one. Rust merges by id at the higher score (`recall_fetch.rs`,
   step 3). Lane B is dark until an estate holds structural fingerprints, so a
   fielded estate reaches this.
2. **Graph ranks under a frame.** Swift ranks only the tunnel neighbours the
   frame admits (`graphHits`); Rust ranks every neighbour it found
   (`graph_score_map`), so a frame-excluded neighbour before an admissible one
   shifts the admissible one's `graph` rank, which the legacy pick reads.
3. **Swift buffer capacity.** Swift's merged buffer holds frontierK × 4 + the
   BM25 cap + 10 rows and drops a merge beyond it, in lane merge order (locus,
   graph, BM25, Hamming, dense). The graph lane alone may supply 512 rows. Rust's
   row set has no bound.

A fourth point is noted, not proposed for change here: the filtered Hamming
lane is the 4 × frontierK nearest rows with the excluded ones dropped, not a
search scoped by the frame, so under a narrow frame it can supply few rows in
both ports alike.

## Options

- **A. Align each to the rule already ruled twice.** Swift merges Lane B by id
  at the higher score (Rust's); Rust ranks only the admissible graph neighbours
  (Swift's, the "an excluded row holds no rank" rule); Swift's buffer is sized
  to the sum of the lane caps so nothing is dropped (Rust's no-drop row set).
  One fetch change, both ports, with a cross-port fixture that has Lane B live
  and a tunnel to an excluded row.
- **B. Align Lane B and graph ranks only;** keep Swift's capacity as a stated
  bound.
- **C. Keep all three** as stated per-port limits.

## Recommendation

A (architecture review). The Lane B append is a defect, not a port preference; the graph
rank follows the admissibility rule both prior records chose; a silent drop
decided by merge order makes the pool depend on lane order. It should land
before any filtered-frame or Rust baseline is recorded.

## Status

Accepted, option A. Implemented in both ports. Only the admitted neighbours hold a
graph rank, ranked densely in discovery order in both ports. Swift's `graphHits`
had taken the order of its frame-matched load, a frame sort over a Set that is
undefined under `byRoomAsc` without a name filter; discovery order is defined
under every ordering (review recommendation). The order choice awaits its
own ruling. The rules are stated in GENIUSLOCUSKIT_SPEC 4.65.1 § Plan, fetch.

## Changelog

- 1.0.1 (2026-10-26): Team-process words reworded for publication (K-722). No contract change.
- 1.0.0 (2026-10-05): Accepted.
