#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01
import Mootx01TestSupport

@Suite("db create encoder provider", .serialized, .quietOutput)
struct DbCreateEncoderProviderTests {
    static let now = Date(timeIntervalSince1970: 1_790_000_000)

    @Test("a created estate has an encoder provider on its first non-serve open")
    func createdEstateFirstNonServeOpenHasEncoderProvider() async throws {
        try await ProcessEnvironmentGate.exclusive {
            var scratch = try DbCreateScratch()
            defer { scratch.tearDown() }
            try #require(scratch.catalogIsScratch)
            let path = scratch.directory("gate").path
            let created = try DbCreateCommand.performCreate(
                value: path, noEncrypt: true, now: Self.now,
                provideKey: nil, disposeKey: { _ in [] }, catalog: &scratch.catalog)

            try await withOpenEstate(db: path) { kit, handle in
                let provisioned = try await kit.provisionDefaultEncoderIfAbsent(for: handle)
                #expect(provisioned == false)
            }
            let provider = try FormatStampFixture.rawValue(
                created.record, "SELECT value FROM manifest WHERE key = 'embedding_provider'")
            #expect(provider == "encoder")
        }
    }
}
#endif
