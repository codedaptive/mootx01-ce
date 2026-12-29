import Testing
import EstateEncryption

struct PreEncryptionAsidePublicNameTests {
    @Test(arguments: [
        ("/d/estate.sqlite", "/d/estate.sqlite.pre-encryption"),
        ("/d/estate.sqlite/", "/d/estate.sqlite.pre-encryption"),
        ("/d/./estate.sqlite", "/d/estate.sqlite.pre-encryption"),
        ("/d/estate.sqlite/..", nil),
        ("/", nil),
    ] as [(String, String?)])
    func preEncryptionAsidePathPublicName(_ input: String, _ expected: String?) {
        #expect(EstateEncryptionMigrator.preEncryptionAsidePath(for: input) == expected, "aside for \(input)")
    }

    @Test(arguments: [
        ("/d/estate.sqlite", PreEncryptionAsideFiles(
            aside: "/d/estate.sqlite.pre-encryption",
            wal: "/d/estate.sqlite.pre-encryption-wal",
            shm: "/d/estate.sqlite.pre-encryption-shm")),
        ("/d/./estate.sqlite", PreEncryptionAsideFiles(
            aside: "/d/estate.sqlite.pre-encryption",
            wal: "/d/estate.sqlite.pre-encryption-wal",
            shm: "/d/estate.sqlite.pre-encryption-shm")),
        ("/d/estate.sqlite/..", nil),
        ("/", nil),
        ("", nil),
    ] as [(String, PreEncryptionAsideFiles?)])
    func preEncryptionAsideFilesPublicName(_ input: String, _ expected: PreEncryptionAsideFiles?) {
        #expect(EstateEncryptionMigrator.preEncryptionAsideFiles(for: input) == expected, "aside files for \(input)")
    }
}
