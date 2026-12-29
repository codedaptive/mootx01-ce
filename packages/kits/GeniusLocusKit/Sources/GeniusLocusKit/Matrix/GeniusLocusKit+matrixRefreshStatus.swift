import Foundation

public extension GeniusLocusKit {
    func matrixRefreshStatus(_ handle: EstateHandle) async throws -> MatrixRefreshStatus {
        let worker = try matrixWorker(for: handle)
        do {
            return try await worker.status()
        } catch {
            throw remap(verb: "matrixRefreshStatus", estateID: handle.estateUUID.uuidString, error: error)
        }
    }
}
