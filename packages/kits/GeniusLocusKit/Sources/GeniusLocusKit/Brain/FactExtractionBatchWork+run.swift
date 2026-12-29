import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateTypes

extension FactExtractionBatchWork {
    /// The retry of failed discards, the first work of every duty run.
    /// Each recorded result goes through `DerivationStore.discardUnaccepted`,
    /// so the same keep rules hold: a result an acceptance pointer or a filed
    /// fact names stays. The record goes once the discard completes, whether
    /// it removed the row or kept it; a discard that fails again keeps the
    /// record for the next run. Every record is tried on every run, so a
    /// record whose discard keeps failing never holds back the others; a
    /// failed discard is rare (a storage fault), so the set stays small. Only
    /// results this duty staged are recorded, so the retry never touches an
    /// attempt record or a peer's result.
    private func retryUndiscardedResults() async throws {
        for payload in try await checkpoints.payloads(stream: Self.undiscardedStream) {
            try Task.checkCancellation()
            guard let resultID = String(data: payload, encoding: .utf8) else { continue }
            do { _ = try await derivations.discardUnaccepted(resultID: resultID) } catch { continue }
            _ = try await checkpoints.delete(id: Self.undiscardedJobID(resultID), stream: Self.undiscardedStream)
        }
    }

    public func run() async throws -> FactExtractionBatchResult {
        defer { lease.release() }
        try await retryUndiscardedResults()
        let prefetched = await prefetchStages()
        do {
            let result = try await runSources()
            await prefetched?.endPrefetch()
            return result
        } catch {
            await prefetched?.endPrefetch()
            throw error
        }
    }

    /// The batch's work for a stage-ordered extractor, run stage by stage
    /// before the per-source loop (`ShapedFactExtractor.prefetch`): every
    /// source's finders, then every Tiny entry, then every judge score, so each
    /// model finishes the batch before the next one loads, instead of each
    /// source loading all three in turn and evicting the others. The loop then
    /// reads each stage's answer and computes only what the prefetch lacks.
    /// The requests are the ones `route` builds for each source's first chunk.
    ///
    /// Only work this device runs itself is prefetched: none when the batch has
    /// a coordination context or upgrade tickets (another worker may run it),
    /// or when the device is not eligible to run local work now; and per source
    /// none for structural or empty content, or a source whose checkpoint is
    /// already past its first chunk or ready to publish. Returns the extractor
    /// to end the prefetch on, or nil when nothing was prefetched.
    private func prefetchStages() async -> (any ShapedFactExtractor)? {
        guard coordination == nil, upgrades.isEmpty, let shaped = extractor as? any ShapedFactExtractor,
              shaped.selectsTemplates, await resourceEligibility().runnable else { return nil }
        var requests: [ShapedFactRequest] = []
        for drawer in drawers {
            guard drawer.contentKind != .fingerprintOnly, drawer.contentKind != .dataset,
                  !drawer.content.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else { continue }
            let digest = GeniusLocusKit.factSourceDigest(drawer.content)
            if let previous = try? await checkpoints.read(id: GeniusLocusKit.factWorkID(drawer.id), stream: GeniusLocusKit.factWorkStream),
               let state = try? JSONDecoder().decode(FactExtractionProgress.self, from: previous),
               state.sourceDigest == digest, state.recipeID == recipeID, state.readyToPublish || state.nextStart != 0 {
                continue
            }
            guard let chunk = FactSourceChunker.next(originalSource: drawer.content, start: 0, startUTF8Byte: 0,
                    maximumCharacters: extractor.spec.maximumInputCharacters),
                  let request = try? FactQualificationWorkflow.shapedRequest(estateID: estateID, source: drawer,
                    request: FactExtractionRequest(sourceID: drawer.id, sourceDigest: digest, sourceText: chunk.text,
                        eligibleSourceSpans: [chunk.span], maximumFacts: extractor.spec.maximumFactsPerSource),
                    extractor: extractor, languageHint: languageHint) else { continue }
            requests.append(request)
        }
        guard !requests.isEmpty else { return nil }
        await shaped.prefetch(requests)
        return shaped
    }
}
