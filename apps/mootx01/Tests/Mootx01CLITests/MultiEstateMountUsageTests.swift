// MultiEstateMountUsageTests.swift

#if os(macOS)
import Testing
@testable import mootx01

@Suite("MultiEstateMount: argument usage errors")
struct MultiEstateMountUsageTests {
    @Test("db mount with no argument is a usage error, exit 64")
    func mountWithoutArgumentIsUsageError() throws {
        do {
            _ = try Mootx01.parseAsRoot(["db", "mount"])
            Issue.record("db mount with no argument parsed; it must be refused as a usage error")
        } catch {
            #expect(Mootx01.exitCode(for: error).rawValue == 64)
            #expect(Mootx01.message(for: error).hasPrefix("Missing expected argument"))
        }
    }

    @Test("db unmount with no argument is a usage error, exit 64")
    func unmountWithoutArgumentIsUsageError() throws {
        do {
            _ = try Mootx01.parseAsRoot(["db", "unmount"])
            Issue.record("db unmount with no argument parsed; it must be refused as a usage error")
        } catch {
            #expect(Mootx01.exitCode(for: error).rawValue == 64)
            #expect(Mootx01.message(for: error).hasPrefix("Missing expected argument"))
        }
    }
}

#endif
