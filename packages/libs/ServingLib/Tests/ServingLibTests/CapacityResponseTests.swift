import Foundation
import Testing
import ServingLib

@Suite("SSE capacity response")
struct CapacityResponseTests {

    @Test
    func capacityResponseIs503RetryAfter5() {
        let http = capacityResponse()
        #expect(http.status == 503)
        #expect(http.headers == ["Content-Type": "application/json", "Retry-After": "5"])
        #expect(String(decoding: http.body, as: UTF8.self) == #"{"error":"sse_capacity_exceeded"}"#)
    }
}
