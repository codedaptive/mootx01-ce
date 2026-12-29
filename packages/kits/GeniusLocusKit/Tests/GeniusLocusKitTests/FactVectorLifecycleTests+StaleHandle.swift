// FactVectorLifecycleTests+StaleHandle.swift
//
// FactVectorLifecycleTests: a stale handle (closed, or never opened) is refused by the deferral's
// begin and end before the deferral is opened or read (suite declared in
// FactVectorLifecycleTests.swift). Twin of Rust `stale_handle_deferral_and_page_verbs_refuse` in
// rust/tests/fact_vector_lifecycle/stale_handle.rs; Swift has no paged fact-pass verbs, so its rows
// are begin and end only.

import Testing
import Foundation
@testable import GeniusLocusKit

enum StaleDeferralRow: String, CaseIterable, Sendable {
    case beginClosed, beginNeverOpened, endClosed, endNeverOpened
}

extension FactVectorLifecycleTests {

    @Test("a stale handle's deferral begin and end throw estateNotOpen", arguments: StaleDeferralRow.allCases)
    func staleHandleDeferralBeginAndEndRefuse(_ row: StaleDeferralRow) async throws {
        let (opener, handle, _) = try await provision()
        let kit: GeniusLocusKit
        switch row {
        case .beginClosed, .endClosed:
            try await opener.close(handle)
            kit = opener
        case .beginNeverOpened, .endNeverOpened:
            // The handle is real, but this kit's registry never held it.
            kit = GeniusLocusKit()
        }
        switch row {
        case .beginClosed, .beginNeverOpened:
            await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
                try await kit.beginDeferredFactVectors(handle)
            }
            #expect(await kit.factVectorDeferrals[handle] == nil, "a refused begin leaves no depth")
        case .endClosed, .endNeverOpened:
            await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
                _ = try await kit.endDeferredFactVectors(handle, now: Self.now)
            }
        }
        if kit !== opener { try await opener.close(handle) }
    }
}
