import Foundation
import Testing
@testable import mootx01

@Suite("Convergence debt files", .quietOutput)
struct ConvergeDebtLedgerFileTests {
    @Test func recordReplaceAndClear() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let ledger = ConvergeDebtLedger(estateDirectory: dir)
        #expect(ledger.fileURL == dir.appendingPathComponent("upgrade-owed.json"))
        #expect(try ledger.owed("first") == [])
        try ledger.clear("absent")
        #expect(!FileManager.default.fileExists(atPath: ledger.fileURL.path))
        try ledger.record("first", owes: ["x", "y"])
        #expect(try ledger.owed("first") == ["x", "y"])
        try ledger.record("second", owes: ["z"])
        #expect(try ledger.owed("first") == ["x", "y"])
        try ledger.record("first", owes: ["new"])
        #expect(try ledger.owed("first") == ["new"])
        #expect(try ledger.owed("second") == ["z"])
        #expect(try FileManager.default.contentsOfDirectory(atPath: dir.path) == ["upgrade-owed.json"])
        #expect(try Data(contentsOf: ledger.fileURL) == Data(#"{"owed":{"first":["new"],"second":["z"]},"version":1}"#.utf8))
        try ledger.clear("first")
        #expect(try ledger.owed("first") == [])
        #expect(try ledger.owed("second") == ["z"])
        try ledger.clear("second")
        #expect(!FileManager.default.fileExists(atPath: ledger.fileURL.path))
    }

    @Test(.enabled(if: geteuid() != 0, "POSIX mode 000 does not deny root's inspection"))
    func unreadableFileIsUnreadableNotAbsent() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let ledger = ConvergeDebtLedger(estateDirectory: dir)
        try Data("existing".utf8).write(to: ledger.fileURL)
        try FileManager.default.setAttributes([.posixPermissions: 0], ofItemAtPath: ledger.fileURL.path)
        do {
            _ = try ledger.owed("step")
            Issue.record("an unreadable file must not be treated as absent")
        } catch let error as ConvergeDebtLedger.Unreadable {
            #expect(String(describing: error) == "upgrade-owed.json is unreadable: Permission denied")
        } catch {
            Issue.record("expected Unreadable, got \(error)")
        }
        try ledger.record("step", owes: ["retry"])
        #expect(try Data(contentsOf: ledger.fileURL) == Data(#"{"owed":{"step":["retry"]},"version":1}"#.utf8))
        try FileManager.default.setAttributes([.posixPermissions: 0], ofItemAtPath: ledger.fileURL.path)
        try ledger.clear("step")
        #expect(!FileManager.default.fileExists(atPath: ledger.fileURL.path))
        try FileManager.default.createDirectory(at: ledger.fileURL, withIntermediateDirectories: false)
        do {
            _ = try ledger.owed("step")
            Issue.record("a directory must not be treated as absent")
        } catch let error as ConvergeDebtLedger.Unreadable {
            #expect(String(describing: error) == "upgrade-owed.json is unreadable: Is a directory")
        } catch {
            Issue.record("expected Unreadable, got \(error)")
        }
    }

    @Test func malformedFileCanBeReplacedOrCleared() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let ledger = ConvergeDebtLedger(estateDirectory: dir)
        try Data("invalid".utf8).write(to: ledger.fileURL)
        #expect(throws: ConvergeDebtLedger.Unreadable.self) { try ledger.owed("step") }
        try ledger.record("step", owes: ["retry"])
        #expect(try Data(contentsOf: ledger.fileURL) == Data(#"{"owed":{"step":["retry"]},"version":1}"#.utf8))
        try Data("invalid".utf8).write(to: ledger.fileURL)
        try ledger.clear("step")
        #expect(!FileManager.default.fileExists(atPath: ledger.fileURL.path))
    }
}
