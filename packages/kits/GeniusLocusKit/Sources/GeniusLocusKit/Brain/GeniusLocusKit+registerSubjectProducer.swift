
import Foundation
import LocusKit

extension GeniusLocusKit {

    /// Register (or replace) the subject producer for `handle`. The
    /// `subject_backfill` drain lane renders from the next
    /// `drainStatuses` call on; `subjectBackfillSweep` becomes runnable.
    public func registerSubjectProducer(
        _ producer: any SubjectProducer, for handle: EstateHandle
    ) throws {
        _ = try estate(for: handle)
        subjectProducers[handle] = producer
    }

    /// The registered producer's pipeline version, or nil when none is registered.
    public func subjectProducerPipeline(for handle: EstateHandle) -> String? {
        subjectProducers[handle]?.pipelineVersion
    }
}
