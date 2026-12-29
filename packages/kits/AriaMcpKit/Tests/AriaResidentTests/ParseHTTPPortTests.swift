import Testing
import AriaResident

@Suite("HTTP port parsing")
struct ParseHTTPPortTests {
    @Test(arguments: [
        (String?.none, AriaResident.HTTPPortSetting.unset),
        ("", .unset),
        ("8080", .port(8080)),
        ("0", .port(0)),
        ("65535", .port(65535)),
        ("08080", .port(8080)),
        ("65536", .refused(AriaResident.HTTPPortRefusal(banner: "ARIA_MCP", value: "65536"))),
        ("-1", .refused(AriaResident.HTTPPortRefusal(banner: "ARIA_MCP", value: "-1"))),
        ("+80", .refused(AriaResident.HTTPPortRefusal(banner: "ARIA_MCP", value: "+80"))),
        (" 80", .refused(AriaResident.HTTPPortRefusal(banner: "ARIA_MCP", value: " 80"))),
        ("abc", .refused(AriaResident.HTTPPortRefusal(banner: "ARIA_MCP", value: "abc"))),
        ("80a", .refused(AriaResident.HTTPPortRefusal(banner: "ARIA_MCP", value: "80a")))
    ])
    func parseHTTPPort(raw: String?, expected: AriaResident.HTTPPortSetting) {
        #expect(AriaResident.parseHTTPPort(banner: "ARIA_MCP", raw: raw) == expected)
    }

    @Test(arguments: [
        ("ARIA_MCP", "bogus", "ARIA_MCP fatal: MOOTX01_HTTP_PORT='bogus' is not a valid TCP port (0–65535)."),
        ("mootx01 serve", "-1", "mootx01 serve fatal: MOOTX01_HTTP_PORT='-1' is not a valid TCP port (0–65535).")
    ])
    func refusalMessage(banner: String, value: String, expected: String) {
        let refusal = AriaResident.HTTPPortRefusal(banner: banner, value: value)
        #expect(refusal.message == expected)
    }
}
