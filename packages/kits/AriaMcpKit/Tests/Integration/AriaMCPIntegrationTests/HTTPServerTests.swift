// Integration tests of the HTTP MCP transport: each binds a real loopback listener,
// exchanges bytes over a socket or reads a shared conformance fixture from disk, so the
// suite runs in the integration group. Its unit tests (no port, no file) are in
// Tests/AriaMCPTests/HTTPServerTests.swift. The harness is in HTTPServerTests+Support.swift
// and the tests are in the HTTPServerTests+<Topic>.swift files beside this one.

import Testing

/// End-to-end coverage for the HTTP MCP transport: the same JSON-RPC surface as
/// stdio, exercised over a real loopback TCP socket. Each test binds an
/// OS-assigned port (0), serves on a dedicated accept thread (or, in a few tests,
/// a `serve(withFD:)` task or inline), and drives a raw
/// HTTP client so the wire bytes are what an MCP client would actually send.
///
/// `.serialized`: each case opens a live in-memory estate and a real listener;
/// keep them one-at-a-time.
@Suite("HTTP transport", .serialized)
struct HTTPServerTests {}
