public struct ResidentBaseAsset: Sendable, Equatable {
    public let step: ResidentBaseStep
    public let path: String
    public let function: String?
    public let files: [InstalledModelPackage.File]

    public init(step: ResidentBaseStep, path: String, function: String?, files: [InstalledModelPackage.File]) {
        self.step = step
        self.path = path
        self.function = function
        self.files = files
    }
}
