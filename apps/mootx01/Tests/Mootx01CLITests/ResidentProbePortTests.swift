import Testing
@testable import mootx01

@Suite struct ResidentProbePortTests {
    @Test(arguments: [
        (String?.none, 4242), ("", 4242), ("abc", 4242), ("+80", 4242),
        (" 80", 4242), ("0", 4242), ("65536", 4242),
        ("4300", 4300), ("00080", 80), ("65535", 65535),
    ])
    func probePort(_ raw: String?, _ expected: Int) {
        let environment = raw.map { ["MOOTX01_HTTP_PORT": $0] } ?? [:]
        #expect(residentProbePort(environment: environment) == expected)
    }
}
