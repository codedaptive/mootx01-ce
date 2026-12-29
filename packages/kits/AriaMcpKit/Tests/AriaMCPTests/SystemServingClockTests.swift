import AriaMCP
import Testing

@Suite struct SystemServingClockTests {
    @Test func nowAdvancesAcrossASleep() async throws {
        let clock = SystemServingClock()
        let first = clock.now()
        try await Task.sleep(for: .milliseconds(5))
        let second = clock.now()
        #expect(second > first)
    }
}
