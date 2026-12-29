import Testing
@testable import ModelRuntimeKit

struct LLMLinguaProfileTests {
    @Test func testAutomaticDesktopMemoryBands() {
        let gib: UInt64 = 1_024 * 1_024 * 1_024
        for ram in [0, 8, 16] {
            #expect(LLMLinguaProfile.automatic(physicalMemoryBytes: UInt64(ram) * gib, isIOS: false) == nil)
        }
        for ram in [18, 20, 24] {
            #expect(LLMLinguaProfile.automatic(physicalMemoryBytes: UInt64(ram) * gib, isIOS: false) == .mbert)
        }
        for ram in [32, 64, 128] {
            #expect(LLMLinguaProfile.automatic(physicalMemoryBytes: UInt64(ram) * gib, isIOS: false) == .xlmr)
        }
    }

    @Test func testIOSDoesNotInheritDesktopMemoryCutoff() {
        for ram in [UInt64(0), 6, 8, 12, 16, 24, 32] {
            #expect(LLMLinguaProfile.automatic(physicalMemoryBytes: ram * 1_024 * 1_024 * 1_024, isIOS: true) == .mbert)
        }
    }
}
