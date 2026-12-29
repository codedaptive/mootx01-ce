// DreamSessionIDTests.swift
//
// The command-owned dream session ID mint: lowercase, hyphenated UUID form,
// fresh for each invocation and distinct from uppercase instance tokens.

#if os(macOS)
import Foundation
import Testing
@testable import mootx01

@Suite("mootx01 dream session id minting")
struct DreamSessionIDTests {

    /// The minted id is lowercase 8-4-4-4-12 and differs between two mints.
    /// Swift twin of Rust `commands::dream::tests::minted_id_has_contract_form_and_is_fresh`
    /// (apps/mootx01/rust/src/commands/dream/mint_dream_session_id.rs).
    @Test("V1: mintDreamSessionID is lowercase 8-4-4-4-12 and differs between calls")
    func mintedIDHasContractFormAndIsFresh() {
        let first = DreamCommand.mintDreamSessionID()
        let second = DreamCommand.mintDreamSessionID()

        #expect(first.wholeMatch(of: /[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/) != nil,
            "session id must match ^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$; got '\(first)'")
        #expect(second.wholeMatch(of: /[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/) != nil,
            "second session id must match the same form; got '\(second)'")
        #expect(first != second,
            "two mints must return different ids; both were '\(first)'")
    }
}
#endif
