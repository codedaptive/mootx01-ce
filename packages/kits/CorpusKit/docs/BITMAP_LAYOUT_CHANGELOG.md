# BITMAP_LAYOUT changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from BITMAP_LAYOUT.md on 2026-11-22

### v0.3 -- 2026-10-17

The bit 16 layout row and the wraparound-sweep note name the partial index `idx_corpus_index_state_shared_rows_retained`, which the release sweep reads through (SPEC I-25, CORPUSKIT_SPEC 3.19.0). Bit assignments are unchanged: the index is a schema object over bits 0 and 16, not a new bit.

### v0.2 -- 2026-10-17

Bit 16 `shared_rows_retained` assigned for the recall tombstone filter (CORPUSKIT_SPEC I-25, CORPUSKIT_SPEC 3.18.0). The layout row, the bit 0 note, the wraparound-sweep note, the Swift and Rust accessors and the construction-helper table are updated. The growth reserve is now bits 17–63. No other bit changes.

## 1.0.0 -- 2026-11-22

- 2026-11-21 — agent-aee5e080580db8a49 (no K or R id recorded): the counts store carries a subsumed reference flag in its bitmap, in both ports, with its bytes and decode paths tested.
