// FirstPartyInProcessProviderTests.swift: the in-process entry matches the daemon path. The suite and
// its CallOutcome live here; its tests are in the FirstPartyInProcessProviderTests+<Topic>.swift
// extensions beside this file, the two-path harness in FirstPartyInProcessProviderTests+Support.swift.

import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import ServingLib
@testable import AriaMCP

/// Equivalence coverage for the in-process stable-provider entry,
/// `FirstPartyInProcessProvider`.
///
/// Every vector runs down two paths over the same provider kind and the same
/// recall authority:
///
/// - the daemon path, built the way `HTTPServer.firstPartyDispatch` builds it:
///   a dispatcher made verified with `withVerifiedFirstPartyRequest`, then one
///   `tools/call` through `handle(_:)`;
/// - the in-process entry, `FirstPartyInProcessProvider.callTool`.
///
/// The two outcomes must be equal: the same result, or the same JSON-RPC error
/// code and message. The recording providers also capture what they were asked
/// to do, so the comparison covers the dispatch-time recall policy and the
/// estate identifier, and a refused call must leave the provider untouched.
@Suite("FirstPartyInProcessProvider matches the daemon path")
struct FirstPartyInProcessProviderTests {

    // MARK: - Call outcome

    /// What one `tools/call` produced, comparable across the two paths.
    enum CallOutcome: Equatable {
        case dispatched(JSONValue)
        case refused(JSONRPCError)

        var refusal: JSONRPCError? {
            if case .refused(let error) = self { return error }
            return nil
        }
    }
}
