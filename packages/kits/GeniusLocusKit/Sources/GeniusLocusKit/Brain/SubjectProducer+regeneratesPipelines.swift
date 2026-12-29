
import Foundation
import LocusKit

extension SubjectProducer {
    /// NULL-only by default — regeneration is an explicit opt-in.
    public var regeneratesPipelines: [String] { [] }
}
