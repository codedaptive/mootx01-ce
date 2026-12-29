// Kept over 150 lines: init and the connection, refresh and recall methods set the model's private
// stored state, and extensions in other files cannot reach private stored properties.
import Foundation
import MootCommunityGateway
import MootProductIdentity
import Observation
import os

private let managerSetupLogger = Logger(
    subsystem: MootProductIdentity.Logging.subsystem,
    category: "MootCommunityUI.ManagerSetup"
)

/// State and actions for the open Community application surface.
///
/// This model reaches only the Community gateway module and the shared
/// MootProductIdentity constants. Pro services stay absent from its dependency
/// graph rather than disabled by a runtime flag.
@MainActor
@Observable
public final class CommunityAppModel {
    public var recallQuery = ""
    /// The Recall pane's decoded state (census com.recall.result R-C6,
    /// com.recall.empty R-C7). Starts idle; every completed call lands as a
    /// `CommunityRecallOutcome`, never as a bare wire-reply string.
    private(set) var recallOutcome: CommunityRecallOutcome = .idle
    public private(set) var connectionState: CommunityDaemonConnectionState = .starting
    public private(set) var estateIdentity: EstateIdentity?
    /// The daemon's hosted estates, kept in its reported order without a guessed fallback.
    public private(set) var hostedEstates: HostedEstatesDisplayState = .notLoaded
    /// The latest completed request to open the moot-mgr setup window. The
    /// code it may carry is shown on screen only: never logged or stored (R-332).
    public internal(set) var managerSetupWindow: ManagerSetupWindowOutcome? = nil
    public internal(set) var isOpeningManagerSetupWindow = false
    /// Receives one diagnostic line per completed setup-window request. The
    /// line names the outcome kind only, never the code.
    var managerSetupLog: @Sendable (String) -> Void = { line in
        managerSetupLogger.info("\(line, privacy: .public)")
    }
    public let setupModel: CommunitySetupModel
    public let captureModel: CommunityCaptureModel
    public let operationsWorkspaceModel: CommunityOperationsWorkspaceModel
    public let reviewCenterModel: ReviewCenterModel
    public let obsidianSyncModel: ObsidianSyncModel
    public let transferModel: TransferModel
    public let lanControlModel: LANControlModel

    // The admitted shared call surface carries tool calls, the first-party
    // hosted-estates read and the manager setup-window request; this model
    // never needs direct storage access.
    private(set) var bridge: (any MootEstateCalling)?
    private let connector: any CommunityDaemonConnecting
    private let liveCaptureService: DaemonCommunityCaptureService?
    private let featureCallerBox: CommunityFeatureCallerBox
    private(set) var connectionAttempt = UUID()
    private var hostedEstatesRefreshGeneration: UInt64 = 0
    var managerSetupGeneration: UInt64 = 0

    public init(
        connector: (any CommunityDaemonConnecting)? = nil,
        setupService: (any CommunityEstateLifecycleServicing)? = nil,
        captureService: (any CommunityCaptureServicing)? = nil,
        reviewPort: (any ReviewCenterPort)? = nil,
        obsidianPort: (any ObsidianSyncPort)? = nil,
        transferPort: (any TransferPort)? = nil,
        lanPort: (any LANControlPort)? = nil
    ) {
        self.connector = connector ?? CommunityDaemonConnections.live()
        let liveFeatureCallerBox = CommunityFeatureCallerBox()
        featureCallerBox = liveFeatureCallerBox
        setupModel = CommunitySetupModel(
            service: setupService ?? DaemonCommunityEstateLifecycleService(
                callerBox: liveFeatureCallerBox
            )
        )
        if let captureService {
            liveCaptureService = nil
            captureModel = CommunityCaptureModel(service: captureService)
        } else {
            let live = DaemonCommunityCaptureService()
            liveCaptureService = live
            captureModel = CommunityCaptureModel(service: live)
        }
        let workspace = CommunityOperationsWorkspaceModel(
            reviewPort: reviewPort ?? DaemonReviewCenterPort(callerBox: liveFeatureCallerBox),
            obsidianPort: obsidianPort ?? DaemonObsidianSyncPort(callerBox: liveFeatureCallerBox),
            transferPort: transferPort ?? DaemonTransferPort(callerBox: liveFeatureCallerBox),
            lanPort: lanPort ?? DaemonLANControlPort(callerBox: liveFeatureCallerBox)
        )
        operationsWorkspaceModel = workspace
        reviewCenterModel = workspace.reviewModel
        obsidianSyncModel = workspace.obsidianModel
        transferModel = workspace.transferModel
        lanControlModel = workspace.lanModel
    }

