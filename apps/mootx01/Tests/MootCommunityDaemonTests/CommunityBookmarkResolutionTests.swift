// CommunityBookmarkResolutionTests.swift
//
// The community bookmark decode on bytes that are not a bookmark: only the
// UTF-8 file-URL fallback can accept them, and only when the text is a file
// URL. No filesystem access. Real bookmarks of real folders are covered by
// Tests/Integration/MootCommunityDaemonIntegrationTests.

import Testing
import Foundation
@testable import MootCommunityDaemon

@Suite("Community bookmark resolution (fallback)")
struct CommunityBookmarkResolutionTests {

    @Test("bytes that are neither a bookmark nor UTF-8 resolve to nothing")
    func nonUTF8NonBookmarkResolvesToNothing() {
        let bytes = Data("bplist00".utf8) + Data([0xFF, 0xFE, 0x80, 0xC0, 0x00, 0x01])
        #expect(CommunityBookmarkResolution.resolve(bytes) == nil)
    }

    @Test("UTF-8 text that is not a file URL resolves to nothing")
    func nonFileURLTextResolvesToNothing() {
        for text in ["https://example.com/x", "bplist00-\(UUID().uuidString)"] {
            #expect(CommunityBookmarkResolution.resolve(Data(text.utf8)) == nil, "\(text)")
        }
    }

    @Test("UTF-8 file URL text resolves to that file URL, not stale")
    func fileURLTextResolvesToItsPath() throws {
        let name = UUID().uuidString
        let resolved = try #require(CommunityBookmarkResolution.resolve(Data("file:///no/such/\(name)".utf8)))
        #expect(resolved.url.isFileURL)
        #expect(resolved.url.path == "/no/such/\(name)")
        #expect(resolved.isStale == false)
    }
}
