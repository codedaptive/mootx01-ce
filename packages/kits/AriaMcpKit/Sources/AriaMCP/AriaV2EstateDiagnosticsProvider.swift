import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import SubstrateTypes

/// Injection seam for the lower estate APIs.  Each method returns an
/// operation-specific value, so ARIA never reparses a legacy tool response.
public protocol AriaV2EstateDiagnosticsProvider: Sendable {
    func ping(context: AriaV2EstateDiagnosticsContext) async throws -> AriaV2EstatePingResult
    func status(context: AriaV2EstateDiagnosticsContext) async throws -> AriaV2EstateStatusData
    func map(context: AriaV2EstateDiagnosticsContext) async throws -> AriaV2EstateMapData
    func drains(context: AriaV2EstateDiagnosticsContext) async throws -> AriaV2DrainStatusData
    func rebuild(context: AriaV2EstateDiagnosticsContext) async throws -> AriaV2RebuildStatusData
    func timing(context: AriaV2EstateDiagnosticsContext) async throws -> AriaV2TimingReportData
}
