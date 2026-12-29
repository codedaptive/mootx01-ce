#if os(macOS)
import Testing
@testable import mootx01

@Suite("ServeMounts database header probe")
struct ServeMountsDatabaseHeaderReadProbeTests {
    @Test func theHeaderReadProbeIsNilByDefault() {
        #expect(ServeMounts.databaseHeaderReadProbe == nil)
    }
}
#endif
