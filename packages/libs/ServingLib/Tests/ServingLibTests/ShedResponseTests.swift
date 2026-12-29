import Foundation
import Testing
import ServingLib

@Suite("Shed response")
struct ShedResponseTests {

    @Test
    func shedResponseIs503RetryAfter1() {
        let http = shedResponse()
        #expect(http.status == 503)
        #expect(http.headers == ["Content-Type": "application/json", "Retry-After": "1"])
        #expect(String(decoding: http.body, as: UTF8.self) == #"{"error":"service_unavailable","retry_after":1}"#)
    }
}
