// PersistenceKitBackend+WriteTests.swift
//
// The extension text the writes store (PersistenceKitBackend+Write.swift), in the
// PersistenceKit backend extension-text suite.

import Foundation
import Testing
@testable import QueueKit

extension PersistenceKitBackendExtensionsTextTests {

    @Test func bytesThatAreNotUTF8AreRefused() {
        let notUTF8 = Data([0x7B, 0xFF, 0xFE, 0x7D])
        do {
            let text = try PersistenceKitBackend.extensionsText(notUTF8)
            Issue.record("bytes that are not UTF-8 must be refused, read \(text)")
        } catch QueueError.writeFailed(let underlying) {
            #expect(underlying as? PersistenceKitBackend.ExtensionsNotUTF8 ==
                    PersistenceKitBackend.ExtensionsNotUTF8(byteCount: 4))
        } catch {
            Issue.record("expected writeFailed, got \(error)")
        }
    }

    @Test func utf8BytesReadAsTheirText() throws {
        let json = Data(#"{"k":"é"}"#.utf8)
        #expect(try PersistenceKitBackend.extensionsText(json) == #"{"k":"é"}"#)
    }
}
