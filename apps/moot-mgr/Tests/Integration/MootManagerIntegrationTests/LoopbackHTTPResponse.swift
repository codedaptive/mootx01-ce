// LoopbackHTTPResponse.swift
//
// The response type of the raw-socket loopback client (LoopbackHTTPTestClient.swift).

/// Result of a loopback HTTP request: status code, response headers (keys
/// lowercased for case-insensitive lookup), and the body as a UTF-8 string.
struct LoopbackHTTPResponse {
    let status: Int
    let headers: [String: String]
    let body: String
}