    public func start() async {
        let attempt = UUID()
        connectionAttempt = attempt
        connectionState = .starting
        bridge = nil
        estateIdentity = nil
        hostedEstates = .notLoaded
        managerSetupGeneration += 1
        managerSetupWindow = nil
        isOpeningManagerSetupWindow = false
        await liveCaptureService?.attach(nil)
        await featureCallerBox.attach(nil)

        let connection = await connector.connect()
        guard connectionAttempt == attempt else { return }
        connectionState = connection.state
        guard case .ready(let identity) = connection.state,
              let caller = connection.caller else {
            return
        }
        bridge = caller
        estateIdentity = identity
        await liveCaptureService?.attach(caller)
        await featureCallerBox.attach(caller)
        await setupModel.refresh()
        guard setupReceiptMatches(identity) else {
            if case .ready = setupModel.state {
                connectionState = .blocked(reason: "estate-identity-mismatch")
                bridge = nil
                estateIdentity = nil
                await liveCaptureService?.attach(nil)
                await featureCallerBox.attach(nil)
            }
            return
        }
        await refreshHostedEstates()
        await captureModel.loadChoices()
        let reviewKindToRestore = reviewCenterModel.activeSession?.kind
        await reviewCenterModel.loadDashboard()
        if let reviewKindToRestore {
            await reviewCenterModel.loadSession(kind: reviewKindToRestore)
        }
        await obsidianSyncModel.loadStatus()
        await obsidianSyncModel.loadAuthorizationState()
        await transferModel.refreshImportJobStatus()
        await transferModel.refreshExportJobStatus()
        await lanControlModel.loadServingStatus()
        await lanControlModel.loadServingPolicy()
    }

    /// Read the hosted estates through the current admitted, identity-checked caller.
    public func refreshHostedEstates() async {
        hostedEstatesRefreshGeneration += 1
        let generation = hostedEstatesRefreshGeneration
        guard let bridge, isEstateReady else {
            hostedEstates = .notLoaded
            return
        }
        let attempt = connectionAttempt
        let result = await HostedEstatesReader.read(from: bridge)
        // Only the latest refresh on the current connection may publish its listing.
        guard connectionAttempt == attempt, hostedEstatesRefreshGeneration == generation else { return }
        guard isEstateReady else {
            hostedEstates = .notLoaded
            return
        }
        switch result {
        case .success(let listing):
            hostedEstates = .loaded(listing)
        case .failure(let failure):
            hostedEstates = .unavailable(failure)
        }
    }

    public func recall() async {
        guard let bridge, isEstateReady else { return }
        let result = await bridge.callToolFull("moot_memory_search", arguments: [
            "query": .string(recallQuery),
            "limit": .integer(20),
        ])
        // The reply's structured rows become the pane's human rendering; the
        // verbatim wire text survives inside the outcome for the labeled
        // "Estate reply" disclosure (census com.recall.result R-C6,
        // com.recall.empty R-C7).
        recallOutcome = CommunityRecallPresentation.outcome(of: result)
    }

    private func setupReceiptMatches(_ identity: EstateIdentity) -> Bool {
        guard case .ready(let receipt) = setupModel.state,
              case .daemon(let estateID, _) = identity else { return false }
        return receipt.estate.id == estateID
    }

}
