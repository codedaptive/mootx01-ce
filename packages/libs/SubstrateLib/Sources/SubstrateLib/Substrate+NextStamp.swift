// Substrate+NextStamp.swift
//
// The audit stamp the mutating verbs (Verbs.swift) take before any write.

import SubstrateTypes

extension Substrate {

    /// The next audit stamp, read without writing anything: the HLC's carry
    /// successor, or `counterExhausted` when the clock has none. The verbs
    /// take it after their precondition checks and before their first write,
    /// so a refused stamp leaves the Substrate unchanged.
    func nextStamp() -> Result<HLC, SubstrateError> {
        do {
            return .success(try hlc.advanced())
        } catch let error as HLCError {
            return .failure(.counterExhausted(error))
        } catch {
            // `advanced()` throws only HLCError.
            return .failure(.counterExhausted(.counterExhausted))
        }
    }
}
