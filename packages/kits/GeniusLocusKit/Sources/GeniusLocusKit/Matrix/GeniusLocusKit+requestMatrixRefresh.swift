import Foundation

public extension GeniusLocusKit {
    @discardableResult
    func requestMatrixRefresh(_ handle: EstateHandle, now: Date,
                              frozen: Bool = false, limits: MatrixRefreshLimits = .init()) async throws -> MatrixRefreshDisposition {
        try await requestMatrixRefresh(forVerb: "requestMatrixRefresh", handle, now: now, frozen: frozen, limits: limits)
    }
}
