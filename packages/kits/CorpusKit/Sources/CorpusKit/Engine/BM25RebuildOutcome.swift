enum BM25RebuildOutcome: Sendable, Equatable {
    case busy, swapped, gaveWay, refused, replayFailed, notNeeded
}
