// ProviderShutdownTests.swift
//
// Every clock is deterministic. No real Keychain, no real estate, no launchd.
// Filesystem work is in per-test 0o700 scratch directories.

import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

@Suite("Provider shutdown and activation failure")
struct ProviderShutdownTests {
    @Test("shutdown removes only its own descriptor and releases its lock")
    func shutdownRemovesOwnDescriptorThenReleasesLock() async throws {
        for foreign in [false, true] {
            let harness = ProviderHarness()
            _ = try await harness.provider.activate()
            let layout = try ProviderRootLayout.resolve(
                resolver: FakeResolver(url: harness.scratch.url),
                groupIdentifier: ProviderEligibilityJudge.requiredAppGroup)
            if foreign {
                var fields = try #require(try JSONSerialization.jsonObject(
                    with: Data(contentsOf: layout.descriptorFile)) as? [String: Any])
                let foreignID = UUID()
                fields["instanceIdentifier"] = foreignID.uuidString
                let bytes = try JSONSerialization.data(withJSONObject: fields, options: [.sortedKeys])
                #expect(DescriptorPublisher.decode(bytes)?.descriptor.instanceIdentifier == foreignID)
                try SecureFiles.atomicReplace(bytes, at: layout.descriptorFile)
            }
            let before = try Data(contentsOf: layout.descriptorFile)
            #expect(throws: DaemonProviderError.lockUnavailable) {
                _ = try ProviderLock.acquire(at: layout.lockFile, context: layout.context)
            }

            let outcome = try await harness.provider.shutdown()
            #expect(outcome == (foreign ? .leftForeign : .removedOwn))
            if foreign {
                #expect(try Data(contentsOf: layout.descriptorFile) == before)
            } else {
                #expect(!FileManager.default.fileExists(atPath: layout.descriptorFile.path))
            }
            let successor = try ProviderLock.acquire(at: layout.lockFile, context: layout.context)
            successor.release()
            await #expect(throws: DaemonProviderError.lockUnavailable) {
                _ = try await harness.provider.shutdown()
            }
        }
    }

    @Test("an estate-open failure propagates after releasing the provider lock")
    func failedEstateOpenReleasesTheLock() async throws {
        let recorder = CallRecorder()
        let failure = DaemonProviderError.publishPreconditionFailed(.estateNotReady)
        let harness = ProviderHarness(
            recorder: recorder, estate: CountingEstate(recorder: recorder, openFailure: failure))
        let layout = try ProviderRootLayout.resolve(
            resolver: FakeResolver(url: harness.scratch.url),
            groupIdentifier: ProviderEligibilityJudge.requiredAppGroup)
        await #expect(throws: failure) {
            _ = try await harness.provider.activate()
        }
        #expect(recorder.count(prefix: "estate.open") == 1)
        #expect(recorder.count(prefix: "bind.") == 0)
        #expect(!FileManager.default.fileExists(atPath: layout.descriptorFile.path))
        let successor = try ProviderLock.acquire(at: layout.lockFile, context: layout.context)
        defer { successor.release() }
    }
}
