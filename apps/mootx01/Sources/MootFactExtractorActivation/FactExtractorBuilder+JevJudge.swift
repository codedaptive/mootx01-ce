import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKit
import MootProductIdentity

extension FactExtractorBuilder {
    /// `extractor` with the Jev judge as its judge stage when the preferences
    /// turn it on and hold a key (`FactChainPreferences.jevKey()`), else
    /// unchanged. Only the selected-Tiny chain has a judge stage. A switch row
    /// that names nothing leaves Jev off and is logged; each kind of request
    /// failure is logged once per extractor (the fact then goes to the local
    /// judge). No line carries the key. `keySource` is read before each
    /// request (the snapshot only decides whether to wrap); without one,
    /// nothing is wrapped and that is logged.
    static func withJevJudge(_ extractor: (any FactExtractor)?, preferences: FactChainPreferences,
                             transport: any JevTransport, keySource: (@Sendable () async -> JevKey?)? = nil,
                             log: @escaping @Sendable (String) -> Void) -> (any FactExtractor)? {
        guard let selected = extractor as? SelectedTinyFactExtractor else { return extractor }
        let key: JevKey?
        do { key = try preferences.jevKey() } catch {
            log("mootx01: \(FactChainSwitches.reason(error)); the Jev judge stays off")
            return extractor
        }
        guard key != nil else { return extractor }
        guard let keySource else {
            log("mootx01: the estate preferences cannot be read live; the Jev judge stays off")
            return extractor
        }
        let once = JevFailureOnce()
        // The pause's clock is the host's wall clock, read here at the boundary.
        return selected.replacingJudge(JevFactJudge(local: selected.judge, keySource: keySource,
            transport: transport,
            failureLog: { failure in if once.first(failure) { log("mootx01: \(failure); the local judge decides") } },
            now: { Date() }))
    }
}
