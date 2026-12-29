import Foundation
import PersistenceKit
import Testing

struct EstateConfigurationSQLiteSynchronousTests {

    @Test func sqliteSynchronous() {
        let url = URL(fileURLWithPath: "/tmp/e/estate.sqlite")
        let byDefault = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url))
        #expect(byDefault.sqliteSynchronous == .normal)

        let full = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url), sqliteSynchronous: .full)
        #expect(full.sqliteSynchronous == .full)

        let replaced = full.replacingEncryption(EstateEncryptionConfig(.rowEncryption))
        #expect(replaced.sqliteSynchronous == .full)
        #expect(replaced.encryptionConfig.mode == .rowEncryption)
    }
}
