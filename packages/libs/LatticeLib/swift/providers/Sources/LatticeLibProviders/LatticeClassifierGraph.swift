import ModelRuntimeKit

public enum LatticeClassifierGraph {
    public static let fgzArchitecture = "fdc-lattice-gliclass-fgz-coreai"
    public static let loadLabel = "gliclass classifier"
    public static let entrypoint = "main"

    public static func preferredUnit(for architecture: String) -> ModelComputeUnit? {
        architecture == fgzArchitecture ? .neuralEngine : nil
    }
}
