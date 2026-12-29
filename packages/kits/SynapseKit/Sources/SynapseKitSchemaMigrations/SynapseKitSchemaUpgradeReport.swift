public struct SynapseKitSchemaUpgradeReport: Sendable, Equatable {
    public let vectorStore: SynapseKitDeclarationUpgrade
    public let claims: SynapseKitDeclarationUpgrade

    public init(vectorStore: SynapseKitDeclarationUpgrade, claims: SynapseKitDeclarationUpgrade) {
        self.vectorStore = vectorStore
        self.claims = claims
    }
}
