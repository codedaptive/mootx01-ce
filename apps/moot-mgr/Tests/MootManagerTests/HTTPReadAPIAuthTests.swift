import Foundation
import Testing
@testable import MootManager

@Suite struct HTTPReadAPIAuthTests {
    @Test func exactTokenPassesButPrefixAndSuffixDoNot() async {
        let secret = "test-control-token"
        let manager = MootManager(config: ManagerConfig(storeURL: URL(fileURLWithPath: "/tmp/auth-unused.sqlite")))
        let api = HTTPReadAPI(manager: manager, port: 0, controlToken: secret, startInstant: Date(timeIntervalSince1970: 0))
        #expect(await api.isAuthorized(secret))
        #expect(!(await api.isAuthorized(secret + "suffix")))
        #expect(!(await api.isAuthorized(String(secret.dropLast()))))
    }
}
