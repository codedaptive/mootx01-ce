import Foundation

extension ModelCompileAhead {
    public static func compile(model: String, loaders: ModelHostLoaders,
                               units: [ModelComputeUnit] = ModelComputeUnit.allCases,
                               announce: @escaping @Sendable (_ model: String, _ unit: ModelComputeUnit) -> Void)
        async -> [ModelUnitCompile] {
        let load: ((ModelComputeUnit) async throws -> Void)? = switch (loaders.spanEncoders[model], loaders.pairScorers[model]) {
        case let (encoder?, nil): { unit in _ = try await encoder(model, unit) }
        case let (nil, scorer?): { unit in _ = try await scorer(model, unit) }
        default: nil
        }
        guard let load else {
            return units.map { ModelUnitCompile(model: model, unit: $0, outcome: .failed("not hosted")) }
        }
        return await compile(model: model, units: units, announce: announce, load)
    }
}
