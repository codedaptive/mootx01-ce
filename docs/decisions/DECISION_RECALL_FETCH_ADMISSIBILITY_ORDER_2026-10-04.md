---
version: 1.0.1
status: accepted
question: Should the two ports rank and cut the lexical lane before or after the frame's admissibility filter, so a filtered unionBest recall builds the same candidate pool in both?
authors: MOOTx01 maintainers
date: 2026-10-04
relates_to:
  - docs/reference/GENIUSLOCUSKIT_SPEC.md (§ the union-best fetch, § Recall settings)
  - docs/reference/ARIA_MCP_SPEC.md (§ 8.5.1 recall settings)
supersedes: none
context:
  - The recall effort setting made the cross-encoder pool pick read the same lanes in both ports; parity holds on an unfiltered frame.
  - Under a frame that excludes some lexical hits the ports still differ, because their fetches order ranking and admissibility differently.
---

# Lexical ranking and the frame's admissibility: one order for both ports

## Context

The union-best fetch reads the lexical lane 1000 deep, ranks it, and cuts it
at the BM25 list cap (frontierK at recall effort low; 128, 256 or 512 above).

- **Swift** (`RecallFetch.swift`): ranks and cuts every lexical hit, then
  loads the pool through the frame; an inadmissible row holds a lexical rank
  and a place in the cut list, and drops out at the pool.
- **Rust** (`recall_fetch.rs`): loads every lane's ids through the frame
  first, keeps the admissible lexical hits, then ranks and cuts them; "a
  frame-excluded row may not steal a lane rank".

GENIUSLOCUSKIT_SPEC records the two pool-load orders as each port's own. With
the candidate pick reading the `bm25` lane rank (legacy) and the BM25 list cap
deciding which rows enter the buffer (both picks), the two orders give
different pools on a filtered frame. The recall effort setting asks
for the same pool in both ports; that change fixed the lane set and the
lexical-rank source and left the fetch order, which changes every filtered
unionBest result in one port, to this record.

## Options

- **A. Rust's order in both ports**: rank after admissibility. A filtered
  frame's cut holds only admissible rows, so a scoped question keeps more of
  its own rows; the Swift fetch must load the lexical ids through the frame
  before the cut (a larger pool load on a wide frame).
- **B. Swift's order in both ports**: rank before admissibility. Keeps the
  Swift read counts; the Rust fetch loads the pool after the cut, and a
  filtered frame's cut can be filled with rows the frame then drops.

## Recommendation

A: it is the order the Rust port states as a rule, and it is the one that
keeps a filtered question's own rows in the cut, which is where the
candidate-pick study found the absent references (a BM25 supply cutoff).
Swift is primary, so this needs a ruling before either port moves; the
change is a fetch change of its own with a cross-port filtered-frame
fixture.

## Status

Accepted: option A. The Swift fetch loads the lexical ids through the
frame before the rank and the cut, as Rust does; GENIUSLOCUSKIT_SPEC 4.55.0
(§ Plan, fetch; § Recall settings) and GENIUSLOCUSKIT_INTERFACE 4.50.0 state
the one order, and the shared fixture
`packages/kits/GeniusLocusKit/Tests/Conformance/recall_fetch_filtered_frame_fixture.txt`
pins it in both ports.

## Changelog

- 1.0.1 (2026-10-26): Team-process words reworded for publication (K-722). No contract change.
- 1.0.0 (2026-10-04): Accepted.
