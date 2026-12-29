// ReleaseDownloaderTestsSupport.swift
//
// Shared fixtures for the ReleaseDownloaderTests extension files: the stubbed
// fetch closure (no real network access) and the minisign scratch directory.

import Foundation
import Testing
#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif
@testable import MootInstallerCore

// MARK: - Mock helpers

/// Build a mock fetch function that returns preset responses keyed by absolute URL string.
/// Accepts an array of (key, value) pairs so call sites can use array-literal syntax.
func mockFetch(
    _ pairs: [(String, Result<(Data, URLResponse), Error>)]
) -> @Sendable (URL) async throws -> (Data, URLResponse) {
    let responses = Dictionary(uniqueKeysWithValues: pairs)
    return { url in
        guard let result = responses[url.absoluteString] else {
            throw URLError(.badURL)
        }
        return try result.get()
    }
}

func ok(_ url: String, _ body: String) -> (String, Result<(Data, URLResponse), Error>) {
    let u = URL(string: url)!
    let response = HTTPURLResponse(url: u, statusCode: 200, httpVersion: nil, headerFields: nil)!
    return (url, .success((Data(body.utf8), response)))
}

func ok(_ url: String, _ data: Data) -> (String, Result<(Data, URLResponse), Error>) {
    let u = URL(string: url)!
    let response = HTTPURLResponse(url: u, statusCode: 200, httpVersion: nil, headerFields: nil)!
    return (url, .success((data, response)))
}

/// A scratch directory with the two file arguments the verifier passes through
/// as `-m` and `-x`. Each test removes the directory in a defer.
func makeVerifyScratch() throws -> (dir: URL, checksums: URL, signature: URL) {
    let dir = FileManager.default.temporaryDirectory
        .appendingPathComponent("mootx01-minisign-bound-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    let checksums = dir.appendingPathComponent("checksums.txt")
    let signature = dir.appendingPathComponent("checksums.txt.minisig")
    try Data("stub checksums\n".utf8).write(to: checksums)
    try Data("stub signature\n".utf8).write(to: signature)
    return (dir, checksums, signature)
}
