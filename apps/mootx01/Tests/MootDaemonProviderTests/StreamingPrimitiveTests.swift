import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib
import SubstrateKernel

// Estate convergence adversarial matrix: streaming digest and chunked copy.
//
// Every clock and byte of randomness is injected. No test touches
// any real estate, provider directory, or Keychain: filesystem work happens
// in per-test scratch directories, Keychain work in recording fakes.
// Shared fixtures: EstateConvergenceSupport.swift.

// MARK: - Streaming digest and chunked copy

@Suite("Bounded-memory file primitives")
struct StreamingPrimitiveTests {

    @Test("the streaming digest equals the one-shot algebra across chunk boundaries")
    func digestEquivalence() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        // Sizes straddling the 256 KiB chunk: empty, one byte, exactly one
        // chunk, one chunk plus one, and two chunks plus a remainder.
        let chunk = SecureFiles.streamChunkBytes
        for size in [0, 1, chunk, chunk + 1, 2 * chunk + 7] {
            let file = scratch.url.appendingPathComponent("blob-\(size).bin")
            var bytes = [UInt8](repeating: 0, count: size)
            for index in bytes.indices { bytes[index] = UInt8(index % 251) }
            try Data(bytes).write(to: file)
            let streamed = try SecureFiles.streamingDigestHex(of: file)
            let oneShot = SHA256.hash(bytes)
                .map { String(format: "%02x", $0) }.joined()
            #expect(streamed == oneShot, "size \(size)")
        }
    }

    @Test("the chunked copy reproduces the bytes and returns their digest in one pass")
    func chunkedCopy() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let source = scratch.url.appendingPathComponent("source.bin")
        let destination = scratch.url.appendingPathComponent("copy.bin")
        var bytes = [UInt8](repeating: 0, count: SecureFiles.streamChunkBytes + 1_234)
        for index in bytes.indices { bytes[index] = UInt8((index * 7) % 253) }
        try Data(bytes).write(to: source)
        let digest = try SecureFiles.streamingCopyDigestHex(from: source, to: destination)
        #expect(try Data(contentsOf: destination) == Data(bytes))
        #expect(digest == SHA256.hash(bytes)
            .map { String(format: "%02x", $0) }.joined())
    }

    @Test("the chunked copy refuses to overwrite an existing destination (O_EXCL)")
    func chunkedCopyRefusesOverwrite() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let source = scratch.url.appendingPathComponent("source.bin")
        let destination = scratch.url.appendingPathComponent("copy.bin")
        try Data("a".utf8).write(to: source)
        try Data("pre-existing".utf8).write(to: destination)
        #expect(throws: DaemonProviderError.hygieneViolation(.unopenable)) {
            _ = try SecureFiles.streamingCopyDigestHex(from: source, to: destination)
        }
        // The pre-existing bytes are intact — a refusal never truncates.
        #expect(try Data(contentsOf: destination) == Data("pre-existing".utf8))
    }

    @Test("the streaming digest applies the full hygiene matrix (symlink refused)")
    func digestRefusesSymlink() throws {
        let scratch = try ConvergenceScratch()
        defer { scratch.remove() }
        let real = scratch.url.appendingPathComponent("real.bin")
        try Data("x".utf8).write(to: real)
        let link = scratch.url.appendingPathComponent("link.bin")
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: real)
        #expect(throws: DaemonProviderError.hygieneViolation(.symlink)) {
            _ = try SecureFiles.streamingDigestHex(of: link)
        }
    }
}
