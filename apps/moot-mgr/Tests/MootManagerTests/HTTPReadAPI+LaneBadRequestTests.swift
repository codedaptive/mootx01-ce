import Foundation
import Testing
@testable import MootManager

@Suite struct HTTPReadAPILaneBadRequestTests {
    @Test(arguments: ["invalid_request", "invalid_file_name", "invalid_path"])
    func refusalIsFourHundredWithItsCodeOnly(code: String) throws {
        let response = HTTPReadAPI.laneBadRequest(code)
        #expect(response.status == 400)
        let body = try #require(JSONSerialization.jsonObject(with: response.body) as? [String: String])
        #expect(body == ["error": code])
    }
}
