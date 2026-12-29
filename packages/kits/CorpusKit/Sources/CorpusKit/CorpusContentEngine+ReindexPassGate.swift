// CorpusContentEngine+ReindexPassGate.swift
//
// The reindex pass gate: one reindex pass at a time per engine. The actor
// is re-entrant across awaits, so without it a pass that starts while
// another is suspended would find that live pass's building shadow in its
// B-30 Find step (CORPUSKIT_SPEC B-30) and resume, empty or abandon it, and
// the live pass's publish would then refuse.
//
// An owner holds the gate from before its Find step until its owned shadows
// end (published or abandoned, a skip included). Both `reindex` overloads,
// the public `trainTrainableSlots` and a first ingest outside a pass wait for
// it in arrival order (code inside a held pass trains through `trainSlots`,
// and first ingest there is told `passHeld`, so neither takes the gate);
// the young-basis settle only takes it when it is free, and otherwise
// skips its retrain (the growth stays owed); once it holds the gate it
// checks again that the retrain is still owed.
// Nothing inside the held span takes the gate again.
//
// Tests: Tests/Integration/CorpusKitIntegrationTests/ReindexPassGateTests.swift
// holds a pass open to prove the wait and the skip.

extension CorpusContentEngine {
    /// Waits until the gate is free, in arrival order, and holds it. A
    /// release hands the gate straight to the first waiter.
    func acquireReindexPass() async {
        guard reindexPassHeld else {
            reindexPassHeld = true
            return
        }
        await withCheckedContinuation { continuation in
            reindexPassWaiters.append(continuation)
        }
    }

    /// Holds the gate if it is free and says whether it did; never waits.
    func tryAcquireReindexPass() -> Bool {
        guard !reindexPassHeld else { return false }
        reindexPassHeld = true
        return true
    }

    /// Test seam: how many reindex, train or first-ingest calls are waiting for the gate right now,
    /// so a test can see a reindex held before its Find step without timing it.
    var _reindexPassWaiterCount: Int { reindexPassWaiters.count }

    /// Hands the gate to the first waiter, or frees it when none waits.
    func releaseReindexPass() {
        guard !reindexPassWaiters.isEmpty else {
            reindexPassHeld = false
            return
        }
        reindexPassWaiters.removeFirst().resume()
    }
}
