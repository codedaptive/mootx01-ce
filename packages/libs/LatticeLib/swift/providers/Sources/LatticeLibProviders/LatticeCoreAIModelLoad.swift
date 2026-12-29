#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit
import ModelRuntimeKitProviders

public enum LatticeCoreAIModelLoad {
    public static func onLadder(recordingIn placements: ModelPlacements = .shared) -> LatticeModelLoad {
        { url, unit, name in
            try await CoreAIModelLoad.load(url, name: name, preferring: unit, recordingIn: placements) { options in
                let model = try await AIModel(contentsOf: url, options: options)
                guard let main = try model.loadFunction(named: LatticeClassifierGraph.entrypoint) else {
                    throw RuntimeFailure.unavailableBackend
                }
                return (model: model, main: main)
            }
        }
    }
}
#endif
