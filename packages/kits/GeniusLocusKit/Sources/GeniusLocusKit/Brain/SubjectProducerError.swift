
import Foundation
import LocusKit

/// How a producer fails, which decides what the sweep does next. A refusal
/// is a property of one drawer: the sweep marks that drawer and moves on, so
/// one refusal cannot pin the lane on the same drawer every cadence.
public enum SubjectProducerError: Error, Sendable, Equatable {
    /// The producer will never produce a subject for THIS content (a
    /// guardrail or model refusal, an over-long input, an unsupported
    /// language, any other error for the drawer). The sweep marks the
    /// drawer refused for the producer's pipeline and moves on.
    case refused(reason: String)
    /// The producer cannot answer right now (assets missing, rate limited,
    /// too many concurrent requests, a timeout, the model not answering within
    /// the producer's deadline, the task cancelled, the
    /// Neural Engine having no resources). The sweep stops at this drawer and
    /// does not mark it (the drawers before it in the batch keep their
    /// answers), and waits `SubjectBackfillWait.duration` (five minutes)
    /// before it asks the producer again.
    case unavailable(reason: String)
}
