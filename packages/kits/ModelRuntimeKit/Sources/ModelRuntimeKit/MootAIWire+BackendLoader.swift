import Foundation

extension MootAIWire {
    public static func backendLoader(
        queue: ModelCompileAheadQueue = .shared,
        _ load: @escaping @Sendable (ModelPackageDescriptor, String?) async throws -> any ModelRuntimeBackend
    ) -> ModelHostLoaders.BackendLoader {
        { descriptor, judgeTemplateSHA256 in
            try descriptor.validateAssets()
            let (backend, placements) = try await ModelCompileAhead.loadAtUse(model: descriptor.packageID, queue: queue, {
                try await ModelPlacements.capturing { try await load(descriptor, judgeTemplateSHA256) }
            }) { _, unit in
                await ModelCompileAhead.compile(descriptor,
                    loaders: ModelHostLoaders(backends: backendLoader(queue: queue, load)),
                    units: [unit], judgeTemplateSHA256: judgeTemplateSHA256, announce: { _, _ in })
            }
            return (backend, hosted(placements.last))
        }
    }

    public static func hosted(_ placement: ModelPlacement?) -> HostedPlacement? {
        placement.map { placement in
            HostedPlacement(unit: placement.unit, fallbackReason: placement.fallbackReason
                ?? (ModelProcessPolicy.gpuFirstModels.contains(placement.model) ? "started GPU-first (--gpu-first)" : nil)
                ?? ModelProcessPolicy.startUnitReason(placedOn: placement.unit, startUnit: ModelProcessPolicy.startUnit))
        }
    }
}
