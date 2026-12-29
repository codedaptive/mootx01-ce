// PreciseRecallTests.swift
//
// The PreciseRecall recipe over GLK's real coarse pool. The pool, tuning,
// room names and hydrated bodies are a recording of real GeniusLocusKit
// estates (Fixtures/glk_recall_recording.json, written by GLKRecallRecorder),
// fed through the read seam, so no estate opens. Proves the ascent closes the
// measured gauntlet gap: the coarse grab keeps the true target in the pool
// (recall), and the precision re-rank lifts it above its near-duplicate
// distractors (found@1).
//
// The recorded estates were seeded into BOTH the corpus (BM25) and vector
// lanes, so the .unionBest pool has real multi-lane candidates. The
// distractors share the query's words and a LOOK-ALIKE number; only the target
// carries the queried figure, so character-shingle / hybrid ranking alone
// cannot tell them apart; the precision signal must.
//
// The tests are the PreciseRecallTests+Ranking and +Manifest extensions.
// CK-PR-7 (the SQLite trace-budget test) is PreciseRecallTraceTests in the
// CognitionKitIntegrationTests target.

import Testing

@Suite("PreciseRecallTests")
struct PreciseRecallTests {}
