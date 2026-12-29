import QueueKit

/// The stream id the pump files its QueueKit jobs under. One logical stream
/// per pump; the queue root is per-run so resume is scoped to that run.
let pumpStreamID = StreamID(rawValue: "mootx01-mp-pump")
