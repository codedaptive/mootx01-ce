#if MOOTX01_HARNESS_KEYFILE
extension EstateEncryptionMigrator {
    public struct InstallKeyBackupProduct: Equatable, Sendable {
        public let folderName: String
        public let registrySegment: String

        public init(folderName: String, registrySegment: String) {
            self.folderName = folderName
            self.registrySegment = registrySegment
        }

        static let mootx01 = InstallKeyBackupProduct(
            folderName: installKeyBackupFolderName, registrySegment: "MOOTx01")
    }
}
#endif
