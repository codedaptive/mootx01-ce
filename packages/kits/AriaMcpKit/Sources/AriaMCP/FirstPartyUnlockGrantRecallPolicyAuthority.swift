// FirstPartyUnlockGrantRecallPolicyAuthority.swift
import Foundation

/// The Community path's default recall authority: the live sensitivity unlock
/// grant.
///
/// It reads the same `SensitivityGrantLedger` that `POST /api/control/unlock`
/// (`mootx01 unlock private|secret`) writes and `POST /api/control/lock`
/// clears, at the moment of the call: a live `secret` grant gives `.secret`, a
/// live `restricted` grant `.restricted`, and no live grant `.elevated`, the
/// ordinary recall ceiling (`FirstPartyRecallPolicy.noGrant`). An expired grant
/// is no grant, so the next call after expiry is back at `.elevated`. It never
/// reads the caller or the request: the grant is the daemon's state, and the
/// session's own cap is applied afterwards by `FirstPartyProviderCallContext
/// .narrowedRecallPolicy(by:)`, so a restricted exportable-only session or a
/// manager session never rises above `.elevated` whatever this returns.
///
/// `now` is the composition's clock (the dispatcher passes the wall clock;
/// tests pass a fixed one), read once per call.
struct FirstPartyUnlockGrantRecallPolicyAuthority: FirstPartyRecallPolicyAuthority {
    let ledger: SensitivityGrantLedger
    let now: @Sendable () -> Date

    func currentFirstPartyRecallPolicy(
        for caller: FirstPartyProviderCallContext
    ) async -> FirstPartyRecallPolicy {
        FirstPartyRecallPolicy(
            maximumSensitivity: await ledger.ceilingSensitivity(now: now())
                ?? FirstPartyRecallPolicy.noGrant.maximumSensitivity,
            exportability: .any
        )
    }
}
