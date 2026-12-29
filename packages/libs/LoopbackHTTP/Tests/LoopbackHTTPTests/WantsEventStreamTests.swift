// WantsEventStreamTests.swift
//
// Tests for HTTPRequest.wantsEventStream exact-parameter matching.
//
// SECURITY: wantsEventStream splits the query on '&' and matches "stream=1" as a
// whole parameter. A substring match would let "stream=10", "mystream=1", or
// "xstream=1" open an SSE stream, so these tests pin those inputs to false.

import Testing
import Foundation
@testable import LoopbackHTTP

@Suite("wantsEventStream exact matching")
struct WantsEventStreamTests {

    /// Helper to build a minimal HTTPRequest with a given query string.
    private func req(query: String, acceptEventStream: Bool = false) -> HTTPRequest {
        var headers: [String: String] = [:]
        if acceptEventStream {
            headers["accept"] = "text/event-stream"
        }
        return HTTPRequest(
            method: "GET",
            path: "/api/events",
            query: query,
            headers: headers,
            body: Data()
        )
    }

    // MARK: - True positives: should activate SSE

    @Test func exactStreamParam_returnsTrue() {
        #expect(req(query: "stream=1").wantsEventStream == true,
                "stream=1 must activate SSE")
    }

    @Test func streamParamAmongOthers_returnsTrue() {
        #expect(req(query: "foo=bar&stream=1&baz=qux").wantsEventStream == true,
                "stream=1 among other params must activate SSE")
    }

    @Test func streamParamLast_returnsTrue() {
        #expect(req(query: "foo=bar&stream=1").wantsEventStream == true)
    }

    @Test func streamParamFirst_returnsTrue() {
        #expect(req(query: "stream=1&foo=bar").wantsEventStream == true)
    }

    @Test func acceptHeader_returnsTrue() {
        #expect(req(query: "", acceptEventStream: true).wantsEventStream == true,
                "Accept: text/event-stream must activate SSE")
    }

    // MARK: - False positives prevented by exact matching

    /// `stream=10` must NOT activate SSE: a substring match would accept it.
    @Test func streamEqualsTen_returnsFalse() {
        #expect(req(query: "stream=10").wantsEventStream == false,
                "stream=10 must NOT activate SSE (was false-positive with contains())")
    }

    /// `mystream=1` must NOT activate SSE: a substring match would accept it.
    @Test func prefixedStreamParam_returnsFalse() {
        #expect(req(query: "mystream=1").wantsEventStream == false,
                "mystream=1 must NOT activate SSE (was false-positive with contains())")
    }

    @Test func xstreamParam_returnsFalse() {
        #expect(req(query: "xstream=1").wantsEventStream == false)
    }

    @Test func emptyQuery_returnsFalse() {
        #expect(req(query: "").wantsEventStream == false)
    }

    @Test func unrelatedParams_returnsFalse() {
        #expect(req(query: "format=json&limit=10").wantsEventStream == false)
    }
}
