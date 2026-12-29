import Foundation

extension ModelCompileAhead {
    public static func compile(model: String, units: [ModelComputeUnit] = ModelComputeUnit.allCases,
                               announce: @escaping @Sendable (_ model: String, _ unit: ModelComputeUnit) -> Void,
                               _ load: (ModelComputeUnit) async throws -> Void) async -> [ModelUnitCompile] {
        await compileUnits(model: model, units: units, announce: announce, load)
    }
}
