#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import ModelRuntimeKit

struct TinyHostedEngine: Sendable {
    let extractor: CoreAINuExtractInlineFactExtractor
    let placements: ModelPlacements
    var compileAhead: TinyCompileAhead? = nil

    static func hosted(on host: ModelHost, configuration: CoreAINuExtractWorkerConfiguration) async throws -> Self {
        try await host.hostedModel(TinyExtractionOperation.model) {
            let placements = ModelPlacements()
            return TinyHostedEngine(
                extractor: CoreAINuExtractInlineFactExtractor(configuration: configuration, placements: placements),
                placements: placements, compileAhead: TinyCompileAhead(configuration: configuration))
        }
    }

    func loaded(on host: ModelHost) async throws {
        do {
            if let compileAhead {
                try await compileAhead.capturing { try await extractor.loaded() }
            } else {
                try await extractor.loaded()
            }
            await recordPlacements(on: host)
        } catch let error where error is CancellationError || error as? RuntimeFailure == .resourceDenied {
            throw error
        } catch {
            await host.record(TinyExtractionOperation.model, failure: error)
            throw error
        }
    }

    func recording<T>(on host: ModelHost, _ work: (CoreAINuExtractInlineFactExtractor) async throws -> T)
        async throws -> T {
        do {
            let value = if let compileAhead {
                try await compileAhead.capturing { try await work(extractor) }
            } else {
                try await work(extractor)
            }
            await recordPlacements(on: host)
            return value
        } catch let refused as ModelEngineRefusal {
            await host.record(TinyExtractionOperation.model, failure: refused)
            throw refused
        } catch {
            await recordPlacements(on: host)
            throw error
        }
    }

    private func recordPlacements(on host: ModelHost) async {
        let unsent = placements.takeUnsent()
        for placement in unsent { ModelPlacements.shared.record(placement) }
        guard let latest = unsent.last else { return }
        await host.record(TinyExtractionOperation.model, placement: MootAIWire.hosted(latest))
    }
}
#endif
