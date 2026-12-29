import Foundation
import GeniusLocusKit
import Testing
@testable import MootManager

@Suite struct HTTPReadAPIEngineFailureDetailTests {
    @Test func engineFailureDetailRendersGLKErrorAsSwiftDescription() throws {
        let uuid = try #require(UUID(uuidString: "E621E1F8-C36C-495A-93FC-0C247A3E6E5F"))
        let error = GeniusLocusKitError.estateNotOpen(estateUUID: uuid)
        #expect(
            HTTPReadAPI.engineFailureDetail(error)
                == "estate operation failed: estate E621E1F8-C36C-495A-93FC-0C247A3E6E5F is not open in this kit"
        )
    }
}
