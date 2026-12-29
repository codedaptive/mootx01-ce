import QueueKit

extension GeniusLocusKit {
    func factExtractionLeaseHeldElsewhere(_ handle: EstateHandle) async -> Bool {
        do {
            guard let lease = try await factCheckpoints(handle).acquireDrainLease(stream: DutyKind.factExtraction.streamID) else {
                return true
            }
            lease.release()
            return false
        } catch {
            return false
        }
    }
}
