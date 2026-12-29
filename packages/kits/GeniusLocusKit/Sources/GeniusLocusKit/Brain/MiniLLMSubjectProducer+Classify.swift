// MiniLLMSubjectProducer+Classify.swift
//
// How the Apple subject rider classifies the errors its session throws: the
// service's moment (a rate limit, a timeout, missing assets, too many
// concurrent requests or the Neural Engine having no resources, typed or
// bridged anywhere in the underlying error graph, the task's cancellation, and
// an error graph too large to search) is `.unavailable` (the sweep waits),
// every other error is `.refused` (the sweep marks the drawer).

import Foundation

#if canImport(FoundationModels)
import FoundationModels

@available(macOS 26.0, iOS 26.0, *)
extension MiniLLMSubjectProducer {

    /// Classifies any error the session throws. Apart from the deadline's own
    /// `.unavailable` (below), only the service's moment is `.unavailable`,
    /// which makes the sweep wait: a rate limit, too many
    /// concurrent requests, a timeout, missing assets, cancellation of the
    /// task (e.g. at shutdown), and the Neural Engine having no resources,
    /// none of which is an answer about the drawer. Each of these but
    /// cancellation is matched by its (domain, code) pair anywhere in the
    /// underlying error graph; the Neural Engine's code 54 is S-620. A typed
    /// moment is matched by the same pairs, since a typed value bridges to
    /// its own pair. An error graph too large to search to its end is also
    /// `.unavailable`: it cannot rule out a service moment.
    /// A `SubjectProducerError` (the deadline's `.unavailable`) passes
    /// through. Every other error, typed or not, is a refusal with its text
    /// as the reason, so the sweep marks the drawer and the lane drains.
    static func classify(_ error: any Error) -> SubjectProducerError {
        if let producerError = error as? SubjectProducerError {
            return producerError
        }
        if error is CancellationError || mayBeServiceMoment(error) {
            return .unavailable(reason: "\(error)")
        }
        return .refused(reason: "\(error)")
    }

    /// The (domain, code) pairs of the service's moments as `NSError`s: the
    /// Neural Engine's "no ANE resources (transient; retry)" code 54, and the
    /// bridged forms of the typed moments, taken from constructed values cast
    /// `as NSError` so they follow the SDK's own bridging.
    private static let serviceMomentPairs: [(domain: String, code: Int)] = [
        ("com.apple.appleneuralengine", 54),
    ] + ([
        LanguageModelError.rateLimited(.init(resetDate: nil, debugDescription: "")),
        LanguageModelError.timeout(.init(debugDescription: "")),
        SystemLanguageModel.Error.assetsUnavailable(.init(debugDescription: "")),
        LanguageModelSession.Error.concurrentRequests,
        LanguageModelSession.GenerationError.rateLimited(.init(debugDescription: "")),
        LanguageModelSession.GenerationError.assetsUnavailable(.init(debugDescription: "")),
        LanguageModelSession.GenerationError.concurrentRequests(.init(debugDescription: "")),
    ] as [any Error]).map { (($0 as NSError).domain, ($0 as NSError).code) }

    /// How many distinct errors the walk visits at most. The live guardrail
    /// chain is six links deep: `FoundationModels.LanguageModelError` -1, then
    /// (under `NSMultipleUnderlyingErrorsKey`) `com.apple.SensitiveContentAnalysisML`
    /// 15, then, each under the previous one's `NSUnderlyingErrorKey`,
    /// `SensitiveContentAnalysisML.CombinedTextSanitizerBackend.BackendError` 1,
    /// `ModelManagerServices.ModelManagerError` 1001,
    /// `ModelManagerServices.InferenceError` 2007 and `com.apple.appleneuralengine`
    /// 54 (the shape
    /// `MiniLLMSubjectProducerANETests.gateHLiveChainWithANENoResourcesIsUnavailable`
    /// pins). 256 leaves room for wide and nested graphs
    /// while still bounding one that never ends (a `userInfo` that mints a new
    /// error on every read). A 257th distinct error answers "may be a service
    /// moment": a search cut short is never a definite no.
    private static let underlyingErrorVisitLimit = 256

    /// Whether the error itself, or any error reachable from it through
    /// `userInfo[NSUnderlyingErrorKey]` and `userInfo[NSMultipleUnderlyingErrorsKey]`,
    /// carries one of `serviceMomentPairs`, or the graph is too large to rule
    /// that out. Each distinct error is visited once, the walk ends when
    /// the queue empties (false) or when a 257th distinct error turns up
    /// (true, so unavailable). Visited errors are held in `visited` for the whole walk so
    /// that no `ObjectIdentifier` in `seen` outlives its error and is reused by
    /// a newly minted one.
    private static func mayBeServiceMoment(_ error: any Error) -> Bool {
        var pending: [NSError] = [error as NSError]
        var next = 0
        var seen = Set<ObjectIdentifier>()
        var visited: [NSError] = []
        while next < pending.count {
            let current = pending[next]
            next += 1
            guard !seen.contains(ObjectIdentifier(current)) else { continue }
            guard visited.count < underlyingErrorVisitLimit else { return true }
            seen.insert(ObjectIdentifier(current))
            visited.append(current)
            if serviceMomentPairs.contains(where: { $0 == (current.domain, current.code) }) {
                return true
            }
            if let underlying = current.userInfo[NSUnderlyingErrorKey] as? NSError {
                pending.append(underlying)
            }
            if let multiple = current.userInfo[NSMultipleUnderlyingErrorsKey] as? [any Error] {
                pending.append(contentsOf: multiple.map { $0 as NSError })
            }
        }
        return false
    }
}
#endif
