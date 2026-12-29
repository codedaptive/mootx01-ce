import Testing
import ServingLib

@Suite struct ProxyFrameSizeCapTests {
    @Test func frameSizeCapIsFourMebibytes() {
        #expect(proxyMaxFrameBytes == 4_194_304)
    }
}
