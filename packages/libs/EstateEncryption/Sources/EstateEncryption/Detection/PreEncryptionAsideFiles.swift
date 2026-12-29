public struct PreEncryptionAsideFiles: Equatable, Sendable {
    public let aside: String
    public let wal: String
    public let shm: String

    public init(aside: String, wal: String, shm: String) {
        self.aside = aside
        self.wal = wal
        self.shm = shm
    }
}
