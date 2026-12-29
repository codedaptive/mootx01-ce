import Foundation
import Testing
@testable import MootCommunityDaemon

@Suite struct ManagerLaneRouterResponsesTests {
    @Test(arguments: [
        (ManagerLaneRefusal.exchangeMalformed, 400, "bad_request"),
        (.passwordNotSet, 401, "password_not_set"),
        (.exchangeInvalid, 401, "exchange_invalid"),
        (.proofWrong, 401, "unauthorized"),
        (.tokenMissing, 401, "token_required"),
        (.tokenInvalid, 401, "token_invalid"),
        (.noSetupWindow, 403, "setup_refused"),
        (.setupCodeWrong, 403, "setup_refused"),
        (.verifierMalformed, 400, "bad_verifier"),
        (.throttled(retryAfterSeconds: 37), 429, "throttled"),
        (.unavailable, 503, "unavailable"),
    ])
    func refusalMapsToWireError(_ refusal: ManagerLaneRefusal, _ status: Int, _ code: String) {
        let response = ManagerLaneRouter.response(for: refusal)
        #expect(response.status == status)
        #expect(response.body == Data("{\"error\":\"\(code)\"}".utf8))
        if case .throttled = refusal {
            #expect(response.headers["Retry-After"] == "37")
        } else {
            #expect(response.headers["Retry-After"] == nil)
        }
    }

    @Test func storeFailureIsUnavailable() {
        struct StoreFailure: Error {}
        let response = ManagerLaneRouter.response(for: StoreFailure())
        #expect(response.status == 503)
        #expect(response.body == Data(#"{"error":"unavailable"}"#.utf8))
    }
}
