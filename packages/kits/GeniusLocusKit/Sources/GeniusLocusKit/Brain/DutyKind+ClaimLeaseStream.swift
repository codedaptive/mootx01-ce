// The stream lease name each duty's claims are made under (DutyClaimLease.swift).

import QueueKit

extension DutyKind {
    /// The stream lease every claim on this duty's stream is made under.
    var claimLeaseStream: StreamID { StreamID(rawValue: "duty-claim-" + rawValue) }
}
