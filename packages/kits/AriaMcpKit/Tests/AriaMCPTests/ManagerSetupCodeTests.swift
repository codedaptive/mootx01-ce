import Testing
@testable import AriaMCP

@Suite("Manager setup code")
struct ManagerSetupCodeTests {
    @Test func w7SetupCodeIsHiddenFromReflection() {
        let code = ManagerSetupCode("setup-secret-9284")
        #expect(Mirror(reflecting: code).children.isEmpty)
        var output = ""
        dump(code, to: &output)
        #expect(!output.isEmpty)
        #expect(!output.contains("setup-secret-9284"))
    }
}
