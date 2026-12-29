// The fixed submission instant the Corpus ingest-queue tests stamp their
// enqueues with, shared by the unit suite (CorpusIngestQueueTests) and the
// integration suite (CorpusOnEncodedDrainClockTests). No Rust twin: the Rust
// tests pass literal millisecond stamps.
import Foundation

public let fixedNow = Date(timeIntervalSinceReferenceDate: 1_000_000)
