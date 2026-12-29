// recall_fetch_row_set_tests.rs — the union-best fetch's row set: the
// structural fingerprint lane merged by id, the graph lane ranked on the
// neighbours the frame admits (the pool is every
// lane's proposals before the caps, GENIUSLOCUSKIT_SPEC § Pool ceiling).
//
// - A row both Hamming lanes list (Lane A, the corpus engram; Lane B, the
//   structural fingerprint) takes one place in the Hamming list at the higher
//   of its two scores, in both ports.
// - A frame-excluded tunnel neighbour holds no `graph` rank. The admitted
//   neighbours are ranked in discovery order (anchor order, each anchor's
//   tunnels in filed order), not the frame's order, in both ports.
// - The cross-port fixture Tests/Conformance/recall_fetch_row_set_fixture.txt
//   pins the Hamming list, the graph ranks, the BM25 cut, the pool rows, the
//   scored set, the hits' lane ranks and the report for both candidate picks at
//   low and high, and the Hamming list under a Jaccard Shape (both lanes read
//   the Shape's binary metric).
//
// The fixture estate is id-free (capture mints ids at random). The corpus's
// one model gives every text the engram `PROBE`, so the Lane A probe is
// `PROBE`; the Lane B probe is the query's structural fingerprint (the query
// names one entity, `Reconciled`). Each vector row is stored as its lane's
// probe with the first `d` bits flipped, so its distance is exactly `d`. The
// merged Hamming list's distances are distinct (each transcript asserts its
// scores are), and every row's content carries its `tag<i>zz` token, so the
// content tie-break is id-free too. Thirteen rows, nine admissible pool rows:
// both picks score the whole pool at low and high (pool 50, head 30), so no
// pick breaks a tie by id. The two admitted neighbours are discovered oldest
// first, the reverse of the frame's order, so the graph line pins discovery
// order. The model opts out of the float lane (the dense lane dark). Twin of Swift RecallFetchRowSetTests.swift.
//
// Recording: with GLK_FETCH_ROW_SET_RECORD_DIR set, the fixture test writes its
// transcript there under the fixture's file name instead of comparing.
//
// Pieces: the cross-port fixture in `cross_port_fixture`, the Hamming merge
// in `hamming_merge`, the graph-lane ranks in `graph_ranks`, the fixture
// estate in `support`.

mod cross_port_fixture;
mod graph_ranks;
mod hamming_merge;
mod support;
