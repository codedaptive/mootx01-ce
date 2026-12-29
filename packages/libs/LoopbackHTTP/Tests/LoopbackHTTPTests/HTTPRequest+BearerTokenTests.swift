// HTTPRequest+BearerTokenTests.swift
// Bearer scheme matching and token trimming use Unicode scalars.

import Testing
import Foundation
@testable import LoopbackHTTP

@Suite("HTTPRequest.bearerToken")
struct HTTPRequestBearerTokenTests {
    @Test("bearer scheme and token", arguments: [
        ("VBT-1", "Bearer abc", Optional("abc")),
        ("VBT-2", "BEARER abc", Optional("abc")),
        ("VBT-3", "bEaReR \tabc \t", Optional("abc")),
        ("VBT-4", "bearer \u{0301}abc", Optional("\u{0301}abc")),
        ("VBT-5", "Bearer\u{0301} abc", Optional<String>.none),
        ("VBT-6", "Bearerabc", Optional<String>.none),
        ("VBT-7", "Bearer", Optional<String>.none),
        ("VBT-8", "Basic abc", Optional<String>.none),
        ("VBT-10", "Bearer \t\u{00A0}tok\u{3000} ", Optional("\u{00A0}tok\u{3000}")),
        ("VBT-11", "Bearer \u{00A0}", Optional("\u{00A0}")),
    ])
    func bearerToken(id: String, raw: String, expected: String?) {
        let request = HTTPRequest(method: "GET", path: "/", query: "", headers: ["authorization": raw], body: Data())
        #expect(request.bearerToken.map { Array($0.unicodeScalars) } == expected.map { Array($0.unicodeScalars) })
    }
}
