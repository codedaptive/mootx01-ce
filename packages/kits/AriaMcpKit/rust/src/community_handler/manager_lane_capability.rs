//! `ManagerLaneCapability`: the right to open manager sessions on one serve's
//! dispatcher. Twin of Swift `FirstPartyManagerLaneCapability` (R-363, S-515).
//! Its impl is in `manager_lane_capability/manager_lane_capability_impl.rs`, a
//! child module so the field stays private.

mod manager_lane_capability_impl;

/// The right to open manager sessions (`AuthenticatedLane::manager_session`).
///
/// A manager session runs review, accept and confirm as the trusted user on a
/// `NO_GRANT` call, so no public call mints one without this capability. Its
/// one field is private and the type is neither `Clone`, `Copy` nor `Default`:
/// outside this crate, and outside a `test-seams` build, a capability exists
/// only as the one the serve hands to its host's hook.
///
/// The issuer is the serve's hand-off (`runtime::dispatcher_hand_off`), once
/// per serve, beside the one dispatcher that serve builds. Not the dispatcher
/// itself: Rust has no first-party authenticator to hold a once-issued shot as
/// Swift's `FirstPartyAuthServer` does, and `Dispatcher::new` is `pub`, so a
/// capability issued once per dispatcher would be no bar to code that builds
/// dispatchers of its own.
///
/// The bar is that the type has no public constructor outside a `test-seams`
/// build. There is no installation-root or entitlement check: any in-process
/// caller of `run_mounted_with` receives that serve's capability. Swift issues
/// its capability only when its installation root reads
/// (`FirstPartyAuthServer+ManagerLaneCapability.swift`).
pub struct ManagerLaneCapability {
    _sealed: (),
}
