import Foundation

public enum ModelCompileAhead {
    public struct Waiting: Error, Sendable, Equatable {
        public let model: String
        public let reason: String

        public init(model: String) {
            self.init(model: model, reason: ModelCompileAhead.compilingAheadReason)
        }

        init(model: String, reason: String) {
            self.model = model
            self.reason = reason
        }
    }

    struct NothingToCompile: Error {}

    public static let compilingAheadReason = "compiled entry missing; compiling ahead"
    public static let notCompiledAtUseReason = "compiled entry missing; not compiled at use"

    public static func compile(_ descriptor: ModelPackageDescriptor, loaders: ModelHostLoaders,
                               units: [ModelComputeUnit] = ModelComputeUnit.allCases,
                               judgeTemplateSHA256: String? = nil,
                               announce: @escaping @Sendable (_ model: String, _ unit: ModelComputeUnit) -> Void)
        async -> [ModelUnitCompile] {
        do { try descriptor.validateIdentity() } catch {
            let reason = ModelComputeLadder.reason(error)
            return units.map { ModelUnitCompile(model: descriptor.packageID, unit: $0, outcome: .failed(reason)) }
        }
        guard let load = loaders.backendLoader(for: descriptor) else {
            return units.map { ModelUnitCompile(model: descriptor.packageID, unit: $0, outcome: .failed("not hosted")) }
        }
        return await compileUnits(model: descriptor.packageID, units: units, announce: announce) { _ in
            try await load(descriptor, judgeTemplateSHA256).backend.unload()
        }
    }
}
