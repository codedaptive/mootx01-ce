// recall_fetch_hamming_tests.rs — the union-best fetch's Hamming cut and the
// compute stage's row set under a filtering frame (the row set follows GENIUSLOCUSKIT_SPEC § Pool ceiling
// under Bob's ruling M-R1 B, 2026-10-12).
//
// - Both ports cut the Hamming lane at frontier_k on the rows the frame admits:
//   a frame-excluded row holds no `hamming` rank and no place in the cut.
// - Both ports build the compute stage's rows (the pool the cross-encoder
//   picks from, the fills, the hits) from every lane's proposals before the
//   caps: a row ranked beyond a lane's cut is a pool row with no lane rank.
// - The cross-port fixture Tests/Conformance/recall_fetch_hamming_filtered_fixture.txt
//   pins the Hamming ranks, the BM25 cut, the pool rows, the scored set and
//   the report for both candidate picks at low and high.
//
// The fixture estate is id-free (capture mints ids at random). The corpus's
// one model gives every text the same engram `PROBE`, so the query probe is
// `PROBE`; each vector row is stored as `PROBE` with its first `d` bits
// flipped, so its Hamming distance is exactly `d` and no two rows share a
// Hamming score (each transcript asserts it). 60 `dropped` rows sit at
// distances 1 to 60 and also carry the query's weighted word, so a fetch that
// cuts before the frame fills its Hamming cut (and its lexical list) with
// them; 100 `kept` rows sit at distances 61 to 160, so 20 admissible rows fall
// beyond the cut of 80. No admissible row carries a weighted query word in the
// fixture, so every pool row has one lane rank (its Hamming rank) and one raw
// score (its Hamming similarity), both distinct: neither pick breaks a tie by
// id. 40 `kept` rows have no vector and match nothing. The model opts out of
// the float lane (the dense lane dark), and nothing is stored under the
// structural fingerprint model (Lane B lists nothing). Ids are written as the
// drawer's `tag<i>zz` token. Twin of Swift RecallFetchHammingTests.swift.
//
// Recording: with GLK_FETCH_HAMMING_RECORD_DIR set, the fixture test writes its
// transcript there under the fixture's file name instead of comparing.

mod beyond_cut;
mod cross_port_fixture;
mod hamming_cut;
mod support;
