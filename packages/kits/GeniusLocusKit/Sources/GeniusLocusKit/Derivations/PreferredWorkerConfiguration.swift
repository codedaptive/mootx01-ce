import Foundation

/// Installed by the product using its accepted qualification catalog. Contains
/// no runtime or weights, so a receiving-only device can configure it.
public struct PreferredWorkerConfiguration: Codable, Sendable {
    enum CodingKeys: String, CodingKey {
        case localDeviceID = "localDeviceId", language, authorizedScopeRef, catalog, resourceClass, policy
    }
    public static func load(directory: URL) throws -> Self? {
        let file = directory.appendingPathComponent("qualified-workers.json")
        guard FileManager.default.fileExists(atPath: file.path) else { return nil }
        return try JSONDecoder().decode(Self.self, from: Data(contentsOf: file))
    }

    public let localDeviceID: String
    public let language: String
    public let authorizedScopeRef: String
    public let catalog: [QualifiedWorkerProfile]
    public let resourceClass: WorkerResourceClass
    public let policy: CoordinationPolicy
    public init(localDeviceID: String, language: String, authorizedScopeRef: String,
                catalog: [QualifiedWorkerProfile], resourceClass: WorkerResourceClass,
                policy: CoordinationPolicy = .init()) {
        self.localDeviceID = localDeviceID; self.language = language
        self.authorizedScopeRef = authorizedScopeRef; self.catalog = catalog
        self.resourceClass = resourceClass; self.policy = policy
    }
}
