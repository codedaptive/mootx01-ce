import Foundation
import Testing
import GeniusLocusKit
@testable import mootx01

@Suite("the files uninstall counts as a registered estate's")
struct UninstallRegisteredEstateFilesTests {
    @Test("one record's files, in order")
    func registeredEstateFiles() {
        let record = EstateRecord(name: "work", directory: URL(fileURLWithPath: "/estates/work", isDirectory: true))
        #expect(UninstallCommand.registeredEstateFiles(of: record).map(\.path) == [
            "/estates/work/estate.json",
            "/estates/work/estate.pid",
            "/estates/work/estate.sqlite",
            "/estates/work/estate.sqlite-wal",
            "/estates/work/estate.sqlite-shm",
            "/estates/work/estate.queue.sqlite",
            "/estates/work/estate.queue.sqlite-wal",
            "/estates/work/estate.queue.sqlite-shm",
            "/estates/work/estate.vectors.vec",
            "/estates/work/encode.drain.lease",
            "/estates/work/no-encrypt",
            "/estates/work/db.key",
            "/estates/work/estate.sqlite.pre-encryption",
            "/estates/work/estate.sqlite.pre-encryption-wal",
            "/estates/work/estate.sqlite.pre-encryption-shm",
        ])
    }
}
