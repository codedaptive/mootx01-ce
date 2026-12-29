// CommunityContractDispatch.swift
// The community-contract tool dispatcher: its coordinators and designated initializers. The stored properties and designated inits alone pass 150 lines.

import AriaMCP
import Foundation

// Community-contract tool dispatch.
//
// `CommunityProviderState` carries the live instance and estate UUIDs that
// come from `DaemonProvider.activate` and are embedded in every
// `moot_community_contract_identity` response. These values are NOT known at
// static init time; they require a real activation run.
//
// `CommunityContractDispatch` conforms to `CommunityToolHandler` (AriaMCP) so
// it can be injected into `ARIA_MCPDispatcher` without pulling GeniusLocusKit
// into MootCommunityDaemon. The dependency direction is:
//   MootCommunityDaemon → AriaMCP (CommunityToolHandler protocol)
//   AriaMCP does NOT import MootCommunityDaemon (no circular dep).
//
// Capture-family tools (CORE-04):
//   moot_community_capture_choices  — read current estate destinations + default policy
//   moot_community_capture          — validate + persist a capture record

// MARK: - CommunityToolHandler conformer

/// Dispatches all `moot_community_*` tool calls for the 1.1 contract.
///
/// This struct conforms to `CommunityToolHandler` and is injected into
/// `ARIA_MCPDispatcher(info:communityHandler:)`. It owns the community
/// tool schema and routes calls to their implementations. Unknown names
/// throw `methodNotFound`; unknown argument fields throw `invalidParams`
/// (fail-closed — the contract defines exact argument shapes per endpoint).
///
/// Estate-lifecycle tools route to `CommunityEstateLifecycleCoordinator`.
public struct CommunityContractDispatch: CommunityToolHandler {

    /// The live provider state, injected after `DaemonProvider.activate`.
    public let state: CommunityProviderState

    /// Optional estate lifecycle coordinator.
    ///
    /// `nil` in callers that use the single-argument init. Otherwise the
    /// composition root injects it after constructing the coordinator over the
    /// daemon layout directory.
    ///
    /// When nil, the six estate-lifecycle tools return
    /// `blocked{reason: "daemon-blocked"}` instead of attempting to open or
    /// create an estate without a configured layout.
    public let lifecycle: CommunityEstateLifecycleCoordinator?

    /// Optional capture coordinator (CORE-04).
    ///
    /// `nil` in callers that don't inject a capture coordinator. When nil,
    /// the capture tools return `failed{daemon-blocked}` instead of
    /// attempting estate access without a configured layout.
    public let capture: CommunityCaptureCoordinator?

    /// Optional review coordinator (CORE-05).
    ///
    /// `nil` in callers that don't inject a review coordinator. When nil,
    /// review tools return `blocked{daemon-blocked}` or `refused{daemon-blocked}`
    /// instead of attempting estate access without a configured layout.
    public let review: CommunityReviewCoordinator?

    /// Optional obsidian sync coordinator (CORE-06).
    ///
    /// `nil` in callers that don't inject an obsidian coordinator. When nil,
    /// obsidian tools return `blocked{daemon-blocked}` or `refused{daemon-blocked}`.
    public let obsidian: CommunityObsidianCoordinator?

    /// Optional transfer coordinator (CORE-07).
    ///
    /// `nil` in callers that don't inject a transfer coordinator. When nil,
    /// the nine transfer tools are absent from the tool list (gating
    /// pattern: tools only appear when coordinator is injected), and any
    /// direct dispatch call returns `failed{daemon-blocked}`.
    public let transfer: CommunityTransferCoordinator?

    /// Optional LAN serving coordinator (CORE-08).
    ///
    /// `nil` in callers that don't inject a LAN coordinator. When nil,
    /// the five LAN tools are absent from the tool list (gating pattern).
    /// Any direct dispatch call to LAN tools returns `failed{daemon-blocked}`.
    public let lan: CommunityLANCoordinator?

    /// Designated initializer with no coordinators beyond the provider state.
    public init(state: CommunityProviderState) {
        self.state = state
        self.lifecycle = nil
        self.capture = nil
        self.review = nil
        self.obsidian = nil
        self.transfer = nil
        self.lan = nil
    }

    /// Designated initializer with a lifecycle coordinator and no capture or review.
    public init(state: CommunityProviderState, lifecycle: CommunityEstateLifecycleCoordinator) {
        self.state = state
        self.lifecycle = lifecycle
        self.capture = nil
        self.review = nil
        self.obsidian = nil
        self.transfer = nil
        self.lan = nil
    }

    /// Designated initializer with lifecycle and capture coordinators, no review.
    public init(
        state: CommunityProviderState,
        lifecycle: CommunityEstateLifecycleCoordinator?,
        capture: CommunityCaptureCoordinator
    ) {
        self.state = state
        self.lifecycle = lifecycle
        self.capture = capture
        self.review = nil
        self.obsidian = nil
        self.transfer = nil
        self.lan = nil
    }

    /// Designated initializer with lifecycle, capture, and review coordinators.
    public init(
        state: CommunityProviderState,
        lifecycle: CommunityEstateLifecycleCoordinator?,
        capture: CommunityCaptureCoordinator?,
        review: CommunityReviewCoordinator
    ) {
        self.state = state
        self.lifecycle = lifecycle
        self.capture = capture
        self.review = review
        self.obsidian = nil
        self.transfer = nil
        self.lan = nil
    }

    /// Designated initializer with all coordinators including obsidian.
    public init(
        state: CommunityProviderState,
        lifecycle: CommunityEstateLifecycleCoordinator?,
        capture: CommunityCaptureCoordinator?,
        review: CommunityReviewCoordinator?,
        obsidian: CommunityObsidianCoordinator
    ) {
        self.state = state
        self.lifecycle = lifecycle
        self.capture = capture
        self.review = review
        self.obsidian = obsidian
        self.transfer = nil
        self.lan = nil
    }

    /// Designated initializer with all coordinators including transfer.
    ///
    /// Transfer tools appear in the tool list ONLY when `transfer` is non-nil
    /// (gating pattern). Without a transfer coordinator the nine transfer
    /// endpoints are absent from the tool list and any dispatch call returns
    /// `failed{daemon-blocked}`.
    public init(
        state: CommunityProviderState,
        lifecycle: CommunityEstateLifecycleCoordinator?,
        capture: CommunityCaptureCoordinator?,
        review: CommunityReviewCoordinator?,
        obsidian: CommunityObsidianCoordinator?,
        transfer: CommunityTransferCoordinator
    ) {
        self.state = state
        self.lifecycle = lifecycle
        self.capture = capture
        self.review = review
        self.obsidian = obsidian
        self.transfer = transfer
        self.lan = nil
    }

    /// Designated initializer with all coordinators including LAN.
    ///
    /// LAN tools appear in the tool list ONLY when `lan` is non-nil (gating pattern).
    /// Without a LAN coordinator the five LAN endpoints are
    /// absent from the tool list and any dispatch call returns `failed{daemon-blocked}`.
    public init(
        state: CommunityProviderState,
        lifecycle: CommunityEstateLifecycleCoordinator?,
        capture: CommunityCaptureCoordinator?,
        review: CommunityReviewCoordinator?,
        obsidian: CommunityObsidianCoordinator?,
        transfer: CommunityTransferCoordinator?,
        lan: CommunityLANCoordinator
    ) {
        self.state = state
        self.lifecycle = lifecycle
        self.capture = capture
        self.review = review
        self.obsidian = obsidian
        self.transfer = transfer
        self.lan = lan
    }
}
