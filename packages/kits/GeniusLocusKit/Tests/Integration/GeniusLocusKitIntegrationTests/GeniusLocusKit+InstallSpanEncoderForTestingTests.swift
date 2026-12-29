import Testing
import GeniusLocusKitTestSupport
@_spi(Testing) import GeniusLocusKit

@Suite struct InstallSpanEncoderForTestingTests {
    @Test func installSpanEncoderForTestingReportsTheModel() async throws {
        let (kit, handle) = try await openEstate(owner: "install-span-encoder")
        await kit.installSpanEncoderForTesting(DrainStubEncoder(), for: handle)
        let status = try await kit.drainStatuses(handle, now: testSupportEstateInstant).first { $0.name == DrainStatus.spanEncodeName }
        #expect(status?.detail == "model: drain-w4")
        try await kit.close(handle)
    }
}
